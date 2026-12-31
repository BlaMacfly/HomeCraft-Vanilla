//! English interface texts: same names as `i18n::fr` (checked by the `memes_entrees` test).

pub const TITLE: &str = "HOMECRAFT EDITION WOTLK";
pub const WINDOW_TITLE: &str = "HomeCraft Edition WoTLK";

// Components
pub const COMP_CLIENT: &str = "Client";
pub const COMP_DB: &str = "Database";
pub const COMP_SERVER: &str = "Server";
pub const COMP_BOTS: &str = "PlayerBots";
pub const COMP_PROXY: &str = "HermesProxy (3.4.3 client)";
pub const CLIENT_OK: &str = "verified";
pub const CLIENT_REPAIR: &str = "repair needed";
pub const CLIENT_MISSING: &str = "not found";
pub const DB_STOPPED: &str = "stopped";
pub const DB_RUNNING: &str = "running";
pub const SERVER_STOPPED: &str = "stopped";
pub const SERVER_STARTING: &str = "starting";
pub const SERVER_RUNNING: &str = "running";
pub const BOTS_ON: &str = "enabled";
pub const BOTS_OFF: &str = "disabled";
pub const PROXY_MISSING: &str = "not installed (Tools/HermesProxy)";
pub const PROXY_READY: &str = "installed";
pub const PROXY_RUNNING: &str = "running";

// Buttons
pub const BTN_PLAY: &str = "PLAY";
pub const BTN_STOP: &str = "STOP THE SERVER";
pub const BTN_VERIFY: &str = "VERIFY FILES";
pub const BTN_REPAIR: &str = "REPAIR";
pub const BTN_BACKUP: &str = "BACK UP";
pub const BTN_RESTORE: &str = "RESTORE";
pub const BTN_SETTINGS: &str = "SETTINGS";
pub const BTN_LOGS: &str = "LOGS";
pub const BTN_START_SERVER: &str = "START THE SERVER";

// Tabs
pub const TAB_HOME: &str = "Home";
pub const TAB_ACCOUNTS: &str = "Accounts";
pub const TAB_DATABASE: &str = "Database";
pub const TAB_SETTINGS: &str = "Settings";
pub const TAB_LOGS: &str = "Logs";

// States
pub const STATE_NOT_INSTALLED: &str = "NOT INSTALLED";
pub const STATE_INSTALLED: &str = "INSTALLED";
pub const STATE_VERIFYING: &str = "VERIFYING";
pub const STATE_INITIALIZING: &str = "INITIALIZING";
pub const STATE_STARTING_DB: &str = "STARTING DATABASE";
pub const STATE_STARTING_AUTH: &str = "STARTING LOGIN SERVER";
pub const STATE_STARTING_WORLD: &str = "STARTING GAME SERVER";
pub const STATE_READY: &str = "READY";
pub const STATE_PLAYING: &str = "GAME RUNNING";
pub const STATE_STOPPING: &str = "STOPPING";
pub const STATE_ERROR: &str = "ERROR";
pub const STATE_REPAIRING: &str = "REPAIRING";

// Progress messages
pub const MSG_IDLE: &str = "Click PLAY to start the local server and launch the game.";
pub const MSG_VERIFY: &str = "Verifying files…";
pub const MSG_INIT: &str = "Preparing the local database…";
pub const MSG_DB: &str = "Starting the database…";
pub const MSG_DB_IMPORT: &str = "First installation: importing the realm data (two to five minutes)…";
pub const MSG_AUTH: &str = "Starting the login server…";
pub const MSG_WORLD: &str = "Loading the world (one to two minutes, then the bots log in)…";
pub const MSG_WORLD_FIRST_BOTS: &str = "First start: preparing the bots (only once, often more than ten minutes depending on the PC)…";
pub const MSG_PROXY: &str = "Starting HermesProxy (gateway for the 3.4.3 client)…";
pub const MSG_READY: &str = "Server running. You can play.";
pub const MSG_PLAYING: &str = "The game is running. The server stays up as long as this window is open.";
pub const MSG_STOPPING: &str = "Stopping the services cleanly…";
pub const MSG_STOPPED: &str = "Services stopped.";
pub const MSG_CLOSING: &str = "Closing: stopping the services…";
pub const MSG_NOT_INSTALLED: &str = "Some components are missing: use REPAIR or reinstall.";
pub const MSG_DBC_OUTDATED: &str = "The DBC files extracted from this client predate 3.3.5a ({files}), even when reading the patches added to the client the way the game does. The server cannot start with these files: select a more complete 3.3.5a client in SETTINGS, then REPAIR.";

// Accounts
pub const ACC_TITLE: &str = "Game accounts";
pub const ACC_USER: &str = "Login";
pub const ACC_PASS: &str = "Password";
pub const ACC_GM: &str = "GM level";
pub const ACC_LAST: &str = "Last login";
pub const ACC_CREATE: &str = "Create the account";
pub const ACC_REFRESH: &str = "Refresh";
pub const ACC_NEED_SERVER: &str = "The game server must be running to create an account or change a password.";
pub const ACC_HINT: &str = "AzerothCore GM levels: 0 player, 1 moderator, 2 game master, 3 administrator. Bot commands (.playerbots) are available to players; level 3 gives every server command. Random bot accounts (rndbot…) are not listed.";
pub const ACC_SET_PASS: &str = "Change the password";
pub const ACC_SET_GM: &str = "Apply the GM level";
pub const ACC_DELETE: &str = "Delete";
pub const ACC_DELETE_CONFIRM_TITLE: &str = "Delete this account permanently?";
pub const ACC_DELETE_CONFIRM: &str = "The account and ALL its characters (items, mail, progress) will be deleted permanently. This cannot be undone: make a backup first (Backups tab) if in doubt.";
pub const ACC_DELETED: &str = "Account deleted:";
pub const ACC_DELETE_FAIL: &str = "Deletion failed";
pub const ACC_DELETE_SELF_WARN: &str = "Warning: this is the account that logged in most recently.";

// Database
pub const DB_TITLE: &str = "Database explorer";
pub const DB_OPEN_HEIDI: &str = "Open in HeidiSQL";
pub const DB_HEIDI_MISSING: &str = "HeidiSQL is not installed in Tools/HeidiSQL.";
pub const DB_OPEN_KEIRA: &str = "Open in Keira3";
pub const DB_KEIRA_HINT: &str = "Keira3: dedicated editor of the AzerothCore world database (creatures, items, quests, loot, SmartAI scripts, conditions…), generating the SQL. Version 3.10.5 built from its sources, matching your database schema. Connection: 127.0.0.1, port 3316, root / root, database acore_world (enter it once, Keira3 remembers it with “Remember me”).";
pub const DB_KEIRA_MISSING: &str = "Keira3 is not installed in Tools/Keira3 (Keira3.exe).";
pub const DB_KEIRA_OPENED: &str = "Keira3 opened: connect with 127.0.0.1, port 3316 (not 3306, Keira3's suggested value), root / root, database acore_world. An old saved connection on port 3306 must be replaced by these values.";
pub const DB_CONN_TITLE: &str = "Connection to the local database (HeidiSQL, Keira3 or any MySQL client)";
pub const DB_CONN_HOST: &str = "Host";
pub const DB_CONN_PORT: &str = "Port";
pub const DB_CONN_USER: &str = "Login";
pub const DB_CONN_PASS: &str = "Password";
pub const DB_CONN_BASES: &str = "Databases";
pub const DB_CONN_COPY: &str = "Copy";
pub const DB_CONN_HINT: &str = "Reachable from this PC only (127.0.0.1). The game server uses its own SQL account (acore), independent from root.";
pub const DB_NEED_DB: &str = "The database must be running.";
pub const DB_BASE: &str = "Database";
pub const DB_TABLE: &str = "Table";
pub const DB_LOAD: &str = "Show (first 200 rows)";
pub const DB_SQL: &str = "SQL query (read only: SELECT / SHOW / DESCRIBE)";
pub const DB_RUN: &str = "Run";
pub const DB_ROWS: &str = "rows";
pub const DB_READONLY_ONLY: &str = "This statement is not a read: use “Run (write)” after checking it.";
pub const DB_INTRO: &str = "Built-in explorer: pick a table in the tree; double-click a cell to edit it (Enter confirms, Escape cancels), insert or delete rows. Tables without a primary key are read only. Every write is logged.";
pub const DB_TAB_DATA: &str = "Data";
pub const DB_TAB_STRUCTURE: &str = "Structure";
pub const DB_TAB_SQL: &str = "SQL query";
pub const DB_FILTER: &str = "Filter (WHERE clause)";
pub const DB_APPLY_FILTER: &str = "Apply";
pub const DB_PREV: &str = "◀ Previous";
pub const DB_NEXT: &str = "Next ▶";
pub const DB_INSERT: &str = "Insert a row";
pub const DB_DELETE_ROW: &str = "Delete the row";
pub const DB_DELETE_ROW_CONFIRM_TITLE: &str = "Delete this row?";
pub const DB_DELETE_ROW_CONFIRM: &str = "The row will be deleted permanently from the table.";
pub const DB_NO_PK: &str = "Table without a primary key: editing disabled in the grid (use the SQL query tab or HeidiSQL).";
pub const DB_RUN_READ: &str = "Run (read)";
pub const DB_RUN_WRITE: &str = "Run (write)";
pub const DB_WRITE_CONFIRM_TITLE: &str = "Run this write statement?";
pub const DB_WRITE_CONFIRM: &str = "It changes the database permanently. Make a backup if in doubt.";
pub const DB_AFFECTED: &str = "row(s) affected";
pub const DB_HISTORY: &str = "History";
pub const DB_COL_NAME: &str = "Column";
pub const DB_COL_TYPE: &str = "Type";
pub const DB_COL_NULL: &str = "NULL";
pub const DB_COL_KEY: &str = "Key";
pub const DB_COL_DEFAULT: &str = "Default";
pub const DB_INSERT_TITLE: &str = "New row";
pub const DB_INSERT_HINT: &str = "Leave empty to use the default value; type NULL for a null value.";
pub const DB_TOTAL: &str = "rows in total";

// Settings
pub const SET_CLIENT_DIR: &str = "World of Warcraft client folder";
pub const SET_CLIENT_HINT: &str = "Empty = the Client/ folder of the installation. Two clients are possible: 3.3.5a (Data/frFR + original Wow.exe, or the open source wowdecomp client WowClient64.exe / Wow64.exe in 64 bits, preferred) or WotLK Classic 3.4.3 (_classic_ folder + Arctium WoW Launcher.exe, through HermesProxy). The client is never downloaded: provide your own.";
pub const SET_CLIENT_KIND: &str = "Client to launch";
pub const SET_CLIENT_AUTO: &str = "Automatic";
pub const SET_CLIENT_335: &str = "3.3.5a (direct connection)";
pub const SET_CLIENT_343: &str = "WotLK Classic 3.4.3 (HermesProxy + Arctium)";
pub const SET_WINDOWED: &str = "Windowed game (recommended: change the mode here rather than in the game options)";
pub const SET_WINDOWED_HINT: &str = "The launcher also caps the 3.3.5a client resolution to your screen (otherwise black screen in windowed mode at the exact screen resolution).";
pub const BTN_KILL_GAME: &str = "CLOSE THE GAME";
pub const BTN_KILL_GAME_HINT: &str = "Forces the game to close (black screen, frozen game). Progress not saved by the server since the last automatic save is lost.";
pub const SET_REALM_NAME: &str = "Realm name shown in the game";
pub const SET_AHBOT: &str = "Stocked auction house (mod-ah-bot, seller)";
pub const SET_AHBOT_HINT: &str = "The module needs an existing “seller” account and character: enter the account id (acore_auth.account.id) and the character GUID (acore_characters.characters.guid). Create them in the game, then read the numbers in the Database tab.";
pub const SET_AHBOT_ACCOUNT: &str = "Seller account (id)";
pub const SET_AHBOT_GUID: &str = "Seller character (guid)";
pub const SET_HERMES_ARGS: &str = "Extra HermesProxy arguments";
pub const SET_HERMES_HINT: &str = "The launcher already passes --set ServerAddress=127.0.0.1, ServerPort=3725, ServerBuild=12340 and InstancePort=8096 (HermesProxy's default port 8086 is the HomeCraft game server's). Add other overrides here (--Section:Key=Value) if your appsettings.json is not the shipped one.";
pub const SET_SAVE: &str = "Save (applied at the next server start)";
pub const SET_SAVED: &str = "Settings saved.";

// Logs / diagnostics
pub const LOG_TITLE: &str = "Launcher log and server console";
pub const LOG_CONSOLE: &str = "worldserver console command";
pub const LOG_SEND: &str = "Send";
pub const LOG_DIAG: &str = "Diagnostics";

// Backups
pub const TAB_BACKUPS: &str = "Backups";
pub const BK_TITLE: &str = "Character and account backups";
pub const BK_HINT: &str = "Each backup holds the acore_characters and acore_auth databases (consistent export, locked tables), your settings and a checksum manifest. Folder: UserData/Sauvegardes, kept across updates. Random bot characters are included.";
pub const BK_NOW: &str = "Back up now";
pub const BK_RESTORE_SEL: &str = "Restore the selection";
pub const BK_DELETE_SEL: &str = "Delete the selection";
pub const BK_OPEN_DIR: &str = "Open the folder";
pub const BK_DIAG: &str = "Export a diagnostic";
pub const BK_DATE: &str = "Date";
pub const BK_LABEL: &str = "Label";
pub const BK_CHARS: &str = "Characters";
pub const BK_ACCOUNTS: &str = "Accounts";
pub const BK_SIZE: &str = "Size";
pub const BK_NONE: &str = "No backup yet.";
pub const BK_PLAYING_WARN: &str = "The game is running: progress not yet saved by the server is forced first (saveall), then exported.";
pub const BK_RESTORE_CONFIRM_TITLE: &str = "Confirm the restore";
pub const BK_RESTORE_CONFIRM: &str = "The current characters and accounts will be REPLACED by those of this backup. A safety backup of the current state is made first. The game server will be stopped.";
pub const BK_DELETE_CONFIRM_TITLE: &str = "Confirm the deletion";
pub const BK_DELETE_CONFIRM: &str = "This backup will be permanently deleted from the disk.";
pub const BK_RESTORE_PLAYING: &str = "Cannot restore while the game is running: close the game first.";
pub const CONFIRM: &str = "Confirm";
pub const CANCEL: &str = "Cancel";
pub const CLOSE: &str = "Close";

// Messages
pub const MSG_BACKUP: &str = "Backing up…";
pub const MSG_BACKUP_DONE: &str = "Backup done.";
pub const MSG_RESTORE: &str = "Restoring…";
pub const MSG_RESTORE_DONE: &str = "Restore done. You can start the server again.";
pub const MSG_VERIFYING_FILES: &str = "Verifying the managed files…";
pub const MSG_REPAIR: &str = "Repairing…";
pub const MSG_REPAIR_DONE: &str = "Repair done: see the report.";
pub const MSG_EXTRACT: &str = "Extracting the client data…";
pub const MSG_DIAG_DONE: &str = "Diagnostic exported: ";

// Verification report
pub const RPT_TITLE: &str = "Verification report";
pub const RPT_MANIFEST_MISSING: &str = "Build/files-manifest.json manifest missing: only the presence of the components was checked.";
pub const RPT_FILES_OK: &str = "Managed files: all present and intact";
pub const RPT_MISSING: &str = "Missing files";
pub const RPT_ALTERED: &str = "Altered files";
pub const RPT_DATA: &str = "Data extracted from the client";
pub const RPT_DB: &str = "Databases";
pub const RPT_DB_OK: &str = "four databases present, complete schema";
pub const RPT_DB_UNKNOWN: &str = "not checked (database stopped)";
pub const RPT_UNREPAIRABLE: &str = "Missing or altered files that REPAIR cannot rebuild: reinstall the package (your characters and backups are kept).";
pub const RPT_REPAIR_HINT: &str = "REPAIR regenerates the configurations, reimports the missing databases (never the characters) and extracts the client data again if needed.";
pub const BTN_MMAPS: &str = "Generate the mmaps (~20 min)";

// PlayerBots
pub const TAB_BOTS: &str = "PlayerBots";
pub const BOT_TITLE: &str = "PlayerBots (mod-playerbots)";
pub const BOT_INTRO: &str = "Random bots populate the world (they quest, travel, run dungeons and battlegrounds) and can join your group. The server creates their accounts (rndbot…) and characters itself at the first start. Settings applied at the next server start.";
pub const BOT_COUNT: &str = "Number of random bots always online";
pub const BOT_COUNT_HINT: &str = "0 = no bot, 1000 at most. Each bot costs memory and CPU: 20 to 60 suit a gaming PC; the server creates 10 bots per rndbot account (plus 2 spare accounts). The mmaps are required for their movements.";
pub const BOT_SAVE: &str = "Save the PlayerBots settings";
pub const BOT_CMDS: &str = "Commands to type in the game chat";
pub const BOT_POOL: &str = "Existing bot accounts and characters";
pub const BOT_POOL_NONE: &str = "none yet: they will be created at the next server start if the number of bots is above 0.";
pub const BOTPOOL_DELETE: &str = "Delete all random bots";
pub const BOTPOOL_DELETE_CONFIRM_TITLE: &str = "Delete the random bots";
pub const BOTPOOL_DELETE_CONFIRM: &str = "All rndbot… accounts and their characters will be deleted (the server recreates them at the next start). Your own accounts and characters are not affected. The server must be stopped.";
pub const BOTPOOL_DELETE_RUNNING: &str = "Stop the server before deleting the bots.";

// Modules
pub const TAB_MODULES: &str = "Modules";
pub const MOD_TITLE: &str = "Core modules (AzerothCore / Sylvania)";
pub const MOD_INTRO: &str = "Each module can be disabled on its own: the checkbox writes its enable key in its configuration file (Server/acore/configs/modules/). “Open” shows this file in your text editor for fine tuning; your changes are kept from one start to the next (the launcher only touches its own keys: database, number of bots, AHBot). “Template” restores the module's original configuration.";
pub const MOD_RESTART_HINT: &str = "Change saved: it will apply at the next server start.";
pub const MOD_OPEN: &str = "Open";
pub const MOD_OPEN_HINT: &str = "Opens the module configuration file in the text editor associated with .conf files (Notepad otherwise).";
pub const MOD_RESET: &str = "Template";
pub const MOD_RESET_HINT: &str = "Restores the module's original configuration (all your changes to this file are lost).";
pub const MOD_RESET_CONFIRM_TITLE: &str = "Restore the original configuration?";
pub const MOD_RESET_CONFIRM: &str = "The module configuration file will be replaced by the shipped template. The launcher settings (bots, AHBot) will be applied again at the next start.";
pub const MOD_RESET_DONE: &str = "Module configuration restored from the template.";
pub const MOD_FAIL: &str = "Change failed";
pub const MOD_ALWAYS_ON: &str = "always on (no setting)";
pub const MOD_SEE_SETTINGS: &str = "enabled in Settings";
pub const MOD_ON: &str = "enabled";
pub const MOD_OFF: &str = "disabled";
pub const MOD_COL_MODULE: &str = "Module";
pub const MOD_COL_STATE: &str = "State";
pub const MOD_OPEN_DIR: &str = "Open the configurations folder";
pub const MOD_PLAYERBOTS_OFF: &str = "The PlayerBots module is disabled: no bot will be loaded, whatever the number set in the PlayerBots tab.";

// World
pub const TAB_WORLD: &str = "World";
pub const WORLD_TITLE: &str = "World settings (worldserver.conf)";
pub const WORLD_INTRO: &str = "The most useful game server settings, with their default values (the realm's). Changes apply at the next server start. The other keys of the file stay managed automatically by the launcher.";
pub const WORLD_SAVE: &str = "Save the world settings";
pub const OPT_DEFAULT: &str = "Default";
pub const OPT_RESET_ALL: &str = "Reset everything to the default values";
pub const OPT_MODIFIED: &str = "modified";

// Client patches
pub const TAB_PATCHES: &str = "Patches";
pub const PATCH_TITLE: &str = "3.3.5a client patches (extra MPQ archives)";
pub const PATCH_INTRO: &str = "After its official archives, the client loads the patch-X.MPQ files of Data/ and patch-frFR-X.MPQ of Data/frFR/ (X: a digit from 4 to 9 or a letter from A to Z; later ones take precedence). You bring your own patches (HD graphics, interface, sounds): the launcher neither ships nor downloads any. Disabling renames the archive to .off without deleting it.";
pub const PATCH_SERVER_NOTE: &str = "Important: the AzerothCore extraction tools only read the official archives. A patch therefore has no effect on the server: purely visual or sound changes work, but a patch that adds races, items or spells on the client side will not be recognized by the server.";
pub const PATCH_CLASSIC_NOTE: &str = "The WotLK Classic 3.4.3 client uses CASC data: no MPQ patches. This tab is for the 3.3.5a client.";
pub const PATCH_NAME: &str = "Archive";
pub const PATCH_SIZE: &str = "Size";
pub const PATCH_STATE: &str = "State";
pub const PATCH_OFFICIAL: &str = "official";
pub const PATCH_ACTIVE: &str = "active";
pub const PATCH_INACTIVE: &str = "disabled";
pub const PATCH_NOT_LOADED: &str = "name not loaded by the client";
pub const PATCH_ENABLE: &str = "Enable";
pub const PATCH_DISABLE: &str = "Disable";
pub const PATCH_REMOVE: &str = "Delete";
pub const PATCH_ADD: &str = "Add a patch…";
pub const PATCH_OPEN_DIR: &str = "Open the Data folder";
pub const PATCH_PLAYING: &str = "The game is running: close it before changing the patches (files in use).";
pub const PATCH_ADDED: &str = "Patch added:";
pub const PATCH_ADD_FAIL: &str = "Could not add";
pub const PATCH_REMOVE_CONFIRM_TITLE: &str = "Delete the patch";
pub const PATCH_REMOVE_CONFIRM: &str = "The archive will be permanently deleted from the client. Prefer “Disable” to keep it.";
pub const PATCH_NONE: &str = "No extra patch: only the official archives are present.";
pub const PATCH_LOCALE: &str = "(locale)";

// AddOns
pub const ADDON_TITLE: &str = "Client AddOns (Interface\\AddOns)";
pub const ADDON_INTRO: &str = "Install your AddOns from their zip archive: the launcher finds the AddOn folder(s) (Name.toc file) and puts them in the right place, even if the archive comes from GitHub (“Name-master” folder). Disabling renames the folder to .off; the final per-character activation is done in the game. No AddOn is shipped or downloaded. 3.3.5a client: “Interface 30300” AddOns; 3.4.3 client: WotLK Classic AddOns (“Interface 30403”).";
pub const ADDON_ADD: &str = "Add an AddOn (zip)…";
pub const ADDON_OPEN_DIR: &str = "Open the AddOns folder";
pub const ADDON_NAME: &str = "Folder";
pub const ADDON_TITLE_COL: &str = "Title";
pub const ADDON_VERSION: &str = "Version";
pub const ADDON_INTERFACE: &str = "Interface";
pub const ADDON_STATE: &str = "State";
pub const ADDON_ACTIVE: &str = "active";
pub const ADDON_INACTIVE: &str = "disabled";
pub const ADDON_NO_TOC: &str = "no .toc (ignored by the game)";
pub const ADDON_OLD_INTERFACE: &str = "Interface version different from the client's: the game may flag it “out of date” (tick “Load out of date AddOns”).";
pub const ADDON_PLAYING: &str = "The game is running: close it before changing the AddOns.";
pub const ADDON_ADDED: &str = "AddOn installed:";
pub const ADDON_ADD_FAIL: &str = "Installation failed";
pub const ADDON_REMOVE: &str = "Delete";
pub const ADDON_REMOVE_CONFIRM_TITLE: &str = "Delete the AddOn";
pub const ADDON_REMOVE_CONFIRM: &str = "The AddOn folder will be permanently deleted (its settings in WTF are kept).";
pub const ADDON_NONE: &str = "No AddOn installed.";

// Movement maps (mmaps) in the background
pub const SET_AUTO_MMAPS: &str = "Generate the movement maps (mmaps) in the background if they are missing";
pub const SET_AUTO_MMAPS_HINT: &str = "Started after the server start, on half of the CPU cores (about 20 minutes on 14 threads). Required for the bots' movements; used from the next server restart.";
pub const HOME_MMAPS: &str = "Movement maps (mmaps)";
pub const HOME_MMAPS_PRESENT: &str = "present";
pub const HOME_MMAPS_ABSENT: &str = "missing (degraded bot movement)";
pub const HOME_MMAPS_RUNNING: &str = "being generated for";
pub const HOME_MMAPS_DONE_RESTART: &str = "generated: active at the next server start";
pub const HOME_MMAPS_FAILED: &str = "generation failed:";
pub const MMAPS_ALREADY_RUNNING: &str = "The mmaps are already being generated.";
pub const BTN_MMAPS_HINT: &str = "Regenerates the movement maps in the background.";

// Automatic backup
pub const SET_AUTO_BACKUP: &str = "Back up the characters automatically each time the game closes";
pub const SET_AUTO_BACKUP_KEEP: &str = "Automatic backups kept";
pub const SET_AUTO_BACKUP_HINT: &str = "Manual and safety backups are never deleted by this rotation.";
pub const BK_AUTO_LABEL: &str = "automatic when the game closes";

// World database reimport
pub const BTN_WORLD_REIMPORT: &str = "Reimport the world database…";
pub const WORLD_REIMPORT_HINT: &str = "Recreates the acore_world database (quests, creatures, items, auction house, translations) from the realm dump shipped with the package, without touching characters or accounts. Useful after an update or to undo changes made in the database explorer.";
pub const WORLD_REIMPORT_CONFIRM_TITLE: &str = "Reimport the world database";
pub const WORLD_REIMPORT_CONFIRM: &str = "The world database (acore_world) will be dropped and reimported from the package, add-ons included. Characters, accounts and backups are kept. Any change made in the world database will be lost. The game server will be stopped; it takes one to two minutes.";
pub const WORLD_REIMPORT_PLAYING: &str = "Cannot reimport the world database while the game is running: close the game first.";
pub const MSG_WORLD_REIMPORT: &str = "Reimporting the world database…";
pub const MSG_WORLD_REIMPORT_DONE: &str = "World database reimported. You can start the server again.";

// Read-only media / portable installation
pub const RO_TITLE: &str = "This folder is read only (DVD, protected stick or protected folder).";
pub const RO_TEXT: &str = "The game needs to write its database and the data extracted from your client. Choose a folder on your hard drive: all the content will be copied there, then the launcher will open from that folder.";
pub const RO_INSTALL: &str = "Install on this PC…";
pub const RO_PICK_TITLE: &str = "Choose the installation folder";
pub const MSG_INSTALLING: &str = "Copying the files to the disk…";
pub const MSG_INSTALLED: &str = "Copy done: opening the installed launcher.";
pub const SET_BROWSE: &str = "Browse…";
pub const MSG_CLIENT_NEEDED: &str = "The client is missing or invalid: set its folder in SETTINGS (it is never shipped with this package). A 3.3.5a client is needed to extract the server data.";
pub const MSG_CLIENT_335_NEEDED_FOR_DATA: &str = "The server data (maps, collisions) is extracted from a 3.3.5a client: set one in SETTINGS for the first installation, or provide a complete Server/Data folder.";
pub const MSG_FIRST_EXTRACT: &str = "First installation: extracting the data of your client (five to ten minutes)…";
pub const MSG_HERMES_NEEDED: &str = "The 3.4.3 client goes through HermesProxy, missing from Tools/HermesProxy. Install it (Windows zip of the release, unpacked in that folder) or use a 3.3.5a client.";

// 1.0 features (accounts in game, profiles, multiplayer)
pub fn acc_delete_online(user: &str) -> String {
    format!("Account {} has a character in game: log it out (back to the character screen or close the game), then try again.", user.to_ascii_uppercase())
}
pub fn profile_already_running(name: &str) -> String {
    format!("Profile “{name}” already has an open client.")
}
pub const NET_NOT_GUEST: &str = "Join a game first (Multiplayer tab).";
pub const NET_GUEST_NO_SERVER: &str = "You joined a host's game: your local server cannot start until you leave that game (Multiplayer tab).";
