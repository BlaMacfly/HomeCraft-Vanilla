# Journal des versions — HomeCraft Edition BC

## 1.0.0 — 2026-11-01 (en validation)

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
