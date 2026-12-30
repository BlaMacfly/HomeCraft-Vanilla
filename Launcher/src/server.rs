//! authserver et worldserver (AzerothCore) : génération des configurations, royaume, démarrage, console, arrêt propre.

use crate::db::{port_open, MySql, CREATE_NO_WINDOW};
use crate::paths::{Layout, AUTH_PORT, CLIENT_BUILD, DB_AUTH, DB_CHARACTERS, DB_PLAYERBOTS, DB_PORT, DB_WORLD, WORLD_PORT};
use crate::settings::Settings;
use mysql::prelude::*;
use std::io::{BufRead, BufReader, Write};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Remplace « Clé = valeur » (clé exacte, hors commentaires). Erreur si la clé n'existe pas dans le modèle.
fn set_conf_value(lines: &mut [String], key: &str, value: &str) -> Result<(), String> {
    for l in lines.iter_mut() {
        let trimmed = l.trim_start();
        if let Some(rest) = trimmed.strip_prefix(key) {
            if rest.trim_start().starts_with('=') {
                *l = format!("{key} = {value}");
                return Ok(());
            }
        }
    }
    Err(format!("clé absente du modèle : {key}"))
}

/// Mode Low Computer : valeurs de worldserver.conf qui allègent le serveur pour un PC modeste (4 Go, processeur lent).
/// Clés relevées dans le worldserver.conf.dist du cœur (AzerothCore n'a pas de GridCleanUpDelay : ses zones vides se
/// déchargent d'elles-mêmes). Les bots (le plus gros de la charge) sont en plus coupés dans playerbots.conf et MySQL
/// réduit sa mémoire (my.ini).
pub const LOW_COMPUTER_WORLD: &[(&str, &str)] = &[
    // Mise à jour des cartes toutes les 50 ms au lieu de 10 ms (modèle) : nettement moins de calcul, jeu fluide.
    ("MapUpdateInterval", "50"),
    // Distances de visibilité réduites (100 / 170 / 250 m dans le modèle) : moins d'objets suivis et envoyés au client.
    ("Visibility.Distance.Continents", "60"),
    ("Visibility.Distance.Instances", "100"),
    ("Visibility.Distance.BGArenas", "150"),
    // Instances vides déchargées après 5 minutes au lieu de 30 : moins de mémoire.
    ("Instance.UnloadDelay", "300000"),
];

fn db_info(creds: &crate::credentials::DbCredentials, db: &str) -> String {
    format!("\"127.0.0.1;{DB_PORT};{};{};{db}\"", creds.user, creds.password)
}

fn write_conf(out: &Path, lines: &[String], extra: &[(String, String)]) -> Result<(), String> {
    let mut text = lines.join("\n");
    if !extra.is_empty() {
        text.push_str("\n\n# --- HomeCraft : clés hors modèle (lues par le cœur patché Playerbot) ---\n");
        for (k, v) in extra {
            text.push_str(&format!("{k} = {v}\n"));
        }
    }
    text.push('\n');
    std::fs::write(out, text).map_err(|e| format!("{} : {e}", out.display()))
}

fn read_dist(cfg: &Path, name: &str) -> Result<Vec<String>, String> {
    let p = cfg.join(name);
    let tpl = std::fs::read_to_string(&p).map_err(|e| format!("{} : {e}", p.display()))?;
    Ok(tpl.lines().map(str::to_string).collect())
}

/// Port de Tools/New-ServerConfig.ps1 : les .conf sont régénérés à chaque démarrage.
/// `authserver.conf`, `worldserver.conf` et `modules/*.conf` (copies des modèles avec surcharges).
pub fn generate_configs(layout: &Layout, db: &MySql, settings: &Settings) -> Result<(), String> {
    let cfg = layout.server_config();
    let log_dir = layout.server_logs();
    std::fs::create_dir_all(&log_dir).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(layout.server_data()).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(cfg.join("modules")).map_err(|e| e.to_string())?;
    let creds = db.creds();
    let q = |p: PathBuf| format!("\"{}\"", Layout::conf_path(&p));
    // Arbre source donné au serveur (corrigé le 2026-12-30, panne du premier démarrage de la 1.0.2) :
    // - poste de développement déclaré (HOMECRAFT_WOTLK_CORE_SOURCE) : dépôt complet, updater sur les quatre bases ;
    // - installation d'utilisateur : mini-arbre livré `Server/Database/source` (SQL de acore_playerbots), updater
    //   seulement sur acore_playerbots ; auth, characters et world viennent des dumps et des migrations.
    // `SourceDirectory` n'est plus jamais vide : vide, AzerothCore prenait le chemin des sources compilé dans le
    // binaire (`C:/hc10/…`, absent chez l'utilisateur) pour remplir la base PlayerBots vide, échouait et s'arrêtait.
    // Chemin passé par la racine sans espace : le serveur transmet ces fichiers au client mysql.
    let dev_source = layout.core_source_dir();
    let source = match &dev_source {
        Some(p) => p.clone(),
        None => layout.short_root().map(|r| r.join("Server").join("Database").join("source")).unwrap_or_else(|_| layout.bundled_sql_source()),
    };
    let playerbots_updates = layout.playerbots_sql_available();
    let updates_mask: u32 = if dev_source.is_some() { 15 } else if playerbots_updates { 8 } else { 0 };
    let source_conf = q(source.clone());
    let mysql_exe = q(layout.mysql_bin().join("mysql.exe"));

    // authserver.conf
    let mut a = read_dist(&cfg, "authserver.conf.dist")?;
    set_conf_value(&mut a, "LogsDir", &q(log_dir.clone()))?;
    set_conf_value(&mut a, "RealmServerPort", &AUTH_PORT.to_string())?;
    set_conf_value(&mut a, "BindIP", "\"127.0.0.1\"")?;
    set_conf_value(&mut a, "PidFile", &q(log_dir.join("authserver.pid")))?;
    set_conf_value(&mut a, "LoginDatabaseInfo", &db_info(creds, DB_AUTH))?;
    set_conf_value(&mut a, "Updates.EnableDatabases", if updates_mask & 1 != 0 { "1" } else { "0" })?;
    set_conf_value(&mut a, "Updates.AutoSetup", "1")?;
    set_conf_value(&mut a, "SourceDirectory", &source_conf)?;
    set_conf_value(&mut a, "MySQLExecutable", &mysql_exe)?;
    write_conf(&cfg.join("authserver.conf"), &a, &[])?;

    // worldserver.conf
    let mut w = read_dist(&cfg, "worldserver.conf.dist")?;
    set_conf_value(&mut w, "RealmID", "1")?;
    set_conf_value(&mut w, "WorldServerPort", &WORLD_PORT.to_string())?;
    set_conf_value(&mut w, "BindIP", "\"127.0.0.1\"")?;
    set_conf_value(&mut w, "LoginDatabaseInfo", &db_info(creds, DB_AUTH))?;
    set_conf_value(&mut w, "WorldDatabaseInfo", &db_info(creds, DB_WORLD))?;
    set_conf_value(&mut w, "CharacterDatabaseInfo", &db_info(creds, DB_CHARACTERS))?;
    set_conf_value(&mut w, "DataDir", &q(layout.server_data()))?;
    set_conf_value(&mut w, "LogsDir", &q(log_dir.clone()))?;
    set_conf_value(&mut w, "PidFile", &q(log_dir.join("worldserver.pid")))?;
    set_conf_value(&mut w, "Console.Enable", "1")?;
    set_conf_value(&mut w, "Ra.Enable", "0")?;
    set_conf_value(&mut w, "SOAP.Enabled", "0")?;
    set_conf_value(&mut w, "Updates.EnableDatabases", &(updates_mask & 7).to_string())?;
    set_conf_value(&mut w, "Updates.AutoSetup", "1")?;
    set_conf_value(&mut w, "SourceDirectory", &source_conf)?;
    set_conf_value(&mut w, "MySQLExecutable", &mysql_exe)?;
    // Obligatoire : Warden rejette le client 3.4.3 et HermesProxy ne relaie pas ses paquets.
    set_conf_value(&mut w, "Warden.Enabled", "0")?;
    set_conf_value(&mut w, "FlashAtStart", "0")?;
    // Défis Sylvania (mod-challenge-modes, mod-survival) : défis choisis, récompenses et jauges Survival enregistrés
    // dans character_settings, que le cœur ne charge ni n'enregistre sans cette option (0 dans le modèle : les défis
    // étaient perdus à la reconnexion). Canal d'addons nécessaire aux jauges de l'addon Sylvania Survival.
    set_conf_value(&mut w, "EnablePlayerSettings", "1")?;
    set_conf_value(&mut w, "AddonChannel", "1")?;
    let mut extra = vec![
        ("PlayerbotsDatabaseInfo".to_string(), db_info(creds, DB_PLAYERBOTS)),
        ("Playerbots.Updates.EnableDatabases".to_string(), if updates_mask & 8 != 0 { "1".to_string() } else { "0".to_string() }),
    ];
    for opt in crate::conf_catalog::options_for(crate::conf_catalog::ConfFile::World) {
        let v = crate::conf_catalog::value(&settings.conf, opt);
        // Options ajoutées par Build/azerothcore-patches/homecraft.patch (absentes du modèle) : en fin de fichier.
        if opt.key.starts_with("HomeCraft.") {
            extra.push((opt.key.to_string(), crate::conf_catalog::conf_value(opt, v)));
        } else {
            set_conf_value(&mut w, opt.key, &crate::conf_catalog::conf_value(opt, v))?;
        }
    }
    // Mode Low Computer : serveur allégé (prioritaire sur l'onglet Monde ; PlayerBots coupés dans playerbots.conf).
    if settings.low_computer {
        for (k, v) in LOW_COMPUTER_WORLD {
            set_conf_value(&mut w, k, v)?;
        }
    }
    write_conf(&cfg.join("worldserver.conf"), &w, &extra)?;

    // Modules : chaque modèle copié en .conf, avec surcharges pour playerbots et l'AHBot.
    let modules = cfg.join("modules");
    let mut dists: Vec<PathBuf> = std::fs::read_dir(&modules)
        .map_err(|e| format!("{} : {e}", modules.display()))?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.to_string_lossy().ends_with(".conf.dist"))
        .collect();
    dists.sort();
    for dist in dists {
        let name = dist.file_name().unwrap().to_string_lossy().replace(".conf.dist", ".conf");
        // Base : le .conf existant (il conserve l'activation des modules et les modifications faites à la main via
        // l'onglet Modules) ; le modèle .conf.dist si le .conf manque ou s'il lui manque une clé gérée.
        let conf_path = modules.join(&name);
        let from_dist: Vec<String> = std::fs::read_to_string(&dist).map_err(|e| e.to_string())?.lines().map(str::to_string).collect();
        let from_conf: Option<Vec<String>> = std::fs::read_to_string(&conf_path).ok().map(|t| t.lines().map(str::to_string).collect());
        let mut lines = match from_conf {
            Some(mut existing) => {
                if apply_module_overrides(&name, &mut existing, creds, settings).is_ok() { existing } else { from_dist }
            }
            None => {
                let mut lines = from_dist;
                // Première génération : Survival proposé à l'autel des défis (désactivé dans le modèle du dépôt ; chaque
                // joueur reste libre de le choisir ou non). Ensuite, l'état vient du .conf (onglet Modules).
                if name == "mod_survival.conf" {
                    set_conf_value(&mut lines, "Survival.Enabled", "1")?;
                }
                lines
            }
        };
        apply_module_overrides(&name, &mut lines, creds, settings)?;
        if name == "playerbots.conf" {
            low_computer_playerbots(&mut lines, settings.low_computer)?;
            // Lu par mod-playerbots (Playerbots.cpp, valeur par défaut « vrai ») dans ce fichier, chargé après
            // worldserver.conf : la valeur écrite seulement dans worldserver.conf était écrasée par le 1 du modèle.
            set_conf_value(&mut lines, "Playerbots.Updates.EnableDatabases", if updates_mask & 8 != 0 { "1" } else { "0" })?;
        }
        // Pont IA (clés lues par Build/azerothcore-patches/playerbots-llm.patch, hors modèle : retirées puis réécrites
        // en fin de fichier à chaque génération).
        let extra: Vec<(String, String)> = if name == "playerbots.conf" {
            let ai = crate::ai_bridge::conf_values(layout);
            lines.retain(|l| !ai.iter().any(|(k, _)| l.trim_start().strip_prefix(k).map(|r| r.trim_start().starts_with('=')).unwrap_or(false)));
            while lines.last().map(|l| l.trim().is_empty() || l.starts_with("# --- HomeCraft")).unwrap_or(false) {
                lines.pop();
            }
            ai.into_iter().map(|(k, v)| (k.to_string(), v)).collect()
        } else {
            Vec::new()
        };
        write_conf(&conf_path, &lines, &extra)?;
    }
    Ok(())
}

/// Marqueur laissé dans playerbots.conf quand le mode Low Computer coupe le module : il garde la valeur choisie dans
/// l'onglet Modules, rétablie à la sortie du mode.
const LOW_COMPUTER_MARK: &str = "# HomeCraft Low Computer : AiPlayerbot.Enabled coupé, valeur à rétablir = ";

/// Mode Low Computer : module de bots désactivé (`AiPlayerbot.Enabled = 0`) ; hors de ce mode, la valeur d'avant est rétablie.
fn low_computer_playerbots(lines: &mut Vec<String>, low: bool) -> Result<(), String> {
    let mark = lines.iter().position(|l| l.starts_with(LOW_COMPUTER_MARK));
    if low {
        if mark.is_none() {
            let before = crate::modules_catalog::read_key(&lines.join("\n"), "AiPlayerbot.Enabled").unwrap_or_else(|| "1".into());
            set_conf_value(lines, "AiPlayerbot.Enabled", "0")?;
            lines.push(format!("{LOW_COMPUTER_MARK}{before}"));
        } else {
            set_conf_value(lines, "AiPlayerbot.Enabled", "0")?;
        }
    } else if let Some(i) = mark {
        let before = lines[i][LOW_COMPUTER_MARK.len()..].trim().to_string();
        lines.remove(i);
        set_conf_value(lines, "AiPlayerbot.Enabled", if before == "0" { "0" } else { "1" })?;
    }
    Ok(())
}

/// Surcharges du launcher sur un `.conf` de module (clés gérées : base, bots, AHBot).
fn apply_module_overrides(name: &str, lines: &mut [String], creds: &crate::credentials::DbCredentials, settings: &Settings) -> Result<(), String> {
    {
        if name == "mod_survival.conf" {
            // Le module ne s'active que sur le royaume indiqué : celui de worldserver.conf (RealmID = 1).
            set_conf_value(lines, "Survival.RealmID", "1")?;
        }
        if name == "playerbots.conf" {
            set_conf_value(lines, "PlayerbotsDatabaseInfo", &db_info(creds, DB_PLAYERBOTS))?;
            let bots = if settings.low_computer { 0 } else { settings.random_bots.min(crate::settings::MAX_RANDOM_BOTS) };
            set_conf_value(lines, "AiPlayerbot.MinRandomBots", &bots.to_string())?;
            set_conf_value(lines, "AiPlayerbot.MaxRandomBots", &bots.to_string())?;
            set_conf_value(lines, "AiPlayerbot.RandomBotAutologin", if bots > 0 { "1" } else { "0" })?;
            // Serveur de commandes TCP du module (port 8888 par défaut, à l'écoute sur TOUTES les interfaces, sans
            // authentification) : inutile en solo et contraire à la règle « tout sur 127.0.0.1 ». 0 = désactivé.
            // Constaté au premier lancement réel (Tests/Test-Launcher.ps1, 2026-10-16).
            set_conf_value(lines, "AiPlayerbot.CommandServerPort", "0")?;
            for opt in crate::conf_catalog::options_for(crate::conf_catalog::ConfFile::Playerbots) {
                let v = crate::conf_catalog::value(&settings.conf, opt);
                set_conf_value(lines, opt.key, &crate::conf_catalog::conf_value(opt, v))?;
            }
        } else if name == "mod_ahbot.conf" {
            let on = settings.ahbot_enabled && settings.ahbot_account > 0 && settings.ahbot_guid > 0;
            set_conf_value(lines, "AuctionHouseBot.EnableSeller", if on { "1" } else { "0" })?;
            set_conf_value(lines, "AuctionHouseBot.Account", &settings.ahbot_account.to_string())?;
            set_conf_value(lines, "AuctionHouseBot.GUID", &settings.ahbot_guid.to_string())?;
        }
    }
    Ok(())
}

/// Active ou désactive un module en écrivant sa clé dans `configs/modules/<conf>` (créé depuis le modèle si absent).
pub fn set_module_enabled(layout: &Layout, module_id: &str, enabled: bool) -> Result<(), String> {
    let def = crate::modules_catalog::find(module_id).ok_or_else(|| format!("module inconnu : {module_id}"))?;
    let conf = def.conf.ok_or_else(|| format!("{} : pas de fichier de configuration", def.label))?;
    let (key, on, off) = def.enable.ok_or_else(|| format!("{} : pas de clé d'activation", def.label))?;
    let modules = layout.server_config().join("modules");
    let path = modules.join(conf);
    let text = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(_) => std::fs::read_to_string(modules.join(format!("{conf}.dist"))).map_err(|e| format!("{conf}.dist : {e}"))?,
    };
    let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
    set_conf_value(&mut lines, key, if enabled { on } else { off })?;
    write_conf(&path, &lines, &[])
}

/// Rétablit le modèle d'un module : supprime son `.conf`, régénéré depuis le `.conf.dist` au prochain démarrage
/// (ou immédiatement si la base est joignable, par `generate_configs`).
pub fn reset_module_conf(layout: &Layout, module_id: &str) -> Result<(), String> {
    let def = crate::modules_catalog::find(module_id).ok_or_else(|| format!("module inconnu : {module_id}"))?;
    let conf = def.conf.ok_or_else(|| format!("{} : pas de fichier de configuration", def.label))?;
    let path = layout.server_config().join("modules").join(conf);
    if path.is_file() {
        std::fs::remove_file(&path).map_err(|e| format!("{} : {e}", path.display()))?;
    }
    // Copie du modèle pour que le bouton « Ouvrir » et l'état restent cohérents sans attendre un démarrage.
    let dist = layout.server_config().join("modules").join(format!("{conf}.dist"));
    std::fs::copy(&dist, &path).map_err(|e| format!("{} : {e}", dist.display()))?;
    Ok(())
}

/// Royaume local : ligne `realmlist` id 1 (INSERT … ON DUPLICATE KEY UPDATE : authserver refuse de démarrer sans
/// royaume, et le dump du royaume livre la table vide).
pub fn ensure_realm(db: &MySql, realm_name: &str) -> Result<(), String> {
    let mut c = db.root_conn()?;
    let rn = realm_name.replace('\'', "''");
    c.query_drop(format!(
        "INSERT INTO {DB_AUTH}.realmlist (id, name, address, localAddress, localSubnetMask, port, icon, flag, timezone, allowedSecurityLevel, population, gamebuild) \
         VALUES (1, '{rn}', '127.0.0.1', '127.0.0.1', '255.255.255.0', {WORLD_PORT}, 0, 0, 0, 0, 0, {CLIENT_BUILD}) \
         ON DUPLICATE KEY UPDATE name='{rn}', address='127.0.0.1', localAddress='127.0.0.1', localSubnetMask='255.255.255.0', port={WORLD_PORT}, gamebuild={CLIENT_BUILD}"
    ))
    .map_err(|e| e.to_string())?;
    // Builds acceptés par authserver (RealmList::LoadBuildInfo) : le dump d'authentification du royaume est livré en
    // schéma seul, table build_info vide, et authserver refusait alors tout client 3.3.5a (WOW_FAIL_VERSION_INVALID,
    // code 9 au défi ; constaté le 2026-11-01 avec Tests\wowclient). Ligne identique à data/sql/base/db_auth/build_info.sql
    // d'AzerothCore ; INSERT IGNORE : une ligne existante n'est jamais modifiée.
    c.query_drop(format!(
        "INSERT IGNORE INTO {DB_AUTH}.build_info (build, majorVersion, minorVersion, bugfixVersion, hotfixVersion, winAuthSeed, win64AuthSeed, mac64AuthSeed, winChecksumSeed, macChecksumSeed) \
         VALUES ({CLIENT_BUILD}, 3, 3, 5, 'a', NULL, NULL, NULL, 'CDCBBD5188315E6B4D19449D492DBCFAF156A347', 'B706D13FF2F4018839729461E3F8A0E2B5FDC034')"
    ))
    .map_err(|e| format!("build_info : {e}"))?;
    Ok(())
}

/// Arguments communs : exécutable et `-c <conf>` depuis la racine courte (chemin sans espace).
fn server_paths(layout: &Layout, exe: &str, conf: &str) -> Result<(PathBuf, PathBuf, PathBuf), String> {
    let short = layout.short_root()?;
    let bin = short.join("Server").join("acore");
    Ok((bin.join(exe), bin.join("configs").join(conf), bin))
}

/// authserver ou worldserver restés en marche après une fermeture forcée du launcher (plantage, fin de tâche) : ils
/// gardent leurs ports et le démarrage suivant échouait (« le port 3725 est déjà utilisé », Test-Integration 3b du
/// 2026-12-13). Seuls les processus lancés depuis le dossier Server\acore de cette installation sont arrêtés (chemins
/// canonisés : jonction C:\hcw et noms courts compris), jamais un autre serveur du PC. Renvoie « authserver 1234 »…
pub fn stop_leftovers(layout: &Layout) -> Vec<String> {
    if !port_open(AUTH_PORT) && !port_open(WORLD_PORT) {
        return Vec::new();
    }
    let procs = crate::db::processes_from(&["authserver", "worldserver"], &layout.server_bin());
    let mut stopped = Vec::new();
    for (name, pid) in procs {
        let ok = Command::new("taskkill")
            .args(["/PID", &pid.to_string(), "/T", "/F"])
            .creation_flags(CREATE_NO_WINDOW)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if ok {
            stopped.push(format!("{name} {pid}"));
        }
    }
    if !stopped.is_empty() {
        // Le temps que Windows libère les ports.
        let start = Instant::now();
        while (port_open(AUTH_PORT) || port_open(WORLD_PORT)) && start.elapsed() < Duration::from_secs(15) {
            std::thread::sleep(Duration::from_millis(300));
        }
    }
    stopped
}

pub struct AuthServer {
    child: Child,
}

impl AuthServer {
    pub fn start(layout: &Layout, timeout: Duration) -> Result<AuthServer, String> {
        if port_open(AUTH_PORT) {
            return Err(format!("le port {AUTH_PORT} est déjà utilisé par un autre programme"));
        }
        let (exe, conf, bin) = server_paths(layout, "authserver.exe", "authserver.conf")?;
        let logs = layout.server_logs();
        std::fs::create_dir_all(&logs).map_err(|e| e.to_string())?;
        let out = std::fs::File::create(logs.join("authserver.stdout.log")).map_err(|e| e.to_string())?;
        let err = std::fs::File::create(logs.join("authserver.stderr.log")).map_err(|e| e.to_string())?;
        let mut child = Command::new(&exe)
            .arg("-c")
            .arg(&conf)
            .current_dir(&bin)
            .creation_flags(CREATE_NO_WINDOW)
            .stdin(Stdio::null())
            .stdout(Stdio::from(out))
            .stderr(Stdio::from(err))
            .spawn()
            .map_err(|e| format!("authserver : {e}"))?;
        let start = Instant::now();
        while start.elapsed() < timeout {
            if port_open(AUTH_PORT) {
                return Ok(AuthServer { child });
            }
            if let Ok(Some(st)) = child.try_wait() {
                let hint = std::fs::read_to_string(logs.join("authserver.stderr.log")).unwrap_or_default();
                let hint = hint.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("").chars().take(200).collect::<String>();
                return Err(format!("authserver s'est arrêté (code {:?}) {hint} — voir Logs/server/Auth.log", st.code()));
            }
            std::thread::sleep(Duration::from_millis(300));
        }
        let _ = child.kill();
        Err("authserver ne répond pas dans le délai imparti".into())
    }

    pub fn is_running(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    /// authserver n'a pas de console : arrêt par terminaison (il est sans état).
    pub fn stop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Dernières lignes de console avant une étape longue et muette d'un premier démarrage (base neuve) : tant que l'une
/// d'elles est la dernière ligne lue, l'attente du monde est prolongée (orchestrateur, une heure au plus). À relever
/// en mesurant un premier démarrage : voir Documentation/08-Portage-1.0-Etat.md.
/// Mesure du 2026-12-13 (Test-Integration, base neuve, 40 bots, monde prêt en 393 s) : silence de 66 s après « No
/// guilds found… » (chargement de mod-playerbots : nœuds de voyage, caches d'objets ; cette ligne n'apparaît que tant
/// qu'aucune guilde n'existe, donc au premier démarrage), 12 s après « Initializing mod-playerbots » (création des
/// comptes et personnages de bots). Sur un PC plus lent ou avec beaucoup de bots, ces étapes peuvent dépasser l'attente
/// de base de 20 min.
pub const LONG_STEPS: &[&str] = &[
    "No guilds found in database, resetting guild cache",
    "Load Playerbots Config...",
    "Initializing mod-playerbots",
    "Creating random bot characters...",
];

pub struct WorldServer {
    child: Child,
    stdin: Option<ChildStdin>,
    pub world_ready: Arc<AtomicBool>,
    /// Passe à vrai quand la console confirme « All players saved. » (réponse à `saveall`)
    players_saved: Arc<AtomicBool>,
    /// Vrai pendant une étape longue et silencieuse d'un premier démarrage (voir LONG_STEPS) : l'attente du monde est
    /// alors prolongée par l'orchestrateur.
    pub long_step: Arc<AtomicBool>,
    /// Dernières lignes de la console (stdout et stderr), pour expliquer un échec de démarrage.
    tail: Arc<std::sync::Mutex<std::collections::VecDeque<String>>>,
    /// Lecteurs de la console : attendus après la fin du processus pour ne perdre aucune ligne du diagnostic.
    readers: Vec<std::thread::JoinHandle<()>>,
}

/// Lignes de console conservées pour le diagnostic.
const TAIL_LINES: usize = 80;

/// Cause reconnue dans la console de worldserver, en français, avec la marche à suivre. Les motifs viennent des
/// messages d'AzerothCore (DBUpdater, DatabaseLoader, DBCStores, réseau) ; la première ligne reconnue l'emporte.
pub fn diagnose_world_console(lines: &[String]) -> Option<String> {
    let find = |pat: &str| lines.iter().find(|l| l.contains(pat));
    if let Some(l) = find("Could not populate the") {
        let db = l.split("Could not populate the ").nth(1).and_then(|s| s.split(' ').next()).unwrap_or("?").to_string();
        let path = lines.iter().find_map(|x| x.split("Directory \"").nth(1).and_then(|s| s.split('"').next()).map(str::to_string));
        let applying = lines.iter().rev().find_map(|x| x.split(">> Applying '").nth(1).and_then(|s| s.split('\'').next()).map(str::to_string));
        return Some(match (path, applying) {
            // Dossier des SQL d'installation absent (panne de la 1.0.2 : chemin des sources du poste de build).
            (Some(p), _) => format!(
                "la base {db} est vide et le serveur n'a pas trouvé ses fichiers SQL d'installation (dossier cherché : {p}). \
                 Installation incomplète ou ancienne version : installez la dernière version du package par-dessus (vos \
                 personnages, comptes et réglages, dans UserData, sont conservés)."
            ),
            // Fichiers présents mais l'un d'eux n'a pas pu être appliqué (fichier abîmé, MySQL interrompue).
            (None, Some(f)) => format!(
                "la base {db} est vide et le fichier d'installation « {f} » n'a pas pu être appliqué (fichier abîmé ou \
                 MySQL interrompue). Installez la dernière version du package par-dessus (UserData est conservé), puis \
                 redémarrez. Si l'erreur persiste, joignez le diagnostic (onglet Sauvegardes) à votre demande d'aide."
            ),
            (None, None) => format!("le remplissage de la base {db}, vide, a échoué. Voir Logs/server/worldserver.console.log."),
        });
    }
    if let Some(l) = find("Could not update the") {
        return Some(format!("une mise à jour de base de données a échoué ({}). Voir les lignes précédentes ; RÉPARER réimporte les bases manquantes.", l.trim()));
    }
    if find("Could not prepare statements").is_some() || (find("Table '").is_some() && find("doesn't exist").is_some()) {
        return Some("le schéma d'une base ne correspond pas à ce serveur (table ou colonne manquante). Utilisez RÉPARER, ou réimportez la base monde.".into());
    }
    if find("NOT opened").is_some() || find("Access denied").is_some() || find("Can't connect to MySQL").is_some() {
        return Some("connexion à la base de données impossible (MySQL arrêtée, identifiants ou base absente). Utilisez RÉPARER.".into());
    }
    if find("outdated DBC").is_some() || find("DBC files").is_some() {
        return Some("fichiers DBC du client absents ou d'une autre version (3.3.5a attendue). Utilisez RÉPARER pour ré-extraire les données du client.".into());
    }
    if find("Map file").is_some() && find("does not exist").is_some() || find("vmap").map(|l| l.contains("not found") || l.contains("failed")).unwrap_or(false) {
        return Some("cartes ou collisions du client introuvables. Utilisez RÉPARER pour ré-extraire les données du client.".into());
    }
    if find("Failed to initialize network").is_some() || find("Failed to bind").is_some() {
        return Some(format!("le port {WORLD_PORT} n'a pas pu être ouvert : un autre programme (ou un autre serveur HomeCraft) l'utilise déjà."));
    }
    None
}

impl WorldServer {
    /// Démarre worldserver avec sa console sur l'entrée standard ; chaque ligne de sortie est envoyée dans `sink`.
    pub fn start(layout: &Layout, sink: Sender<String>) -> Result<WorldServer, String> {
        if port_open(WORLD_PORT) {
            return Err(format!("le port {WORLD_PORT} est déjà utilisé par un autre programme"));
        }
        let (exe, conf, bin) = server_paths(layout, "worldserver.exe", "worldserver.conf")?;
        let mut child = Command::new(&exe)
            .arg("-c")
            .arg(&conf)
            .current_dir(&bin)
            .creation_flags(CREATE_NO_WINDOW)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("worldserver : {e}"))?;
        let world_ready = Arc::new(AtomicBool::new(false));
        let players_saved = Arc::new(AtomicBool::new(false));
        let long_step = Arc::new(AtomicBool::new(false));
        let tail = Arc::new(std::sync::Mutex::new(std::collections::VecDeque::with_capacity(TAIL_LINES)));
        let mut readers = Vec::new();
        let stdin = child.stdin.take();
        let stdout = child.stdout.take().ok_or("sortie standard de worldserver indisponible")?;
        let stderr = child.stderr.take().ok_or("sortie d'erreur de worldserver indisponible")?;
        let console_log = layout.server_logs().join("worldserver.console.log");
        let file = std::fs::File::create(&console_log).ok();
        for (reader, is_err) in [(Box::new(stdout) as Box<dyn std::io::Read + Send>, false), (Box::new(stderr), true)] {
            let sink = sink.clone();
            let ready = world_ready.clone();
            let saved = players_saved.clone();
            let long = long_step.clone();
            let tail = tail.clone();
            let mut file = file.as_ref().and_then(|f| f.try_clone().ok());
            readers.push(std::thread::spawn(move || {
                let mut reader = BufReader::new(reader);
                let mut buf = Vec::new();
                loop {
                    buf.clear();
                    match reader.read_until(b'\n', &mut buf) {
                        Ok(0) | Err(_) => break,
                        Ok(_) => {
                            let line = String::from_utf8_lossy(&buf).trim_end().to_string();
                            if line.is_empty() {
                                continue;
                            }
                            long.store(LONG_STEPS.iter().any(|k| line.contains(k)), Ordering::SeqCst);
                            if line.to_ascii_lowercase().contains("all players saved") {
                                saved.store(true, Ordering::SeqCst);
                            }
                            if line.contains("World Initialized") || line.contains("World initialized") {
                                ready.store(true, Ordering::SeqCst);
                            }
                            if let Some(f) = file.as_mut() {
                                let _ = writeln!(f, "{line}");
                            }
                            if let Ok(mut t) = tail.lock() {
                                if t.len() >= TAIL_LINES {
                                    t.pop_front();
                                }
                                t.push_back(line.clone());
                            }
                            // Les barres de progression des updates sont très verbeuses : on filtre les lignes « >> Applying ».
                            if line.starts_with(">> Applying") {
                                continue;
                            }
                            let _ = sink.send(if is_err { format!("[worldserver!] {line}") } else { format!("[worldserver] {line}") });
                        }
                    }
                }
            }));
        }
        Ok(WorldServer { child, stdin, world_ready, players_saved, long_step, tail, readers })
    }

    /// Prêt = port du monde ouvert ET « World Initialized » lu sur la console.
    pub fn wait_ready(&mut self, timeout: Duration) -> Result<(), String> {
        let start = Instant::now();
        while start.elapsed() < timeout {
            if self.world_ready.load(Ordering::SeqCst) && port_open(WORLD_PORT) {
                return Ok(());
            }
            if let Ok(Some(st)) = self.child.try_wait() {
                return Err(format!("worldserver s'est arrêté pendant le chargement (code {:?}), voir Logs/server/worldserver.console.log", st.code()));
            }
            std::thread::sleep(Duration::from_millis(500));
        }
        Err("le serveur de jeu ne répond pas dans le délai imparti".into())
    }

    pub fn is_running(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    /// Explication d'un démarrage du monde qui n'a pas abouti, pour le journal et l'écran (ajouté le 2026-12-30 : le
    /// launcher affichait « le serveur de jeu ne répond pas dans le délai imparti » une seconde après le lancement,
    /// alors que worldserver s'était arrêté, et ses lignes de console n'arrivaient qu'après l'erreur).
    /// Distingue un processus arrêté (code de sortie) d'un processus vivant qui n'a pas fini de charger, reconnaît les
    /// causes connues dans la console et joint ses dernières lignes.
    pub fn failure_report(&mut self, waited: Duration) -> String {
        let exit = self.child.try_wait().ok().flatten();
        if exit.is_some() {
            // Processus terminé : ses lecteurs de console finissent de vider les tubes, on les attend (2 s au plus).
            let until = Instant::now() + Duration::from_secs(2);
            while Instant::now() < until && self.readers.iter().any(|h| !h.is_finished()) {
                std::thread::sleep(Duration::from_millis(50));
            }
        }
        let lines: Vec<String> = self.tail.lock().map(|t| t.iter().cloned().collect()).unwrap_or_default();
        let mut out = match exit {
            Some(st) => match st.code() {
                Some(c) if c < 0 || c > 0xFFFF => format!("worldserver s'est arrêté au bout de {} s (code 0x{:08X} : plantage)", waited.as_secs(), c as u32),
                Some(c) => format!("worldserver s'est arrêté au bout de {} s (code {c})", waited.as_secs()),
                None => format!("worldserver s'est arrêté au bout de {} s", waited.as_secs()),
            },
            None => format!(
                "worldserver tourne toujours mais n'est pas prêt au bout de {} min ({})",
                waited.as_secs() / 60,
                if self.world_ready.load(Ordering::SeqCst) { format!("monde chargé, port {WORLD_PORT} fermé") } else { "chargement du monde inachevé".into() }
            ),
        };
        if let Some(cause) = diagnose_world_console(&lines) {
            out.push_str("\nCause probable : ");
            out.push_str(&cause);
        }
        let last: Vec<&String> = lines.iter().rev().take(15).collect::<Vec<_>>().into_iter().rev().collect();
        if !last.is_empty() {
            out.push_str("\nDernières lignes de la console du serveur (complète : Logs/server/worldserver.console.log) :");
            for l in last {
                out.push_str("\n    ");
                out.push_str(l);
            }
        }
        out
    }

    pub fn send(&mut self, command: &str) -> Result<(), String> {
        match self.stdin.as_mut() {
            Some(s) => writeln!(s, "{command}").and_then(|_| s.flush()).map_err(|e| format!("console : {e}")),
            None => Err("console fermée".into()),
        }
    }

    /// Sauvegarde immédiate de tous les personnages (joueurs et bots) : `saveall`, puis attente de la confirmation
    /// « All players saved. » et d'un court délai pour que les écritures asynchrones partent vers MySQL.
    /// Renvoie vrai si la confirmation a été lue.
    pub fn save_all(&mut self, timeout: Duration) -> bool {
        self.players_saved.store(false, Ordering::SeqCst);
        if self.send("saveall").is_err() {
            return false;
        }
        let start = Instant::now();
        while start.elapsed() < timeout {
            if self.players_saved.load(Ordering::SeqCst) {
                std::thread::sleep(Duration::from_secs(2));
                return true;
            }
            if !self.is_running() {
                return false;
            }
            std::thread::sleep(Duration::from_millis(200));
        }
        false
    }

    /// Arrêt propre en trois temps (corrigé le 2026-10-18 : l'ancien arrêt fermait la console aussitôt après
    /// « server shutdown 1 » ; sur une fin de fichier, la console d'AzerothCore appelle World::StopNow, arrêt brutal
    /// qui abandonnait des opérations en file) :
    /// 1. `saveall` et attente de sa confirmation ;
    /// 2. « server shutdown 1 », console laissée ouverte, attente de la fin normale du processus
    ///    (déconnexion et sauvegarde de chaque personnage, vidage des files SQL) ;
    /// 3. en dernier recours seulement : fermeture de la console, puis terminaison forcée.
    /// Renvoie vrai si l'arrêt a été propre (étape 2).
    pub fn stop(&mut self, timeout: Duration) -> bool {
        self.save_all(Duration::from_secs(30));
        let _ = self.send("server shutdown 1");
        let start = Instant::now();
        while start.elapsed() < timeout {
            if let Ok(Some(_)) = self.child.try_wait() {
                return true;
            }
            std::thread::sleep(Duration::from_millis(200));
        }
        drop(self.stdin.take());
        let grace = Instant::now();
        while grace.elapsed() < Duration::from_secs(30) {
            if let Ok(Some(_)) = self.child.try_wait() {
                return false;
            }
            std::thread::sleep(Duration::from_millis(200));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
        false
    }
}

/// HermesProxy (client 3.4.3) : processus séparé, journal dans Logs/server/hermesproxy.log.
pub struct HermesProxy {
    child: Child,
}

impl HermesProxy {
    pub fn exe(layout: &Layout) -> PathBuf {
        layout.hermes_dir().join("HermesProxy.exe")
    }

    pub fn is_installed(layout: &Layout) -> bool {
        Self::exe(layout).is_file()
    }

    pub fn start(layout: &Layout, extra_args: &str, timeout: Duration) -> Result<HermesProxy, String> {
        let exe = Self::exe(layout);
        if !exe.is_file() {
            return Err(format!("HermesProxy absent : {}", exe.display()));
        }
        if port_open(crate::paths::HERMES_BNET_PORT) {
            return Err(format!("le port {} (HermesProxy) est déjà utilisé", crate::paths::HERMES_BNET_PORT));
        }
        let logs = layout.server_logs();
        std::fs::create_dir_all(&logs).map_err(|e| e.to_string())?;
        let out = std::fs::File::create(logs.join("hermesproxy.log")).map_err(|e| e.to_string())?;
        let err = out.try_clone().map_err(|e| e.to_string())?;
        let mut cmd = Command::new(&exe);
        // Serveur 3.3.5a local : hôte et port d'authentification, build serveur WotLK. Le port d'instance par défaut de
        // HermesProxy (8086) est celui de worldserver : déplacé. Chez un invité multijoueur, 127.0.0.1:3725/8086 sont les
        // redirections du launcher vers l'hôte : HermesProxy les joint exactement comme un serveur local.
        cmd.args(["--set", "ServerAddress=127.0.0.1"])
            .args(["--set", &format!("ServerPort={AUTH_PORT}")])
            .args(["--set", "ServerBuild=12340"])
            .args(["--set", &format!("InstancePort={}", crate::paths::HERMES_INSTANCE_PORT)]);
        for a in extra_args.split_whitespace() {
            cmd.arg(a);
        }
        let mut child = cmd
            .current_dir(layout.hermes_dir())
            .creation_flags(CREATE_NO_WINDOW)
            .stdin(Stdio::null())
            .stdout(Stdio::from(out))
            .stderr(Stdio::from(err))
            .spawn()
            .map_err(|e| format!("HermesProxy : {e}"))?;
        let start = Instant::now();
        while start.elapsed() < timeout {
            if port_open(crate::paths::HERMES_BNET_PORT) {
                return Ok(HermesProxy { child });
            }
            if let Ok(Some(st)) = child.try_wait() {
                return Err(format!("HermesProxy s'est arrêté (code {:?}), voir Logs/server/hermesproxy.log", st.code()));
            }
            std::thread::sleep(Duration::from_millis(300));
        }
        let _ = child.kill();
        Err("HermesProxy ne répond pas dans le délai imparti".into())
    }

    pub fn is_running(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    pub fn stop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn conf(enabled: &str) -> Vec<String> {
        vec!["# modèle".into(), format!("AiPlayerbot.Enabled = {enabled}"), "AiPlayerbot.MinRandomBots = 50".into()]
    }

    #[test]
    fn low_computer_coupe_puis_retablit_les_bots() {
        let mut l = conf("1");
        low_computer_playerbots(&mut l, true).unwrap();
        assert!(l.contains(&"AiPlayerbot.Enabled = 0".to_string()));
        // Deuxième génération en mode Low Computer : la valeur d'origine reste mémorisée.
        low_computer_playerbots(&mut l, true).unwrap();
        assert_eq!(l.iter().filter(|x| x.starts_with(LOW_COMPUTER_MARK)).count(), 1);
        low_computer_playerbots(&mut l, false).unwrap();
        assert!(l.contains(&"AiPlayerbot.Enabled = 1".to_string()));
        assert!(!l.iter().any(|x| x.starts_with(LOW_COMPUTER_MARK)));
    }

    #[test]
    fn low_computer_respecte_un_module_deja_coupe() {
        let mut l = conf("0");
        low_computer_playerbots(&mut l, true).unwrap();
        low_computer_playerbots(&mut l, false).unwrap();
        assert!(l.contains(&"AiPlayerbot.Enabled = 0".to_string()));
        // Hors mode et sans marqueur : rien n'est touché.
        let mut m = conf("1");
        low_computer_playerbots(&mut m, false).unwrap();
        assert_eq!(m, conf("1"));
    }

    #[test]
    fn cles_low_computer_presentes_dans_le_modele() {
        // Le worldserver.conf.dist du cœur est livré dans Server/acore/configs (HOMECRAFT_WOTLK_ROOT pour une installation
        // ailleurs ; absent d'un clone neuf : test ignoré).
        let root = std::env::var("HOMECRAFT_WOTLK_ROOT").map(std::path::PathBuf::from).unwrap_or_else(|_| std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(".."));
        let dist = root.join("Server/acore/configs/worldserver.conf.dist");
        let Ok(text) = std::fs::read_to_string(&dist) else {
            eprintln!("modèle absent, test ignoré : {}", dist.display());
            return;
        };
        let mut lines: Vec<String> = text.lines().map(String::from).collect();
        for (k, v) in LOW_COMPUTER_WORLD {
            set_conf_value(&mut lines, k, v).unwrap_or_else(|e| panic!("{e}"));
        }
    }
}

#[cfg(test)]
mod diag_tests {
    use super::diagnose_world_console;

    /// Lignes du journal de l'utilisateur de la 1.0.2 (panne du premier démarrage, 2026-12-30).
    #[test]
    fn diagnostic_base_playerbots_sans_sql() {
        let lines: Vec<String> = [
            ">> Directory \"C:/hc10/modules/mod-playerbots/data/sql/playerbots/base/\" not exist",
            "Could not populate the Playerbots database, see log for details.",
            "Database Playerbots is empty, auto populating it...",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        let d = diagnose_world_console(&lines).expect("cause reconnue");
        assert!(d.contains("Playerbots"), "{d}");
        assert!(d.contains("C:/hc10/modules/mod-playerbots/data/sql/playerbots/base/"), "{d}");
    }

    #[test]
    fn diagnostic_port_occupe_et_inconnu() {
        let port = vec!["Failed to initialize network".to_string()];
        assert!(diagnose_world_console(&port).unwrap().contains("port"));
        let rien = vec!["World Initialized In 1 Minutes".to_string()];
        assert!(diagnose_world_console(&rien).is_none());
    }
}
