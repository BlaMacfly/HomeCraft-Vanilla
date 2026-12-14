# Portage des fonctions Vanilla 1.0 — conception et état (2026-11-01)

Branche `claude/wotlk-1.0` (part de `HomeCraft-WoTLK` ; commit `b341d4b` = reprise à l'identique des modifications non
commitées du 2026-10-18 du checkout principal). Référence : `../HomeCraft/Documentation/12-Portage-Fonctions-1.0.md` et le
commit Vanilla `9ce3938` (branche `cmangos`). Statut détaillé, commandes et preuves : `docs/IMPLEMENTATION_VALIDATION.md`.

## 1. Launcher (Rust, compilé hors ligne : `cargo build --release --offline`)

| Module | Origine | Adaptation WoTLK |
|---|---|---|
| `secret.rs` | Vanilla | entropie « HomeCraft Edition WoTLK / secret local v1 » |
| `profiles.rs`, `ui/profiles.rs` | Vanilla | textes propres au 3.3.5a / 3.4.3 ; pas d'entrée directe en jeu |
| `network.rs`, `nat.rs`, `ui/multiplayer.rs` | Vanilla | ports `AUTH_PORT`/`WORLD_PORT` (3725/8086), `LISTEN_PORT` 11011, nom UPnP |
| `ai_bridge.rs`, `ui/ai.rs` | Vanilla | port 15911, clés `AiPlayerbot.HomeCraftLLM.*` (le module n'avait pas d'interface LLM), pas de paroles spontanées |
| `i18n.rs` + `i18n_en.rs`, `conf_catalog_en.rs` | mécanisme Vanilla | catalogue WoTLK traduit en entier (tests `memes_entrees`, `toutes_les_cles_traduites`) |
| `client.rs` | — | `launch_with` / `Prefill` : `SET accountName`, `SET lastCharacterIndex` (rang du personnage dans l'ordre de `CHAR_SEL_ENUM`, `COALESCE(order, guid)`), mot de passe par `WM_CHAR` ; 3.4.3 : PID de WowClassic.exe apparu après le lancement d'Arctium ; `realmList 127.0.0.1:3725` (le client accepte hôte:port : valeur par défaut de la CVar dans wowdecomp) |
| `orchestrator.rs` | Vanilla | `GameProc` (suivi de WowClassic.exe pour le 3.4.3), `PlayProfile`, `PlayGuest`, `AiSettingsChanged` (régénération puis `reload config`), pont IA avant worldserver, refus de démarrer en mode invité, suppression d'un compte refusée seulement si un de ses personnages est en jeu, `masked_console` (mots de passe masqués) |
| `server.rs` | — | options `HomeCraft.*` en fin de `worldserver.conf`, clés du pont en fin de `playerbots.conf` (retirées et réécrites à chaque génération), `--set InstancePort=8096` pour HermesProxy, `build_info` 12340 |
| `paths.rs`, `Tools/Common.ps1` | — | ports 3316 / 3725 / 8086 |

## 2. Cœur AzerothCore : `Build/azerothcore-patches/homecraft.patch`

Différences de structure avec CMaNGOS relevées dans le fork : les sessions sont dans `WorldSessionMgr` (`_sessions`,
`_offlineSessions` « pussywizard » : un personnage dont le client a coupé reste 60 s en jeu et peut être repris) ; les
requêtes asynchrones (`QueryCallback`, `AddQueryHolderCallback`) sont liées à l'objet session (`this`), pas à
l'identifiant du compte : aucune recherche de session au retour, donc pas d'équivalent de `FindSessionForCallback`.
Il n'y a pas d'expulsion AFK côté serveur : c'est le client qui envoie `CMSG_LOGOUT_REQUEST` après une longue absence ;
le cœur sait déjà la refuser (`PreventAFKLogout = 2`).

- `WorldConfig` : `HomeCraft.DisableAfkKick`, `HomeCraft.AllowMultipleSessionsPerAccount` (non rechargeable),
  `HomeCraft.MaxSessionsPerAccount` (1 à 10, 4 par défaut) ; désactivés par défaut dans le cœur, activés par le launcher.
- `WorldSessionMgr` : `SessionMap` en `unordered_multimap` ; `AddSession_` en mode multisession n'expulse rien et refuse
  au-delà du maximum (`AUTH_ALREADY_ONLINE`, session détruite, les autres intactes) ; `FindSession` préfère la session dont
  le personnage est en jeu ; `KickSession` expulse toutes les sessions du compte ; sessions hors ligne multiples ;
  `IsAccountLoadingCharacter`.
- `HandlePlayerLoginOpcode` : en mode multisession, reprise de la session hors ligne **de ce personnage** (jamais celle d'un
  autre client du compte) ; refus d'un personnage déjà en jeu dans un autre client ou d'un second chargement simultané.
- `HandleLogoutRequestOpcode` : `HomeCraft.DisableAfkKick` refuse la déconnexion d'un personnage AFK et le lui dit.

## 3. mod-playerbots : `Build/azerothcore-patches/playerbots-llm.patch`

Aucune interface LLM dans le module (versions d'avril et d'octobre 2026). Ajout de `PlayerbotHomeCraftLLM` :
- `PlayerbotAI` (paquet `SMSG_MESSAGECHAT` reçu par le bot) : un vrai joueur qui chuchote, parle en groupe ou nomme le bot
  obtient toujours une réponse (file d'attente à 1 s au lieu du tirage aléatoire et des 5 à 25 s du module) ;
- `ChatReplyAction::ChatReplyDo` : après les filtres d'ordres, la génération est demandée au pont si l'interface est
  activée, disponible, et l'émetteur est un joueur réel ; sinon réponse classique ;
- génération sur un fil séparé (boost::asio, 127.0.0.1 seulement, délai, jeton), contexte construit dans le fil du jeu
  (nom, niveau, race, classe, zone ; 6 dernières répliques) ; réponse, intention (liste blanche, à 60 m, par
  `PlayerbotAI::HandleCommand` comme un chuchotement du joueur, gestes par `HandleEmoteCommand`) et repli (réponse classique)
  appliqués dans `UpdateAIInternal` ; après un échec, réponses classiques 60 s ;
- configuration relue à chaque demande (`.reload config` / `reload config` suffit).

## 4. Points ouverts

Voir `docs/IMPLEMENTATION_VALIDATION.md` §5 : compilation du cœur (accord), tests de bout en bout, HermesProxy figé.

## 5. Version 1.0.1 (2026-12-13)

- **Premier démarrage patient** : server::LONG_STEPS rempli d'après Test-Integration sur base neuve (monde prêt en 393 s ;
  silences de 66 s après « No guilds found in database, resetting guild cache », chargement de mod-playerbots, et de 12 s
  après « Initializing mod-playerbots », création des bots). Tant que la dernière ligne lue est l'une d'elles, l'attente du
  monde (20 min de base) est repoussée par tranches de 10 min jusqu'à une heure et l'accueil affiche
  MSG_WORLD_FIRST_BOTS. Non exercé sur ce PC : l'attente de base n'a jamais été atteinte.
- **Base neuve** : le package livre les noms de mod-playerbots dans Server\Database\custom\acore_characters\
  (Build\New-Package.ps1 -CoreSource), sans quoi aucun bot n'était créé.
- **Fermeture forcée** : server::stop_leftovers et MySql::running_from_this_install (chemins canonisés,
  db::processes_from), repris de Vanilla.
- **Suppression hors ligne** : db::delete_characters, colonnes relevées sur le schéma AzerothCore (CHARACTER_LINKS).

## 6. Version 1.0.2 (2026-12-14) : défis Sylvania

- **Source** : `BlaMacfly/Sylvania-Challenges` v1.0.0-beta.2, commit `545def6cb2b824f9340cc18ba46616124cfb56c3`
  (`Build/manifest.json`, composant `sylvania-challenges`, empreintes SHA-256 des fichiers clés). Clone dans
  `Build/src/sylvania-challenges` ; `Build/Update-SylvaniaChallenges.ps1` vérifie commit et empreintes puis remplace
  `modules/mod-challenge-modes` et ajoute `modules/mod-survival` dans `Build/src/sylvaniacore-wotlk-1.0` (une seule copie
  active, comme l'exige le guide du dépôt). Ces modules ne font partie d'aucun des deux correctifs (`homecraft.patch`,
  `playerbots-llm.patch`) : ils se reproduisent par le manifeste et ce script. Seul `src/` d'un module est compilé
  (`GetPathToModuleSource`), donc `mod-survival/tests/model_tests.cpp` (qui a son propre `main`) ne l'est pas.
- **SQL** : nouveau mécanisme `db::apply_migrations` (fichiers de `Server/Database/migrations/<base>/`, une fois par base,
  table `homecraft_migrations`), appelé à chaque démarrage et à la réparation, pour les installations existantes dont les
  bases ne sont jamais réimportées. Le package y place les quatre SQL du dépôt (tous idempotents : `CREATE TABLE IF NOT
  EXISTS`, colonne ajoutée seulement si absente, `DELETE` + `INSERT` de l'autel, aura insérée si absente).
- **Configuration** : `EnablePlayerSettings = 1` et `AddonChannel = 1` forcés (worldserver.conf) ; `mod_survival.conf`
  créé avec `Survival.Enabled = 1` à la première génération, `Survival.RealmID = 1` toujours ; modèles `.conf.dist` des deux
  modules copiés depuis les sources par `New-Package.ps1`.
- **Addon** : `Server/AddOns/SylvaniaSurvival` copié par `client::install_addons` dans `Interface/AddOns` du client 3.3.5a
  à chaque lancement (fichier réécrit seulement s'il diffère, fichiers du joueur conservés ; client 3.4.3 non concerné).
- **Installation principale de l'utilisateur** (`HomeCraft WoTLK`) : son `Server/acore` reste l'ancien cœur ; les défis
  à jour n'y sont présents qu'après installation du cœur 1.0 (décision de l'utilisateur). Le package et le dossier du
  Bureau, eux, les contiennent.
