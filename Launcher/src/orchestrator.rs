//! Machine à états et pilotage des services, sur un thread dédié. L'interface n'y accède que par
//! des commandes (canal) et par un instantané partagé (`Snapshot`).

use crate::backup::{self, BackupInfo};
use crate::client::{self, ClientInfo};
use crate::credentials;
use crate::db::{self, MariaDb, QueryResult, BOT_ACCOUNT_PREFIX};
use crate::tr;
use crate::paths::{Layout, DB_CHARACTERS, DB_LOGS, DB_REALMD, DB_WORLD, MARIADB_PORT, REALMD_PORT, WORLD_PORT};
use crate::repair::{self, ExtractStep, VerifyReport};
use crate::server::{self, Mangosd, Realmd};
use crate::settings::Settings;
use crate::util;
use std::collections::VecDeque;
use std::io::Write;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Child;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    NotInstalled,
    Installed,
    Verifying,
    Initializing,
    StartingDb,
    StartingAuth,
    StartingWorld,
    Ready,
    Playing,
    Stopping,
    Error,
    Repairing,
}

impl State {
    pub fn label(self) -> &'static str {
        match self {
            State::NotInstalled => tr!(STATE_NOT_INSTALLED),
            State::Installed => tr!(STATE_INSTALLED),
            State::Verifying => tr!(STATE_VERIFYING),
            State::Initializing => tr!(STATE_INITIALIZING),
            State::StartingDb => tr!(STATE_STARTING_DB),
            State::StartingAuth => tr!(STATE_STARTING_AUTH),
            State::StartingWorld => tr!(STATE_STARTING_WORLD),
            State::Ready => tr!(STATE_READY),
            State::Playing => tr!(STATE_PLAYING),
            State::Stopping => tr!(STATE_STOPPING),
            State::Error => tr!(STATE_ERROR),
            State::Repairing => tr!(STATE_REPAIRING),
        }
    }
    pub fn is_busy(self) -> bool {
        matches!(self, State::Verifying | State::Initializing | State::StartingDb | State::StartingAuth | State::StartingWorld | State::Stopping | State::Repairing)
    }
    pub fn services_up(self) -> bool {
        matches!(self, State::Ready | State::Playing)
    }
}

#[derive(Clone, Debug, Default)]
pub struct AccountRow {
    pub username: String,
    pub gmlevel: u8,
    pub last_login: String,
    pub characters: u64,
}

#[derive(Clone, Debug)]
pub struct Snapshot {
    pub state: State,
    pub message: String,
    pub error: Option<String>,
    pub progress: f32,
    pub db_up: bool,
    pub realmd_up: bool,
    pub world_up: bool,
    pub bots_enabled: bool,
    pub client: ClientInfo,
    pub online: u64,
    pub logs: VecDeque<String>,
    pub accounts: Vec<AccountRow>,
    pub databases: Vec<String>,
    pub tables: Vec<String>,
    pub query: Option<Result<QueryResult, String>>,
    pub notice: Option<String>,
    pub components: Vec<(String, bool)>,
    pub backups: Vec<BackupInfo>,
    pub report: Option<VerifyReport>,
    pub report_fresh: bool,
    pub readonly: bool,
    pub exit_requested: bool,
    pub bot_pool: Option<u64>,
    pub patches: Vec<crate::patches::PatchEntry>,
    pub addons: Vec<crate::addons::AddonEntry>,
    pub table_view: Option<TableView>,
    /// Une écriture a eu lieu : la page affichée doit être rechargée
    pub table_dirty: bool,
    pub mmaps: MmapsStatus,
    /// Clients ouverts : (profil, libellé)
    pub games: Vec<(Option<String>, String)>,
}

/// État des cartes de déplacement (mmaps), générées en arrière-plan.
#[derive(Clone, Debug, PartialEq)]
pub enum MmapsStatus {
    Unknown,
    Present,
    Absent,
    /// Génération lancée à cet instant
    Running(std::time::Instant),
    /// Générées pendant cette session : prises en compte au prochain démarrage du serveur
    DoneRestartNeeded,
    Failed(String),
}

#[derive(Clone, Debug)]
pub struct TableView {
    pub db: String,
    pub table: String,
    pub columns: Vec<crate::db::ColumnInfo>,
    pub page: QueryResult,
    pub total: u64,
    pub offset: u64,
}

pub enum Command {
    StartAll,
    Play,
    /// Lance un client avec le préremplissage d'un profil (un client par profil)
    PlayProfile(crate::profiles::Profile),
    /// Invité d'une partie multijoueur : client lancé sans serveur local (connexion à l'hôte par le réseau)
    PlayGuest(Option<crate::profiles::Profile>),
    StopAll,
    Verify,
    Repair,
    GenerateMmaps,
    Backup(String),
    RefreshBackups,
    Restore(PathBuf),
    DeleteBackup(PathBuf),
    ExportDiagnostic,
    Console(String),
    RefreshAccounts,
    CreateAccount { user: String, pass: String, gm: u8 },
    SetPassword { user: String, pass: String },
    SetGm { user: String, gm: u8 },
    DeleteAccount(String),
    ListTables(String),
    Query { db: String, sql: String },
    /// Instruction d'écriture confirmée par l'utilisateur
    Exec { db: String, sql: String },
    /// Charge structure + page de données d'une table
    LoadTable { db: String, table: String, filter: String, order: Option<(String, bool)>, offset: u64 },
    OpenHeidi,
    SettingsChanged(Settings),
    InstallTo(PathBuf),
    KillGame,
    GenerateBots(u32),
    DeleteBots,
    RefreshPatches,
    /// nom logique du patch (ex. patch-3.MPQ), actif ou non
    PatchSetActive(String, bool),
    PatchAdd(PathBuf),
    PatchRemove(String),
    /// Construit un patch-X.MPQ depuis un dossier (arborescence de fichiers)
    PatchBuild(PathBuf),
    RefreshAddons,
    AddonAdd(PathBuf),
    AddonSetActive(String, bool),
    AddonRemove(String),
    /// Recrée la base monde (mangos) depuis le package ; personnages et comptes conservés
    ReimportWorld,
    /// Réglages de l'IA des bots enregistrés (UserData\ai-settings.json) : pont relancé
    AiSettingsChanged,
    Shutdown,
}

/// Un client de jeu lancé par le launcher.
struct GameProc {
    /// Profil utilisé (None : lancement simple)
    profile: Option<String>,
    label: String,
    child: Child,
}

pub struct Orchestrator {
    layout: Layout,
    settings: Settings,
    shared: Arc<Mutex<Snapshot>>,
    rx: Receiver<Command>,
    log_tx: Sender<String>,
    log_rx: Receiver<String>,
    db: Option<MariaDb>,
    /// Le processus mariadbd a été lancé par ce launcher (sinon : base d'une autre instance ou d'un script, jamais arrêtée ici)
    db_owned: bool,
    /// Base démarrée pour une opération annexe (sauvegarde, réparation…) : arrêtée dès la fin de l'opération si possédée
    db_annex: bool,
    realmd: Option<Realmd>,
    mangosd: Option<Mangosd>,
    /// Clients lancés par ce launcher (un par profil au plus ; plusieurs pour le multiboxing)
    games: Vec<GameProc>,
    log_file: Option<std::fs::File>,
    /// MoveMapGenerator en arrière-plan
    mmaps_job: Option<Child>,
}

pub fn spawn(layout: Layout, settings: Settings) -> (Arc<Mutex<Snapshot>>, Sender<Command>) {
    let shared = Arc::new(Mutex::new(Snapshot {
        state: State::Installed,
        message: tr!(MSG_IDLE).into(),
        error: None,
        progress: 0.0,
        db_up: false,
        realmd_up: false,
        world_up: false,
        bots_enabled: settings.bots_active(),
        client: ClientInfo::default(),
        online: 0,
        logs: VecDeque::new(),
        accounts: Vec::new(),
        databases: vec![DB_CHARACTERS.into(), DB_REALMD.into(), DB_WORLD.into(), DB_LOGS.into()],
        tables: Vec::new(),
        query: None,
        notice: None,
        components: Vec::new(),
        backups: Vec::new(),
        report: None,
        report_fresh: false,
        readonly: false,
        exit_requested: false,
        bot_pool: None,
        patches: Vec::new(),
        addons: Vec::new(),
        table_view: None,
        table_dirty: false,
        mmaps: MmapsStatus::Unknown,
        games: Vec::new(),
    }));
    let (tx, rx) = mpsc::channel();
    let (log_tx, log_rx) = mpsc::channel();
    let shared2 = shared.clone();
    std::thread::Builder::new()
        .name("orchestrateur".into())
        .spawn(move || {
            let log_file = std::fs::create_dir_all(layout.logs()).ok().and_then(|_| std::fs::OpenOptions::new().create(true).append(true).open(layout.launcher_log()).ok());
            let mut o = Orchestrator { layout, settings, shared: shared2, rx, log_tx, log_rx, db: None, db_owned: false, db_annex: false, realmd: None, mangosd: None, games: Vec::new(), log_file, mmaps_job: None };
            o.run();
        })
        .expect("thread orchestrateur");
    (shared, tx)
}

impl Orchestrator {
    fn log(&mut self, line: impl Into<String>) {
        let line = line.into();
        let stamped = format!("{} {line}", util::time_hms());
        if let Some(f) = self.log_file.as_mut() {
            let _ = writeln!(f, "{stamped}");
        }
        let mut s = self.shared.lock().unwrap();
        s.logs.push_back(stamped);
        while s.logs.len() > 3000 {
            s.logs.pop_front();
        }
    }

    fn set(&self, state: State, message: &str, progress: f32) {
        let mut s = self.shared.lock().unwrap();
        s.state = state;
        s.message = message.to_string();
        s.progress = progress;
        if state != State::Error {
            s.error = None;
        }
    }

    fn set_message(&self, message: String) {
        self.shared.lock().unwrap().message = message;
    }

    fn state(&self) -> State {
        self.shared.lock().unwrap().state
    }

    fn fail(&mut self, context: &str, err: String) {
        let msg = format!("{context} : {err}");
        self.log(format!("ERREUR {msg}"));
        let mut s = self.shared.lock().unwrap();
        s.state = State::Error;
        s.error = Some(msg.clone());
        s.message = msg;
        s.progress = 0.0;
    }

    fn client_dir(&self) -> PathBuf {
        if self.settings.client_dir.trim().is_empty() { self.layout.default_client_dir() } else { PathBuf::from(self.settings.client_dir.trim()) }
    }

    fn drain_server_logs(&mut self) {
        while let Ok(l) = self.log_rx.try_recv() {
            self.log(l);
        }
    }

    fn run(&mut self) {
        if !self.layout.is_writable() {
            self.log(format!("support en lecture seule : {}", self.layout.root.display()));
            let mut s = self.shared.lock().unwrap();
            s.readonly = true;
            s.state = State::NotInstalled;
            s.message = tr!(RO_TITLE).into();
        } else {
            self.verify(false);
            self.refresh_backups();
        }
        loop {
            self.drain_server_logs();
            match self.rx.recv_timeout(Duration::from_millis(1000)) {
                Ok(Command::Shutdown) => {
                    self.stop_all();
                    self.abort_mmaps();
                    break;
                }
                Ok(cmd) => self.handle(cmd),
                Err(mpsc::RecvTimeoutError::Timeout) => self.tick(),
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    self.stop_all();
                    self.abort_mmaps();
                    break;
                }
            }
        }
    }

    fn handle(&mut self, cmd: Command) {
        match cmd {
            Command::StartAll => {
                if self.start_all() {
                    self.set(State::Ready, tr!(MSG_READY), 1.0);
                }
            }
            Command::Play => {
                if !self.state().services_up() && !self.start_all() {
                    return;
                }
                self.play();
            }
            Command::PlayProfile(p) => {
                if crate::network::guest_active() {
                    self.play_with(Some(p), true);
                    return;
                }
                if !self.state().services_up() && !self.start_all() {
                    return;
                }
                self.play_with(Some(p), false);
            }
            Command::PlayGuest(p) => {
                if !crate::network::guest_active() {
                    self.shared.lock().unwrap().notice = Some(tr!(NET_NOT_GUEST).into());
                    return;
                }
                self.play_with(p, true);
            }
            Command::AiSettingsChanged => {
                if self.mangosd.is_some() {
                    match crate::ai_bridge::restart(&self.layout) {
                        Ok(on) => self.log(if on { "pont IA relancé avec les nouveaux réglages (configuration du module appliquée au prochain démarrage du serveur)" } else { "pont IA arrêté (IA désactivée ; le module la verra au prochain démarrage du serveur)" }),
                        Err(e) => self.log(format!("pont IA non démarré : {e}")),
                    }
                }
            }
            Command::StopAll => self.stop_all(),
            Command::Verify => self.verify(true),
            Command::Repair => self.repair(),
            Command::GenerateMmaps => self.start_mmaps(true),
            Command::ReimportWorld => self.reimport_world(),
            Command::Backup(label) => self.backup(&label),
            Command::RefreshBackups => self.refresh_backups(),
            Command::Restore(p) => self.restore(&p),
            Command::DeleteBackup(p) => {
                match std::fs::remove_file(&p) {
                    Ok(()) => self.log(format!("sauvegarde supprimée : {}", p.display())),
                    Err(e) => self.log(format!("suppression impossible : {e}")),
                }
                self.refresh_backups();
            }
            Command::ExportDiagnostic => {
                let report = self.shared.lock().unwrap().report.clone();
                match repair::export_diagnostic(&self.layout, report.as_ref()) {
                    Ok(p) => {
                        self.log(format!("diagnostic exporté : {}", p.display()));
                        self.shared.lock().unwrap().notice = Some(format!("{}{}", tr!(MSG_DIAG_DONE), p.display()));
                    }
                    Err(e) => self.log(format!("diagnostic : {e}")),
                }
            }
            Command::Console(c) => self.console(&c),
            Command::RefreshAccounts => self.refresh_accounts(),
            Command::CreateAccount { user, pass, gm } => self.create_account(&user, &pass, gm),
            Command::SetPassword { user, pass } => {
                self.console_shown(&format!("account set password {user} {pass} {pass}"), &format!("account set password {user} ******** ********"))
            }
            Command::DeleteAccount(user) => {
                if self.state().is_busy() {
                    return;
                }
                // Seul un compte dont un personnage est en jeu ne peut pas être supprimé (jeu ouvert sur un autre
                // compte, serveur arrêté : la suppression reste possible).
                if self.mangosd.is_some() {
                    let upper = user.to_ascii_uppercase().replace('\'', "");
                    let online = self.db.as_ref().and_then(|d| d.root_conn().ok()).and_then(|mut c| {
                        use mysql::prelude::Queryable;
                        c.query_first::<u64, _>(format!("SELECT COUNT(*) FROM {DB_CHARACTERS}.characters ch JOIN {DB_REALMD}.account a ON a.id=ch.account WHERE UPPER(a.username)='{upper}' AND ch.online=1")).ok().flatten()
                    });
                    if online.unwrap_or(0) > 0 {
                        self.shared.lock().unwrap().notice = Some(tr!(acc_delete_online)(&user));
                        return;
                    }
                }
                if self.mangosd.is_some() {
                    // Le serveur supprime lui-même le compte et ses personnages (commande console SEC_CONSOLE).
                    self.console(&format!("account delete {user}"));
                    std::thread::sleep(Duration::from_millis(800));
                    self.log(format!("compte {user} : suppression demandée au serveur"));
                } else {
                    let was_temp = self.db.is_none();
                    let r = self.ensure_db().and_then(|db| db.delete_account_offline(&user));
                    match r {
                        Ok(n) => {
                            self.log(format!("compte {user} supprimé ({n} personnage(s))"));
                            self.shared.lock().unwrap().notice = Some(format!("{} {user} ({n} {})", tr!(ACC_DELETED), tr!(BK_CHARS).to_lowercase()));
                        }
                        Err(e) => self.shared.lock().unwrap().notice = Some(format!("{} : {e}", tr!(ACC_DELETE_FAIL))),
                    }
                    self.refresh_accounts();
                    if was_temp {
                        self.release_temp_db();
                    }
                    return;
                }
                self.refresh_accounts();
            }
            Command::SetGm { user, gm } => {
                self.console(&format!("account set gmlevel {user} {gm}"));
                std::thread::sleep(Duration::from_millis(400));
                self.refresh_accounts();
            }
            Command::ListTables(dbname) => {
                let r = self.db.as_ref().ok_or(tr!(DB_NEED_DB).to_string()).and_then(|d| d.tables(&dbname));
                let mut s = self.shared.lock().unwrap();
                match r {
                    Ok(t) => s.tables = t,
                    Err(e) => s.query = Some(Err(e)),
                }
            }
            Command::Query { db: dbname, sql } => {
                let r = self.db.as_ref().ok_or(tr!(DB_NEED_DB).to_string()).and_then(|d| d.query(Some(&dbname), &sql, 500));
                self.shared.lock().unwrap().query = Some(r);
            }
            Command::Exec { db: dbname, sql } => {
                let r = self.db.as_ref().ok_or(tr!(DB_NEED_DB).to_string()).and_then(|d| d.exec(Some(&dbname), &sql));
                match &r {
                    Ok(n) => self.log(format!("SQL ({dbname}) : {n} ligne(s) affectée(s) — {}", sql.chars().take(160).collect::<String>())),
                    Err(e) => self.log(format!("SQL ({dbname}) ERREUR : {e}")),
                }
                let mut s = self.shared.lock().unwrap();
                s.query = Some(r.map(|n| QueryResult { affected: Some(n), ..Default::default() }));
                s.table_dirty = true;
            }
            Command::LoadTable { db: dbname, table, filter, order, offset } => {
                let r = self.db.as_ref().ok_or(tr!(DB_NEED_DB).to_string()).and_then(|d| {
                    let cols = d.table_columns(&dbname, &table)?;
                    let (page, total) = d.table_rows(&dbname, &table, &filter, order.as_ref().map(|(c, a)| (c.as_str(), *a)), offset, 200)?;
                    Ok(TableView { db: dbname.clone(), table: table.clone(), columns: cols, page, total, offset })
                });
                let mut s = self.shared.lock().unwrap();
                match r {
                    Ok(v) => {
                        s.table_view = Some(v);
                        s.query = None;
                    }
                    Err(e) => s.query = Some(Err(e)),
                }
                s.table_dirty = false;
            }
            Command::OpenHeidi => self.open_heidi(),
            Command::SettingsChanged(s) => {
                self.settings = s;
                self.shared.lock().unwrap().bots_enabled = self.settings.bots_active();
                self.verify(false);
            }
            Command::InstallTo(dest) => self.install_to(&dest),
            Command::GenerateBots(n) => self.generate_bots(n),
            Command::RefreshPatches => self.refresh_patches(),
            Command::PatchBuild(dir) => {
                let st = self.state();
                if st == State::Playing || st.is_busy() {
                    self.shared.lock().unwrap().notice = Some(tr!(PATCH_PLAYING).into());
                    return;
                }
                let client = self.client_dir();
                let Some(name) = crate::patches::next_free_name(&client) else {
                    self.shared.lock().unwrap().notice = Some(tr!(PATCH_ADD_FAIL).into());
                    return;
                };
                let out = client.join("Data").join(&name);
                self.set(State::Repairing, tr!(PATCH_BUILDING), 0.0);
                let shared = self.shared.clone();
                let r = crate::mpqbuild::build_from_dir(&dir, &out, &|i, n| {
                    let mut s = shared.lock().unwrap();
                    s.progress = i as f32 / n.max(1) as f32;
                    s.message = format!("{} {i}/{n}", tr!(PATCH_BUILDING));
                });
                let check = r.as_ref().ok().and_then(|_| crate::mpqbuild::inspect(&out).ok());
                let mut s = self.shared.lock().unwrap();
                s.state = if st.services_up() { State::Ready } else { State::Installed };
                s.progress = 0.0;
                s.message = if st.services_up() { tr!(MSG_READY).into() } else { tr!(MSG_IDLE).into() };
                drop(s);
                match (r, check) {
                    (Ok(n), Some((listed, size))) => {
                        self.log(format!("patch construit : {name} ({n} fichiers, {listed} listés, {})", util::human_size(size)));
                        self.shared.lock().unwrap().notice = Some(format!("{} {name} ({n} fichiers, {})", tr!(PATCH_BUILT), util::human_size(size)));
                    }
                    (Ok(n), None) => {
                        self.log(format!("patch construit : {name} ({n} fichiers) mais relecture impossible"));
                        self.shared.lock().unwrap().notice = Some(format!("{} {name}", tr!(PATCH_BUILT)));
                    }
                    (Err(e), _) => {
                        self.log(format!("ERREUR construction du patch : {e}"));
                        self.shared.lock().unwrap().notice = Some(format!("{} : {e}", tr!(PATCH_ADD_FAIL)));
                    }
                }
                self.refresh_patches();
            }
            Command::RefreshAddons => self.refresh_addons(),
            Command::AddonAdd(src) => {
                if self.state() == State::Playing {
                    self.shared.lock().unwrap().notice = Some(tr!(ADDON_PLAYING).into());
                    return;
                }
                let prev = self.shared.lock().unwrap().message.clone();
                let shared = self.shared.clone();
                match crate::addons::add_from_zip(&src, &self.client_dir(), &|m| shared.lock().unwrap().message = m.to_string()) {
                    Ok(names) => {
                        self.log(format!("AddOns installés : {} (depuis {})", names.join(", "), src.display()));
                        self.shared.lock().unwrap().notice = Some(format!("{} {}", tr!(ADDON_ADDED), names.join(", ")));
                    }
                    Err(e) => self.shared.lock().unwrap().notice = Some(format!("{} : {e}", tr!(ADDON_ADD_FAIL))),
                }
                self.shared.lock().unwrap().message = prev;
                self.refresh_addons();
            }
            Command::AddonSetActive(name, active) => {
                if self.state() == State::Playing {
                    self.shared.lock().unwrap().notice = Some(tr!(ADDON_PLAYING).into());
                    return;
                }
                let entries = crate::addons::list(&self.client_dir());
                if let Some(e) = entries.iter().find(|a| a.name.eq_ignore_ascii_case(&name)) {
                    match crate::addons::set_active(e, active) {
                        Ok(()) => self.log(format!("AddOn {} {}", e.name, if active { "activé" } else { "désactivé" })),
                        Err(err) => self.shared.lock().unwrap().notice = Some(err),
                    }
                }
                self.refresh_addons();
            }
            Command::AddonRemove(name) => {
                if self.state() == State::Playing {
                    self.shared.lock().unwrap().notice = Some(tr!(ADDON_PLAYING).into());
                    return;
                }
                let entries = crate::addons::list(&self.client_dir());
                if let Some(e) = entries.iter().find(|a| a.name.eq_ignore_ascii_case(&name)) {
                    match crate::addons::remove(e) {
                        Ok(()) => self.log(format!("AddOn supprimé : {}", e.name)),
                        Err(err) => self.shared.lock().unwrap().notice = Some(err),
                    }
                }
                self.refresh_addons();
            }
            Command::PatchSetActive(name, active) => {
                if self.state() == State::Playing {
                    self.shared.lock().unwrap().notice = Some(tr!(PATCH_PLAYING).into());
                    return;
                }
                let entries = crate::patches::list(&self.client_dir());
                match entries.iter().find(|p| p.name.eq_ignore_ascii_case(&name)) {
                    Some(e) => match crate::patches::set_active(e, active) {
                        Ok(_) => self.log(format!("patch {} {}", e.name, if active { "activé" } else { "désactivé" })),
                        Err(err) => self.shared.lock().unwrap().notice = Some(format!("{} : {err}", e.name)),
                    },
                    None => self.shared.lock().unwrap().notice = Some(format!("{name} : introuvable")),
                }
                self.refresh_patches();
            }
            Command::PatchAdd(src) => {
                if self.state() == State::Playing {
                    self.shared.lock().unwrap().notice = Some(tr!(PATCH_PLAYING).into());
                    return;
                }
                let prev = self.shared.lock().unwrap().message.clone();
                let shared = self.shared.clone();
                match crate::patches::add(&src, &self.client_dir(), &|m| shared.lock().unwrap().message = m.to_string()) {
                    Ok(name) => {
                        self.log(format!("patch ajouté : {name} (depuis {})", src.display()));
                        self.shared.lock().unwrap().notice = Some(format!("{} {name}", tr!(PATCH_ADDED)));
                    }
                    Err(e) => self.shared.lock().unwrap().notice = Some(format!("{} : {e}", tr!(PATCH_ADD_FAIL))),
                }
                self.shared.lock().unwrap().message = prev;
                self.refresh_patches();
            }
            Command::PatchRemove(name) => {
                if self.state() == State::Playing {
                    self.shared.lock().unwrap().notice = Some(tr!(PATCH_PLAYING).into());
                    return;
                }
                let entries = crate::patches::list(&self.client_dir());
                if let Some(e) = entries.iter().find(|p| p.name.eq_ignore_ascii_case(&name)) {
                    match crate::patches::remove(e) {
                        Ok(()) => self.log(format!("patch supprimé : {}", e.name)),
                        Err(err) => self.shared.lock().unwrap().notice = Some(err),
                    }
                }
                self.refresh_patches();
            }
            Command::DeleteBots => {
                // Les bots sont connectés tant que le serveur tourne : suppression serveur arrêté seulement.
                if self.mangosd.is_some() {
                    self.shared.lock().unwrap().notice = Some(tr!(BOTDEL_NEED_STOP).into());
                    return;
                }
                let was_temp = self.db.is_none();
                let r = self.ensure_db().and_then(|db| crate::botgen::delete_all(&db));
                match r {
                    Ok(k) => {
                        self.log(format!("{k} personnage(s) bot(s) supprimé(s)"));
                        self.shared.lock().unwrap().notice = Some(format!("{k} personnages bots supprimés."));
                    }
                    Err(e) => self.log(format!("ERREUR suppression des bots : {e}")),
                }
                self.refresh_accounts();
                if was_temp {
                    self.release_temp_db();
                }
            }
            Command::KillGame => {
                for mut g in std::mem::take(&mut self.games) {
                    let _ = g.child.kill();
                    let _ = g.child.wait();
                    self.log(format!("jeu fermé de force à la demande de l'utilisateur ({})", g.label));
                }
                self.shared.lock().unwrap().games.clear();
                // Instances de WoW.exe lancées hors launcher : fermées aussi si elles viennent du dossier client.
                let dir = self.client_dir();
                let _ = std::process::Command::new("taskkill").args(["/F", "/IM", "WoW.exe"]).creation_flags(crate::db::CREATE_NO_WINDOW).output();
                self.log(format!("WoW.exe terminé (client : {})", dir.display()));
                if self.state() == State::Playing {
                    self.set(State::Ready, tr!(MSG_READY), 1.0);
                }
            }
            Command::Shutdown => {}
        }
    }

    fn refresh_patches(&mut self) {
        let list = crate::patches::list(&self.client_dir());
        self.shared.lock().unwrap().patches = list;
        self.refresh_addons();
    }

    fn refresh_addons(&mut self) {
        let list = crate::addons::list(&self.client_dir());
        self.shared.lock().unwrap().addons = list;
    }

    /// Bots aléatoires : le module PlayerBots les crée lui-même au démarrage du serveur. Le launcher règle seulement
    /// leur nombre (AiPlayerbot.MinRandomBots / MaxRandomBots), enregistré et appliqué au prochain démarrage.
    fn generate_bots(&mut self, count: u32) {
        if self.state().is_busy() {
            return;
        }
        for (k, v) in crate::botgen::count_overrides(count) {
            self.settings.conf.insert(k.to_string(), v);
        }
        match self.settings.save(&self.layout.settings_file()) {
            Ok(()) => {
                self.log(format!("bots aléatoires : {count} demandés (appliqué au prochain démarrage du serveur)"));
                self.shared.lock().unwrap().notice = Some(format!("{count} {}", tr!(BOTGEN_DONE)));
            }
            Err(e) => self.shared.lock().unwrap().notice = Some(format!("{} : {e}", tr!(BOTGEN_FAIL))),
        }
    }

    /// Installation depuis un support en lecture seule : copie intégrale vers `dest`, puis lancement du launcher copié.
    fn install_to(&mut self, dest: &std::path::Path) {
        self.set(State::Repairing, tr!(MSG_INSTALLING), 0.0);
        let shared = self.shared.clone();
        let r = std::fs::create_dir_all(dest).map_err(|e| e.to_string()).and_then(|_| {
            util::copy_tree(&self.layout.root, dest, &["UserData", "Logs", "target"], &|i, n| {
                let mut s = shared.lock().unwrap();
                s.progress = i as f32 / n.max(1) as f32;
                s.message = format!("{} {i}/{n}", tr!(MSG_INSTALLING));
            })
        });
        match r {
            Ok(()) => {
                self.log(format!("copié vers {}", dest.display()));
                let exe_name = std::env::current_exe().ok().and_then(|p| p.file_name().map(|n| n.to_os_string())).unwrap_or_else(|| "HomeCraft Edition BC.exe".into());
                let new_exe = dest.join(&exe_name);
                let launched = std::process::Command::new(&new_exe).current_dir(dest).spawn().is_ok();
                self.log(if launched { "launcher installé démarré" } else { "lancement du launcher installé impossible : ouvrez-le manuellement" });
                let mut s = self.shared.lock().unwrap();
                s.state = State::NotInstalled;
                s.message = tr!(MSG_INSTALLED).into();
                s.progress = 0.0;
                s.exit_requested = launched;
            }
            Err(e) => self.fail("installation", e),
        }
    }

    /// Contrôle périodique : santé réelle des services, fin du jeu, plantages.
    fn tick(&mut self) {
        self.poll_games();
        let db_up = self.db.as_ref().map(|d| d.ping()).unwrap_or(false);
        let realmd_up = self.realmd.as_mut().map(|r| r.is_running()).unwrap_or(false) && db::port_open(REALMD_PORT);
        let world_up = self.mangosd.as_mut().map(|m| m.is_running()).unwrap_or(false) && db::port_open(WORLD_PORT);
        let online = if db_up && world_up { self.db.as_ref().map(|d| d.online_count()).unwrap_or(0) } else { 0 };
        let state = self.state();
        {
            let mut s = self.shared.lock().unwrap();
            s.db_up = db_up;
            s.realmd_up = realmd_up;
            s.world_up = world_up;
            s.online = online;
        }
        if state.services_up() && !(db_up && realmd_up && world_up) {
            let which = if !db_up { "base de données" } else if !realmd_up { "serveur d'authentification" } else { "serveur de jeu" };
            self.fail("service interrompu", format!("{which} ne répond plus"));
            self.stop_services_quiet();
            return;
        }
        if state == State::Playing && self.games.is_empty() {
            self.set(State::Ready, tr!(MSG_READY), 1.0);
            if self.settings.auto_backup {
                self.backup(tr!(BK_AUTO_LABEL));
                self.rotate_auto_backups();
                self.set_message(tr!(MSG_READY).into());
            }
        }
        self.poll_mmaps();
    }

    // ------------------------------------------------------------------ mmaps en arrière-plan

    /// Lance MoveMapGenerator en arrière-plan si les mmaps manquent (ou toujours si `force`).
    fn start_mmaps(&mut self, force: bool) {
        if self.mmaps_job.is_some() {
            if force {
                self.shared.lock().unwrap().notice = Some(tr!(MMAPS_ALREADY_RUNNING).into());
            }
            return;
        }
        let present = repair::data_status(&self.layout).iter().any(|(n, ok)| n == "mmaps" && *ok);
        if present && !force {
            self.shared.lock().unwrap().mmaps = MmapsStatus::Present;
            return;
        }
        let data = repair::data_status(&self.layout);
        let has = |n: &str| data.iter().any(|(k, ok)| k == n && *ok);
        if !has("maps") || !has("vmaps") {
            self.log("mmaps : cartes ou vmaps absentes, génération impossible");
            self.shared.lock().unwrap().mmaps = MmapsStatus::Absent;
            return;
        }
        // La moitié des cœurs : le serveur et le jeu doivent rester fluides pendant la génération.
        let threads = (std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4) / 2).max(1);
        match repair::spawn_mmaps(&self.layout, threads, &self.log_tx) {
            Ok(child) => {
                self.log(format!("mmaps {} : génération en arrière-plan ({threads} threads)", if present { "régénérées" } else { "absentes" }));
                self.mmaps_job = Some(child);
                self.shared.lock().unwrap().mmaps = MmapsStatus::Running(std::time::Instant::now());
            }
            Err(e) => {
                self.log(format!("mmaps : {e}"));
                self.shared.lock().unwrap().mmaps = MmapsStatus::Failed(e);
            }
        }
    }

    fn poll_mmaps(&mut self) {
        let Some(job) = self.mmaps_job.as_mut() else { return };
        match job.try_wait() {
            Ok(Some(status)) => {
                self.mmaps_job = None;
                let ok = status.success();
                repair::mmaps_finished(&self.layout, ok);
                let present = repair::data_status(&self.layout).iter().any(|(n, k)| n == "mmaps" && *k);
                let mut s = self.shared.lock().unwrap();
                if ok && present {
                    s.mmaps = MmapsStatus::DoneRestartNeeded;
                    drop(s);
                    self.log("mmaps générées en arrière-plan : prises en compte au prochain démarrage du serveur");
                } else {
                    let e = format!("MoveMapGenerator terminé avec le code {:?}", status.code());
                    s.mmaps = MmapsStatus::Failed(e.clone());
                    drop(s);
                    self.log(format!("ERREUR mmaps : {e}"));
                }
            }
            Ok(None) => {}
            Err(e) => {
                self.mmaps_job = None;
                self.log(format!("ERREUR mmaps : {e}"));
                self.shared.lock().unwrap().mmaps = MmapsStatus::Failed(e.to_string());
            }
        }
    }

    /// Fermeture du launcher : la génération est interrompue, le marqueur reste et elle reprendra au prochain démarrage.
    fn abort_mmaps(&mut self) {
        if let Some(mut job) = self.mmaps_job.take() {
            let _ = job.kill();
            let _ = job.wait();
            self.log("génération des mmaps interrompue par la fermeture du launcher : reprendra au prochain démarrage du serveur");
        }
    }

    fn refresh_mmaps_status(&mut self) {
        if self.mmaps_job.is_some() {
            return;
        }
        let present = repair::data_status(&self.layout).iter().any(|(n, ok)| n == "mmaps" && *ok);
        let mut s = self.shared.lock().unwrap();
        if !matches!(s.mmaps, MmapsStatus::DoneRestartNeeded | MmapsStatus::Failed(_)) {
            s.mmaps = if present { MmapsStatus::Present } else { MmapsStatus::Absent };
        }
    }

    /// Ne conserve que les `auto_backup_keep` sauvegardes automatiques les plus récentes.
    fn rotate_auto_backups(&mut self) {
        let keep = self.settings.auto_backup_keep.max(1) as usize;
        let auto: Vec<_> = backup::list(&self.layout).into_iter().filter(|b| b.manifest.label == tr!(BK_AUTO_LABEL)).collect();
        let mut removed = 0;
        for b in auto.iter().skip(keep) {
            if std::fs::remove_file(&b.path).is_ok() {
                removed += 1;
            }
        }
        if removed > 0 {
            self.log(format!("rotation des sauvegardes automatiques : {removed} supprimée(s), {keep} conservée(s)"));
            self.refresh_backups();
        }
    }

    /// Recrée la base monde depuis les dumps du package (compléments compris). Personnages et comptes intacts.
    fn reimport_world(&mut self) {
        let st = self.state();
        if st.is_busy() {
            return;
        }
        if st == State::Playing {
            self.shared.lock().unwrap().notice = Some(tr!(WORLD_REIMPORT_PLAYING).into());
            return;
        }
        if st.services_up() {
            self.set(State::Stopping, tr!(MSG_STOPPING), 0.3);
            self.stop_world_only();
        }
        self.set(State::Repairing, tr!(MSG_WORLD_REIMPORT), 0.2);
        let r = self.ensure_db().and_then(|db| {
            let shared = self.shared.clone();
            let tx = self.log_tx.clone();
            db.import_dumps(&[DB_WORLD], &|step| {
                shared.lock().unwrap().message = format!("{} ({step})", tr!(MSG_WORLD_REIMPORT));
                let _ = tx.send(format!("import : {step}"));
            })
        });
        self.drain_server_logs();
        self.release_temp_db();
        match r {
            Ok(()) => {
                self.log("base monde réimportée (personnages et comptes conservés)");
                self.set(State::Installed, tr!(MSG_WORLD_REIMPORT_DONE), 0.0);
            }
            Err(e) => self.fail("réimport de la base monde", e),
        }
    }

    // ------------------------------------------------------------------ vérification / réparation

    /// Vérification : composants, client, et (si `full`) fichiers gérés par empreinte + données + bases.
    fn verify(&mut self, full: bool) {
        let prev = self.state();
        let components = self.layout.components_present();
        let info = client::inspect(&self.client_dir());
        let all = components.iter().all(|(_, ok)| *ok);
        self.log(format!(
            "vérification : composants {}, client {} ({}), MPQ manquants : {}",
            if all { "OK" } else { "INCOMPLETS" },
            if info.exe_present { info.version_string() } else { "absent".into() },
            info.dir.display(),
            info.missing_mpq.len()
        ));
        {
            let mut s = self.shared.lock().unwrap();
            s.components = components;
            s.client = info;
        }
        self.refresh_patches();
        self.refresh_mmaps_status();
        // Base déjà en service (lancée par un script ou une autre instance) : on s'y attache pour l'explorateur
        // et les comptes, sans en prendre la propriété.
        if self.db.is_none() {
            if let Ok(creds) = credentials::load_or_create(&self.layout.credentials_file()) {
                let d = MariaDb::new(self.layout.clone(), creds);
                if d.ping() {
                    self.db = Some(d);
                    self.db_owned = false;
                    self.db_annex = false;
                    self.shared.lock().unwrap().db_up = true;
                    self.log("MariaDB déjà en service : utilisée telle quelle (non gérée par ce launcher)");
                    self.refresh_accounts();
                }
            }
        }
        if full && !prev.is_busy() {
            let restore_state = prev;
            self.set(State::Verifying, tr!(MSG_VERIFYING_FILES), 0.1);
            let report = self.build_report();
            self.log(format!("fichiers gérés : {} vérifiés, {} manquants, {} altérés", report.checked, report.missing.len(), report.altered.len()));
            let mut s = self.shared.lock().unwrap();
            s.report = Some(report);
            s.report_fresh = true;
            s.state = restore_state;
            s.message = if restore_state.services_up() { tr!(MSG_READY).into() } else { tr!(MSG_IDLE).into() };
            s.progress = 0.0;
            return;
        }
        if !prev.services_up() && !prev.is_busy() {
            let mut s = self.shared.lock().unwrap();
            s.state = if all { State::Installed } else { State::NotInstalled };
            s.message = if all { tr!(MSG_IDLE).into() } else { tr!(MSG_NOT_INSTALLED).into() };
        }
    }

    fn build_report(&mut self) -> VerifyReport {
        let mut report = VerifyReport::default();
        match repair::load_manifest(&self.layout) {
            Some(m) => {
                report.manifest_present = true;
                let shared = self.shared.clone();
                let (missing, altered) = repair::verify_files(&self.layout, &m, &|i, n| {
                    let mut s = shared.lock().unwrap();
                    s.progress = i as f32 / n.max(1) as f32;
                    s.message = format!("{} {i}/{n}", tr!(MSG_VERIFYING_FILES));
                });
                report.checked = m.files.len();
                report.missing = missing;
                report.altered = altered;
            }
            None => report.notes.push(tr!(RPT_MANIFEST_MISSING).into()),
        }
        report.data = repair::data_status(&self.layout);
        report.db_ok = self.db.as_ref().filter(|d| d.ping()).map(|d| d.databases_missing().map(|m| m.is_empty()).unwrap_or(false) && d.databases_without_migrations().map(|m| m.is_empty()).unwrap_or(false));
        if !report.files_ok() {
            report.notes.push(tr!(RPT_UNREPAIRABLE).into());
        }
        report
    }

    /// Base disponible pour une opération hors service (sauvegarde, réparation) : démarrée temporairement si besoin.
    fn ensure_db(&mut self) -> Result<MariaDb, String> {
        if let Some(d) = self.db.as_ref() {
            if d.ping() {
                return Ok(d.clone());
            }
        }
        let creds = credentials::load_or_create(&self.layout.credentials_file())?;
        let d = MariaDb::new(self.layout.clone(), creds);
        // Base déjà en service (autre instance du launcher, script Tools) : on l'utilise sans jamais l'arrêter ensuite.
        if d.ping() {
            self.log("MariaDB déjà en service : utilisée telle quelle");
            self.db = Some(d.clone());
            self.db_owned = false;
            self.db_annex = false;
            return Ok(d);
        }
        d.write_my_ini()?;
        if !d.is_initialized() {
            self.log("première initialisation du datadir MariaDB");
            d.initialize()?;
        }
        let started = d.start(Duration::from_secs(90))?;
        self.log(if started { "MariaDB démarrée temporairement" } else { "MariaDB déjà en service : utilisée telle quelle" });
        self.db = Some(d.clone());
        self.db_owned = started;
        self.db_annex = started;
        Ok(d)
    }

    fn release_temp_db(&mut self) {
        if self.db_annex {
            if let Some(d) = self.db.take() {
                if self.db_owned {
                    match d.shutdown(Duration::from_secs(60)) {
                        Ok(()) => self.log("MariaDB temporaire arrêtée"),
                        Err(e) => self.log(format!("MariaDB : {e}")),
                    }
                }
            }
            self.db_annex = false;
            self.db_owned = false;
            self.shared.lock().unwrap().db_up = false;
        }
    }

    fn repair(&mut self) {
        let st = self.state();
        if st.is_busy() || st == State::Playing {
            return;
        }
        let services_were_up = st.services_up();
        self.set(State::Repairing, tr!(MSG_REPAIR), 0.05);
        let mut notes: Vec<String> = Vec::new();
        let result: Result<(), String> = (|| {
            // 1. Base : bases manquantes réimportées (jamais characters si elle contient des personnages).
            self.set_message(format!("{} (base de données)", tr!(MSG_REPAIR)));
            let db = self.ensure_db()?;
            let mut missing = db.databases_missing()?;
            for d in db.databases_without_migrations()? {
                if d != DB_CHARACTERS && !missing.iter().any(|m| *m == d.as_str()) {
                    if let Some((name, _)) = MariaDb::ALL_DBS.iter().find(|(n, _)| *n == d.as_str()) {
                        missing.push(name);
                    }
                }
            }
            if !missing.is_empty() {
                self.log(format!("bases à réimporter : {}", missing.join(", ")));
                let shared = self.shared.clone();
                let tx = self.log_tx.clone();
                db.import_dumps(&missing, &|step| {
                    shared.lock().unwrap().message = format!("{} ({step})", tr!(MSG_REPAIR));
                    let _ = tx.send(format!("import : {step}"));
                })?;
                notes.push(format!("bases réimportées : {}", missing.join(", ")));
            }
            // 2. Configurations gérées régénérées.
            self.shared.lock().unwrap().progress = 0.4;
            server::generate_configs(&self.layout, &db, &self.settings)?;
            server::ensure_realm(&db)?;
            notes.push("configurations régénérées".into());
            // 3. Données du client.
            let data = repair::data_status(&self.layout);
            let mut steps = Vec::new();
            if !data.iter().any(|(n, ok)| n == "dbc" && *ok) || !data.iter().any(|(n, ok)| n == "maps" && *ok) {
                steps.push(ExtractStep::DbcMaps);
            }
            if !data.iter().any(|(n, ok)| n == "vmaps" && *ok) {
                steps.push(ExtractStep::Vmaps);
            }
            if !steps.is_empty() {
                let info = client::inspect(&self.client_dir());
                if !info.is_ok() {
                    return Err(format!("données du client absentes et client non valide dans {}", info.dir.display()));
                }
                self.shared.lock().unwrap().progress = 0.5;
                let shared = self.shared.clone();
                repair::extract(&self.layout, &info.dir, &steps, &self.log_tx, &|step| shared.lock().unwrap().message = format!("{} ({step})", tr!(MSG_EXTRACT)))?;
                notes.push("données du client ré-extraites".into());
            }
            Ok(())
        })();
        self.drain_server_logs();
        if let Err(e) = result {
            self.fail("réparation", e);
            self.release_temp_db();
            return;
        }
        self.shared.lock().unwrap().progress = 0.9;
        let mut report = self.build_report();
        report.notes.extend(notes);
        self.release_temp_db();
        self.log(format!("réparation terminée : {}", report.notes.join(" ; ")));
        let mut s = self.shared.lock().unwrap();
        s.report = Some(report);
        s.report_fresh = true;
        s.state = if services_were_up { State::Ready } else { State::Installed };
        s.message = tr!(MSG_REPAIR_DONE).into();
        s.progress = 0.0;
    }

    // ------------------------------------------------------------------ sauvegardes

    fn refresh_backups(&mut self) {
        let list = backup::list(&self.layout);
        self.shared.lock().unwrap().backups = list;
    }

    fn backup(&mut self, label: &str) {
        let st = self.state();
        if st.is_busy() {
            return;
        }
        if st == State::Playing {
            self.log(tr!(BK_PLAYING_WARN));
            self.console("saveall");
            std::thread::sleep(Duration::from_secs(3));
        }
        let prev_msg = self.shared.lock().unwrap().message.clone();
        self.set_message(tr!(MSG_BACKUP).into());
        let r = self.ensure_db().and_then(|db| {
            let shared = self.shared.clone();
            backup::create(&self.layout, &db, label, &|step| shared.lock().unwrap().message = format!("{} ({step})", tr!(MSG_BACKUP)))
        });
        self.release_temp_db();
        match r {
            Ok(info) => {
                self.log(format!("sauvegarde créée : {} ({} personnages, {} comptes, {})", info.path.display(), info.manifest.characters, info.manifest.accounts, util::human_size(info.size)));
                self.set_message(format!("{} {}", tr!(MSG_BACKUP_DONE), info.manifest.created));
            }
            Err(e) => {
                self.log(format!("ERREUR sauvegarde : {e}"));
                self.shared.lock().unwrap().notice = Some(format!("Sauvegarde impossible : {e}"));
                self.set_message(prev_msg);
            }
        }
        self.refresh_backups();
    }

    fn restore(&mut self, path: &std::path::Path) {
        let st = self.state();
        if st.is_busy() {
            return;
        }
        if st == State::Playing {
            self.shared.lock().unwrap().notice = Some(tr!(BK_RESTORE_PLAYING).into());
            return;
        }
        if st.services_up() {
            self.set(State::Stopping, tr!(MSG_STOPPING), 0.3);
            self.stop_world_only();
        }
        self.set(State::Repairing, tr!(MSG_RESTORE), 0.2);
        let r = self.ensure_db().and_then(|db| {
            let shared = self.shared.clone();
            backup::restore(&self.layout, &db, path, &|step| shared.lock().unwrap().message = format!("{} ({step})", tr!(MSG_RESTORE)))
        });
        self.release_temp_db();
        self.refresh_backups();
        match r {
            Ok(m) => {
                self.log(format!("restauration terminée depuis {} ({} personnages, {} comptes)", path.display(), m.characters, m.accounts));
                self.settings = Settings::load(&self.layout.settings_file());
                self.set(State::Installed, tr!(MSG_RESTORE_DONE), 0.0);
            }
            Err(e) => self.fail("restauration", e),
        }
    }

    // ------------------------------------------------------------------ démarrage / arrêt

    /// Enchaînement complet : vérification -> initialisation -> base -> authentification -> monde.
    fn start_all(&mut self) -> bool {
        let st = self.state();
        if st.is_busy() || st.services_up() {
            return st.services_up();
        }
        if self.shared.lock().unwrap().readonly {
            self.fail("démarrage", tr!(RO_TITLE).into());
            return false;
        }
        // Invité d'une partie multijoueur : les ports locaux 3726/8087 mènent à l'hôte, le serveur local ne peut pas démarrer.
        if crate::network::guest_active() {
            self.shared.lock().unwrap().notice = Some(tr!(NET_GUEST_NO_SERVER).into());
            return false;
        }
        self.set(State::Verifying, tr!(MSG_VERIFY), 0.05);
        self.verify(false);
        if self.state() == State::NotInstalled {
            self.fail("vérification", "composants manquants".into());
            return false;
        }

        self.set(State::Initializing, tr!(MSG_INIT), 0.15);
        let creds = match credentials::load_or_create(&self.layout.credentials_file()) {
            Ok(c) => c,
            Err(e) => return self.fail_ret("identifiants", e),
        };
        let db = MariaDb::new(self.layout.clone(), creds);
        if let Err(e) = db.write_my_ini() {
            return self.fail_ret("configuration MariaDB", e);
        }
        if !db.is_initialized() {
            self.log("première initialisation du datadir MariaDB");
            if let Err(e) = db.initialize() {
                return self.fail_ret("initialisation MariaDB", e);
            }
        }

        self.set(State::StartingDb, tr!(MSG_DB), 0.3);
        let started = match db.start(Duration::from_secs(90)) {
            Ok(s) => s,
            Err(e) => return self.fail_ret("démarrage MariaDB", e),
        };
        self.db_owned = started;
        self.db_annex = false;
        self.log(format!("MariaDB opérationnelle sur 127.0.0.1:{MARIADB_PORT}{}", if started { "" } else { " (déjà en service, non gérée par ce launcher)" }));
        match db.databases_missing() {
            Ok(missing) if !missing.is_empty() => {
                self.set(State::StartingDb, tr!(MSG_DB_IMPORT), 0.4);
                let shared = self.shared.clone();
                let tx = self.log_tx.clone();
                if let Err(e) = db.import_dumps(&missing, &|step| {
                    shared.lock().unwrap().message = format!("{} ({step})", tr!(MSG_DB_IMPORT));
                    let _ = tx.send(format!("import : {step}"));
                }) {
                    self.drain_server_logs();
                    return self.fail_ret("import des bases", e);
                }
                self.drain_server_logs();
                self.log(format!("bases importées : {}", missing.join(", ")));
            }
            Ok(_) => {}
            Err(e) => return self.fail_ret("contrôle des bases", e),
        }
        if let Err(e) = server::generate_configs(&self.layout, &db, &self.settings).and_then(|_| server::ensure_realm(&db)) {
            return self.fail_ret("configuration serveur", e);
        }
        self.db = Some(db);

        // Première installation : données du client (dbc, maps, vmaps) extraites si absentes, puis cartes de déplacement.
        // Les mmaps sont OBLIGATOIRES avec ce core : sans elles, MMapManager::loadMap échoue sur une assertion et mangosd
        // s'arrête au démarrage du système de cartes (constaté le 2026-10-17, même avec mmap.enabled = 0).
        let data = repair::data_status(&self.layout);
        let need = |n: &str| !data.iter().any(|(k, ok)| k == n && *ok);
        let mut steps = Vec::new();
        if need("dbc") || need("maps") {
            steps.push(ExtractStep::DbcMaps);
        }
        if need("vmaps") {
            steps.push(ExtractStep::Vmaps);
        }
        if need("mmaps") {
            // Une génération déjà lancée depuis l'onglet Paramètres est attendue plutôt que doublée.
            if let Some(mut job) = self.mmaps_job.take() {
                self.set(State::Initializing, tr!(MSG_FIRST_MMAPS), 0.5);
                let ok = job.wait().map(|s| s.success()).unwrap_or(false);
                repair::mmaps_finished(&self.layout, ok);
            }
            if !repair::data_status(&self.layout).iter().any(|(k, ok)| k == "mmaps" && *ok) {
                steps.push(ExtractStep::Mmaps);
            }
        }
        if !steps.is_empty() {
            let info = client::inspect(&self.client_dir());
            if !info.is_ok() {
                return self.fail_ret("données du client", tr!(MSG_CLIENT_NEEDED).into());
            }
            let msg = if steps == [ExtractStep::Mmaps] { tr!(MSG_FIRST_MMAPS) } else { tr!(MSG_FIRST_EXTRACT) };
            self.set(State::Initializing, msg, 0.45);
            let shared = self.shared.clone();
            if let Err(e) = repair::extract(&self.layout, &info.dir, &steps, &self.log_tx, &|step| shared.lock().unwrap().message = format!("{msg} ({step})")) {
                self.drain_server_logs();
                return self.fail_ret("extraction", e);
            }
            self.drain_server_logs();
            self.log("données du client extraites");
        }

        self.set(State::StartingAuth, tr!(MSG_AUTH), 0.55);
        match Realmd::start(&self.layout, Duration::from_secs(30)) {
            Ok(r) => self.realmd = Some(r),
            Err(e) => return self.fail_ret("démarrage realmd", e),
        }
        self.log(format!("realmd opérationnel sur 127.0.0.1:{REALMD_PORT}"));

        // Pont IA (si activé) avant mangosd : le module playerbots s'y adresse dès les premières discussions. Inutile en
        // mode Low Computer (PlayerBots coupés).
        if self.settings.low_computer {
            crate::ai_bridge::stop();
            self.log("mode Low Computer : serveur allégé, PlayerBots et pont IA désactivés");
        } else {
            match crate::ai_bridge::restart(&self.layout) {
                Ok(true) => self.log(format!("pont IA opérationnel sur 127.0.0.1:{}", crate::ai_bridge::BRIDGE_PORT)),
                Ok(false) => {}
                Err(e) => self.log(format!("pont IA non démarré : {e} — les bots répondront de façon classique")),
            }
        }
        self.set(State::StartingWorld, tr!(MSG_WORLD), 0.7);
        let mut m = match Mangosd::start(&self.layout, self.log_tx.clone()) {
            Ok(m) => m,
            Err(e) => return self.fail_ret("démarrage mangosd", e),
        };
        // Attente du monde : 10 min sans aucune sortie de mangosd font échouer le démarrage (serveur bloqué). Toute ligne
        // de la console repousse l'échéance ; une étape longue et muette connue (server::LONG_STEPS : cache d'équipement
        // des bots au tout premier démarrage, plusieurs millions de lignes sur un seul cœur, plusieurs dizaines de minutes
        // sur un PC lent) la repousse tant qu'elle dure. Une construction interrompue laisserait un cache partiel que le
        // module rechargerait tel quel ensuite : plafond total de 3 h.
        let started = std::time::Instant::now();
        let cap = started + Duration::from_secs(3 * 3600);
        let mut deadline = started + Duration::from_secs(600);
        let mut long_notice = false;
        loop {
            while let Ok(l) = self.log_rx.try_recv() {
                deadline = (std::time::Instant::now() + Duration::from_secs(600)).min(cap);
                self.log(l);
            }
            if m.long_step.load(std::sync::atomic::Ordering::SeqCst) {
                deadline = (std::time::Instant::now() + Duration::from_secs(600)).min(cap);
                if !long_notice {
                    long_notice = true;
                    self.set(State::StartingWorld, tr!(MSG_BOTS_FIRST_INIT), 0.75);
                    self.log("premier démarrage : préparation de l'équipement des bots (une seule fois, souvent plus de 10 minutes)");
                }
            }
            match m.wait_ready(Duration::from_millis(500)) {
                Ok(()) => break,
                Err(e) if std::time::Instant::now() > deadline || !m.is_running() => {
                    // `m` n'est pas encore dans self.mangosd : l'arrêter ici, sinon il resterait orphelin (abandonner un
                    // Child ne tue pas le processus) pendant que la base est arrêtée (constaté le 2026-10-17).
                    if m.is_running() {
                        m.stop(Duration::from_secs(30));
                    }
                    return self.fail_ret("chargement du monde", e);
                }
                Err(_) => {}
            }
        }
        self.mangosd = Some(m);
        self.log(format!("monde opérationnel sur 127.0.0.1:{WORLD_PORT}"));
        {
            let mut s = self.shared.lock().unwrap();
            s.db_up = true;
            s.realmd_up = true;
            s.world_up = true;
        }
        self.refresh_accounts();
        // Le serveur vient de charger les mmaps présentes : l'indicateur « au prochain démarrage » n'a plus lieu d'être.
        if self.mmaps_job.is_none() {
            self.shared.lock().unwrap().mmaps = MmapsStatus::Unknown;
        }
        self.refresh_mmaps_status();
        true
    }

    fn fail_ret(&mut self, context: &str, err: String) -> bool {
        self.fail(context, err);
        self.stop_services_quiet();
        false
    }

    fn play(&mut self) {
        self.play_with(None, false);
    }

    /// Lance un client : simple, ou avec le préremplissage d'un profil (un seul client par profil) ; `guest` : partie
    /// multijoueur d'un hôte, sans serveur local (les ports 3726/8087 locaux mènent à l'hôte par le réseau).
    fn play_with(&mut self, profile: Option<crate::profiles::Profile>, guest: bool) {
        self.poll_games();
        if let Some(p) = &profile {
            if self.games.iter().any(|g| g.profile.as_deref() == Some(p.id.as_str())) {
                self.shared.lock().unwrap().notice = Some(tr!(profile_already_running)(&p.name));
                return;
            }
        }
        let dir = self.client_dir();
        let info = client::inspect(&dir);
        if !info.is_ok() {
            self.fail("client", format!("client non valide dans {} (attendu 2.4.3.8606, archives Data et Data/frFR)", dir.display()));
            return;
        }
        if let Err(e) = client::configure(&dir, self.settings.windowed) {
            self.fail("configuration du client", e);
            return;
        }
        let prefill = match &profile {
            Some(p) => {
                // Personnage préféré : sa position dans la liste du serveur (personnages du compte triés par guid,
                // comme la requête CharEnum de mangos-tbc) ; inconnue en invité (base de l'hôte) ou sans base.
                let character_index = if guest || p.character.is_empty() { None } else { self.character_index(&p.account, &p.character) };
                let password = match p.password_plain() {
                    Ok(pw) => pw,
                    Err(e) => {
                        self.shared.lock().unwrap().notice = Some(format!("{} : {e}", p.name));
                        None
                    }
                };
                Some(client::Prefill { account: p.account.clone(), password, character_index, extra_args: p.args() })
            }
            None => None,
        };
        match client::launch_with(&dir, prefill.as_ref()) {
            Ok((child, mode)) => {
                let label = profile.as_ref().map(|p| p.name.clone()).unwrap_or_else(|| "WoW.exe".into());
                // Jamais de mot de passe dans le journal : seulement la façon dont la connexion a été préremplie.
                let how = match &mode {
                    client::PrefillMode::None => String::new(),
                    client::PrefillMode::Config { password_typed, character, agreements_pending } => format!(
                        ", profil « {label} » : compte prérempli (Config.wtf){}{}{}",
                        if *character { ", personnage présélectionné" } else { "" },
                        if *password_typed { ", mot de passe saisi dans la fenêtre du client" } else { "" },
                        if *agreements_pending { ", mot de passe NON saisi : contrat de licence, conditions d'utilisation ou cinématiques d'introduction pas encore passés dans le client" } else { "" }
                    ),
                };
                if matches!(mode, client::PrefillMode::Config { agreements_pending: true, .. }) {
                    self.shared.lock().unwrap().notice = Some(tr!(PROFILE_AGREEMENTS).into());
                }
                self.log(format!("jeu lancé{}{how}", if guest { " (partie multijoueur de l'hôte)" } else { "" }));
                self.games.push(GameProc { profile: profile.map(|p| p.id), label, child });
                self.publish_games();
                if !guest {
                    self.set(State::Playing, tr!(MSG_PLAYING), 1.0);
                }
            }
            Err(e) => self.fail("lancement du jeu", e),
        }
    }

    /// Position (0, 1, …) d'un personnage dans la liste des personnages de son compte telle que le serveur l'envoie.
    fn character_index(&mut self, account: &str, character: &str) -> Option<u32> {
        let acc = account.to_ascii_uppercase().replace('\'', "");
        let name = character.replace('\'', "");
        let names: Vec<String> = {
            let mut c = self.db.as_ref()?.root_conn().ok()?;
            use mysql::prelude::Queryable;
            c.query(format!("SELECT ch.name FROM {DB_CHARACTERS}.characters ch JOIN {DB_REALMD}.account a ON a.id=ch.account WHERE UPPER(a.username)='{acc}' ORDER BY ch.guid")).ok()?
        };
        let i = names.iter().position(|n| n.eq_ignore_ascii_case(&name));
        if i.is_none() {
            self.log(format!("profil : personnage « {name} » introuvable sur le compte {acc}, pas de présélection"));
        }
        i.map(|i| i as u32)
    }

    /// Retire les clients fermés.
    fn poll_games(&mut self) {
        let before = self.games.len();
        let mut closed: Vec<String> = Vec::new();
        self.games.retain_mut(|g| match g.child.try_wait() {
            Ok(None) => true,
            Ok(Some(st)) => {
                closed.push(format!("jeu terminé (code {:?}, {})", st.code(), g.label));
                false
            }
            Err(_) => false,
        });
        for l in closed {
            self.log(l);
        }
        if self.games.len() != before {
            self.publish_games();
        }
    }

    fn publish_games(&mut self) {
        let list = self.games.iter().map(|g| (g.profile.clone(), g.label.clone())).collect();
        self.shared.lock().unwrap().games = list;
    }

    /// Arrête mangosd et realmd, conserve MariaDB (restauration, etc.).
    fn stop_world_only(&mut self) {
        if let Some(mut m) = self.mangosd.take() {
            let clean = m.stop(Duration::from_secs(60));
            self.log(if clean { "mangosd arrêté proprement" } else { "mangosd arrêté de force après délai" });
        }
        if let Some(mut r) = self.realmd.take() {
            r.stop();
            self.log("realmd arrêté");
        }
        let mut s = self.shared.lock().unwrap();
        s.realmd_up = false;
        s.world_up = false;
        s.online = 0;
    }

    fn stop_services_quiet(&mut self) {
        self.stop_world_only();
        crate::ai_bridge::stop();
        if let Some(d) = self.db.take() {
            if self.db_owned {
                match d.shutdown(Duration::from_secs(60)) {
                    Ok(()) => self.log("MariaDB arrêtée"),
                    Err(e) => self.log(format!("MariaDB : {e}")),
                }
            } else {
                self.log("MariaDB laissée en service (non démarrée par ce launcher)");
            }
        }
        self.db_owned = false;
        self.db_annex = false;
        self.shared.lock().unwrap().db_up = false;
    }

    fn stop_all(&mut self) {
        if self.state() == State::Stopping {
            return;
        }
        self.set(State::Stopping, tr!(MSG_STOPPING), 0.5);
        self.poll_games();
        if !self.games.is_empty() && !crate::network::guest_active() {
            self.log("le jeu est encore ouvert : les services s'arrêtent, le client sera déconnecté");
        }
        self.stop_services_quiet();
        self.set(State::Installed, tr!(MSG_STOPPED), 0.0);
        self.verify(false);
    }

    // ------------------------------------------------------------------ console, comptes, outils

    fn console(&mut self, command: &str) {
        self.console_shown(command, &mask_console_secrets(command));
    }

    /// Commande console dont le journal affiche `shown` (mots de passe masqués) au lieu de `command`.
    fn console_shown(&mut self, command: &str, shown: &str) {
        self.log(format!("console> {shown}"));
        match self.mangosd.as_mut() {
            Some(m) => {
                if let Err(e) = m.send(command) {
                    self.log(format!("console : {e}"));
                }
            }
            None => self.log(tr!(ACC_NEED_SERVER)),
        }
    }

    /// Création par la console du serveur, puis contrôle en base : le journal ne dit « créé » que si le compte existe
    /// vraiment avec le niveau MJ et l'extension demandés. La console traite les commandes de façon asynchrone :
    /// « account set gmlevel / addon » envoyées juste après « account create » arrivaient parfois avant que le compte
    /// existe (« Compte inexistant », constaté le 2026-11-01) ; elles ne partent donc qu'une fois le compte en base.
    fn create_account(&mut self, user: &str, pass: &str, gm: u8) {
        let upper = user.to_ascii_uppercase().replace('\'', "");
        // (niveau MJ, extension) du compte, None s'il n'existe pas (ou base injoignable)
        let state = |o: &Orchestrator| -> Option<(u8, u8)> {
            let mut c = o.db.as_ref()?.root_conn().ok()?;
            use mysql::prelude::Queryable;
            c.query_first::<(u8, u8), _>(format!("SELECT gmlevel, expansion FROM {DB_REALMD}.account WHERE UPPER(username)='{upper}'")).ok().flatten()
        };
        let wait_for = |o: &Orchestrator, ok: &dyn Fn(Option<(u8, u8)>) -> bool| -> bool {
            for _ in 0..40 {
                if ok(state(o)) {
                    return true;
                }
                std::thread::sleep(Duration::from_millis(250));
            }
            false
        };
        if self.mangosd.is_none() {
            self.log(tr!(ACC_NEED_SERVER));
            self.log(format!("création du compte impossible : {upper}"));
            return;
        }
        if state(self).is_some() {
            self.log(format!("compte {upper} : existe déjà, non recréé"));
            self.shared.lock().unwrap().notice = Some(format!("{upper} : existe déjà"));
            return;
        }
        self.console_shown(&format!("account create {user} {pass}"), &format!("account create {user} ********"));
        if !wait_for(self, &|s| s.is_some()) {
            self.log(format!("création du compte impossible : {upper} (voir la sortie de la console)"));
            self.refresh_accounts();
            return;
        }
        self.console(&format!("account set gmlevel {user} {gm}"));
        // Extension du compte : 1 = The Burning Crusade (0 = classique). Sans elle, pas de races ni de zones BC.
        self.console(&format!("account set addon {user} 1"));
        if wait_for(self, &|s| s == Some((gm, 1))) {
            self.log(format!("compte {upper} créé (niveau GM {gm}, extension TBC)"));
        } else {
            let st = state(self);
            self.log(format!("création du compte impossible : {upper} créé mais niveau MJ / extension non appliqués ({st:?}, attendu ({gm}, 1))"));
        }
        self.refresh_accounts();
    }

    fn refresh_accounts(&mut self) {
        let Some(db) = self.db.as_ref() else { return };
        let r = db.root_conn().and_then(|mut c| {
            use mysql::prelude::Queryable;
            // CMaNGOS : niveau GM dans account.gmlevel (pas de table account_access), connexions dans account_logons.
            // Les comptes des bots aléatoires (RNDBOT…) sont masqués : ils appartiennent au module PlayerBots.
            c.query_map(
                format!(
                    "SELECT a.username, a.gmlevel AS gm, COALESCE(DATE_FORMAT(MAX(l.loginTime),'%Y-%m-%d %H:%i'),'') AS ll, \
                     (SELECT COUNT(*) FROM {DB_CHARACTERS}.characters ch WHERE ch.account=a.id) AS nb \
                     FROM {DB_REALMD}.account a LEFT JOIN {DB_REALMD}.account_logons l ON l.accountId=a.id \
                     WHERE a.username NOT LIKE '{BOT_ACCOUNT_PREFIX}%' GROUP BY a.id ORDER BY a.username"
                ),
                |(username, gm, ll, nb): (String, u8, String, u64)| AccountRow { username, gmlevel: gm, last_login: ll, characters: nb },
            )
            .map_err(|e| e.to_string())
        });
        let pool = db.bot_pool_count();
        match r {
            Ok(list) => {
                let mut s = self.shared.lock().unwrap();
                s.accounts = list;
                s.bot_pool = pool;
            }
            Err(e) => self.log(format!("comptes : {e}")),
        }
    }

    fn open_heidi(&mut self) {
        let exe = self.layout.heidisql_exe();
        if !exe.is_file() {
            self.shared.lock().unwrap().notice = Some(tr!(DB_HEIDI_MISSING).into());
            return;
        }
        let Some(db) = self.db.as_ref() else {
            self.shared.lock().unwrap().notice = Some(tr!(DB_NEED_DB).into());
            return;
        };
        let c = db.creds();
        // Session non enregistrée : pas de -d (sinon HeidiSQL cherche une session sauvegardée de ce nom et ouvre son
        // gestionnaire), adresse sans guillemets (std::process les échapperait et HeidiSQL ne les comprendrait pas).
        let r = std::process::Command::new(&exe)
            .args([
                "-n=0".to_string(),
                "-h=127.0.0.1".to_string(),
                format!("-P={MARIADB_PORT}"),
                format!("-u={}", c.user),
                format!("-p={}", c.password),
                format!("-db={DB_CHARACTERS};{DB_REALMD};{DB_WORLD};{DB_LOGS}"),
            ])
            .current_dir(exe.parent().unwrap())
            .spawn();
        match r {
            Ok(_) => self.log("HeidiSQL ouvert"),
            Err(e) => self.log(format!("HeidiSQL : {e}")),
        }
    }
}

/// Commande console telle qu'elle est journalisée : les mots de passe des commandes de compte sont masqués.
fn mask_console_secrets(cmd: &str) -> String {
    let words: Vec<&str> = cmd.split_whitespace().collect();
    let lower: Vec<String> = words.iter().map(|w| w.trim_start_matches('.').to_ascii_lowercase()).collect();
    let l: Vec<&str> = lower.iter().map(String::as_str).collect();
    let keep = match l.as_slice() {
        ["account", "create", ..] => 3,
        ["account", "set", "password", ..] => 4,
        ["account", "password", ..] => 2,
        _ => return cmd.to_string(),
    };
    words.iter().enumerate().map(|(i, w)| if i < keep { (*w).to_string() } else { "********".to_string() }).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::mask_console_secrets;

    #[test]
    fn secrets_masques_dans_le_journal() {
        assert_eq!(mask_console_secrets("account create bob secret"), "account create bob ********");
        assert_eq!(mask_console_secrets("account set password bob a b"), "account set password bob ******** ********");
        assert_eq!(mask_console_secrets(".account password old new new"), ".account password ******** ******** ********");
        assert_eq!(mask_console_secrets("account set gmlevel bob 3"), "account set gmlevel bob 3");
        assert_eq!(mask_console_secrets("rndbot stats"), "rndbot stats");
    }
}
