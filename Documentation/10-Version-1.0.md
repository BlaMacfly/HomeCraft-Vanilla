# HomeCraft Edition BC 1.0.0 — portage des fonctions de l'édition Vanilla 1.0

Date : 2026-11-01. Cahier des charges : `..\HomeCraft\Documentation\12-Portage-Fonctions-1.0.md` (code de référence : dépôt
Vanilla, branche `cmangos`, commit `d0d81cf`, lu sans modification). État réel, fonction par fonction, avec preuves :
`docs/IMPLEMENTATION_VALIDATION.md`.

## 1. Serveur compilé par HomeCraft

Le build Windows officiel « with-all » ne peut pas recevoir les correctifs nécessaires au multiboxing, à l'AFK et au pont
IA : le serveur est désormais compilé par `Build/Build-Cmangos.ps1` (accord de l'utilisateur du 2026-11-01).

| Élément | Source | Contrôle |
|---|---|---|
| mangos-tbc | `Build/downloads/mangos-tbc-src-15b6ddb4.zip` (déjà téléchargé en phase 2) | SHA-256 du manifeste |
| playerbots | `Build/downloads/cmangos-playerbots-81fea4cd.zip` (idem) | SHA-256 du manifeste |
| Boost 1.87 statique | copie locale de l'archive de l'édition Vanilla (`HomeCraft\Build\deps`) | SHA-256 identique au manifeste Vanilla |
| zlib 1.3.2 | copie locale du clone FetchContent de la compilation Vanilla | commit `da607da` contrôlé |
| OpenSSL, MySQL client | `dep/lib` des sources mangos-tbc | — |

Aucun téléchargement : `FETCHCONTENT_FULLY_DISCONNECTED=ON`, `FETCHCONTENT_SOURCE_DIR_PLAYERBOTS` et `_ZLIB` pointés
sur les copies locales. Compilation Release x64 (Build Tools 2022) : **5 min 30, 0 erreur** (2026-11-01, mangosd SHA-256
`a2994a6e3c655a88…`). Dossier de travail court conseillé (`-WorkDir`), les sources de recastnavigation dépassant sinon
260 caractères.

Pièges relevés :
- `git apply` exécuté dans un dossier qui se trouve à l'intérieur d'un autre dépôt git applique les chemins par rapport
  à la racine de ce dépôt et **n'applique rien, sans erreur** : `GIT_CEILING_DIRECTORIES` (et contrôle explicite du
  résultat dans le script) ;
- `core.autocrlf=true` (Git pour Windows) convertit les fins de ligne : `git -c core.autocrlf=false apply` ;
  `PlayerbotAI.cpp` est en CRLF dans les sources, les autres fichiers en LF : patchs conservés octet pour octet (`-text`).

## 2. Correctif du core (`Build/cmangos-patches/homecraft.patch`)

Porté du correctif Classic. Fichiers : `World.h/.cpp`, `WorldSession.h/.cpp`, `WorldSocket.cpp`, `CharacterHandler.cpp`,
`MiscHandler.cpp`, `QueryHandler.cpp`, `MoveMap.cpp`, `PathFinder.cpp`, `mangosd/Main.cpp`. Six blocs ne s'appliquaient pas
tels quels (signatures TBC : `AsyncPQuery` avec `friendNote`, constructeur de `WorldSession` avec extension et
recrutement, énumérations de configuration différentes) : reportés à la main. Retirés : les ajouts du build 5880 (client
1.12.1 frFR), sans objet en 2.4.3.

Vérifié dans les sources TBC avant portage : même structure de `World::AddSession_` (remplacement de session), même
reprise de session dans `WorldSocket::HandleAuthSession`, `WorldSession::IsOffline`, `KickPlayer`, `setConfigMinMax`,
mécanisme AFK identique (`ShouldAfkDisconnect`, 15 minutes, `AfkStateChange` sur `CHAT_MSG_AFK`).

## 3. Module playerbots (`Build/cmangos-patches/playerbots.patch`)

Le module est un dépôt unique pour Classic, TBC et WotLK. Comparaison des fichiers de l'interface LLM entre le commit
Vanilla (`39d4700`) et le commit BC (`81fea4c`) : `PlayerbotLLMInterface.cpp/.h`, `SayAction.cpp/.h`,
`PlayerbotAIConfig.cpp` **identiques** (0 ligne différente, fins de ligne ignorées). Le correctif Vanilla s'applique sans
modification (décalages de lignes seulement). Clés `AiPlayerbot.LLM*` présentes dans `aiplayerbot.conf.dist` TBC.

## 4. Launcher

| Module | Reprise | Adaptation BC |
|---|---|---|
| `secret.rs` | telle quelle | entropie « HomeCraft Edition BC / secret local v1 » |
| `network.rs`, `nat.rs`, `ui/multiplayer.rs` | telles quelles | ports 3726/8087, écoute 11012 ; en-tête `HCB1` et champ `e = "bc"` dans l'invitation : un code d'une autre édition est refusé (test unitaire) |
| `profiles.rs`, `ui/profiles.rs` | modèle et interface | pas d'« entrée directe en jeu » ; préremplissage 2.4.3 (§5) |
| `ai_bridge.rs`, `ui/ai.rs` | tels quels | port 15912 ; message d'enregistrement exact (le module n'est reconfiguré qu'au redémarrage) |
| `orchestrator.rs` | clients suivis par profil (`GameProc`), mode invité, pont IA, suppression de compte selon les personnages en ligne | requêtes sur `tbccharacters`/`tbcrealmd` ; présélection du personnage ; création de compte confirmée en base |
| `i18n.rs`, `i18n_en.rs`, `conf_catalog_en.rs` | mécanisme `tr!` / `t()` | environ 280 textes et les ~100 clés du catalogue BC traduits (tests `memes_entrees`, `toutes_les_cles_traduites`) |
| `server.rs` | options `HomeCraft.*` en fin de `mangosd.conf`, configuration du pont dans `aiplayerbot.conf` | plus de copie de `aiplayerbot.conf` dans le dossier du programme (le core lit `-p`) |

Corrections faites au passage :
- **secret dans le journal** : la console journalisait `account create <compte> <mot de passe>` et `account set password`
  en clair dans `Logs\launcher.log` ; masqués (`mask_console_secrets`, test unitaire) ;
- **`my.ini`** : chemins écrits avec des antislashs, interprétés comme échappements par MariaDB (`\b`, `\t`, `\n`…) ; une
  installation dans `…\bc\…` ou `C:\temp\…` ne démarrait pas. Barres obliques (launcher et `Tools/Start-MariaDB.ps1`) ;
- dossier par défaut de « Installer sur ce PC » : « HomeCraft Edition BC » (était « … Vanilla »).

## 5. Préremplissage du client 2.4.3

Relevé dans `Wow.exe` 8606 (chaînes du binaire, lecture seule) : variables `accountName`, `lastCharacterIndex`,
`realmName` présentes. Le launcher écrit dans `WTF\Config.wtf` : `accountName` (compte), `lastCharacterIndex` (position du
personnage préféré parmi les personnages du compte **triés par guid**, ordre de la requête CharEnum de mangos-tbc,
`CharacterHandler.cpp`), `realmName` (déjà écrit). Le mot de passe enregistré est saisi par `PostMessageW(WM_CHAR)` dans
la seule fenêtre du client lancé, 8 s après son apparition (dernier recours, aucun mécanisme officiel). Pas d'entrée
directe en jeu.

## 6. Client de test du protocole 2.4.3 (`Tests/wowclient`)

Différences avec le 1.12, relevées dans les sources mangos-tbc : version 2.4.3 et build 8606 au défi ; réponse à la preuve
avec `accountFlags`, `surveyId`, `unkFlags` ; liste des royaumes à compte sur 16 bits et octet de verrou ; clé de
chiffrement des en-têtes = HMAC-SHA1(graine de 16 octets d'`AuthCrypt.cpp`, K) au lieu de K ; `CHAR_CREATE_SUCCESS` = 0x2F ;
20 emplacements de 9 octets dans `SMSG_CHAR_ENUM` ; `SMSG_MESSAGECHAT` avec un `u32` après l'émetteur ; types de chat
`SAY` = 1, `WHISPER` = 7, `AFK` = 0x17. Opcodes utilisés identiques au 1.12. Validé contre le serveur réel (test de
fumée : authentification, royaume, session chiffrée, création d'un elfe de sang paladin, 20 s en jeu, déconnexion).

## 7. Documentation

Manuel réécrit pour BC (29 sections), 8 schémas adaptés (`Documentation/images/manuel/*.svg`, vérifiés à l'affichage),
liste des commandes MJ régénérée depuis le `Chat.cpp` de mangos-tbc (544 commandes ; chaque commande citée dans la partie
rédigée revérifiée, même niveau qu'en Classic).
