# Journal des versions — HomeCraft Edition BC

## 1.0.1 — 2026-12-13

Portage des ajouts 1.0.1 et 1.0.2 de l'édition Vanilla (section 9 de `..\HomeCraft\Documentation\12-Portage-Fonctions-1.0.md`).
Preuves : `docs/IMPLEMENTATION_VALIDATION.md`.

- **Le vrai client 2.4.3 peut enfin se connecter** : le `Wow.exe` 2.4.3 repackagé couramment diffusé (fichier
  2.4.3.8606) s'annonce au serveur en build **8610** (constaté par capture du paquet d'authentification) ; mangos-tbc
  n'acceptait que 8606 et répondait « version invalide » : le jeu affichait « Déconnecté du serveur » après le mot de
  passe, avec toutes les versions précédentes. `homecraft.patch` accepte 8610 comme un 2.4.3 (même protocole), le
  royaume déclare `8606 8610`. Prouvé de bout en bout : profil lancé, mot de passe tapé par le launcher, compte
  authentifié sans saisie (`Tests/Test-Profiles.ps1`). **Serveur recompilé** (`Build/Build-Cmangos.ps1`).
- **Suppression de compte et des bots sans dommage pour les autres joueurs** : la suppression hors ligne effaçait les
  lignes de toutes les tables ayant une colonne `guid` ; or dans `item_instance`, `creature_respawn`,
  `gameobject_respawn`, `corpse`, `item_loot` ou `pet_*`, ce `guid` est le numéro d'un objet, d'une créature ou d'un
  familier : supprimer un compte (ou « Supprimer tous les bots ») pouvait effacer un objet d'un autre personnage ou
  l'état de réapparition d'une créature (trouvé par `Tests/Test-Integration.ps1`). Repris du Vanilla 1.0
  (`delete_characters`), étendu au schéma TBC : équipes d'arène et banque de guilde des personnages supprimés.
- **Launcher sans dépendance au « Visual C++ Redistributable »** : il exigeait `VCRUNTIME140.dll` (absent d'un Windows
  neuf) ; bibliothèque C liée statiquement (`Launcher/.cargo/config.toml`, comme le Vanilla 0.9.17), vérifié par
  `Tests/Test-Dependencies.ps1`.
- **Bouton « Low Computer »** sur l'accueil, pour les PC de 4 Go : `MapUpdateInterval` 200, `GridCleanUpDelay` 60000,
  distances de visibilité 60 / 100 / 200 m (continents, instances, champs de bataille et arènes ; clés relevées dans le
  `mangosd.conf.dist` de mangos-tbc, vérifiées par un test unitaire), PlayerBots désactivés, MariaDB 128 Mo, pont IA non
  démarré ; onglet PlayerBots grisé avec infobulle, accueil « désactivés (Low Computer) ». Mesuré : serveur prêt en 22 s,
  mangosd 1,1 Go et MariaDB 180 Mo, contre 115 s et 3,3 Go avec les 50 bots par défaut (`Tests/Test-LowComputer.ps1`).
- **Premier démarrage patient, mais plus jamais bloqué indéfiniment** : l'attente du monde échoue après 10 minutes sans
  aucune sortie de mangosd ; les deux étapes muettes du premier démarrage du module de bots (cache d'équipement, cache
  d'objets aléatoires, `RandomItemMgr.cpp`) repoussent l'échéance, dans la limite de 3 heures (avant : attente de 3 heures
  quoi qu'il arrive, même serveur bloqué).
- **Profils : mot de passe tapé quand l'écran de connexion est prêt**. Le client 2.4.3 n'écrit pas le `Sound.log` du 1.12
  mais `Logs\SESound.log`, terminé juste après l'affichage de l'écran de connexion (mesuré : écran à 3-4 s, fichier à 3,4 et
  8,2 s) ; saisie 3 s après ce signal, secours à 30 s (avant : délai fixe de 8 s). Le launcher ne tape plus rien tant que
  les cinématiques d'introduction n'ont pas été vues (`movie` / `expansionMovie`) : au premier lancement, le client joue
  le logo Blizzard puis le film de TBC avant l'écran de connexion (toujours en vidéo 34 s après le lancement).
- **Package** : `Build/New-Package.ps1 -DataRoot` et `-ServerBuild` (programmes d'une compilation plus récente) (binaires pris dans l'installation, sources dans le dépôt), refus d'un
  `mangosd.exe` qui ne serait pas le core compilé par HomeCraft ; `LICENCES\SOURCES.md` décrit enfin le core compilé avec
  ses deux correctifs, Boost et zlib (il annonçait encore le build officiel « livré tel quel »).
- **Scripts du package** : `Tools\Scripts\Common.ps1` trouve la racine de l'installation (avant, dans le package, il la
  cherchait dans `Tools\` : les scripts d'exploitation livrés ne marchaient pas).
- **Tests** : `Test-LowComputer.ps1`, `Test-GmFly.ps1` (`.gm fly on` : vol accordé par le serveur au client 2.4.3),
  `Test-Integration.ps1` (base neuve) et `Test-Dependencies.ps1` portés du Vanilla ; client de test : événement
  `can_fly` ; test unitaire de révocation réseau stabilisé (attente de 20 s au lieu de 10 : la détection prend 8 à 9 s).
- Non applicable à BC : correctif `.gm fly` du Vanilla (le client 2.4.3 vole nativement) et correctif Benilla (client 1.12).

## 1.0.0 — 2026-11-01

Portage des fonctions de HomeCraft Edition Vanilla 1.0.0 (cahier : `..\HomeCraft\Documentation\12-Portage-Fonctions-1.0.md`).
État réel de chaque fonction (écrit, compilé, testé, opérationnel) : `docs/IMPLEMENTATION_VALIDATION.md`.

- **Serveur compilé par HomeCraft** (`Build/Build-Cmangos.ps1`) depuis les sources locales figées de mangos-tbc 15b6ddb4 et
  playerbots 81fea4c, sans aucun téléchargement (Boost et zlib recopiés de l'édition Vanilla, SHA-256 et commit contrôlés).
- **Multiboxing et AFK** (`Build/cmangos-patches/homecraft.patch`, porté du correctif Classic) : `HomeCraft.AllowMultipleSessionsPerAccount`,
  `HomeCraft.MaxSessionsPerAccount` (1-10, la session en trop est refusée sans couper les autres), `HomeCraft.DisableAfkKick` ;
  groupe « Sessions » de l'onglet Monde. Le même correctif fait enfin lire l'option `-p` de mangosd (plus de copie de
  `aiplayerbot.conf` dans le dossier du programme) et laisse démarrer le serveur sans mmaps.
- **Pont IA des bots** (`playerbots.patch` : repli 60 s, intentions en liste blanche exécutées dans le fil du monde ;
  interface LLM du module TBC identique à celle de Classic, vérifiée octet pour octet) : 7 fournisseurs, clé chiffrée DPAPI,
  pont local 127.0.0.1:15912.
- **Multijoueur intégré** : Noise sur TCP, invitations `HC2-` révocables marquées de l'édition (un code Vanilla ou WotLK est
  refusé), UPnP, perçage de NAT (STUN + QUIC, code de réponse `HCR-`) ; port 11012 ; seuls 3726/8087 sont joignables.
- **Profils de lancement** : mot de passe chiffré DPAPI ; client 2.4.3 prérempli par `Config.wtf` (`accountName`,
  `lastCharacterIndex` calculé depuis la base dans l'ordre du serveur, `realmName`) ; mot de passe saisi dans la fenêtre
  du jeu ; un client suivi par profil.
- **Langue FR/EN** : `tr!`, `i18n_en.rs`, `conf_catalog_en.rs`, sélecteur en tête de Paramètres.
- **Sécurité** : les mots de passe des commandes de compte sont masqués dans le journal du launcher (avant : `account create
  <compte> <mot de passe>` y était écrit en clair) ; création de compte confirmée en base.
- **Corrections trouvées par les tests de bout en bout** : création de compte fiable (« account set gmlevel / addon »
  partaient parfois avant que le compte existe : compte sans extension TBC ni niveau MJ ; désormais envoyés après la
  création et vérifiés en base) ; `AiPlayerbot.LevelCheck` = 70 (un bot n'oppose plus « You are too low level » à un
  joueur de bas niveau) ; `GM.WhisperingTo` = 1 (un personnage MJ recevait sans cela aucune réponse chuchotée des bots) ;
  sortie de mangosd décodée en page OEM (accents) ; profils : mot de passe jamais tapé tant que le contrat de licence
  du client n'a pas été accepté par le joueur.
- **Correctif** : `my.ini` écrit avec des barres obliques (un dossier d'installation contenant `\b`, `\t`, `\n`… empêchait
  MariaDB de démarrer).
- **Tests** : client du protocole 2.4.3 (`Tests/wowclient`), `Test-Multisession`, `Test-Network`, `Test-AI` (avec `-Mock` :
  fournisseur simulé), `Test-Profiles`, copie isolée `New-TestCopy.ps1`.
- **Documentation** : manuel complet avec 8 schémas, `Documentation/Commandes-GM.md` régénérée depuis le `Chat.cpp` de
  mangos-tbc (544 commandes).

## 0.1.0 — 2026-10-17

Première version : launcher Rust adapté de l'édition Vanilla, serveur officiel mangos-tbc « with-all », TBC-DB, PlayerBots,
AHBot, complément français, package portable validé.
