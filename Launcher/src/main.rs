//! HomeCraft Edition BC — launcher (Rust, egui). © 2026 BlaMacfly. Licence propriétaire : voir LICENCE.txt.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod addons;
mod ai_bridge;
mod backup;
mod botgen;
mod client;
mod conf_catalog;
mod conf_catalog_en;
mod credentials;
mod db;
mod i18n;
mod mpqbuild;
mod nat;
mod network;
mod orchestrator;
mod patches;
mod paths;
mod profiles;
mod repair;
mod secret;
mod server;
mod settings;
mod ui;
mod util;

fn main() -> eframe::Result {
    let layout = paths::Layout::detect();
    let settings = settings::Settings::load(&layout.settings_file());
    i18n::set_english(settings.language == "en");
    let net = network::spawn(layout.clone());
    let net_exit = net.clone();
    let (shared, tx) = orchestrator::spawn(layout.clone(), settings.clone());

    // Options de test (Tests/) : --start démarre les services immédiatement, --quit-after N ferme après N secondes.
    let args: Vec<String> = std::env::args().collect();
    let auto_start = args.iter().any(|a| a == "--start");
    let quit_after = args.iter().position(|a| a == "--quit-after").and_then(|i| args.get(i + 1)).and_then(|v| v.parse::<u64>().ok());
    let start_tab = args.iter().position(|a| a == "--tab").and_then(|i| args.get(i + 1)).cloned();
    if auto_start {
        let _ = tx.send(orchestrator::Command::StartAll);
    }
    // --do <action> [argument] : backup | verify | repair | restore <zip> | diagnostic | reimportworld | mmaps … (tests d'intégration).
    if let Some(i) = args.iter().position(|a| a == "--do") {
        let cmd = match (args.get(i + 1).map(String::as_str), args.get(i + 2)) {
            (Some("backup"), _) => Some(orchestrator::Command::Backup("test automatique".into())),
            (Some("verify"), _) => Some(orchestrator::Command::Verify),
            (Some("repair"), _) => Some(orchestrator::Command::Repair),
            (Some("diagnostic"), _) => Some(orchestrator::Command::ExportDiagnostic),
            (Some("restore"), Some(p)) => Some(orchestrator::Command::Restore(std::path::PathBuf::from(p))),
            (Some("botgen"), Some(n)) => n.parse().ok().map(orchestrator::Command::GenerateBots),
            (Some("botdel"), _) => Some(orchestrator::Command::DeleteBots),
            (Some("patchoff"), Some(n)) => Some(orchestrator::Command::PatchSetActive(n.clone(), false)),
            (Some("patchon"), Some(n)) => Some(orchestrator::Command::PatchSetActive(n.clone(), true)),
            (Some("addonadd"), Some(p)) => Some(orchestrator::Command::AddonAdd(std::path::PathBuf::from(p))),
            (Some("addonoff"), Some(n)) => Some(orchestrator::Command::AddonSetActive(n.clone(), false)),
            (Some("addonon"), Some(n)) => Some(orchestrator::Command::AddonSetActive(n.clone(), true)),
            (Some("addondel"), Some(n)) => Some(orchestrator::Command::AddonRemove(n.clone())),
            (Some("accdel"), Some(n)) => Some(orchestrator::Command::DeleteAccount(n.clone())),
            // Tests : --do acccreate <compte> <mot de passe> [niveau GM] (après --start, exécuté une fois le monde prêt)
            (Some("acccreate"), Some(u)) => args.get(i + 3).map(|p| orchestrator::Command::CreateAccount { user: u.clone(), pass: p.clone(), gm: args.get(i + 4).and_then(|g| g.parse().ok()).unwrap_or(0) }),
            (Some("mpqbuild"), Some(p)) => Some(orchestrator::Command::PatchBuild(std::path::PathBuf::from(p))),
            (Some("reimportworld"), _) => Some(orchestrator::Command::ReimportWorld),
            (Some("mmaps"), _) => Some(orchestrator::Command::GenerateMmaps),
            // Tests : commande envoyée à la console du serveur (après --start), par ex. « rndbot stats ».
            (Some("console"), Some(c)) => Some(orchestrator::Command::Console(c.clone())),
            // Tests : lance le client avec un profil de UserData\profiles.json (nom ou identifiant), comme son bouton.
            (Some("playprofile"), Some(n)) => profiles::Profiles::load(&layout.user_data()).list.into_iter().find(|p| &p.name == n || &p.id == n).map(orchestrator::Command::PlayProfile),
            _ => None,
        };
        if let Some(c) = cmd {
            let _ = tx.send(c);
        }
    }
    // Tests du multijoueur : --net host | join <fichier contenant le code> | leave, puis --invite <libellé>
    // (répétable). HOMECRAFT_NET_CODE_DIR=<dossier> reçoit le code de chaque invitation créée (<libellé>.txt).
    if let Some(i) = args.iter().position(|a| a == "--net") {
        let c = match (args.get(i + 1).map(String::as_str), args.get(i + 2)) {
            (Some("host"), _) => Some(network::NetCmd::Host),
            (Some("join"), Some(f)) => std::fs::read_to_string(f).ok().map(network::NetCmd::Join),
            (Some("leave"), _) => Some(network::NetCmd::Leave),
            _ => None,
        };
        if let Some(c) = c {
            net.send(c);
        }
    }
    for (i, a) in args.iter().enumerate() {
        if a == "--invite" {
            if let Some(l) = args.get(i + 1) {
                net.send(network::NetCmd::Invite(l.clone()));
            }
        }
    }
    // --install-to <dossier> : copie depuis un support en lecture seule sans passer par le sélecteur (tests).
    if let Some(i) = args.iter().position(|a| a == "--install-to") {
        if let Some(p) = args.get(i + 1) {
            let _ = tx.send(orchestrator::Command::InstallTo(std::path::PathBuf::from(p)));
        }
    }
    let mut viewport = eframe::egui::ViewportBuilder::default().with_inner_size([980.0, 700.0]).with_min_inner_size([760.0, 520.0]).with_title(crate::tr!(WINDOW_TITLE));
    if let Ok(img) = image::load_from_memory(include_bytes!("../assets/logo-256.png")) {
        let rgba = img.to_rgba8();
        let (width, height) = rgba.dimensions();
        viewport = viewport.with_icon(std::sync::Arc::new(eframe::egui::IconData { rgba: rgba.into_raw(), width, height }));
    }
    let options = eframe::NativeOptions { viewport, ..Default::default() };
    let tx_exit = tx.clone();
    let result = eframe::run_native(
        crate::tr!(WINDOW_TITLE),
        options,
        Box::new(move |cc| Ok(Box::new(ui::App::new(cc, layout, settings, shared, tx, quit_after, start_tab, net)))),
    );
    // Fermeture : le réseau multijoueur se ferme (invités déconnectés, redirection UPnP retirée), puis l'orchestrateur
    // arrête les services qu'il a démarrés.
    net_exit.shutdown_and_wait();
    let _ = tx_exit.send(orchestrator::Command::Shutdown);
    std::thread::sleep(std::time::Duration::from_millis(200));
    result
}
