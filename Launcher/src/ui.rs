//! Interface egui : écran principal, onglets Comptes / Base de données / Sauvegardes / Paramètres / Journaux,
//! fenêtres de confirmation et rapport de vérification.

use crate::conf_catalog;
use crate::tr;
use crate::orchestrator::{Command, MmapsStatus, Snapshot, State};
use crate::paths::Layout;
use crate::settings::{ClientKind, Settings};
use crate::util;
use eframe::egui::{self, Color32, RichText};
use egui_extras::{Column, TableBuilder};
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};

mod ai;
mod multiplayer;
mod profiles;

#[derive(PartialEq, Clone, Copy)]
enum Tab {
    Home,
    Accounts,
    Bots,
    Modules,
    World,
    Patches,
    Database,
    Backups,
    Multiplayer,
    Settings,
    Logs,
}

enum Pending {
    Restore(PathBuf, String),
    Delete(PathBuf, String),
    DeleteBots,
    ResetModule(String, String),
    RemovePatch(String),
    RemoveAddon(String),
    DeleteAccount(String, String),
    /// (base, sql, titre, texte)
    ExecSql(String, String, &'static str, &'static str),
    ReimportWorld,
    /// (identifiant, nom du profil)
    DeleteProfile(String, String),
}

pub struct App {
    layout: Layout,
    shared: Arc<Mutex<Snapshot>>,
    tx: Sender<Command>,
    tab: Tab,
    settings: Settings,
    settings_notice: Option<String>,
    closing: bool,
    quit_at: Option<std::time::Instant>,
    /// Visite de captures (--screenshots) : dossier, index de l'onglet, échéance de la prochaine étape, capture demandée
    shots: Option<(PathBuf, usize, std::time::Instant, bool)>,
    /// Délai d'attente des bots déjà accordé (visite avec --start)
    shots_settled: bool,
    pending: Option<Pending>,
    show_report: bool,
    // Comptes
    acc_user: String,
    acc_pass: String,
    acc_gm: u8,
    acc_selected: Option<String>,
    // Base de données
    db_selected: String,
    table_selected: String,
    sql: String,
    db_tab: u8,
    db_filter: String,
    db_order: Option<(String, bool)>,
    editing: Option<(usize, usize, String)>,
    insert_form: Option<Vec<String>>,
    sql_history: Vec<String>,
    tables_requested_for: Option<String>,
    // Sauvegardes
    backup_selected: Option<PathBuf>,
    backup_label: String,
    // Journaux
    console_cmd: String,
    // Multijoueur
    net: crate::network::Network,
    net_cfg: crate::network::NetSettings,
    net_code: String,
    net_label: String,
    net_reply: String,
    // Profils de lancement
    profiles: crate::profiles::Profiles,
    prof_edit: Option<profiles::ProfileEdit>,
    show_profiles: bool,
    // IA des bots
    ai: ai::AiUi,
}

impl App {
    #[allow(clippy::too_many_arguments)]
    pub fn new(cc: &eframe::CreationContext<'_>, layout: Layout, settings: Settings, shared: Arc<Mutex<Snapshot>>, tx: Sender<Command>, quit_after: Option<u64>, start_tab: Option<String>, shots_dir: Option<PathBuf>, net: crate::network::Network) -> App {
        let tab = match start_tab.as_deref() {
            Some("multiplayer") => Tab::Multiplayer,
            Some("accounts") => Tab::Accounts,
            Some("bots") => Tab::Bots,
            Some("modules") => Tab::Modules,
            Some("world") => Tab::World,
            Some("patches") => Tab::Patches,
            Some("database") => Tab::Database,
            Some("backups") => Tab::Backups,
            Some("settings") => Tab::Settings,
            Some("logs") => Tab::Logs,
            _ => Tab::Home,
        };
        egui_extras::install_image_loaders(&cc.egui_ctx);
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = Color32::TRANSPARENT;
        visuals.window_fill = Color32::from_rgba_unmultiplied(20, 16, 12, 240);
        visuals.extreme_bg_color = Color32::from_black_alpha(160);
        visuals.faint_bg_color = Color32::from_white_alpha(10);
        cc.egui_ctx.set_visuals(visuals);
        let mut style = (*cc.egui_ctx.style()).clone();
        style.spacing.item_spacing = egui::vec2(8.0, 6.0);
        style.spacing.button_padding = egui::vec2(12.0, 6.0);
        cc.egui_ctx.set_style(style);
        App {
            shared,
            tx,
            tab,
            settings,
            settings_notice: None,
            closing: false,
            quit_at: quit_after.map(|s| std::time::Instant::now() + std::time::Duration::from_secs(s)),
            shots: shots_dir.map(|d| (d, 0, std::time::Instant::now() + std::time::Duration::from_secs(6), false)),
            shots_settled: false,
            pending: None,
            show_report: false,
            acc_user: String::new(),
            acc_pass: String::new(),
            acc_gm: 3,
            acc_selected: None,
            db_selected: crate::paths::DB_CHARACTERS.into(),
            table_selected: String::new(),
            sql: "SELECT guid, name, race, class, level, money FROM characters LIMIT 200".into(),
            db_tab: 0,
            db_filter: String::new(),
            db_order: None,
            editing: None,
            insert_form: None,
            sql_history: Vec::new(),
            tables_requested_for: None,
            backup_selected: None,
            backup_label: String::new(),
            console_cmd: String::new(),
            net_cfg: crate::network::NetSettings::load(&layout),
            net,
            net_code: String::new(),
            net_label: String::new(),
            net_reply: String::new(),
            profiles: crate::profiles::Profiles::load(&layout.user_data()),
            prof_edit: None,
            show_profiles: false,
            ai: ai::AiUi::new(&layout),
            layout,
        }
    }

    fn send(&self, c: Command) {
        let _ = self.tx.send(c);
    }
}

fn status_color(ok: bool, busy: bool) -> Color32 {
    if ok {
        Color32::from_rgb(90, 200, 90)
    } else if busy {
        Color32::from_rgb(230, 180, 60)
    } else {
        Color32::from_rgb(200, 90, 90)
    }
}

/// Ouvre un fichier texte dans l'application associée (`.conf` : souvent aucune) ; Bloc-notes en repli.
fn open_text_file(path: &std::path::Path) {
    let opened = std::process::Command::new("cmd").args(["/C", "start", "", &path.to_string_lossy()]).creation_flags(crate::db::CREATE_NO_WINDOW).status().map(|s| s.success()).unwrap_or(false);
    if !opened {
        let _ = std::process::Command::new("notepad.exe").arg(path).spawn();
    }
}

const WARN: Color32 = Color32::from_rgb(230, 180, 60);
const OK_COLOR: Color32 = Color32::from_rgb(90, 200, 90);
const ERR: Color32 = Color32::from_rgb(230, 110, 110);

/// Onglets capturés par `--screenshots` (documentation, README), avec le nom du fichier PNG.
const SHOT_TABS: &[(Tab, &str)] = &[
    (Tab::Home, "launcher-home"),
    (Tab::Accounts, "launcher-accounts"),
    (Tab::Bots, "launcher-bots"),
    (Tab::Modules, "launcher-modules"),
    (Tab::World, "launcher-world"),
    (Tab::Patches, "launcher-patches"),
    (Tab::Database, "launcher-database"),
    (Tab::Backups, "launcher-backups"),
    (Tab::Multiplayer, "launcher-multiplayer"),
    (Tab::Settings, "launcher-settings"),
];

impl App {
    /// `--screenshots <dossier>` : parcourt les onglets et enregistre une capture PNG de chacun, puis ferme. Avec
    /// `--start`, la visite attend que les services soient prêts. Outil de documentation uniquement.
    fn screenshot_tour(&mut self, ctx: &egui::Context, snap: &Snapshot) {
        let Some((dir, idx, next, requested)) = self.shots.as_mut() else { return };
        ctx.request_repaint_after(std::time::Duration::from_millis(200));
        // Réponse à une capture demandée : enregistrement, puis onglet suivant.
        let image = ctx.input(|i| {
            i.raw.events.iter().find_map(|e| match e {
                egui::Event::Screenshot { image, .. } => Some(image.clone()),
                _ => None,
            })
        });
        if let Some(img) = image {
            if *requested {
                let name = SHOT_TABS[*idx].1;
                let [w, h] = img.size;
                let rgba: Vec<u8> = img.pixels.iter().flat_map(|c| c.to_srgba_unmultiplied()).collect();
                let _ = std::fs::create_dir_all(&*dir);
                if let Some(buf) = image::RgbaImage::from_raw(w as u32, h as u32, rgba) {
                    let _ = buf.save(dir.join(format!("{name}.png")));
                }
                *requested = false;
                *idx += 1;
                *next = std::time::Instant::now() + std::time::Duration::from_millis(2500);
                if *idx >= SHOT_TABS.len() {
                    self.shots = None;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    return;
                }
                self.tab = SHOT_TABS[*idx].0;
            }
            return;
        }
        if *requested || std::time::Instant::now() < *next {
            return;
        }
        // Attente d'un état stable : services prêts si l'orchestrateur démarre, ou au repos sinon.
        if snap.state.is_busy() {
            *next = std::time::Instant::now() + std::time::Duration::from_secs(1);
            return;
        }
        // Services tout juste prêts : laisser 45 s aux bots pour se connecter avant la première capture.
        if *idx == 0 && snap.state.services_up() && !self.shots_settled {
            self.shots_settled = true;
            if let Some((_, _, next, _)) = self.shots.as_mut() {
                *next = std::time::Instant::now() + std::time::Duration::from_secs(45);
            }
            return;
        }
        let Some((_, idx, next, requested)) = self.shots.as_mut() else { return };
        if self.tab != SHOT_TABS[*idx].0 {
            self.tab = SHOT_TABS[*idx].0;
            *next = std::time::Instant::now() + std::time::Duration::from_millis(2500);
            return;
        }
        *requested = true;
        ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.request_repaint_after(std::time::Duration::from_millis(500));
        let snap = self.shared.lock().unwrap().clone();
        if self.settings.low_computer && self.tab == Tab::Bots && self.shots.is_none() {
            self.tab = Tab::Home;
        }
        if snap.report_fresh {
            self.shared.lock().unwrap().report_fresh = false;
            self.show_report = true;
        }

        self.screenshot_tour(ctx, &snap);
        if let Some(t) = self.quit_at {
            if std::time::Instant::now() >= t && !self.closing {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
        if snap.exit_requested && !self.closing {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        // Fermeture : on arrête d'abord les services, puis on laisse la fenêtre se fermer.
        if ctx.input(|i| i.viewport().close_requested()) && (snap.state.services_up() || snap.state.is_busy()) {
            if !self.closing {
                self.closing = true;
                self.send(Command::StopAll);
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        }
        if self.closing && !(snap.state.services_up() || snap.state.is_busy()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }

        // Fond : image de taverne recouvrant toute la fenêtre (aspect conservé), assombrie pour la lisibilité,
        // peinte sur le calque d'arrière-plan avant les panneaux.
        {
            let screen = ctx.screen_rect();
            let painter = ctx.layer_painter(egui::LayerId::background());
            let (iw, ih) = (1659.0_f32, 948.0_f32);
            let scale = (screen.width() / iw).max(screen.height() / ih);
            let rect = egui::Rect::from_center_size(screen.center(), egui::vec2(iw * scale, ih * scale));
            let img = egui::Image::new(egui::include_image!("../assets/fond.jpg"));
            if let Ok(egui::load::TexturePoll::Ready { texture }) = img.load_for_size(ctx, rect.size()) {
                painter.image(texture.id, rect, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
            }
            painter.rect_filled(screen, 0.0, Color32::from_black_alpha(150));
        }
        let panel_frame = egui::Frame::new().inner_margin(8.0).fill(Color32::from_black_alpha(110));

        egui::TopBottomPanel::top("titre").frame(panel_frame).show(ctx, |ui| {
            ui.add_space(2.0);
            ui.horizontal(|ui| {
                ui.add(egui::Image::new(egui::include_image!("../assets/logo-512.png")).fit_to_exact_size(egui::vec2(56.0, 56.0)));
                ui.add_space(8.0);
                ui.label(RichText::new(tr!(TITLE)).size(26.0).strong().color(Color32::from_rgb(255, 204, 51)));
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.selectable_value(&mut self.tab, Tab::Home, tr!(TAB_HOME));
                ui.selectable_value(&mut self.tab, Tab::Accounts, tr!(TAB_ACCOUNTS));
                // Mode Low Computer : onglet PlayerBots grisé, avec une infobulle.
                if ui
                    .add_enabled(!self.settings.low_computer, egui::Button::selectable(self.tab == Tab::Bots, tr!(TAB_BOTS)))
                    .on_disabled_hover_text(crate::i18n::t("Option non disponible en mode Low Computer", "Not available in Low Computer mode"))
                    .clicked()
                {
                    self.tab = Tab::Bots;
                }
                ui.selectable_value(&mut self.tab, Tab::Modules, tr!(TAB_MODULES));
                ui.selectable_value(&mut self.tab, Tab::World, tr!(TAB_WORLD));
                ui.selectable_value(&mut self.tab, Tab::Patches, tr!(TAB_PATCHES));
                ui.selectable_value(&mut self.tab, Tab::Database, tr!(TAB_DATABASE));
                ui.selectable_value(&mut self.tab, Tab::Backups, tr!(TAB_BACKUPS));
                ui.selectable_value(&mut self.tab, Tab::Multiplayer, crate::i18n::t("Multijoueur", "Multiplayer"));
                ui.selectable_value(&mut self.tab, Tab::Settings, tr!(TAB_SETTINGS));
                ui.selectable_value(&mut self.tab, Tab::Logs, tr!(TAB_LOGS));
            });
            ui.add_space(4.0);
        });

        egui::TopBottomPanel::bottom("etat").frame(panel_frame).show(ctx, |ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(snap.state.label()).strong().color(status_color(snap.state.services_up(), snap.state.is_busy())));
                ui.separator();
                ui.label(if self.closing { tr!(MSG_CLOSING) } else { snap.message.as_str() });
            });
            if snap.state.is_busy() {
                ui.add(egui::ProgressBar::new(snap.progress).animate(true));
            }
            ui.add_space(4.0);
        });

        egui::CentralPanel::default().frame(egui::Frame::new().inner_margin(14.0).fill(Color32::from_black_alpha(90))).show(ctx, |ui| match self.tab {
            Tab::Home => self.home(ui, &snap),
            Tab::Accounts => self.accounts(ui, &snap),
            Tab::Bots => self.bots(ui, &snap),
            Tab::Modules => self.modules(ui, &snap),
            Tab::World => self.world(ui, &snap),
            Tab::Patches => self.patches(ui, &snap),
            Tab::Database => self.database(ui, &snap),
            Tab::Backups => self.backups(ui, &snap),
            Tab::Multiplayer => self.multiplayer(ui, &snap),
            Tab::Settings => self.settings_tab(ui),
            Tab::Logs => self.logs(ui, &snap),
        });

        self.confirm_window(ctx);
        self.profiles_window(ctx, &snap);
        self.report_window(ctx, &snap);
    }
}

impl App {
    fn home(&mut self, ui: &mut egui::Ui, snap: &Snapshot) {
        let busy = snap.state.is_busy();
        if snap.readonly {
            ui.colored_label(WARN, RichText::new(tr!(RO_TITLE)).strong());
            ui.label(tr!(RO_TEXT));
            ui.add_space(6.0);
            if ui.add_enabled(!busy, egui::Button::new(RichText::new(tr!(RO_INSTALL)).size(18.0).strong()).min_size(egui::vec2(220.0, 40.0))).clicked() {
                if let Some(dir) = rfd::FileDialog::new().set_title(tr!(RO_PICK_TITLE)).pick_folder() {
                    let dest = if dir.file_name().map(|n| n.to_string_lossy().contains("HomeCraft")).unwrap_or(false) { dir } else { dir.join("HomeCraft Edition WoTLK") };
                    self.send(Command::InstallTo(dest));
                }
            }
            if let Some(err) = &snap.error {
                ui.colored_label(ERR, err);
            }
            return;
        }
        egui::Grid::new("composants").num_columns(2).spacing([24.0, 8.0]).show(ui, |ui| {
            let client_txt = if snap.client.is_ok() { tr!(CLIENT_OK) } else if snap.client.exe_present { tr!(CLIENT_REPAIR) } else { tr!(CLIENT_MISSING) };
            ui.label(RichText::new(tr!(COMP_CLIENT)).strong());
            ui.label(RichText::new(client_txt).color(status_color(snap.client.is_ok(), false)));
            ui.end_row();
            ui.label(RichText::new(tr!(COMP_DB)).strong());
            ui.label(RichText::new(if snap.db_up { tr!(DB_RUNNING) } else { tr!(DB_STOPPED) }).color(status_color(snap.db_up, busy)));
            ui.end_row();
            let srv = if snap.world_up { tr!(SERVER_RUNNING) } else if busy { tr!(SERVER_STARTING) } else { tr!(SERVER_STOPPED) };
            ui.label(RichText::new(tr!(COMP_SERVER)).strong());
            ui.label(RichText::new(srv).color(status_color(snap.world_up, busy)));
            ui.end_row();
            ui.label(RichText::new(tr!(COMP_BOTS)).strong());
            let bots = if self.settings.low_computer { crate::i18n::t("désactivés (Low Computer)", "disabled (Low Computer)") } else if snap.bots_enabled { tr!(BOTS_ON) } else { tr!(BOTS_OFF) };
            ui.label(RichText::new(bots).color(status_color(snap.bots_enabled && !self.settings.low_computer, false)));
            ui.end_row();
            if snap.client.is_classic() {
                ui.label(RichText::new(tr!(COMP_PROXY)).strong());
                let (txt, ok) = if snap.hermes_up { (tr!(PROXY_RUNNING), true) } else if snap.hermes_installed { (tr!(PROXY_READY), true) } else { (tr!(PROXY_MISSING), false) };
                ui.label(RichText::new(txt).color(status_color(ok, false)));
                ui.end_row();
            }
        });
        ui.add_space(12.0);

        // JEU EN COURS : un client de plus reste possible (multiboxing, plusieurs personnages d'un même compte).
        let can_play = matches!(snap.state, State::Ready | State::Playing) && snap.client.is_ok();
        let can_start = matches!(snap.state, State::Installed | State::Error);
        let idle = matches!(snap.state, State::Installed | State::Error | State::Ready | State::NotInstalled);
        ui.horizontal_wrapped(|ui| {
            let play = ui.add_enabled(can_play || (can_start && snap.client.is_ok()), egui::Button::new(RichText::new(tr!(BTN_PLAY)).size(20.0).strong()).min_size(egui::vec2(180.0, 44.0)));
            if play.clicked() {
                self.send(Command::Play);
            }
            if ui.add_enabled(can_start, egui::Button::new(tr!(BTN_START_SERVER)).min_size(egui::vec2(0.0, 44.0))).clicked() {
                self.send(Command::StartAll);
            }
            if ui.add_enabled(snap.state.services_up(), egui::Button::new(tr!(BTN_STOP)).min_size(egui::vec2(0.0, 44.0))).clicked() {
                self.send(Command::StopAll);
            }
            if snap.state == State::Playing && ui.add(egui::Button::new(tr!(BTN_KILL_GAME)).min_size(egui::vec2(0.0, 44.0))).on_hover_text(tr!(BTN_KILL_GAME_HINT)).clicked() {
                self.send(Command::KillGame);
            }
        });
        ui.add_space(6.0);
        self.home_profiles(ui, snap);
        ui.add_space(6.0);
        self.low_computer_toggle(ui, snap);
        if !snap.games.is_empty() {
            ui.label(format!("{} {}", crate::i18n::t("Clients ouverts :", "Open clients:"), snap.games.iter().map(|g| g.1.clone()).collect::<Vec<_>>().join(", ")));
        }
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            if ui.add_enabled(!busy, egui::Button::new(tr!(BTN_VERIFY))).clicked() {
                self.send(Command::Verify);
            }
            if ui.add_enabled(idle, egui::Button::new(tr!(BTN_REPAIR))).on_hover_text(tr!(RPT_REPAIR_HINT)).clicked() {
                self.send(Command::Repair);
            }
            if ui.add_enabled(!busy, egui::Button::new(tr!(BTN_BACKUP))).clicked() {
                self.send(Command::Backup("manuelle".into()));
                self.tab = Tab::Backups;
            }
            if ui.add_enabled(idle, egui::Button::new(tr!(BTN_RESTORE))).clicked() {
                self.tab = Tab::Backups;
            }
            if ui.button(tr!(BTN_SETTINGS)).clicked() {
                self.tab = Tab::Settings;
            }
            if ui.button(tr!(BTN_LOGS)).clicked() {
                self.tab = Tab::Logs;
            }
        });
        if let Some(err) = &snap.error {
            ui.add_space(8.0);
            ui.colored_label(ERR, err);
        }
        ui.add_space(12.0);
        ui.separator();
        ui.label(RichText::new(tr!(LOG_DIAG)).strong());
        egui::Grid::new("diag").num_columns(2).spacing([24.0, 4.0]).show(ui, |ui| {
            ui.label(crate::i18n::t("Dossier d’installation", "Installation folder"));
            ui.label(self.layout.root.display().to_string());
            ui.end_row();
            ui.label(crate::i18n::t("Version du launcher", "Launcher version"));
            ui.label(Layout::version());
            ui.end_row();
            ui.label("Client");
            ui.label(format!("{} — {} {}", snap.client.dir.display(), crate::i18n::t("version", "version"), snap.client.version_string()));
            ui.end_row();
            if snap.client.is_classic() && !snap.client.arctium_present {
                ui.label("Arctium");
                ui.colored_label(ERR, crate::i18n::t("Arctium WoW Launcher.exe absent de la racine du client", "Arctium WoW Launcher.exe missing from the client folder"));
                ui.end_row();
            }
            if !snap.client.missing_mpq.is_empty() {
                ui.label(crate::i18n::t("MPQ manquants", "Missing MPQ"));
                ui.label(snap.client.missing_mpq.join(", "));
                ui.end_row();
            }
            for (name, ok) in &snap.components {
                ui.label(name);
                ui.label(RichText::new(if *ok { crate::i18n::t("présent", "present") } else { crate::i18n::t("ABSENT", "MISSING") }).color(status_color(*ok, false)));
                ui.end_row();
            }
            ui.label(tr!(HOME_MMAPS));
            match &snap.mmaps {
                MmapsStatus::Unknown => ui.label("…"),
                MmapsStatus::Present => ui.label(RichText::new(tr!(HOME_MMAPS_PRESENT)).color(status_color(true, false))),
                MmapsStatus::Absent => ui.label(RichText::new(tr!(HOME_MMAPS_ABSENT)).color(WARN)),
                MmapsStatus::Running(since) => {
                    let m = since.elapsed().as_secs() / 60;
                    ui.label(RichText::new(format!("{} {m} min {}", tr!(HOME_MMAPS_RUNNING), crate::i18n::t("(le jeu reste jouable)", "(the game stays playable)"))).color(WARN))
                }
                MmapsStatus::DoneRestartNeeded => ui.label(RichText::new(tr!(HOME_MMAPS_DONE_RESTART)).color(WARN)),
                MmapsStatus::Failed(e) => ui.label(RichText::new(format!("{} {e}", tr!(HOME_MMAPS_FAILED))).color(ERR)),
            };
            ui.end_row();
            ui.label(crate::i18n::t("Personnages en ligne", "Characters online"));
            ui.label(snap.online.to_string());
            ui.end_row();
        });
    }

    /// Bouton à bascule « Low Computer » : serveur allégé pour les PC modestes (server::LOW_COMPUTER_WORLD, MySQL réduit),
    /// PlayerBots et IA des bots désactivés, onglet PlayerBots grisé. Enregistré dans settings.json, pris en compte au
    /// démarrage suivant du serveur.
    fn low_computer_toggle(&mut self, ui: &mut egui::Ui, snap: &Snapshot) {
        ui.horizontal_wrapped(|ui| {
            let label = RichText::new("Low Computer").strong();
            let r = ui.toggle_value(&mut self.settings.low_computer, label).on_hover_text(crate::i18n::t(
                "Mode pour PC modeste (4 Go de mémoire, processeur lent) : serveur allégé (mises à jour du monde moins fréquentes, distances de visibilité réduites, instances vides déchargées plus tôt, base de données réduite) et PlayerBots désactivés. Cliquez de nouveau pour revenir au mode normal.",
                "Mode for modest PCs (4 GB of memory, slow processor): lighter server (less frequent world updates, shorter view distances, empty instances unloaded sooner, smaller database) and PlayerBots disabled. Click again to go back to normal mode.",
            ));
            if r.changed() {
                self.save_settings();
                if snap.state.services_up() || snap.state.is_busy() {
                    self.settings_notice = Some(crate::i18n::t("Low Computer : pris en compte au prochain démarrage du serveur.", "Low Computer: applied at the next server start.").into());
                }
            }
            if self.settings.low_computer {
                ui.label(RichText::new(crate::i18n::t("serveur allégé, PlayerBots désactivés", "lighter server, PlayerBots disabled")).color(WARN));
            }
        });
        if let Some(n) = &self.settings_notice {
            if n.starts_with("Low Computer") {
                ui.label(RichText::new(n).color(WARN));
            }
        }
    }

    fn accounts(&mut self, ui: &mut egui::Ui, snap: &Snapshot) {
        ui.heading(tr!(ACC_TITLE));
        ui.label(tr!(ACC_HINT));
        if !snap.world_up {
            ui.colored_label(WARN, tr!(ACC_NEED_SERVER));
        }
        ui.add_space(8.0);
        ui.group(|ui| {
            egui::Grid::new("acc_form").num_columns(2).show(ui, |ui| {
                ui.label(tr!(ACC_USER));
                ui.text_edit_singleline(&mut self.acc_user);
                ui.end_row();
                ui.label(tr!(ACC_PASS));
                ui.add(egui::TextEdit::singleline(&mut self.acc_pass).password(true));
                ui.end_row();
                ui.label(tr!(ACC_GM));
                ui.add(egui::Slider::new(&mut self.acc_gm, 0..=3));
                ui.end_row();
            });
            let valid = !self.acc_user.trim().is_empty() && self.acc_pass.len() >= 4 && self.acc_user.chars().all(|c| c.is_ascii_alphanumeric());
            ui.horizontal(|ui| {
                if ui.add_enabled(snap.world_up && valid, egui::Button::new(tr!(ACC_CREATE))).clicked() {
                    self.send(Command::CreateAccount { user: self.acc_user.trim().to_string(), pass: self.acc_pass.clone(), gm: self.acc_gm });
                    self.acc_pass.clear();
                }
                let sel = self.acc_selected.clone();
                if ui.add_enabled(snap.world_up && sel.is_some() && self.acc_pass.len() >= 4, egui::Button::new(tr!(ACC_SET_PASS))).clicked() {
                    self.send(Command::SetPassword { user: sel.clone().unwrap(), pass: self.acc_pass.clone() });
                    self.acc_pass.clear();
                }
                if ui.add_enabled(snap.world_up && sel.is_some(), egui::Button::new(tr!(ACC_SET_GM))).clicked() {
                    self.send(Command::SetGm { user: sel.unwrap(), gm: self.acc_gm });
                }
                if ui.add_enabled(snap.db_up, egui::Button::new(tr!(ACC_REFRESH))).clicked() {
                    self.send(Command::RefreshAccounts);
                }
            });
        });
        if let Some(n) = &snap.notice {
            ui.colored_label(WARN, n);
        }
        ui.add_space(8.0);
        let playing = snap.state == State::Playing;
        let last_login_user = snap.accounts.iter().filter(|a| !a.last_login.is_empty()).max_by(|a, b| a.last_login.cmp(&b.last_login)).map(|a| a.username.clone());
        TableBuilder::new(ui)
            .striped(true)
            .column(Column::auto().at_least(140.0))
            .column(Column::auto().at_least(80.0))
            .column(Column::auto().at_least(140.0))
            .column(Column::auto().at_least(100.0))
            .column(Column::remainder())
            .header(22.0, |mut h| {
                h.col(|ui| { ui.strong(tr!(ACC_USER)); });
                h.col(|ui| { ui.strong(tr!(ACC_GM)); });
                h.col(|ui| { ui.strong(tr!(ACC_LAST)); });
                h.col(|ui| { ui.strong(tr!(BK_CHARS)); });
                h.col(|_| {});
            })
            .body(|body| {
                body.rows(22.0, snap.accounts.len(), |mut row| {
                    let a = &snap.accounts[row.index()];
                    let selected = self.acc_selected.as_deref() == Some(a.username.as_str());
                    row.set_selected(selected);
                    row.col(|ui| { if ui.selectable_label(selected, &a.username).clicked() { self.acc_selected = Some(a.username.clone()); } });
                    row.col(|ui| { ui.label(a.gmlevel.to_string()); });
                    row.col(|ui| { ui.label(&a.last_login); });
                    row.col(|ui| { ui.label(a.characters.to_string()); });
                    row.col(|ui| {
                        if ui.add_enabled(!playing && snap.db_up, egui::Button::new(RichText::new(tr!(ACC_DELETE)).color(ERR))).clicked() {
                            let mut detail = format!("{} — {} {}", a.username, a.characters, tr!(BK_CHARS).to_lowercase());
                            if last_login_user.as_deref() == Some(a.username.as_str()) {
                                detail.push_str(&format!("\n{}", tr!(ACC_DELETE_SELF_WARN)));
                            }
                            self.pending = Some(Pending::DeleteAccount(a.username.clone(), detail));
                        }
                    });
                });
            });
    }

    /// Rendu générique d'un catalogue d'options (voir conf_catalog) sur les surcharges `conf`.
    fn render_options(ui: &mut egui::Ui, catalog: &[conf_catalog::Opt], conf: &mut std::collections::BTreeMap<String, String>, id: &str) {
        let mut groups: Vec<&str> = Vec::new();
        for o in catalog {
            if !groups.contains(&o.group) {
                groups.push(o.group);
            }
        }
        for g in groups {
            ui.add_space(6.0);
            ui.label(RichText::new(crate::conf_catalog_en::group(g)).strong().color(Color32::from_rgb(255, 204, 51)));
            egui::Grid::new(format!("{id}-{g}")).num_columns(3).spacing([14.0, 6.0]).striped(true).show(ui, |ui| {
                for o in catalog.iter().filter(|o| o.group == g) {
                    let current = conf.get(o.key).cloned().unwrap_or_else(|| o.default.to_string());
                    let mut new_value: Option<String> = None;
                    let r = ui.label(crate::conf_catalog_en::label(o));
                    if !o.help.is_empty() {
                        r.on_hover_text(crate::conf_catalog_en::help(o));
                    }
                    match o.kind {
                        conf_catalog::Kind::Bool => {
                            let mut b = current == "1";
                            if ui.checkbox(&mut b, "").changed() {
                                new_value = Some(if b { "1".into() } else { "0".into() });
                            }
                        }
                        conf_catalog::Kind::Int { min, max } => {
                            let mut v: i64 = current.parse().unwrap_or(0);
                            if ui.add(egui::Slider::new(&mut v, min..=max)).changed() {
                                new_value = Some(v.to_string());
                            }
                        }
                        conf_catalog::Kind::Float { min, max } => {
                            let mut v: f64 = current.parse().unwrap_or(1.0);
                            if ui.add(egui::Slider::new(&mut v, min..=max).step_by(0.05).fixed_decimals(2)).changed() {
                                new_value = Some(format!("{v:.2}"));
                            }
                        }
                        conf_catalog::Kind::Choice(items) => {
                            let label = items.iter().find(|(v, _)| *v == current).map(|(_, l)| crate::conf_catalog_en::choice(l)).unwrap_or(current.as_str());
                            egui::ComboBox::from_id_salt(format!("{id}-{}", o.key)).selected_text(label).show_ui(ui, |ui| {
                                for (v, l) in items {
                                    if ui.selectable_label(*v == current, crate::conf_catalog_en::choice(l)).clicked() {
                                        new_value = Some(v.to_string());
                                    }
                                }
                            });
                        }
                        conf_catalog::Kind::Text => {
                            let mut t = current.clone();
                            if ui.add(egui::TextEdit::singleline(&mut t).desired_width(360.0)).changed() {
                                new_value = Some(t);
                            }
                        }
                    }
                    let modified = conf.contains_key(o.key) && conf.get(o.key).map(String::as_str) != Some(o.default);
                    ui.horizontal(|ui| {
                        if modified {
                            ui.small(RichText::new(tr!(OPT_MODIFIED)).color(WARN));
                            if ui.small_button(tr!(OPT_DEFAULT)).clicked() {
                                conf.remove(o.key);
                            }
                        }
                    });
                    ui.end_row();
                    if let Some(v) = new_value {
                        if v == o.default {
                            conf.remove(o.key);
                        } else {
                            conf.insert(o.key.to_string(), v);
                        }
                    }
                }
            });
        }
    }

    fn save_settings(&mut self) {
        match self.settings.save(&self.layout.settings_file()) {
            Ok(()) => {
                self.settings_notice = Some(tr!(SET_SAVED).into());
                self.send(Command::SettingsChanged(self.settings.clone()));
            }
            Err(e) => self.settings_notice = Some(e),
        }
    }

    fn world(&mut self, ui: &mut egui::Ui, snap: &Snapshot) {
        ui.heading(tr!(WORLD_TITLE));
        ui.label(tr!(WORLD_INTRO));
        if snap.state.services_up() {
            ui.colored_label(WARN, tr!(SET_SAVE));
        }
        ui.horizontal(|ui| {
            if ui.button(tr!(WORLD_SAVE)).clicked() {
                self.save_settings();
            }
            if ui.button(tr!(OPT_RESET_ALL)).clicked() {
                for o in conf_catalog::WORLD_OPTIONS {
                    self.settings.conf.remove(o.key);
                }
            }
            if let Some(n) = &self.settings_notice {
                ui.label(n);
            }
        });
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            Self::render_options(ui, conf_catalog::WORLD_OPTIONS, &mut self.settings.conf, "world");
        });
    }

    fn bots(&mut self, ui: &mut egui::Ui, snap: &Snapshot) {
        ui.heading(tr!(BOT_TITLE));
        ui.label(tr!(BOT_INTRO));
        if snap.state.services_up() {
            ui.colored_label(WARN, tr!(SET_SAVE));
        }
        ui.add_space(6.0);
        ui.group(|ui| {
            ui.label(RichText::new(tr!(BOT_COUNT)).strong());
            ui.add(egui::Slider::new(&mut self.settings.random_bots, 0..=crate::settings::MAX_RANDOM_BOTS));
            ui.small(tr!(BOT_COUNT_HINT));
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(tr!(BOT_POOL));
                match snap.bot_pool {
                    Some((accounts, chars)) if accounts > 0 || chars > 0 => {
                        ui.label(RichText::new(if crate::i18n::is_en() { format!("{accounts} rndbot accounts, {chars} characters") } else { format!("{accounts} comptes rndbot, {chars} personnages") }).strong());
                    }
                    _ => {
                        ui.colored_label(WARN, tr!(BOT_POOL_NONE));
                    }
                }
                let has_pool = matches!(snap.bot_pool, Some((a, c)) if a > 0 || c > 0);
                let idle = !snap.state.is_busy() && !snap.state.services_up();
                if ui.add_enabled(idle && has_pool, egui::Button::new(RichText::new(tr!(BOTPOOL_DELETE)).color(ERR))).on_disabled_hover_text(tr!(BOTPOOL_DELETE_RUNNING)).clicked() {
                    self.pending = Some(Pending::DeleteBots);
                }
            });
            if let Some(n) = &snap.notice {
                ui.colored_label(WARN, n);
            }
        });
        ui.horizontal(|ui| {
            if ui.button(tr!(BOT_SAVE)).clicked() {
                self.save_settings();
            }
            if ui.button(tr!(OPT_RESET_ALL)).clicked() {
                for o in conf_catalog::BOT_OPTIONS {
                    self.settings.conf.remove(o.key);
                }
            }
            if let Some(n) = &self.settings_notice {
                ui.label(n);
            }
        });
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            self.ai_section(ui, snap);
            Self::render_options(ui, conf_catalog::BOT_OPTIONS, &mut self.settings.conf, "bots");
            ui.add_space(12.0);
            ui.separator();
            ui.strong(tr!(BOT_CMDS));
            egui::Grid::new("bot_cmds").num_columns(2).spacing([16.0, 4.0]).striped(true).show(ui, |ui| {
                for (cmd, fr_desc, en_desc) in [
                    (".playerbots bot add <nom>", "invite un bot aléatoire (ou un de vos personnages hors ligne) dans votre groupe", "invites a random bot (or one of your offline characters) into your group"),
                    (".playerbots bot addclass tank | heal | dps", "invite un bot aléatoire de ce rôle, à votre niveau", "invites a random bot of that role, at your level"),
                    (".playerbots bot addclass warrior | paladin | hunter | rogue | priest | shaman | mage | warlock | druid | dk", "invite un bot aléatoire de cette classe", "invites a random bot of that class"),
                    (".playerbots bot init <nom>", "rééquipe et réinitialise le bot ciblé pour son niveau", "re-equips and resets the targeted bot for its level"),
                    (".playerbots bot remove <nom>", "renvoie le bot", "dismisses the bot"),
                    (".playerbots self", "votre propre personnage est joué par l'IA (selon le réglage « Contrôle de son propre personnage »)", "your own character is played by the AI (depending on the “AI control of your own character” setting)"),
                    ("/w <bot> follow / stay / flee", "ordres de déplacement au bot (par murmure)", "movement orders to the bot (by whisper)"),
                    ("/w <bot> attack / tank attack", "attaquer la cible / tanker la cible", "attack the target / tank the target"),
                    ("/w <bot> co ? / nc ? / dead ?", "liste les stratégies de combat / hors combat / de mort", "lists the combat / non-combat / dead strategies"),
                    ("/w <bot> co +tank,-dps", "ajoute ou retire des stratégies", "adds or removes strategies"),
                    ("/w <bot> summon", "le bot vient à vous (ou vous rejoint via aubergiste)", "the bot comes to you (or joins you through an innkeeper)"),
                    ("/w <bot> talents spec <n>", "choisit une spécialisation de talents", "picks a talent specialization"),
                    ("/w <bot> e <lien d'objet> / ue <lien>", "équipe / déséquipe un objet", "equips / unequips an item"),
                    ("/w <bot> accept / reward", "accepte / rend les quêtes partagées", "accepts / turns in shared quests"),
                    ("/w <bot> stats / items / spells", "état, inventaire, sorts du bot", "bot status, inventory, spells"),
                    ("/w <bot> help", "aide complète du bot", "full bot help"),
                ] {
                    ui.monospace(cmd);
                    ui.label(crate::i18n::t(fr_desc, en_desc));
                    ui.end_row();
                }
            });
        });
    }

    fn modules(&mut self, ui: &mut egui::Ui, snap: &Snapshot) {
        ui.heading(tr!(MOD_TITLE));
        ui.label(tr!(MOD_INTRO));
        if snap.state.services_up() {
            ui.colored_label(WARN, tr!(SET_SAVE));
        }
        let modules_dir = self.layout.server_config().join("modules");
        ui.horizontal(|ui| {
            if ui.button(tr!(MOD_OPEN_DIR)).clicked() {
                let _ = std::process::Command::new("explorer.exe").arg(&modules_dir).spawn();
            }
            if ui.button(tr!(ACC_REFRESH)).clicked() {
                self.send(Command::RefreshModules);
            }
            if let Some(n) = &snap.notice {
                ui.colored_label(WARN, n);
            }
        });
        if snap.modules.iter().any(|m| m.id == "mod-playerbots" && m.enabled == Some(false)) {
            ui.colored_label(WARN, tr!(MOD_PLAYERBOTS_OFF));
        }
        ui.add_space(6.0);
        let mut action: Option<Command> = None;
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            egui::Grid::new("modules").num_columns(3).striped(true).spacing([14.0, 8.0]).show(ui, |ui| {
                ui.strong(tr!(MOD_COL_MODULE));
                ui.strong(tr!(MOD_COL_STATE));
                ui.label("");
                ui.end_row();
                for m in &snap.modules {
                    ui.vertical(|ui| {
                        // Largeur fixe : sans elle, egui réduit la colonne au minimum et coupe chaque mot.
                        ui.set_width((ui.available_width() - 260.0).clamp(320.0, 620.0));
                        ui.label(RichText::new(crate::modules_catalog::label(m.id, m.label)).strong());
                        ui.add(egui::Label::new(RichText::new(crate::modules_catalog::description(m.id, m.description)).small()).wrap());
                        ui.small(RichText::new(m.id).weak());
                    });
                    if m.id == "mod-ah-bot" {
                        let on = self.settings.ahbot_enabled;
                        let r = ui.colored_label(status_color(on, false), if on { tr!(MOD_ON) } else { tr!(MOD_OFF) });
                        r.on_hover_text(tr!(MOD_SEE_SETTINGS));
                    } else if !m.switchable {
                        ui.label(tr!(MOD_ALWAYS_ON));
                    } else {
                        let mut on = m.enabled.unwrap_or(true);
                        let label = if on { tr!(MOD_ON) } else { tr!(MOD_OFF) };
                        if ui.checkbox(&mut on, label).changed() {
                            action = Some(Command::ModuleSetEnabled(m.id.to_string(), on));
                        }
                    }
                    ui.horizontal(|ui| {
                        if let Some(p) = &m.conf_path {
                            if ui.button(tr!(MOD_OPEN)).on_hover_text(tr!(MOD_OPEN_HINT)).clicked() {
                                open_text_file(p);
                            }
                            if ui.button(tr!(MOD_RESET)).on_hover_text(tr!(MOD_RESET_HINT)).clicked() {
                                self.pending = Some(Pending::ResetModule(m.id.to_string(), m.label.to_string()));
                            }
                        }
                    });
                    ui.end_row();
                }
            });
        });
        if let Some(c) = action {
            self.send(c);
        }
    }

    fn patches(&mut self, ui: &mut egui::Ui, snap: &Snapshot) {
        ui.heading(tr!(PATCH_TITLE));
        if snap.client.is_classic() {
            ui.colored_label(WARN, tr!(PATCH_CLASSIC_NOTE));
            ui.add_space(8.0);
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                self.addons_section(ui, snap);
            });
            return;
        }
        ui.label(tr!(PATCH_INTRO));
        ui.colored_label(WARN, tr!(PATCH_SERVER_NOTE));
        let playing = snap.state == State::Playing;
        if playing {
            ui.colored_label(ERR, tr!(PATCH_PLAYING));
        }
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if ui.add_enabled(!playing, egui::Button::new(tr!(PATCH_ADD))).clicked() {
                if let Some(f) = rfd::FileDialog::new().set_title(tr!(PATCH_ADD)).add_filter("Archive MPQ", &["mpq", "MPQ"]).pick_file() {
                    self.send(Command::PatchAdd(f));
                }
            }
            if ui.button(tr!(PATCH_OPEN_DIR)).clicked() {
                let _ = std::process::Command::new("explorer.exe").arg(snap.client.dir.join("Data")).spawn();
            }
            if ui.button(tr!(ACC_REFRESH)).clicked() {
                self.send(Command::RefreshPatches);
            }
            if let Some(n) = &snap.notice {
                ui.colored_label(WARN, n);
            }
        });
        ui.add_space(6.0);
        if !snap.patches.iter().any(|p| !p.official) {
            ui.label(tr!(PATCH_NONE));
        }
        let mut action: Option<Command> = None;
        TableBuilder::new(ui)
            .striped(true)
            .column(Column::auto().at_least(160.0))
            .column(Column::auto().at_least(90.0))
            .column(Column::auto().at_least(180.0))
            .column(Column::remainder())
            .header(22.0, |mut h| {
                h.col(|ui| { ui.strong(tr!(PATCH_NAME)); });
                h.col(|ui| { ui.strong(tr!(PATCH_SIZE)); });
                h.col(|ui| { ui.strong(tr!(PATCH_STATE)); });
                h.col(|_| {});
            })
            .body(|body| {
                body.rows(22.0, snap.patches.len(), |mut row| {
                    let p = &snap.patches[row.index()];
                    row.col(|ui| { ui.label(if p.locale { format!("{} {}", p.name, tr!(PATCH_LOCALE)) } else { p.name.clone() }); });
                    row.col(|ui| { ui.label(util::human_size(p.size)); });
                    row.col(|ui| {
                        if p.official {
                            ui.label(tr!(PATCH_OFFICIAL));
                        } else if !p.loaded_by_client {
                            ui.colored_label(WARN, tr!(PATCH_NOT_LOADED));
                        } else if p.active {
                            ui.colored_label(status_color(true, false), tr!(PATCH_ACTIVE));
                        } else {
                            ui.colored_label(ERR, tr!(PATCH_INACTIVE));
                        }
                    });
                    row.col(|ui| {
                        if !p.official {
                            if ui.add_enabled(!playing, egui::Button::new(if p.active { tr!(PATCH_DISABLE) } else { tr!(PATCH_ENABLE) })).clicked() {
                                action = Some(Command::PatchSetActive(p.name.clone(), !p.active));
                            }
                            if ui.add_enabled(!playing, egui::Button::new(tr!(PATCH_REMOVE))).clicked() {
                                self.pending = Some(Pending::RemovePatch(p.name.clone()));
                            }
                        }
                    });
                });
            });
        if let Some(c) = action {
            self.send(c);
        }
        ui.add_space(8.0);
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            self.addons_section(ui, snap);
        });
    }

    fn load_table(&self, offset: u64) {
        if self.table_selected.is_empty() {
            return;
        }
        self.send(Command::LoadTable {
            db: self.db_selected.clone(),
            table: self.table_selected.clone(),
            filter: self.db_filter.clone(),
            order: self.db_order.clone(),
            offset,
        });
    }

    /// Clause WHERE identifiant une ligne par sa clé primaire (None si la table n'en a pas).
    fn pk_where(view: &crate::orchestrator::TableView, row: &[String]) -> Option<String> {
        let parts: Vec<String> = view
            .columns
            .iter()
            .enumerate()
            .filter(|(_, c)| c.primary)
            .map(|(i, c)| format!("`{}`={}", c.name, crate::db::sql_literal(row.get(i).map(String::as_str).unwrap_or("NULL"))))
            .collect();
        if parts.is_empty() { None } else { Some(parts.join(" AND ")) }
    }

    fn database(&mut self, ui: &mut egui::Ui, snap: &Snapshot) {
        ui.heading(tr!(DB_TITLE));
        ui.small(tr!(DB_INTRO));
        ui.group(|ui| {
            ui.label(RichText::new(tr!(DB_CONN_TITLE)).strong());
            let port = crate::paths::DB_PORT.to_string();
            let bases = crate::paths::ALL_DATABASES.join(", ");
            ui.horizontal_wrapped(|ui| {
                for (label, value) in [
                    (tr!(DB_CONN_HOST), "127.0.0.1"),
                    (tr!(DB_CONN_PORT), port.as_str()),
                    (tr!(DB_CONN_USER), "root"),
                    (tr!(DB_CONN_PASS), crate::credentials::ROOT_PASSWORD),
                ] {
                    ui.label(format!("{label} :"));
                    ui.label(RichText::new(value).monospace().strong().color(Color32::from_rgb(255, 204, 51)));
                    if ui.small_button(tr!(DB_CONN_COPY)).clicked() {
                        ui.ctx().copy_text(value.to_string());
                    }
                    ui.separator();
                }
            });
            ui.horizontal_wrapped(|ui| {
                ui.label(format!("{} :", tr!(DB_CONN_BASES)));
                ui.label(RichText::new(bases).monospace());
            });
            ui.small(tr!(DB_CONN_HINT));
        });
        ui.horizontal(|ui| {
            if ui.add_enabled(snap.db_up, egui::Button::new(tr!(DB_OPEN_HEIDI))).clicked() {
                self.send(Command::OpenHeidi);
            }
            let keira_present = self.layout.keira_exe().is_file();
            if ui.add_enabled(snap.db_up && keira_present, egui::Button::new(tr!(DB_OPEN_KEIRA))).on_hover_text(tr!(DB_KEIRA_HINT)).on_disabled_hover_text(if keira_present { tr!(DB_NEED_DB) } else { tr!(DB_KEIRA_MISSING) }).clicked() {
                self.send(Command::OpenKeira);
            }
            if !snap.db_up {
                ui.colored_label(WARN, tr!(DB_NEED_DB));
            }
            if let Some(n) = &snap.notice {
                ui.colored_label(ERR, n);
            }
        });
        if snap.table_dirty && snap.db_up {
            let off = snap.table_view.as_ref().map(|v| v.offset).unwrap_or(0);
            self.load_table(off);
        }
        // Liste des tables de la base courante chargée dès que la base répond (une seule demande par base).
        if snap.db_up && snap.tables.is_empty() && self.tables_requested_for.as_deref() != Some(self.db_selected.as_str()) {
            self.tables_requested_for = Some(self.db_selected.clone());
            self.send(Command::ListTables(self.db_selected.clone()));
        }
        ui.add_space(4.0);
        egui::SidePanel::left("db_tree").resizable(true).default_width(220.0).show_inside(ui, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                for d in snap.databases.clone() {
                    let open = self.db_selected == d;
                    let header = egui::CollapsingHeader::new(RichText::new(&d).strong()).default_open(open).show(ui, |ui| {
                        if open {
                            if snap.tables.is_empty() && snap.db_up {
                                ui.small("…");
                            }
                            for t in &snap.tables {
                                let sel = self.table_selected == *t;
                                if ui.selectable_label(sel, t).clicked() {
                                    self.table_selected = t.clone();
                                    self.db_filter.clear();
                                    self.db_order = None;
                                    self.editing = None;
                                    self.load_table(0);
                                }
                            }
                        }
                    });
                    if header.header_response.clicked() && !open && snap.db_up {
                        self.db_selected = d.clone();
                        self.table_selected.clear();
                        self.tables_requested_for = Some(d.clone());
                        self.send(Command::ListTables(d.clone()));
                    }
                }
            });
        });
        egui::CentralPanel::default().frame(egui::Frame::NONE).show_inside(ui, |ui| {
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.db_tab, 0, tr!(DB_TAB_DATA));
                ui.selectable_value(&mut self.db_tab, 1, tr!(DB_TAB_STRUCTURE));
                ui.selectable_value(&mut self.db_tab, 2, tr!(DB_TAB_SQL));
                if !self.table_selected.is_empty() {
                    ui.separator();
                    ui.label(RichText::new(format!("{}.{}", self.db_selected, self.table_selected)).strong());
                }
            });
            ui.separator();
            match self.db_tab {
                0 => self.db_data_tab(ui, snap),
                1 => self.db_structure_tab(ui, snap),
                _ => self.db_sql_tab(ui, snap),
            }
        });
    }

    fn db_data_tab(&mut self, ui: &mut egui::Ui, snap: &Snapshot) {
        let Some(view) = snap.table_view.as_ref() else {
            if let Some(Err(e)) = &snap.query {
                ui.colored_label(ERR, e);
            }
            return;
        };
        let has_pk = view.columns.iter().any(|c| c.primary);
        ui.horizontal(|ui| {
            ui.label(tr!(DB_FILTER));
            let r = ui.add(egui::TextEdit::singleline(&mut self.db_filter).desired_width(320.0).hint_text("ex. level > 10 AND race = 1"));
            if ui.button(tr!(DB_APPLY_FILTER)).clicked() || (r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))) {
                self.load_table(0);
            }
            ui.separator();
            if ui.add_enabled(view.offset > 0, egui::Button::new(tr!(DB_PREV))).clicked() {
                self.load_table(view.offset.saturating_sub(200));
            }
            ui.label(format!("{}–{} / {} {}", view.offset + 1, (view.offset + view.page.rows.len() as u64).min(view.total), view.total, tr!(DB_TOTAL)));
            if ui.add_enabled(view.offset + 200 < view.total, egui::Button::new(tr!(DB_NEXT))).clicked() {
                self.load_table(view.offset + 200);
            }
            ui.separator();
            if ui.add_enabled(has_pk, egui::Button::new(tr!(DB_INSERT))).clicked() {
                self.insert_form = Some(view.columns.iter().map(|_| String::new()).collect());
            }
        });
        if !has_pk {
            ui.colored_label(WARN, tr!(DB_NO_PK));
        }
        if let Some(Err(e)) = &snap.query {
            ui.colored_label(ERR, e);
        }
        // Formulaire d'insertion
        if let Some(form) = self.insert_form.as_mut() {
            let mut submit = false;
            let mut cancel = false;
            egui::Window::new(tr!(DB_INSERT_TITLE)).collapsible(false).show(ui.ctx(), |ui| {
                ui.small(tr!(DB_INSERT_HINT));
                egui::ScrollArea::vertical().max_height(360.0).show(ui, |ui| {
                    egui::Grid::new("insert_form").num_columns(2).show(ui, |ui| {
                        for (i, c) in view.columns.iter().enumerate() {
                            ui.label(format!("{} ({})", c.name, c.col_type));
                            ui.add(egui::TextEdit::singleline(&mut form[i]).desired_width(260.0).hint_text(c.default.clone().unwrap_or_default()));
                            ui.end_row();
                        }
                    });
                });
                ui.horizontal(|ui| {
                    if ui.button(tr!(CONFIRM)).clicked() { submit = true; }
                    if ui.button(tr!(CANCEL)).clicked() { cancel = true; }
                });
            });
            if submit {
                let cols: Vec<String> = view.columns.iter().zip(form.iter()).filter(|(_, v)| !v.is_empty()).map(|(c, _)| format!("`{}`", c.name)).collect();
                let vals: Vec<String> = form.iter().filter(|v| !v.is_empty()).map(|v| crate::db::sql_literal(v)).collect();
                let sql = if cols.is_empty() { format!("INSERT INTO `{}` () VALUES ()", view.table) } else { format!("INSERT INTO `{}` ({}) VALUES ({})", view.table, cols.join(","), vals.join(",")) };
                self.send(Command::Exec { db: view.db.clone(), sql });
                self.insert_form = None;
            } else if cancel {
                self.insert_form = None;
            }
        }
        // Grille
        let ncols = view.columns.len().max(1);
        let mut pending_sql: Option<String> = None;
        let mut delete_row: Option<usize> = None;
        let mut sort_click: Option<usize> = None;
        egui::ScrollArea::horizontal().show(ui, |ui| {
            let mut tb = TableBuilder::new(ui).striped(true).resizable(true).vscroll(true).max_scroll_height(f32::INFINITY).column(Column::auto().at_least(28.0));
            for _ in 0..ncols {
                tb = tb.column(Column::auto().at_least(70.0).clip(true));
            }
            tb.header(22.0, |mut h| {
                h.col(|_| {});
                for (ci, c) in view.columns.iter().enumerate() {
                    h.col(|ui| {
                        let mark = match &self.db_order { Some((col, asc)) if *col == c.name => if *asc { " ▲" } else { " ▼" }, _ => "" };
                        if ui.add(egui::Label::new(RichText::new(format!("{}{}{}", if c.primary { "🔑 " } else { "" }, c.name, mark)).strong()).sense(egui::Sense::click())).clicked() {
                            sort_click = Some(ci);
                        }
                    });
                }
            })
            .body(|body| {
                body.rows(20.0, view.page.rows.len(), |mut row| {
                    let ri = row.index();
                    let data = &view.page.rows[ri];
                    row.col(|ui| {
                        if has_pk && ui.add(egui::Button::new("✖").small()).on_hover_text(tr!(DB_DELETE_ROW)).clicked() {
                            delete_row = Some(ri);
                        }
                    });
                    for (ci, v) in data.iter().enumerate() {
                        row.col(|ui| {
                            let editing_here = matches!(self.editing, Some((r, c, _)) if r == ri && c == ci);
                            if editing_here {
                                let (_, _, text) = self.editing.as_mut().unwrap();
                                let resp = ui.add(egui::TextEdit::singleline(text).desired_width(f32::INFINITY));
                                resp.request_focus();
                                if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                                    if let Some(w) = Self::pk_where(view, data) {
                                        let new_val = text.clone();
                                        if new_val != *v {
                                            pending_sql = Some(format!("UPDATE `{}` SET `{}`={} WHERE {} LIMIT 1", view.table, view.columns[ci].name, crate::db::sql_literal(&new_val), w));
                                        }
                                    }
                                    self.editing = None;
                                } else if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                                    self.editing = None;
                                }
                            } else {
                                let r = ui.add(egui::Label::new(v).sense(egui::Sense::click()));
                                if r.double_clicked() && has_pk {
                                    self.editing = Some((ri, ci, v.clone()));
                                }
                            }
                        });
                    }
                });
            });
        });
        if let Some(ci) = sort_click {
            let col = view.columns[ci].name.clone();
            self.db_order = match &self.db_order { Some((c, true)) if *c == col => Some((col, false)), Some((c, false)) if *c == col => None, _ => Some((col, true)) };
            self.load_table(0);
        }
        if let Some(sql) = pending_sql {
            self.send(Command::Exec { db: view.db.clone(), sql });
        }
        if let Some(ri) = delete_row {
            if let Some(w) = Self::pk_where(view, &view.page.rows[ri]) {
                self.pending = Some(Pending::ExecSql(view.db.clone(), format!("DELETE FROM `{}` WHERE {} LIMIT 1", view.table, w), tr!(DB_DELETE_ROW_CONFIRM_TITLE), tr!(DB_DELETE_ROW_CONFIRM)));
            }
        }
    }

    fn db_structure_tab(&mut self, ui: &mut egui::Ui, snap: &Snapshot) {
        let Some(view) = snap.table_view.as_ref() else { return };
        egui::Grid::new("structure").num_columns(6).striped(true).spacing([14.0, 4.0]).show(ui, |ui| {
            for h in [tr!(DB_COL_NAME), tr!(DB_COL_TYPE), tr!(DB_COL_NULL), tr!(DB_COL_KEY), tr!(DB_COL_DEFAULT), "Extra"] {
                ui.strong(h);
            }
            ui.end_row();
            for c in &view.columns {
                ui.label(&c.name);
                ui.label(&c.col_type);
                ui.label(if c.nullable { "oui" } else { "non" });
                ui.label(if c.primary { "PRIMARY" } else { "" });
                ui.label(c.default.clone().unwrap_or_else(|| "NULL".into()));
                ui.label(&c.extra);
                ui.end_row();
            }
        });
    }

    fn db_sql_tab(&mut self, ui: &mut egui::Ui, snap: &Snapshot) {
        ui.add(egui::TextEdit::multiline(&mut self.sql).desired_rows(5).desired_width(f32::INFINITY).code_editor());
        ui.horizontal(|ui| {
            let is_read = crate::db::is_read_statement(&self.sql);
            if ui.add_enabled(snap.db_up && is_read, egui::Button::new(tr!(DB_RUN_READ))).clicked() {
                self.sql_history.push(self.sql.clone());
                self.send(Command::Query { db: self.db_selected.clone(), sql: self.sql.clone() });
            }
            if ui.add_enabled(snap.db_up && !is_read && !self.sql.trim().is_empty(), egui::Button::new(RichText::new(tr!(DB_RUN_WRITE)).color(WARN))).clicked() {
                self.sql_history.push(self.sql.clone());
                self.pending = Some(Pending::ExecSql(self.db_selected.clone(), self.sql.clone(), tr!(DB_WRITE_CONFIRM_TITLE), tr!(DB_WRITE_CONFIRM)));
            }
            if !self.sql_history.is_empty() {
                egui::ComboBox::from_id_salt("sql_hist").selected_text(tr!(DB_HISTORY)).show_ui(ui, |ui| {
                    for h in self.sql_history.iter().rev().take(20) {
                        if ui.selectable_label(false, h.lines().next().unwrap_or("").chars().take(80).collect::<String>()).clicked() {
                            self.sql = h.clone();
                        }
                    }
                });
            }
        });
        match &snap.query {
            None => {}
            Some(Err(e)) => { ui.colored_label(ERR, e); }
            Some(Ok(r)) if r.affected.is_some() => { ui.colored_label(status_color(true, false), format!("{} {}", r.affected.unwrap(), tr!(DB_AFFECTED))); }
            Some(Ok(r)) => {
                ui.label(format!("{} {}{}", r.rows.len(), tr!(DB_ROWS), if r.truncated { " (tronqué à 500)" } else { "" }));
                let ncols = r.columns.len().max(1);
                egui::ScrollArea::horizontal().show(ui, |ui| {
                    let mut tb = TableBuilder::new(ui).striped(true).resizable(true).vscroll(true).max_scroll_height(f32::INFINITY);
                    for _ in 0..ncols {
                        tb = tb.column(Column::auto().at_least(60.0).clip(true));
                    }
                    tb.header(22.0, |mut h| {
                        for c in &r.columns {
                            h.col(|ui| { ui.strong(c); });
                        }
                    })
                    .body(|body| {
                        body.rows(18.0, r.rows.len(), |mut row| {
                            let data = &r.rows[row.index()];
                            for v in data {
                                row.col(|ui| { ui.label(v); });
                            }
                        });
                    });
                });
            }
        }
    }

    fn backups(&mut self, ui: &mut egui::Ui, snap: &Snapshot) {
        ui.heading(tr!(BK_TITLE));
        ui.label(tr!(BK_HINT));
        if snap.state == State::Playing {
            ui.colored_label(WARN, tr!(BK_PLAYING_WARN));
        }
        if let Some(n) = &snap.notice {
            ui.colored_label(WARN, n);
        }
        ui.add_space(6.0);
        let busy = snap.state.is_busy();
        let idle = matches!(snap.state, State::Installed | State::Error | State::Ready | State::NotInstalled);
        ui.horizontal_wrapped(|ui| {
            ui.label(tr!(BK_LABEL));
            ui.add(egui::TextEdit::singleline(&mut self.backup_label).desired_width(200.0));
            if ui.add_enabled(!busy, egui::Button::new(tr!(BK_NOW))).clicked() {
                let label = if self.backup_label.trim().is_empty() { "manuelle".to_string() } else { self.backup_label.trim().to_string() };
                self.send(Command::Backup(label));
                self.backup_label.clear();
            }
            let sel = self.backup_selected.clone();
            let sel_info = sel.as_ref().and_then(|p| snap.backups.iter().find(|b| &b.path == p));
            if ui.add_enabled(idle && sel_info.is_some(), egui::Button::new(tr!(BK_RESTORE_SEL))).clicked() {
                let b = sel_info.unwrap();
                self.pending = Some(Pending::Restore(b.path.clone(), format!("{} — {} personnages, {} comptes", b.manifest.created, b.manifest.characters, b.manifest.accounts)));
            }
            if ui.add_enabled(!busy && sel_info.is_some(), egui::Button::new(tr!(BK_DELETE_SEL))).clicked() {
                let b = sel_info.unwrap();
                self.pending = Some(Pending::Delete(b.path.clone(), b.manifest.created.clone()));
            }
            if ui.button(tr!(BK_OPEN_DIR)).clicked() {
                let dir = self.layout.backups();
                let _ = std::fs::create_dir_all(&dir);
                let _ = std::process::Command::new("explorer.exe").arg(&dir).spawn();
            }
            if ui.add_enabled(!busy, egui::Button::new(tr!(BK_DIAG))).clicked() {
                self.send(Command::ExportDiagnostic);
            }
            if ui.button(tr!(ACC_REFRESH)).clicked() {
                self.send(Command::RefreshBackups);
            }
        });
        ui.add_space(8.0);
        if snap.backups.is_empty() {
            ui.label(tr!(BK_NONE));
            return;
        }
        TableBuilder::new(ui)
            .striped(true)
            .column(Column::auto().at_least(150.0))
            .column(Column::auto().at_least(180.0))
            .column(Column::auto().at_least(90.0))
            .column(Column::auto().at_least(70.0))
            .column(Column::remainder())
            .header(22.0, |mut h| {
                h.col(|ui| { ui.strong(tr!(BK_DATE)); });
                h.col(|ui| { ui.strong(tr!(BK_LABEL)); });
                h.col(|ui| { ui.strong(tr!(BK_CHARS)); });
                h.col(|ui| { ui.strong(tr!(BK_ACCOUNTS)); });
                h.col(|ui| { ui.strong(tr!(BK_SIZE)); });
            })
            .body(|body| {
                body.rows(20.0, snap.backups.len(), |mut row| {
                    let b = &snap.backups[row.index()];
                    let selected = self.backup_selected.as_ref() == Some(&b.path);
                    row.set_selected(selected);
                    row.col(|ui| { if ui.selectable_label(selected, &b.manifest.created).clicked() { self.backup_selected = Some(b.path.clone()); } });
                    row.col(|ui| { ui.label(&b.manifest.label); });
                    row.col(|ui| { ui.label(b.manifest.characters.to_string()); });
                    row.col(|ui| { ui.label(b.manifest.accounts.to_string()); });
                    row.col(|ui| { ui.label(util::human_size(b.size)); });
                });
            });
    }

    fn addons_section(&mut self, ui: &mut egui::Ui, snap: &Snapshot) {
        ui.separator();
        ui.strong(tr!(ADDON_TITLE));
        ui.small(tr!(ADDON_INTRO));
        let playing = snap.state == State::Playing;
        if playing {
            ui.colored_label(ERR, tr!(ADDON_PLAYING));
        }
        ui.horizontal(|ui| {
            if ui.add_enabled(playing == false, egui::Button::new(tr!(ADDON_ADD))).clicked() {
                if let Some(f) = rfd::FileDialog::new().set_title(tr!(ADDON_ADD)).add_filter("Archive zip", &["zip"]).pick_file() {
                    self.send(Command::AddonAdd(f));
                }
            }
            if ui.button(tr!(ADDON_OPEN_DIR)).clicked() {
                let dir = crate::addons::addons_dir(&snap.client.interface_root());
                let _ = std::fs::create_dir_all(&dir);
                let _ = std::process::Command::new("explorer.exe").arg(dir).spawn();
            }
            if ui.button(tr!(ACC_REFRESH)).clicked() {
                self.send(Command::RefreshAddons);
            }
            if let Some(n) = &snap.notice {
                ui.colored_label(WARN, n);
            }
        });
        if snap.addons.is_empty() {
            ui.label(tr!(ADDON_NONE));
            return;
        }
        let mut action: Option<Command> = None;
        egui::Grid::new("addons").num_columns(6).striped(true).spacing([12.0, 4.0]).show(ui, |ui| {
            ui.strong(tr!(ADDON_NAME));
            ui.strong(tr!(ADDON_TITLE_COL));
            ui.strong(tr!(ADDON_VERSION));
            ui.strong(tr!(ADDON_INTERFACE));
            ui.strong(tr!(ADDON_STATE));
            ui.label("");
            ui.end_row();
            for a in &snap.addons {
                ui.label(&a.name);
                ui.label(&a.title);
                ui.label(&a.version);
                let r = ui.label(&a.interface);
                let expected = if snap.client.is_classic() { "30403" } else { "30300" };
                if !a.interface.is_empty() && a.interface != expected {
                    r.on_hover_text(tr!(ADDON_OLD_INTERFACE));
                }
                if !a.has_toc {
                    ui.colored_label(WARN, tr!(ADDON_NO_TOC));
                } else if a.active {
                    ui.colored_label(status_color(true, false), tr!(ADDON_ACTIVE));
                } else {
                    ui.colored_label(ERR, tr!(ADDON_INACTIVE));
                }
                ui.horizontal(|ui| {
                    if ui.add_enabled(!playing, egui::Button::new(if a.active { tr!(PATCH_DISABLE) } else { tr!(PATCH_ENABLE) })).clicked() {
                        action = Some(Command::AddonSetActive(a.name.clone(), !a.active));
                    }
                    if ui.add_enabled(!playing, egui::Button::new(tr!(ADDON_REMOVE))).clicked() {
                        self.pending = Some(Pending::RemoveAddon(a.name.clone()));
                    }
                });
                ui.end_row();
            }
        });
        if let Some(c) = action {
            self.send(c);
        }
    }

    fn settings_tab(&mut self, ui: &mut egui::Ui) {
        ui.heading(tr!(TAB_SETTINGS));
        let snap = self.shared.lock().unwrap().clone();
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            // Langue de l'interface : appliquée tout de suite et enregistrée (settings.json, clé language).
            ui.horizontal(|ui| {
                ui.label(RichText::new(crate::i18n::t("Langue de l'interface", "Interface language")).strong());
                let before = self.settings.language.clone();
                ui.selectable_value(&mut self.settings.language, "fr".to_string(), "Français");
                ui.selectable_value(&mut self.settings.language, "en".to_string(), "English");
                if self.settings.language != before {
                    crate::i18n::set_english(self.settings.language == "en");
                    self.save_settings();
                }
            });
            ui.small(crate::i18n::t(
                "Les journaux techniques (serveur, launcher) et le jeu lui-même gardent leur propre langue.",
                "Technical logs (server, launcher) and the game itself keep their own language.",
            ));
            ui.add_space(6.0);
            ui.label(RichText::new(tr!(SET_CLIENT_DIR)).strong());
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.settings.client_dir).desired_width(480.0));
                if ui.button(tr!(SET_BROWSE)).clicked() {
                    if let Some(dir) = rfd::FileDialog::new().set_title(tr!(SET_CLIENT_DIR)).pick_folder() {
                        self.settings.client_dir = dir.to_string_lossy().into_owned();
                    }
                }
            });
            ui.small(tr!(SET_CLIENT_HINT));
            ui.horizontal_wrapped(|ui| {
                ui.label(tr!(SET_CLIENT_KIND));
                ui.radio_value(&mut self.settings.client_kind, ClientKind::Auto, tr!(SET_CLIENT_AUTO));
                ui.radio_value(&mut self.settings.client_kind, ClientKind::Wotlk335, tr!(SET_CLIENT_335));
                ui.radio_value(&mut self.settings.client_kind, ClientKind::Classic343, tr!(SET_CLIENT_343));
            });
            ui.add_space(6.0);
            ui.checkbox(&mut self.settings.windowed, tr!(SET_WINDOWED));
            ui.small(tr!(SET_WINDOWED_HINT));
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(tr!(SET_REALM_NAME));
                ui.add(egui::TextEdit::singleline(&mut self.settings.realm_name).desired_width(240.0).hint_text(crate::paths::REALM_NAME));
            });
            ui.add_space(6.0);
            ui.checkbox(&mut self.settings.ahbot_enabled, tr!(SET_AHBOT));
            ui.add_enabled_ui(self.settings.ahbot_enabled, |ui| {
                ui.horizontal(|ui| {
                    ui.label(tr!(SET_AHBOT_ACCOUNT));
                    ui.add(egui::DragValue::new(&mut self.settings.ahbot_account).range(0..=u32::MAX));
                    ui.label(tr!(SET_AHBOT_GUID));
                    ui.add(egui::DragValue::new(&mut self.settings.ahbot_guid).range(0..=u32::MAX));
                });
            });
            ui.small(tr!(SET_AHBOT_HINT));
            ui.add_space(6.0);
            ui.label(tr!(SET_HERMES_ARGS));
            ui.add(egui::TextEdit::singleline(&mut self.settings.hermes_args).desired_width(480.0));
            ui.small(tr!(SET_HERMES_HINT));
            if !snap.hermes_installed {
                ui.colored_label(WARN, tr!(MSG_HERMES_NEEDED));
            }
            ui.add_space(6.0);
            ui.checkbox(&mut self.settings.auto_mmaps, tr!(SET_AUTO_MMAPS));
            ui.small(tr!(SET_AUTO_MMAPS_HINT));
            ui.add_space(4.0);
            ui.checkbox(&mut self.settings.auto_backup, tr!(SET_AUTO_BACKUP));
            ui.horizontal(|ui| {
                ui.label(tr!(SET_AUTO_BACKUP_KEEP));
                ui.add(egui::DragValue::new(&mut self.settings.auto_backup_keep).range(1..=100));
            });
            ui.small(tr!(SET_AUTO_BACKUP_HINT));
            ui.add_space(8.0);
            if ui.button(tr!(SET_SAVE)).clicked() {
                self.save_settings();
            }
            if let Some(n) = &self.settings_notice {
                ui.label(n);
            }
            ui.add_space(12.0);
            ui.separator();
            let idle = matches!(snap.state, State::Installed | State::Error | State::Ready | State::NotInstalled);
            ui.horizontal_wrapped(|ui| {
                let running = matches!(snap.mmaps, MmapsStatus::Running(_));
                if ui.add_enabled(!running && !snap.state.is_busy(), egui::Button::new(tr!(BTN_MMAPS))).on_hover_text(tr!(BTN_MMAPS_HINT)).clicked() {
                    self.send(Command::GenerateMmaps);
                }
                if ui.add_enabled(idle, egui::Button::new(tr!(BTN_WORLD_REIMPORT))).on_hover_text(tr!(WORLD_REIMPORT_HINT)).clicked() {
                    self.pending = Some(Pending::ReimportWorld);
                }
            });
            ui.small(tr!(WORLD_REIMPORT_HINT));
            if let Some(n) = &snap.notice {
                ui.colored_label(WARN, n);
            }
        });
    }

    fn logs(&mut self, ui: &mut egui::Ui, snap: &Snapshot) {
        ui.heading(tr!(LOG_TITLE));
        ui.horizontal(|ui| {
            ui.label(tr!(LOG_CONSOLE));
            let r = ui.add(egui::TextEdit::singleline(&mut self.console_cmd).desired_width(400.0));
            let submit = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if (ui.add_enabled(snap.world_up, egui::Button::new(tr!(LOG_SEND))).clicked() || submit) && !self.console_cmd.trim().is_empty() {
                self.send(Command::Console(self.console_cmd.trim().to_string()));
                self.console_cmd.clear();
            }
        });
        egui::ScrollArea::vertical().stick_to_bottom(true).auto_shrink([false, false]).show(ui, |ui| {
            for l in snap.logs.iter() {
                ui.monospace(l);
            }
        });
    }

    fn confirm_window(&mut self, ctx: &egui::Context) {
        let Some(p) = self.pending.as_ref() else { return };
        let (title, text, detail) = match p {
            Pending::Restore(_, d) => (tr!(BK_RESTORE_CONFIRM_TITLE), tr!(BK_RESTORE_CONFIRM), d.clone()),
            Pending::Delete(_, d) => (tr!(BK_DELETE_CONFIRM_TITLE), tr!(BK_DELETE_CONFIRM), d.clone()),
            Pending::DeleteBots => (tr!(BOTPOOL_DELETE_CONFIRM_TITLE), tr!(BOTPOOL_DELETE_CONFIRM), String::new()),
            Pending::ResetModule(_, label) => (tr!(MOD_RESET_CONFIRM_TITLE), tr!(MOD_RESET_CONFIRM), label.clone()),
            Pending::RemovePatch(n) => (tr!(PATCH_REMOVE_CONFIRM_TITLE), tr!(PATCH_REMOVE_CONFIRM), n.clone()),
            Pending::RemoveAddon(n) => (tr!(ADDON_REMOVE_CONFIRM_TITLE), tr!(ADDON_REMOVE_CONFIRM), n.clone()),
            Pending::DeleteAccount(_, d) => (tr!(ACC_DELETE_CONFIRM_TITLE), tr!(ACC_DELETE_CONFIRM), d.clone()),
            Pending::ExecSql(_, sql, t, x) => (*t, *x, sql.chars().take(300).collect()),
            Pending::ReimportWorld => (tr!(WORLD_REIMPORT_CONFIRM_TITLE), tr!(WORLD_REIMPORT_CONFIRM), String::new()),
            Pending::DeleteProfile(_, n) => (crate::i18n::t("Supprimer le profil", "Delete the profile"), crate::i18n::t("Supprimer ce profil ? Le compte et ses personnages ne sont pas touchés.", "Delete this profile? The account and its characters are not affected."), n.clone()),
        };
        let mut decision: Option<bool> = None;
        egui::Window::new(title).collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
            ui.label(text);
            ui.label(RichText::new(detail).strong());
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button(RichText::new(tr!(CONFIRM)).strong()).clicked() {
                    decision = Some(true);
                }
                if ui.button(tr!(CANCEL)).clicked() {
                    decision = Some(false);
                }
            });
        });
        if let Some(ok) = decision {
            if let Some(p) = self.pending.take() {
                if ok {
                    match p {
                        Pending::Restore(path, _) => self.send(Command::Restore(path)),
                        Pending::Delete(path, _) => {
                            self.backup_selected = None;
                            self.send(Command::DeleteBackup(path));
                        }
                        Pending::DeleteBots => self.send(Command::DeleteBots),
                        Pending::ResetModule(id, _) => self.send(Command::ModuleReset(id)),
                        Pending::RemovePatch(n) => self.send(Command::PatchRemove(n)),
                        Pending::RemoveAddon(n) => self.send(Command::AddonRemove(n)),
                        Pending::DeleteAccount(n, _) => {
                            self.acc_selected = None;
                            self.send(Command::DeleteAccount(n));
                        }
                        Pending::ExecSql(db, sql, _, _) => self.send(Command::Exec { db, sql }),
                        Pending::ReimportWorld => self.send(Command::ReimportWorld),
                        Pending::DeleteProfile(id, _) => {
                            self.profiles.remove(&id);
                            self.save_profiles();
                        }
                    }
                }
            }
        }
    }

    fn report_window(&mut self, ctx: &egui::Context, snap: &Snapshot) {
        if !self.show_report {
            return;
        }
        let Some(r) = snap.report.as_ref() else { return };
        let mut open = true;
        egui::Window::new(tr!(RPT_TITLE)).open(&mut open).collapsible(false).default_width(560.0).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
            egui::ScrollArea::vertical().max_height(420.0).show(ui, |ui| {
                if !r.manifest_present {
                    ui.colored_label(WARN, tr!(RPT_MANIFEST_MISSING));
                } else if r.files_ok() {
                    ui.colored_label(status_color(true, false), format!("{} ({})", tr!(RPT_FILES_OK), r.checked));
                } else {
                    if !r.missing.is_empty() {
                        ui.colored_label(ERR, format!("{} ({})", tr!(RPT_MISSING), r.missing.len()));
                        for m in r.missing.iter().take(50) {
                            ui.monospace(m);
                        }
                    }
                    if !r.altered.is_empty() {
                        ui.colored_label(ERR, format!("{} ({})", tr!(RPT_ALTERED), r.altered.len()));
                        for m in r.altered.iter().take(50) {
                            ui.monospace(m);
                        }
                    }
                }
                ui.add_space(6.0);
                ui.strong(tr!(RPT_DATA));
                for (n, ok) in &r.data {
                    ui.horizontal(|ui| {
                        ui.label(n);
                        ui.label(RichText::new(if *ok { "OK" } else if n == "mmaps" { "absentes (optionnel : pathfinding dégradé)" } else { "MANQUANTES" }).color(status_color(*ok, n == "mmaps")));
                    });
                }
                ui.add_space(6.0);
                ui.strong(tr!(RPT_DB));
                ui.label(match r.db_ok {
                    Some(true) => tr!(RPT_DB_OK).to_string(),
                    Some(false) => "bases ou schéma incomplets : utilisez RÉPARER".to_string(),
                    None => tr!(RPT_DB_UNKNOWN).to_string(),
                });
                for n in &r.notes {
                    ui.add_space(4.0);
                    ui.label(n);
                }
            });
            ui.add_space(6.0);
            ui.label(tr!(RPT_REPAIR_HINT));
        });
        if !open {
            self.show_report = false;
        }
    }
}
