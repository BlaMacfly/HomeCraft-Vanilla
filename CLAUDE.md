# HomeCraft Edition BC — instructions de session

Projet frère de HomeCraft Edition Vanilla (`..\HomeCraft`, VMaNGOS 1.12.1) : même launcher Rust, même disposition, adapté à
The Burning Crusade 2.4.3 (client build 8606) sur CMaNGOS `mangos-tbc`. Répondre en français.

## Lire d'abord
1. `Documentation/Prompt-Session-BC.md` (copie du prompt initial, dans `..\HomeCraft\Documentation\`) — cahier des charges complet.
2. `Documentation/01-Audit-Phase1.md` — core retenu (build Windows quotidien officiel `with-all`), TBC-DB, playerbots, ports, identité, points non vérifiés.
3. Les documents suivants (`02-Construction.md`, …) au fur et à mesure des phases.
4. Version 1.0 : `Documentation/10-Version-1.0.md` (portage des fonctions Vanilla 1.0) et `docs/IMPLEMENTATION_VALIDATION.md` (état réel de chaque fonction, preuves dans `docs/preuves/`).

## Décisions de l'utilisateur
- Launcher **entièrement en Rust** (eframe/egui 0.32, ne pas monter en 0.36), un seul exécutable, portable uniquement, aucun installateur.
- Le client WoW n'est **jamais** inclus dans un livrable ; `Client/`, `Server/Data/`, `UserData/`, `Logs/` jamais archivés.
- Tout composant externe passe par `Build/manifest.json` + `Build/Get-Components.ps1 -Pin` ; **demander l'accord avant chaque téléchargement ou compilation longue**.
- Ports BC : MariaDB **3317**, authentification **3726**, monde **8087**, 127.0.0.1 seulement (Vanilla 3315/3724/8085, WotLK 3316/3725/8086).
- Royaume « HomeCraft BC », exécutable `HomeCraft Edition BC.exe`, MOTD « Bienvenue dans HomeCraft Edition BC ! ».

## Construction du launcher
- `Launcher/` : `cargo build --release` (PATH : `~/.cargo/bin`), exe `target/release/homecraft-bc-launcher.exe`.
- Après chaque build : `& Build\Sign-Launcher.ps1 -Thumbprint <empreinte>` (signe **et** déploie à la racine ; appeler avec `&`, pas `powershell -File`), puis `Build\New-FilesManifest.ps1`.
- Icône : `Launcher/assets/homecraft.ico` (générée par `Build/New-InstallerImages.ps1`), intégrée par `build.rs` (winresource, rc.exe).
- Captures : `Tools/Capture-Launcher.ps1 -Tab <onglet>` → `Documentation/images/launcher-<onglet>.png`.
- Ligne de commande de test : `--start`, `--quit-after N`, `--tab <onglet>`, `--do …`, `--install-to <dossier>` ; racine forcée par `HOMECRAFT_BC_ROOT`.

## Règles
- **Ne jamais** lancer un test qui démarre ou arrête des services pendant qu'un launcher de l'utilisateur tourne (Vanilla, WotLK ou BC).
- Scripts PowerShell en **UTF-8 avec BOM**, jamais `2>$null` sur un exécutable natif, `Set-Content -Encoding utf8`, pas de chemin absolu codé en dur (tout passe par `Tools/Common.ps1`).
- Les `.conf` de `Server/Config/` et `my.ini` sont générés par le launcher : ne pas les éditer à la main.
- Vérifier chaque point « à vérifier » de l'audit dans le code ou la configuration du core avant de le coder.

## Serveur (voir Documentation/02-Construction.md)
- Core : `Server/mangos-tbc/` **compilé par `Build/Build-Cmangos.ps1`** (sources locales mangos-tbc 15b6ddb4 + playerbots 81fea4c de `Build/downloads`, Boost et zlib locaux, `-WorkDir` court conseillé) avec `Build/cmangos-patches/homecraft.patch` (sessions multiples, AFK, option `-p`, sans mmaps, build 8610 accepté : le Wow.exe repackagé du client s'annonce en 8610) et `playerbots.patch` (pont IA) : modifier les patchs, jamais les binaires ; patchs octet pour octet (`-text`, `git -c core.autocrlf=false apply`, hors dépôt : `GIT_CEILING_DIRECTORIES`). Le build officiel `with-all` reste la référence des extracteurs. bases `tbcrealmd`, `tbccharacters`, `tbcmangos`, `tbclogs` importées par `Tools/Init-Database.ps1`.
- **realmd et mangosd doivent être lancés avec `Server/mangos-tbc` comme dossier courant** (legacy.dll d'OpenSSL y est cherché, sinon arrêt immédiat). mangosd : `-c mangosd.conf -a ahbot.conf -p aiplayerbot.conf` ; anticheat désactivé par les variables `Anticheat_Enable=0`, `Anticheat_Warden_Enable=0`, `Anticheat_Antispam_Enable=0`.
- Harnais : `Tools/Run-World.ps1` (arrêt : fichier `Logs/server/stop`), console : `Tools/Send-Console.ps1`, arrêt console `server shutdown 0` puis fermeture de stdin.

## Tests 1.0 (Tests/)
- Copie isolée : `Tests/New-TestCopy.ps1 -Source <installation> -Launcher <exe> -ServerBuild <dossier bin\x64_Release>` → `%USERPROFILE%\HomeCraftTests\bc` (Server\Data et MPQ en liens physiques, base copiée). Jamais l'installation de l'utilisateur.
- `Test-Multisession.ps1 [-Afk] [-AfkControlOnly]`, `Test-Network.ps1 [-QuicOnly]` (invité `HomeCraftTests\bc-guest`, ports 13726/18087), `Test-AI.ps1 [-Mock]` (sans `-Mock` : LM Studio sur 1234), `Test-Profiles.ps1` ; client du protocole 2.4.3 : `Tests/wowclient` (`cargo build --release`).
- 1.0.1 : `Test-LowComputer.ps1`, `Test-GmFly.ps1` (copie de test) ; sur le package (`Build\New-Package.ps1 -DataRoot <installation>` depuis un worktree) : `Test-Dependencies.ps1`, `Test-Integration.ps1` (base neuve), `Test-Package.ps1` (installation complète).
- Les launchers de test d'autres éditions sous `HomeCraftTests` sont tolérés par les gardes (autres ports) ; un launcher de l'utilisateur ailleurs bloque tout test.
- **Verrou partagé avec les autres éditions** : `%USERPROFILE%\HomeCraftTests\tests-en-cours.txt` (première ligne : édition, date, tests). L'écrire avant une série de tests qui démarre des services, le supprimer à la fin ; attendre s'il existe et n'est pas « BC » (convenu avec la session WotLK le 2026-12-13 : son garde refuse tout test pendant qu’un launcher HomeCraft tourne, et des tests simultanés faussent les mesures de mémoire et de processeur).
- Ports 1.0 : pont IA 15912 (Vanilla 15910, WotLK 15911), multijoueur 11012 (Vanilla 11010, WotLK 11011).

## Client, données, launcher, français
- Client 2.4.3.8606 frFR dans `Client/` (venu de `Téléchargements\TGCfrFR.zip`, serveur tiers The Geek Crusade) ; `realmlist.wtf` **à la racine** du client en 2.4.3 ; `patch-frFR-3.MPQ` est non officiel (modifie Spell.dbc) : l'extraction n'utilise que les archives officielles (vue par liens physiques, `Tools/Extract-ClientData.ps1`, `repair.rs`).
- Launcher adapté à CMaNGOS (voir `Documentation/03-Launcher-Adaptation-BC.md`) ; tests unitaires : `cargo test --release` dans `Launcher/` (`HOMECRAFT_BC_ROOT` pour le contrôle des clés du catalogue). Textes : `tr!(NOM)` / `t("fr", "en")`, module `i18n_en.rs` aux mêmes noms (test `memes_entrees`), catalogue `conf_catalog_en.rs`.
- Français : `Documentation/09-Localisation-Inventaire.md` ; complément `Server/Database/custom/50_homecraft_frFR.sql` généré par `Tools/Localisation/frmerge` (sources locales VMaNGOS, AzerothCore/SylvaniaCore, mod-playerbots ; dérivé de sources GPL-2, pas sous licence HomeCraft).
