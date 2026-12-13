//! Client WoW 2.4.3 (build 8606, frFR) fourni par l'utilisateur : vérification, configuration
//! (realmlist.wtf à la racine du client, Config.wtf), lancement.
//!
//! Disposition 2.4.3 vérifiée sur le client de l'utilisateur (2026-10-17) : archives générales dans Data\,
//! archives de langue dans Data\frFR\, realmlist.wtf À LA RACINE du client (le déplacement dans Data\<locale>\
//! date de WotLK), WTF\Config.wtf.

use crate::db::CREATE_NO_WINDOW;
use crate::paths::{CLIENT_BUILD, REALMD_PORT, REALM_NAME};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

/// Archives officielles 2.4.3 obligatoires (chemins relatifs à Data\).
pub const REQUIRED_MPQ: &[&str] = &[
    "common.MPQ", "expansion.MPQ", "patch.MPQ", "patch-2.MPQ",
    "frFR/locale-frFR.MPQ", "frFR/expansion-locale-frFR.MPQ", "frFR/patch-frFR.MPQ", "frFR/patch-frFR-2.MPQ",
    "frFR/speech-frFR.MPQ", "frFR/expansion-speech-frFR.MPQ",
];
/// Archives officielles facultatives (présentes selon l'installation).
pub const OPTIONAL_OFFICIAL_MPQ: &[&str] = &["frFR/base-frFR.MPQ", "frFR/backup-frFR.MPQ"];

/// Une archive est-elle officielle ? Toute autre (patch-frFR-3.MPQ d'un serveur tiers, patch-X.MPQ ajouté…) est
/// ignorée par l'extraction des données serveur (repair.rs) : les extracteurs chargent sinon tous les patchs.
pub fn is_official_mpq(rel: &str) -> bool {
    let rel = rel.replace('\\', "/");
    REQUIRED_MPQ.iter().chain(OPTIONAL_OFFICIAL_MPQ.iter()).any(|m| m.eq_ignore_ascii_case(&rel))
}

#[derive(Clone, Debug, Default)]
pub struct ClientInfo {
    pub dir: PathBuf,
    pub exe_present: bool,
    pub version: Option<(u16, u16, u16, u16)>,
    pub missing_mpq: Vec<String>,
}

impl ClientInfo {
    pub fn is_ok(&self) -> bool {
        self.exe_present && self.version == Some(CLIENT_BUILD) && self.missing_mpq.is_empty()
    }
    pub fn version_string(&self) -> String {
        match self.version {
            Some((a, b, c, d)) => format!("{a}.{b}.{c}.{d}"),
            None => "?".into(),
        }
    }
}

/// Version du fichier via l'API Windows, sans dépendance C. On lit d'abord la chaîne « FileVersion »
/// (StringFileInfo : « 2, 4, 3, 8606 » sur le client fourni). Le bloc binaire VS_FIXEDFILEINFO peut mentir (constaté sur un
/// client 1.12.1 : 5880 au lieu de 5875) ; il sert de repli si la chaîne est absente.
pub fn file_version(path: &Path) -> Option<(u16, u16, u16, u16)> {
    use windows_sys::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW, VS_FIXEDFILEINFO};
    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }
    let file: Vec<u16> = path.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    unsafe {
        let mut handle = 0u32;
        let size = GetFileVersionInfoSizeW(file.as_ptr(), &mut handle);
        if size == 0 {
            return None;
        }
        let mut data = vec![0u8; size as usize];
        if GetFileVersionInfoW(file.as_ptr(), 0, size, data.as_mut_ptr() as *mut _) == 0 {
            return None;
        }
        let query = |sub: &str| -> Option<(*mut core::ffi::c_void, u32)> {
            let sub = wide(sub);
            let mut ptr: *mut core::ffi::c_void = std::ptr::null_mut();
            let mut len = 0u32;
            if VerQueryValueW(data.as_ptr() as *const _, sub.as_ptr(), &mut ptr, &mut len) == 0 || ptr.is_null() {
                None
            } else {
                Some((ptr, len))
            }
        };
        // 1. Chaîne FileVersion dans la première traduction disponible.
        if let Some((ptr, len)) = query("\\VarFileInfo\\Translation") {
            if len >= 4 {
                let lang = *(ptr as *const u16);
                let cp = *(ptr as *const u16).add(1);
                if let Some((sptr, slen)) = query(&format!("\\StringFileInfo\\{lang:04x}{cp:04x}\\FileVersion")) {
                    let s = std::slice::from_raw_parts(sptr as *const u16, slen as usize);
                    let text = String::from_utf16_lossy(s);
                    let nums: Vec<u16> = text.split(|c: char| !c.is_ascii_digit()).filter(|p| !p.is_empty()).filter_map(|p| p.parse().ok()).collect();
                    if nums.len() >= 4 {
                        return Some((nums[0], nums[1], nums[2], nums[3]));
                    }
                }
            }
        }
        // 2. Repli : bloc binaire.
        let (ptr, _) = query("\\")?;
        let info = &*(ptr as *const VS_FIXEDFILEINFO);
        Some(((info.dwFileVersionMS >> 16) as u16, (info.dwFileVersionMS & 0xffff) as u16, (info.dwFileVersionLS >> 16) as u16, (info.dwFileVersionLS & 0xffff) as u16))
    }
}

/// Taille de l'écran principal (pixels).
pub fn primary_screen() -> (u32, u32) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};
    unsafe { (GetSystemMetrics(SM_CXSCREEN).max(640) as u32, GetSystemMetrics(SM_CYSCREEN).max(480) as u32) }
}

/// Résolution sûre pour le client : en fenêtré, la fenêtre (bordures comprises) doit tenir dans l'écran ;
/// en plein écran, ne jamais dépasser l'écran. Choisie parmi les modes 4:3 / 16:9 / 16:10 connus du client 2.4.3.
pub fn safe_resolution(current: Option<(u32, u32)>, windowed: bool) -> (u32, u32) {
    let (sw, sh) = primary_screen();
    let (max_w, max_h) = if windowed { (sw.saturating_sub(16), sh.saturating_sub(120)) } else { (sw, sh) };
    const MODES: [(u32, u32); 12] = [(800, 600), (1024, 768), (1152, 864), (1280, 720), (1280, 800), (1280, 1024), (1366, 768), (1440, 900), (1600, 900), (1680, 1050), (1920, 1080), (2560, 1440)];
    if let Some((w, h)) = current {
        if w <= max_w && h <= max_h {
            return (w, h);
        }
    }
    MODES.iter().rev().copied().find(|(w, h)| *w <= max_w && *h <= max_h).unwrap_or((800, 600))
}

/// realmlist.wtf (racine du client) -> 127.0.0.1:<port d'authentification> (original conservé une fois en .orig) ;
/// Config.wtf fusionné clé par clé. La résolution est bornée à l'écran (piège Vanilla : fenêtré à la taille exacte de
/// l'écran = écran noir).
pub fn configure(dir: &Path, windowed: bool) -> Result<(), String> {
    let rl = dir.join("realmlist.wtf");
    let orig = dir.join("realmlist.wtf.orig");
    if rl.is_file() && !orig.exists() {
        std::fs::copy(&rl, &orig).map_err(|e| e.to_string())?;
    }
    std::fs::write(&rl, format!("set realmlist 127.0.0.1:{REALMD_PORT}\r\nset patchlist 127.0.0.1\r\n")).map_err(|e| format!("realmlist.wtf : {e}"))?;

    let wtf = dir.join("WTF");
    std::fs::create_dir_all(&wtf).map_err(|e| e.to_string())?;
    let cfg = wtf.join("Config.wtf");
    let existing = std::fs::read_to_string(&cfg).unwrap_or_default();
    let current_res = existing.lines().find_map(|l| {
        let l = l.trim();
        let v = l.strip_prefix("SET gxResolution ")?.trim().trim_matches('"');
        let (w, h) = v.split_once('x')?;
        Some((w.parse().ok()?, h.parse().ok()?))
    });
    let (rw, rh) = safe_resolution(current_res, windowed);
    let managed: [(&str, String); 6] = [
        ("locale", "frFR".into()),
        ("realmList", format!("127.0.0.1:{REALMD_PORT}")),
        ("realmName", REALM_NAME.into()),
        ("patchlist", "127.0.0.1".into()),
        ("gxWindow", if windowed { "1" } else { "0" }.into()),
        ("gxResolution", format!("{rw}x{rh}")),
    ];
    let mut out: Vec<String> = Vec::new();
    let mut done = [false; 6];
    for line in existing.lines() {
        let mut replaced = false;
        if let Some(rest) = line.trim().strip_prefix("SET ") {
            if let Some(key) = rest.split_whitespace().next() {
                if let Some(i) = managed.iter().position(|(k, _)| *k == key) {
                    out.push(format!("SET {} \"{}\"", key, managed[i].1));
                    done[i] = true;
                    replaced = true;
                }
            }
        }
        if !replaced {
            out.push(line.to_string());
        }
    }
    for (i, (k, v)) in managed.iter().enumerate() {
        if !done[i] {
            out.push(format!("SET {k} \"{v}\""));
        }
    }
    std::fs::write(&cfg, out.join("\r\n") + "\r\n").map_err(|e| format!("Config.wtf : {e}"))
}


pub fn inspect(dir: &Path) -> ClientInfo {
    let exe = dir.join("WoW.exe"); // « Wow.exe » sur le client fourni : Windows ignore la casse
    let exe_present = exe.is_file();
    let version = if exe_present { file_version(&exe) } else { None };
    let missing_mpq = REQUIRED_MPQ.iter().filter(|m| !dir.join("Data").join(m).is_file()).map(|m| m.to_string()).collect();
    ClientInfo { dir: dir.to_path_buf(), exe_present, version, missing_mpq }
}

/// Préremplissage de la connexion par un profil.
pub struct Prefill {
    pub account: String,
    /// En clair en mémoire seulement le temps du lancement
    pub password: Option<String>,
    /// Position du personnage préféré dans la liste du serveur (personnages du compte triés par guid), s'il existe
    pub character_index: Option<u32>,
    pub extra_args: Vec<String>,
}

/// Comment le préremplissage a été appliqué (journalisé sans aucun secret).
#[derive(Debug, PartialEq)]
pub enum PrefillMode {
    None,
    /// `SET accountName` (et `lastCharacterIndex`) dans Config.wtf ; mot de passe saisi dans la fenêtre du client.
    /// `agreements_pending` : mot de passe enregistré mais NON saisi, le contrat de licence ou les conditions
    /// d'utilisation n'ayant pas encore été acceptés dans ce client (fenêtre de contrat au lieu de l'écran de connexion),
    /// ou ses cinématiques d'introduction pas encore vues (voir `login_screen_direct`).
    Config { password_typed: bool, character: bool, agreements_pending: bool },
}

/// Le joueur a-t-il déjà accepté, dans ce client, le contrat de licence et les conditions d'utilisation ? (variables
/// `readEULA` et `readTOS` de Config.wtf, écrites par le client lui-même ; relevées dans Wow.exe 8606). Le launcher ne
/// les écrit jamais : accepter ces contrats revient au joueur.
pub fn agreements_accepted(dir: &Path) -> bool {
    cvar(dir, "readEULA").as_deref() == Some("1") && cvar(dir, "readTOS").as_deref() == Some("1")
}

/// Le client s'ouvre-t-il directement sur l'écran de connexion ? Contrats acceptés ET cinématiques déjà vues : tant que
/// `movie` et `expansionMovie` ne valent pas 0 (le client les écrit après les avoir jouées), il joue d'abord le logo
/// Blizzard puis l'introduction de The Burning Crusade (mesuré le 2026-12-13 : toujours en vidéo 34 s après le
/// lancement), et un mot de passe tapé pendant ce temps serait perdu.
pub fn login_screen_direct(dir: &Path) -> bool {
    agreements_accepted(dir) && cvar(dir, "movie").as_deref() == Some("0") && cvar(dir, "expansionMovie").as_deref() == Some("0")
}

/// Valeur d'une variable `SET clé "valeur"` de WTF\Config.wtf (nom insensible à la casse).
fn cvar(dir: &Path, key: &str) -> Option<String> {
    let cfg = std::fs::read_to_string(dir.join("WTF").join("Config.wtf")).ok()?;
    cfg.lines().rev().find_map(|l| {
        let mut it = l.trim().strip_prefix("SET ")?.splitn(2, char::is_whitespace);
        it.next().filter(|k| k.eq_ignore_ascii_case(key))?;
        Some(it.next()?.trim().trim_matches('"').to_string())
    })
}

/// Lance le client, avec le préremplissage d'un profil le cas échéant. Le client 2.4.3 n'a aucun moyen officiel de
/// recevoir un mot de passe ; il a en revanche deux variables de Config.wtf (relevées dans Wow.exe 8606) :
/// - `accountName` : nom de compte mémorisé (case « Mémoriser le nom de compte »), le champ mot de passe a alors le
///   focus à l'écran de connexion ;
/// - `lastCharacterIndex` : personnage présélectionné à l'écran des personnages (position dans la liste du serveur).
/// Le mot de passe enregistré est saisi dans la fenêtre du client lancé (dernier recours : messages clavier adressés à
/// cette seule fenêtre, jamais au bureau). `realmName` (écrit par `configure`) évite l'écran de choix du royaume.
pub fn launch_with(dir: &Path, prefill: Option<&Prefill>) -> Result<(Child, PrefillMode), String> {
    let mut cmd = Command::new(dir.join("WoW.exe"));
    cmd.current_dir(dir).creation_flags(CREATE_NO_WINDOW).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    let mut mode = PrefillMode::None;
    let mut type_password: Option<String> = None;
    if let Some(p) = prefill.filter(|p| !p.account.is_empty()) {
        cmd.args(&p.extra_args);
        let mut values = vec![("accountName", p.account.clone())];
        if let Some(i) = p.character_index {
            values.push(("lastCharacterIndex", i.to_string()));
        }
        set_config_wtf(dir, &values)?;
        // Contrats pas encore acceptés : le client s'ouvre sur la fenêtre du contrat, pas sur l'écran de connexion. Les
        // frappes (et Entrée) n'y sont jamais envoyées : seul le joueur accepte ou refuse. Même chose tant que les
        // cinématiques d'introduction n'ont pas été vues (elles passent avant l'écran de connexion).
        let accepted = login_screen_direct(dir);
        type_password = if accepted { p.password.clone() } else { None };
        mode = PrefillMode::Config { password_typed: type_password.is_some(), character: p.character_index.is_some(), agreements_pending: p.password.is_some() && !accepted };
    }
    let child = cmd.spawn().map_err(|e| format!("WoW.exe : {e}"))?;
    if let Some(pw) = type_password {
        let pid = child.id();
        let logs = dir.join("Logs");
        let launched = std::time::SystemTime::now();
        std::thread::spawn(move || type_into_login(pid, &logs, launched, &pw));
    }
    Ok((child, mode))
}

/// Remplace ou ajoute des `SET clé "valeur"` dans WTF\Config.wtf.
fn set_config_wtf(dir: &Path, values: &[(&str, String)]) -> Result<(), String> {
    let wtf = dir.join("WTF");
    std::fs::create_dir_all(&wtf).map_err(|e| e.to_string())?;
    let cfg = wtf.join("Config.wtf");
    let existing = std::fs::read_to_string(&cfg).unwrap_or_default();
    std::fs::write(&cfg, merge_config(&existing, values)).map_err(|e| format!("Config.wtf : {e}"))
}

fn merge_config(existing: &str, values: &[(&str, String)]) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut done = vec![false; values.len()];
    for line in existing.lines() {
        let key = line.trim().strip_prefix("SET ").and_then(|r| r.split_whitespace().next());
        match key.and_then(|k| values.iter().position(|(v, _)| v.eq_ignore_ascii_case(k))) {
            Some(i) => {
                out.push(format!("SET {} \"{}\"", values[i].0, values[i].1));
                done[i] = true;
            }
            None => out.push(line.to_string()),
        }
    }
    for (i, (k, v)) in values.iter().enumerate() {
        if !done[i] {
            out.push(format!("SET {k} \"{v}\""));
        }
    }
    out.join("\r\n") + "\r\n"
}

/// Fenêtre principale visible d'un processus.
fn main_window_of(pid: u32) -> Option<windows_sys::Win32::Foundation::HWND> {
    use windows_sys::Win32::Foundation::{HWND, LPARAM};
    use windows_sys::Win32::UI::WindowsAndMessaging::{EnumWindows, GetWindowThreadProcessId, IsWindowVisible};
    struct Search {
        pid: u32,
        found: HWND,
    }
    unsafe extern "system" fn cb(hwnd: HWND, l: LPARAM) -> i32 {
        let s = unsafe { &mut *(l as *mut Search) };
        let mut p = 0u32;
        unsafe { GetWindowThreadProcessId(hwnd, &mut p) };
        if p == s.pid && unsafe { IsWindowVisible(hwnd) } != 0 {
            s.found = hwnd;
            return 0;
        }
        1
    }
    let mut s = Search { pid, found: std::ptr::null_mut() };
    unsafe { EnumWindows(Some(cb), &mut s as *mut Search as LPARAM) };
    if s.found.is_null() { None } else { Some(s.found) }
}

/// Saisie du mot de passe dans l'écran de connexion du client lancé par le launcher : attend sa fenêtre (90 s au plus),
/// puis que l'écran de connexion soit prêt, et envoie les caractères et Entrée à cette fenêtre (le champ mot de passe a
/// le focus quand le nom de compte est mémorisé). Abandon silencieux si le client se ferme.
fn type_into_login(pid: u32, logs: &Path, launched: std::time::SystemTime, password: &str) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_CHAR, WM_KEYDOWN, WM_KEYUP};
    let start = std::time::Instant::now();
    let hwnd = loop {
        if let Some(h) = main_window_of(pid) {
            break h;
        }
        if start.elapsed() > std::time::Duration::from_secs(90) {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(500));
    };
    wait_login_screen(logs, launched);
    if main_window_of(pid).is_none() {
        return;
    }
    for u in password.encode_utf16() {
        unsafe { PostMessageW(hwnd, WM_CHAR, u as usize, 1) };
        std::thread::sleep(std::time::Duration::from_millis(15));
    }
    const VK_RETURN: usize = 0x0D;
    unsafe {
        PostMessageW(hwnd, WM_KEYDOWN, VK_RETURN, 0x001C_0001);
        PostMessageW(hwnd, WM_CHAR, VK_RETURN, 0x001C_0001);
        PostMessageW(hwnd, WM_KEYUP, VK_RETURN, 0xC01C_0001u32 as isize);
    }
}

/// Écran de connexion prêt. Le client 2.4.3 n'écrit pas le Sound.log du 1.12.1 mais Logs\SESound.log, terminé par
/// « End of User Settings Report » une fois le son initialisé. Mesuré le 2026-12-13 sur 8606 frFR, cinématiques déjà
/// vues : écran de connexion affiché à 3-4 s, SESound.log terminé à 3,4 puis 8,2 s, donc après l'écran (signal prudent).
/// Sans ce signal (son désactivé), délai de secours ; puis une marge pour l'affichage.
fn wait_login_screen(logs: &Path, launched: std::time::SystemTime) {
    let sound = logs.join("SESound.log");
    let start = std::time::Instant::now();
    while start.elapsed() < std::time::Duration::from_secs(LOGIN_SCREEN_FALLBACK_SECS) {
        if sound_ready(&sound, launched) {
            std::thread::sleep(std::time::Duration::from_secs(LOGIN_SCREEN_MARGIN_SECS));
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(300));
    }
}

/// SESound.log réécrit depuis le lancement et terminé (le client le recrée à chaque lancement).
fn sound_ready(sound: &Path, launched: std::time::SystemTime) -> bool {
    let fresh = std::fs::metadata(sound).and_then(|m| m.modified()).map(|t| t >= launched).unwrap_or(false);
    fresh && std::fs::read_to_string(sound).map(|t| t.contains("End of User Settings Report")).unwrap_or(false)
}

/// Délai de secours si le client n'écrit pas SESound.log ; marge après le signal « écran prêt ».
pub const LOGIN_SCREEN_FALLBACK_SECS: u64 = 30;
pub const LOGIN_SCREEN_MARGIN_SECS: u64 = 3;

#[cfg(test)]
mod tests {
    #[test]
    fn official_archives() {
        assert!(super::is_official_mpq("frFR\\patch-frFR-2.MPQ"));
        assert!(super::is_official_mpq("common.mpq"));
        assert!(!super::is_official_mpq("frFR/patch-frFR-3.MPQ"));
        assert!(!super::is_official_mpq("patch-3.MPQ"));
    }

    #[test]
    fn contrats_acceptes() {
        let dir = std::env::temp_dir().join(format!("hc-eula-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("WTF")).unwrap();
        let cfg = dir.join("WTF").join("Config.wtf");
        std::fs::write(&cfg, "SET locale \"frFR\"\r\n").unwrap();
        assert!(!super::agreements_accepted(&dir));
        std::fs::write(&cfg, "SET readEULA \"1\"\r\nSET readTOS \"0\"\r\n").unwrap();
        assert!(!super::agreements_accepted(&dir));
        std::fs::write(&cfg, "SET readEULA \"1\"\r\nSET readTOS \"1\"\r\n").unwrap();
        assert!(super::agreements_accepted(&dir));
        // Contrats acceptés mais cinématiques pas encore vues : pas d'écran de connexion direct.
        assert!(!super::login_screen_direct(&dir));
        std::fs::write(&cfg, "SET readEULA \"1\"\r\nSET readTOS \"1\"\r\nSET movie \"0\"\r\nSET expansionMovie \"1\"\r\n").unwrap();
        assert!(!super::login_screen_direct(&dir));
        std::fs::write(&cfg, "SET readEULA \"1\"\r\nSET readTOS \"1\"\r\nSET movie \"0\"\r\nSET expansionMovie \"0\"\r\n").unwrap();
        assert!(super::login_screen_direct(&dir));
        // Signal « écran prêt » : SESound.log terminé et écrit depuis le lancement.
        let logs = dir.join("Logs");
        std::fs::create_dir_all(&logs).unwrap();
        let before = std::time::SystemTime::now() - std::time::Duration::from_secs(5);
        std::fs::write(logs.join("SESound.log"), "=> Game Sound is ready.\r\n").unwrap();
        assert!(!super::sound_ready(&logs.join("SESound.log"), before));
        std::fs::write(logs.join("SESound.log"), "=> End of User Settings Report\r\n").unwrap();
        assert!(super::sound_ready(&logs.join("SESound.log"), before));
        assert!(!super::sound_ready(&logs.join("SESound.log"), std::time::SystemTime::now() + std::time::Duration::from_secs(60)));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn config_prerempli() {
        let before = "SET locale \"frFR\"\r\nSET accountName \"ANCIEN\"\r\n";
        let out = super::merge_config(before, &[("accountName", "JOUEUR".into()), ("lastCharacterIndex", "2".into())]);
        assert_eq!(out, "SET locale \"frFR\"\r\nSET accountName \"JOUEUR\"\r\nSET lastCharacterIndex \"2\"\r\n");
    }
}
