# HomeCraft Edition BC 1.0.0 et 1.0.1 — validation de l'implémentation

La section « Version 1.0.1 », en fin de document, complète et parfois corrige ce rapport 1.0.0 (notamment E2 : le vrai
client s'authentifie depuis la 1.0.1).

Rapport du 1er novembre 2026, branche `claude/upbeat-dewdney-15a93f` (issue de `HomeCraft-BC`), portage des fonctions de
HomeCraft Edition Vanilla 1.0.0 (`..\HomeCraft\Documentation\12-Portage-Fonctions-1.0.md`). Chaque ligne distingue ce
qui est **écrit**, **compilé**, **testé** et **réellement opérationnel** ; aucun résultat n'est supposé. Les preuves sont
dans `docs/preuves/` (sorties des tests recopiées, adresse IP publique masquée) ; les commandes se rejouent depuis la
racine du dépôt, sur une copie de test créée par `Tests/New-TestCopy.ps1`.

**Statuts** : VALIDÉ (testé de bout en bout, preuve jointe) · PARTIEL (une partie testée, le reste dit) · NON TESTÉ (écrit
et compilé, aucun test ne l'a exercé) · ÉCHEC · BLOQUÉ (test impossible pour une raison extérieure, dite).

## Environnement

| Élément | Valeur |
|---|---|
| Machine | Windows 11 Famille 10.0.26200, une seule machine (box en réseau local, UPnP non exercé) |
| Compilateurs | rustc / cargo 1.99.0 ; Visual Studio Build Tools 2022 (MSBuild, CMake 3.31) |
| Serveur testé | `mangosd.exe` compilé par `Build/Build-Cmangos.ps1`, SHA-256 `a2994a6e3c655a88b94149dc7188f4d6197c54c5f9ec8bd41b37174e3274b28f` (mangos-tbc 15b6ddb4 + playerbots 81fea4c + correctifs HomeCraft) |
| Launcher testé | `homecraft-bc-launcher.exe` 1.0.0, SHA-256 `2e70288f97f9552a…` (non signé : copie de test) |
| Installation de test | `%USERPROFILE%\HomeCraftTests\bc` (copie isolée : Server\Data et MPQ en liens physiques, base copiée de l'installation de l'utilisateur) ; invité : `%USERPROFILE%\HomeCraftTests\bc-guest` |
| Clients | client de test du protocole 2.4.3 (`Tests/wowclient`, Rust) ; vrai client `Wow.exe` 2.4.3.8606 frFR de la copie de test (profils) |
| Fournisseur d'IA | **simulé** (`Tests/Mock-LlmProvider.ps1`, compatible OpenAI, réponse fixe) : LM Studio non lancé, choix de l'utilisateur (« Simulé seulement ») |

## Compilation

| Composant | Commande | Statut | Preuve |
|---|---|---|---|
| Core mangos-tbc + playerbots + correctifs | `Build/Build-Cmangos.ps1 -NoInstall -Downloads <Build\downloads> -WorkDir <dossier court>` | VALIDÉ : 5 min 30, 0 erreur ; chaînes `HomeCraft.AllowMultipleSessionsPerAccount`, `HomeCraft.DisableAfkKick`, `HomeCraft.MaxSessionsPerAccount`, `BotLLM: intention` présentes dans `mangosd.exe` | journal de la session ; SHA-256 ci-dessus |
| Correctifs applicables sur les sources figées | `git -c core.autocrlf=false apply` (contrôle du script : fichiers modifiés) | VALIDÉ (11 fichiers core, 8 fichiers module ; réappliqués et comparés octet pour octet) | `Build/cmangos-patches/` |
| Aucun téléchargement pendant la compilation | `FETCHCONTENT_FULLY_DISCONNECTED=ON`, sources locales (SHA-256, commit zlib contrôlés) | VALIDÉ | `Build/Build-Cmangos.ps1` |
| Launcher 1.0.0 | `cargo build --release --offline` (Launcher/) | VALIDÉ : 0 erreur (avertissements de code inutilisé hérités) | — |
| Client de test 2.4.3 | `cargo build --release --offline` (Tests/wowclient) | VALIDÉ | — |
| Licences des crates | `cargo metadata` | VALIDÉ : 591 crates, aucune GPL/LGPL obligatoire (`r-efi` : MIT OR Apache-2.0 OR LGPL, UEFI seulement) | — |
| Exécutable signé, déployé, package 1.0.0 | `Build/Sign-Launcher.ps1`, `Build/New-FilesManifest.ps1`, `Build/New-Package.ps1` | NON TESTÉ : pas fait (déploiement dans l'installation de l'utilisateur en attente de son accord, voir « Reste à faire ») | — |

## Tests automatisés (unitaires)

`cargo test --release --offline` (Launcher/, avec `HOMECRAFT_BC_ROOT` pointant une installation pour le contrôle des
clés du catalogue) : **29 réussis, 0 échec** ; Tests/wowclient : **4 réussis** — `docs/preuves/tests-unitaires-*.txt`.

| Domaine | Tests |
|---|---|
| Secrets | aller-retour DPAPI (entropie BC), masquage ; mots de passe masqués dans le journal de la console |
| Réseau | code d'invitation (aller-retour, altération, expiration, **édition** : un code Vanilla ou WotLK est refusé), tunnel Noise, clé fausse, révocation, type de connexion inconnu, en-tête invalide, port occupé, code de réponse signé, liaison complète par QUIC |
| Perçage de NAT | réponse STUN, HMAC (RFC 4231), tuyau QUIC local |
| IA | nettoyage des réponses, intentions en liste blanche, consignes |
| Profils | mot de passe jamais en clair, arguments, comptes ; `Config.wtf` prérempli (`accountName`, `lastCharacterIndex`) ; contrats du client acceptés ou non |
| Langue | toutes les entrées françaises traduites ; toutes les clés du catalogue traduites |
| Client de test | HMAC-SHA1 (RFC 2202), K sans octets de poids fort nuls, `SMSG_CHAR_ENUM` et `SMSG_MESSAGECHAT` 2.4.3 |

## Tests de bout en bout

| # | Fonction | Commande | Statut | Preuve |
|---|---|---|---|---|
| P1 | Client du protocole 2.4.3 contre le serveur compilé : SRP6, liste des royaumes, session chiffrée, création d'un elfe de sang paladin, 20 s en jeu, déconnexion | test de fumée (session) | VALIDÉ | `fumee-client-243.txt` |
| A1 | 2 personnages du même compte en jeu ensemble | `Tests/Test-Multisession.ps1 -Afk` | VALIDÉ (online = 2) | `multisession-bc.txt` |
| A2 | 4 personnages du même compte | idem | VALIDÉ (online = 4) | idem |
| A3 | 5e session refusée sans déconnecter les 4 autres | idem | VALIDÉ | idem |
| A4 | coupure brutale (processus tué) puis reconnexion, autre session non affectée | idem | VALIDÉ | idem |
| A5 | sauvegarde à la déconnexion (hors ligne, temps de jeu enregistré) | idem | VALIDÉ | idem |
| B1 | AFK 17 minutes sans expulsion (`HomeCraft.DisableAfkKick = 1`) | idem | VALIDÉ | idem |
| B2 | contrôle : option à 0 → expulsion par le serveur au bout de 15 min | idem (étape 7) | VALIDÉ | idem |
| B3 | arrêt sans processus résiduel | idem | VALIDÉ | idem |
| C1 | multijoueur, deux launchers, liaison TCP : vrai client du protocole créé et en jeu 40 s à travers la liaison (royaume 13726, monde 18087 côté invité) | `Tests/Test-Network.ps1` | VALIDÉ (sur une seule machine) | `reseau-tcp.txt` |
| C2 | même scénario par QUIC seul (chemin du perçage de NAT) | `Test-Network.ps1 -QuicOnly` | VALIDÉ (sur une seule machine) | `reseau-quic.txt`, `reseau-quic-hote.log`, `reseau-quic-invite.log` |
| C3 | connexion sans invitation valide fermée sans réponse | C1/C2 étape 2 | VALIDÉ | idem |
| C4 | MariaDB et autres ports de l'hôte injoignables par la liaison | test unitaire `type_inconnu_et_en_tete_invalide_refuses` | VALIDÉ (par construction, refus testé) | `tests-unitaires-launcher.txt` |
| C5 | révocation d'un invité | test unitaire `revocation_coupe_et_refuse` | VALIDÉ (unitaire, vraies connexions TCP) ; non rejoué entre deux launchers | idem |
| C6 | clé d'invitation, code et mot de passe absents des journaux | C1/C2 étape 4 | VALIDÉ | idem |
| C7 | adresse publique par STUN ; UPnP | journal de l'hôte (C2) | PARTIEL : STUN VALIDÉ (adresse publique trouvée, masquée dans la preuve) ; UPnP **non exercé** (désactivé pour le test local) | `reseau-quic-hote.log` |
| C8 | traversée réelle d'une box / d'Internet entre deux réseaux | — | NON TESTÉ : une seule machine | — |
| D1 | IA : configuration générée (module → pont local seulement, jeton exigé), pont démarré avant mangosd | `Tests/Test-AI.ps1 -Mock` | VALIDÉ | `ia-fournisseur-simule.txt` |
| D2 | IA : un joueur chuchote à un bot, le module appelle le pont, le pont appelle le fournisseur avec la clé déchiffrée et 797 caractères de consignes, le bot répond en chuchotant ; intention `[hc:follow]` exécutée par le bot (fil du monde, liste blanche, joueur à côté) | idem | VALIDÉ **avec un fournisseur simulé** | `ia-client-chuchotement.log`, `ia-fournisseur-simule.log`, `ia-pont.log` |
| D2r | IA avec un vrai modèle de langage (LM Studio, Ollama ou fournisseur en ligne) | `Tests/Test-AI.ps1` (sans `-Mock`) | BLOQUÉ : aucun fournisseur réel disponible (LM Studio arrêté ; choix de l'utilisateur de s'en tenir au simulé) | — |
| D3 | repli : fournisseur injoignable → échec journalisé par le pont, bascule du module (60 s), réponse classique du bot | idem étape 3 | VALIDÉ | `ia-fournisseur-simule.txt` |
| D4 | clé d'API factice introuvable en clair (80 fichiers : journaux, configuration, UserData) | idem étape 4 | VALIDÉ | idem |
| E1 | profil : client lancé par le profil, `accountName` et `lastCharacterIndex` (personnage préféré) écrits dans `Config.wtf`, journal sans mot de passe | `Tests/Test-Profiles.ps1` | VALIDÉ | `profils-client-243.txt` |
| E2 | profil : mot de passe tapé dans la fenêtre du client, compte authentifié sans saisie humaine | idem | **VALIDÉ en 1.0.1 (P6)** ; en 1.0.0 BLOQUÉ : le client de la copie de test s'ouvre sur le **contrat de licence** de Blizzard, jamais accepté dans ce client ; le launcher et les tests ne l'acceptent jamais à la place de l'utilisateur. Constaté par capture de la fenêtre du jeu. Comportement vérifié à la place : **mot de passe NON saisi** tant que `readEULA`/`readTOS` ne valent pas 1, journal explicite, aucune connexion (VALIDÉ) | idem |
| E3 | mot de passe introuvable en clair (86 fichiers : journaux, UserData, WTF du client) | idem étape 3 | VALIDÉ | idem |
| E4 | un seul client par profil | code (`orchestrator::play_with`) | NON TESTÉ (vérifié par lecture du code) | — |
| E5 | plusieurs profils ouverts en même temps | — | NON TESTÉ avec de vrais clients (le multiboxing serveur est VALIDÉ en A) | — |
| F1 | interface en anglais | capture (`Tools/Capture-Launcher.ps1`, langue `en`) | VALIDÉ | `interface-anglaise-playerbots.png` |
| F2 | manuel : 29 sections, 8 schémas adaptés, 7 captures réelles ; commandes MJ régénérées (544, extraites de `Chat.cpp` de mangos-tbc) | relecture, affichage des SVG | VALIDÉ (contenu revérifié dans le code ; schémas affichés) | `Documentation/` |
| G1 | non-régression complète du launcher (sauvegarde, restauration, réparation, réimport, package) | `Tests/Test-Phase5.ps1`, `Test-Package.ps1` | NON TESTÉ en 1.0.0 (démarrages et arrêts propres exercés par tous les tests ci-dessus) | — |

## Défauts trouvés et corrigés pendant la validation

| Défaut | Effet constaté | Correction |
|---|---|---|
| Mot de passe des comptes en clair dans `Logs\launcher.log` (`console> account create <compte> <mdp>`) | secret journalisé | masquage (`mask_console_secrets`, test unitaire) |
| `my.ini` avec antislashs | MariaDB ne démarrait pas dans un dossier contenant `\b`, `\t`, `\n`… (copie `…\bc\…`) | barres obliques (launcher et `Tools/Start-MariaDB.ps1`) |
| Création de compte : `set gmlevel` / `set addon` avant l'existence du compte | compte sans niveau MJ ni extension TBC (« Compte inexistant ») | commandes envoyées après création, valeurs vérifiées en base |
| `AiPlayerbot.LevelCheck` = 30 (module) | « You are too low level » : un joueur de bas niveau ne peut pas parler aux bots de haut niveau (IA comprise) | 70 par défaut (catalogue PlayerBots) |
| `GM.WhisperingTo` = 2 (core) | un personnage MJ neuf n'accepte pas les chuchotements : aucune réponse des bots | 1 par défaut (catalogue Monde) |
| Sortie de mangosd en page OEM 850 | accents illisibles dans le journal (« Compte cr�� ») | décodage OEM (test unitaire) |
| Profils : saisie du mot de passe alors que le client affiche son contrat de licence | frappes envoyées dans la fenêtre du contrat | saisie seulement si `readEULA` et `readTOS` valent 1 ; avertissement dans l'interface |
| Client de test : téléportation sans accusé, arguments PowerShell non cités | `.appear` sans effet, chuchotements tronqués (défauts hérités du `Test-AI.ps1` Vanilla, qui n'avait jamais pu tourner) | `MSG_MOVE_TELEPORT_ACK` / `MSG_MOVE_WORLDPORT_ACK`, arguments entre guillemets |

## Incident pendant les tests (dit, non masqué)

Le 2026-11-01 vers 17:55, un test a démarré **l'installation de l'utilisateur** au lieu de la copie de test : la
variable `HOMECRAFT_BC_ROOT`, positionnée dans la même commande pour les tests unitaires, a été héritée par le launcher
lancé par `Test-AI.ps1`. Effets constatés : MariaDB, realmd et mangosd (serveur officiel non corrigé) de l'installation
de l'utilisateur démarrés, configurations régénérées (le launcher 0.1.0 de l'utilisateur les régénère à chaque
démarrage), **compte `AITESTWLU` (MJ 3, mot de passe aléatoire perdu) créé dans sa base**, puis arrêt **brutal** des
services vers 18:05 (arrêt de la tâche de test ; reprise automatique d'InnoDB au prochain démarrage). Aucun personnage
créé, aucune autre donnée de `UserData` touchée. Correction : chaque test force désormais `HOMECRAFT_BC_ROOT` sur sa copie
avant de lancer un launcher. Le compte `AITESTWLU` est à supprimer avec l'accord de l'utilisateur.

## Limites connues

- **Traversée de box non prouvée** : liaison TCP et QUIC validées entre deux launchers sur une seule machine ; perçage de
  NAT et UPnP réels à vérifier entre deux réseaux. Le perçage échoue par principe derrière un NAT symétrique (CGNAT).
- **IA avec un vrai modèle non testée** : toute la chaîne est prouvée avec un fournisseur simulé ; qualité et durée des
  réponses d'un vrai modèle non mesurées.
- **Saisie automatique du mot de passe non prouvée** sur le client 2.4.3 (contrat de licence non accepté dans le client de
  test) ; le délai de 8 s avant saisie est celui du 1.12.1, à confirmer.
- Tous les invités apparaissent en 127.0.0.1 au serveur : bannir par compte, pas par adresse.
- Réglages des onglets Monde et PlayerBots appliqués au **prochain démarrage** du serveur (pas de rechargement à chaud en BC).

## Reste à faire avant de publier 1.0.0

1. FAIT (voir ci-dessus) — installer le serveur compilé dans `Server\mangos-tbc` (l'officiel conservé à côté), signer et
   déployer le launcher 1.0.0 (`Build\Sign-Launcher.ps1`), régénérer `Build\files-manifest.json` — le nouveau launcher
   exige le serveur compilé (il ne recopie plus `aiplayerbot.conf` dans le dossier du programme). Supprimer le compte `AITESTWLU`.
2. FAIT en 1.0.1 (P6) — E2 : contrat accepté par l'utilisateur dans son client (2026-11-03) ; il fallait en plus accepter le build 8610 du client.
3. D2r : `Tests\Test-AI.ps1` avec LM Studio et un modèle chargé.
4. G1 : `Tests\Test-Phase5.ps1` et `Test-Package.ps1` sur le package 1.0.0.

## Installation dans l'installation de l'utilisateur (2026-11-01, avec son accord)

- Serveur compilé installé dans `Server\mangos-tbc` ; serveur officiel et launcher 0.1.0 conservés dans `Build\tmp\sauvegarde-0.1.0`.
- Launcher 1.0.0 signé (certificat auto-signé HomeCraft, horodatage DigiCert) et déployé ; `Build\files-manifest.json` régénéré (932 fichiers).
- Compte de test `AITESTWLU` supprimé (`--do accdel`, 0 personnage).
- Sauvegarde `sauvegarde-20261101-212120.zip` ; `mariadb-check` : 95 tables de `tbcrealmd` et `tbccharacters` saines (la table `account`, marquée endommagée par l'arrêt brutal, a été réparée par la récupération automatique de MariaDB).
- Démarrage de contrôle `--start` : VALIDÉ (monde prêt, PlayerBots initialisés avec la configuration lue par `-p`, arrêt propre, aucun processus restant).
- Défaut cosmétique : la bannière du mangosd installé affiche le commit du dépôt HomeCraft (`6d83461`) ; corrigé dans `Build-Cmangos.ps1` (`GIT_CEILING_DIRECTORIES`), effectif à la prochaine compilation.

## Version 1.0.1 (2026-12-13) — portage des ajouts Vanilla 1.0.1 et 1.0.2

Cahier : section 9 de `..\HomeCraft\Documentation\12-Portage-Fonctions-1.0.md` (commit Vanilla `78ff950`), commits
`6a50526` (Low Computer), `ef8e4bf` (premier démarrage patient), `fe2977e` (profils : écran de connexion prêt). Launcher
1.0.1, SHA-256 `75b8f0d47fbc3f23782d51ce52bde2c5651ffd816bc56bbe07810e1a174b7062` (signé : certificat auto-signé
HomeCraft, horodatage DigiCert ; bibliothèque C statique) ; serveur **recompilé** pour le build 8610 : `mangosd.exe`
SHA-256 `80eb02f4ddafde3fb5a54e0a9ba287e84943a1189664cde91347f95614d4ecb0`, `realmd.exe`
`640ba152b16956486257419621b49e45ce946a9c1761921b5999994c384949d2` (`Build/Build-Cmangos.ps1 -NoInstall`, 9 min, 0 erreur). Tests sur la copie isolée
`%USERPROFILE%\HomeCraftTests\bc` (et le package 1.0.1 pour Test-Integration, Test-Dependencies, Test-Package), jamais
pendant qu'un launcher de l'utilisateur tournait ; série réservée par le verrou `HomeCraftTests\tests-en-cours.txt`
convenu avec la session WotLK.

### Compilation et tests unitaires

| Élément | Commande | Statut | Preuve |
|---|---|---|---|
| Launcher 1.0.1 | `cargo build --release --offline` (bibliothèque C statique, `Launcher/.cargo/config.toml`) | VALIDÉ : 0 erreur | — |
| Core mangos-tbc avec le correctif 8610 | `Build/Build-Cmangos.ps1 -NoInstall -Downloads <Build\downloads> -WorkDir <Build\tmp\hc>` | VALIDÉ : 9 min, 0 erreur ; `homecraft.patch` appliqué sur les sources figées | `Build/cmangos-patches/homecraft.patch` |
| Tests unitaires du launcher | `cargo test --release --offline` (`HOMECRAFT_BC_ROOT` = installation, lecture des modèles seulement) | VALIDÉ : 30/30, trois passages de suite | `tests-unitaires-launcher-1.0.1.txt` |
| Nouveaux tests unitaires | `low_computer_cles_du_modele` (les 5 clés s'écrivent dans le vrai `mangosd.conf.dist` de mangos-tbc) ; `contrats_acceptes` étendu (cinématiques, signal `SESound.log`) | VALIDÉ | idem |
| Test unitaire instable corrigé | `revocation_coupe_et_refuse` a échoué une fois sur quatre passages complets : la révocation n'est vue par l'invité qu'au ping suivant (3 s) puis à la reconnexion (5 s), 8 à 9 s mesurées contre une attente de 10 s | VALIDÉ après correction du test seul (attente 20 s ; comportement du réseau inchangé) | idem |
| Client de test 2.4.3 | `cargo build --release --offline` (Tests/wowclient) ; événement `can_fly` | VALIDÉ | — |

### Fonctions

| # | Fonction | Commande | Statut | Preuve |
|---|---|---|---|---|
| L1 | Low Computer : clés relevées dans le `mangosd.conf.dist` de mangos-tbc (`MapUpdateInterval`, `GridCleanUpDelay`, `Visibility.Distance.Continents`, `.Instances`, **`.BGArenas`** en plus de Classic) | lecture du modèle + test unitaire | VALIDÉ | `tests-unitaires-launcher-1.0.1.txt` |
| L2 | Low Computer de bout en bout : fichiers générés (200 / 60000 / 60 / 100 / 200), `AiPlayerbot.Enabled = 0`, MariaDB 128M, pont IA non démarré (journal explicite), module de bots désactivé par mangosd (« AI Playerbot is Disabled in aiplayerbot.conf ») ; mode normal : valeurs du modèle, 256M, module initialisé ; arrêts propres | `Tests/Test-LowComputer.ps1` | VALIDÉ (14/14) | `low-computer-serveur.txt` |
| L3 | Mesure (même PC, 2 min après le démarrage) : **Low Computer** prêt en 22 s, mangosd 1 117 Mo, MariaDB 180 Mo, 0,04 cœur ; **normal** (50 bots) prêt en 115 s, mangosd 3 336 Mo, MariaDB 190 Mo, 0,12 cœur | idem | VALIDÉ (mesure) ; la réduction de MariaDB est faible au bout de 2 min (cache encore peu rempli) | idem |
| L4 | Interface : bouton bleu enclenché, mention orange, onglet PlayerBots grisé, accueil « désactivés (Low Computer) », version 1.0.1 | `Tools/Capture-Launcher.ps1` sur la copie de test, `low_computer` à vrai | VALIDÉ (capture) ; infobulle de l'onglet grisé non capturée (survol) | `low-computer-interface.png` |
| L5 | Low Computer sur un vrai PC de 4 Go | — | NON TESTÉ : aucun PC de 4 Go disponible ; le serveur seul occupe 1,3 Go (mangosd + MariaDB), le client 2.4.3 s'y ajoute | — |
| S1 | Premier démarrage patient : échéance de 10 min sans sortie de mangosd, repoussée par toute ligne et par les étapes muettes connues (`LONG_STEPS` : « Building equipment cache », « Building random item cache », relevées dans `RandomItemMgr.cpp`), plafond 3 h | `Tests/Test-Integration.ps1` étape 1 (base neuve, package) | VALIDÉ : étape longue annoncée par le launcher, cache d'équipement construit, monde prêt ; premier démarrage complet en 23 min (deux passages) | `integration-1.0.1.txt` |
| P1 | Signal « écran de connexion prêt » du client 2.4.3 : pas de `Sound.log` ; `Logs\SESound.log` terminé par « End of User Settings Report » **après** l'affichage de l'écran de connexion (écran à la capture de 3-4 s, fichier terminé à 3,4 puis 8,2 s) | `Tests/Measure-LoginScreen.ps1`, trois lancements | VALIDÉ (mesure) | `ecran-connexion-243.txt`, `ecran-connexion-243-essai1.png`, `ecran-connexion-243-essais2-3.png` |
| P2 | Cinématiques : au premier lancement (`movie`/`expansionMovie` absents), logo Blizzard puis film de TBC, **aucun écran de connexion 34 s après le lancement** ; le launcher ne tape donc rien tant que `movie` et `expansionMovie` ne valent pas 0 | idem (essai 1) + test unitaire | VALIDÉ | idem |
| P3 | Profil : mot de passe tapé par le launcher après le signal (constaté par capture : champ rempli, connexion tentée) | `Tests/Test-Profiles.ps1` + capture de la fenêtre | VALIDÉ (saisie) | `profils-client-243-1.0.1-echec-8610.txt`, `client-8610-deconnecte.png` |
| P4 | **Build annoncé par le vrai client** : le `Wow.exe` 2.4.3 fourni (paquet The Geek Crusade, fichier 2.4.3.8606, SHA-1 `fe11fb55…`, identique dans l'installation de l'utilisateur) envoie **8610** dans `AUTH_LOGON_CHALLENGE` (capture par un relais TCP local : `…0204 03a2 21…`) ; realmd répond `00 00 09` (version invalide) et le client affiche « Déconnecté du serveur ». Aucun serveur HomeCraft BC antérieur (0.1.0 officiel, 1.0.0) n'acceptait donc ce client | relais `Tests/AuthProxy.py` + client lancé à la main sur la copie de test | VALIDÉ (cause établie) | `auth-8610-capture.txt` |
| P5 | Correctif : 8610 accepté comme 2.4.3 (`homecraft.patch` : `RealmList.cpp`, `EXPECTED_MANGOSD_CLIENT_BUILD`) ; royaume `realmbuilds = '8606 8610'` (launcher, `Run-World.ps1`) ; client du protocole en build 8610 : authentification, création d'un personnage, entrée en jeu | `Tests/Test-Profiles.ps1` étape 1 (`-Build 8610`, défaut) | VALIDÉ | `profils-client-243-1.0.1.txt` |
| P6 | Profil de bout en bout avec le **vrai client** `Wow.exe` 2.4.3 : lancé par le profil, mot de passe déchiffré (DPAPI) et tapé par le launcher au signal `SESound.log`, **compte authentifié sans saisie humaine** (connexion enregistrée par realmd 7 s après le lancement), `accountName` et personnage préremplis, mot de passe absent de 99 fichiers (ancien E2, BLOQUÉ en 1.0.0) | `Tests/Test-Profiles.ps1` | VALIDÉ (9/9) | `profils-client-243-1.0.1.txt` |
| R1 | Multijoueur inchangé : `nat.rs` identique au Vanilla `78ff950` ; `network.rs` ne diffère que par les adaptations BC (ports 3726/8087/11012, en-tête `HCB1`, champ d'édition) | `diff` | VALIDÉ | — |
| R2 | Test-Network TCP (deux launchers, une machine) | `Tests/Test-Network.ps1` | VALIDÉ | `reseau-tcp-1.0.1.txt` |
| R3 | Test-Network QUIC seul (chemin du perçage de NAT) | `Tests/Test-Network.ps1 -QuicOnly` | VALIDÉ (une seule machine) | `reseau-quic-1.0.1.txt` |
| M1 | `.gm fly on` (vol natif du client 2.4.3 ; correctif `.gm fly` du Vanilla non applicable) : compte MJ 3, le serveur envoie `SMSG_MOVE_SET_CAN_FLY` et « Fly Mode » ; compte de test supprimé ; mot de passe masqué dans le journal | `Tests/Test-GmFly.ps1` | VALIDÉ (premier passage : vol accordé mais motifs du script faux, corrigés, second passage 6/6) | `gm-fly-243.txt` |
| M2 | Correctif Benilla (`UnitDebuff`) | — | NON APPLICABLE (client 1.12) | — |
| K1 | Package portable 1.0.1 sans client : 585 fichiers, 642 Mo, archive 202 Mo ; ni `Wow.exe`, ni MPQ, ni `Server\Data`, ni `UserData`, ni `.conf` générés, aucun mot de passe de base | `Build/New-Package.ps1 -Zip -DataRoot <installation> -ServerBuild <bin\x64_Release>` + contrôle par recherche de fichiers | VALIDÉ ; archive `HomeCraft-Edition-BC-v1.0.1.zip` SHA-256 `4ce1af4582c74e198a36713419efd31c5a3e1fb187951d79301dc065036572ed` | `SHA256SUMS.txt` du package |
| K2 | Aucune dépendance à un runtime Visual C++ installé (89 fichiers) | `Tests/Test-Dependencies.ps1` | VALIDÉ au second passage : le premier a trouvé `VCRUNTIME140.dll` importé par le launcher (corrigé : bibliothèque C statique) | `dependances-package-1.0.1.txt` |
| K3 | Intégration sur base neuve (package 1.0.1) : import des 4 bases, compte MJ 3 + extension TBC vérifiés en base, builds `8606 8610` dans le royaume, 6 comptes / 50 bots créés et connectés, `-p` lu, mot de passe absent du journal ; suppression hors ligne d'un compte sans toucher aux données d'un autre ; bots qui gagnent de l'expérience (22 bots en 5 min) ; démarrage suivant sans reconstruction du cache (0,17 cœur, 3,5 Go) ; suppression puis recréation des bots, aucun orphelin, arrêts propres | `Tests/Test-Integration.ps1` | VALIDÉ (32/32) au second passage ; le premier a trouvé le défaut de suppression (2 ÉCHEC, corrigé) | `integration-1.0.1.txt`, `integration-1.0.1-echec-suppression.txt` |
| K4 | Installation complète depuis le package 1.0.1 (copie vierge `%USERPROFILE%\HomeCraftTestBC`, client de la copie de test) : empreintes SHA256SUMS, datadir, 4 bases et compléments, archive non officielle ignorée, extraction dbc/maps/vmaps/mmaps, Spell.dbc officiel, PlayerBots, monde prêt en 34 min ; arrêt brutal puis redémarrage, arrêt propre, aucun orphelin — non-régression G1 | `Tests/Test-Package.ps1` | VALIDÉ (14/14) | `package-1.0.1.txt` |

### Défauts trouvés et corrigés en 1.0.1

| Défaut | Effet | Correction |
|---|---|---|
| Suppression hors ligne (compte, « Supprimer tous les bots ») : `DELETE … WHERE guid IN (personnages)` sur **toutes** les tables ayant une colonne `guid` | objet 90001 d'un autre personnage et réapparition de la créature 90001 effacés (Test-Integration, étape 2, premier passage : 2 ÉCHEC sur 32 ; `integration-1.0.1-echec-suppression.txt`) ; présent depuis 0.1.0 dans l'installation de l'utilisateur | `delete_characters` du Vanilla 1.0, chaque table par sa vraie colonne de personnage, étendu au schéma TBC (équipes d'arène, banque de guilde) |
| Launcher lié dynamiquement à la bibliothèque C de Visual C++ | `VCRUNTIME140.dll` exigé : le launcher ne démarrait pas sur un Windows neuf sans « Redistributable » (jamais vu sur ce PC, qui l'a) | `+crt-static` (`Launcher/.cargo/config.toml`, comme le Vanilla 0.9.17) |
| Build 8610 du `Wow.exe` repackagé refusé par mangos-tbc (8606 seul) | **le vrai client ne pouvait pas se connecter** (« Déconnecté du serveur ») ; invisible aux tests précédents, faits avec le client du protocole en 8606, et au test des profils 1.0.0, bloqué par le contrat de licence | 8610 accepté (core, royaume) ; client du protocole testable en 8610 |
| `Test-Profiles` 2c lisait `Config.wtf` après la fermeture du client | le client réécrit `Config.wtf` en quittant et omet `lastCharacterIndex` quand il vaut 0 (valeur par défaut) : faux échec | constaté, sans effet sur le jeu ; à lire tant que le client tourne |
| `Tools\Scripts\Common.ps1` du package cherchait la racine dans `Tools\` | scripts d'exploitation livrés inutilisables (Start-MariaDB, Init-Database…) | recherche du premier parent contenant `Server\` (comme le Vanilla) |
| `New-Package.ps1` lisait tout dans le dossier du script | impossible de construire depuis un worktree (pas de `Server\`) ; risque de livrer un build officiel | `-DataRoot` ; refus d'un `mangosd.exe` sans les options HomeCraft |
| `LICENCES\SOURCES.md` du package | annonçait encore le build officiel « livré tel quel » | core compilé, correctifs, Boost et zlib décrits |
| `Test-Package.ps1` | client attendu dans `<projet>\Client` ; launcher lancé sans racine forcée (cause de l'incident du 2026-11-01) | `-ClientDir` ; `HOMECRAFT_BC_ROOT` forcé |
| LISEZMOI du package | ni multijoueur, ni profils, ni IA ; « démarrages suivants en moins d'une minute » (115 s mesurées avec les bots) | sections 1.0 et 1.0.1, durées mesurées |
| Attente du monde | 3 h quoi qu'il arrive, même serveur bloqué | 10 min sans sortie, étapes longues connues tolérées, plafond 3 h |
| Profils | délai fixe de 8 s ; mot de passe tapé pendant les cinématiques au premier lancement | signal `SESound.log` + 3 s, secours 30 s ; rien tant que les cinématiques n'ont pas été vues |

### Non fait en 1.0.1

- `Tests/Test-Phase5.ps1` (sauvegarde, restauration, réparation, réimport) : il opère sur l'installation du dépôt, c'est-à-dire
  l'installation de l'utilisateur ; non lancé (NON TESTÉ en 1.0.1). Non-régression couverte en partie par Test-Package et
  Test-Integration.
- D2r (vrai modèle de langage) : toujours BLOQUÉ (aucun fournisseur réel).
- Traversée d'une box réelle (C8) : toujours NON TESTÉ (une seule machine).

### Installation 1.0.1 dans l'installation de l'utilisateur (2026-12-13, avec son accord, après les tests)

- Launcher 1.0.1 signé (`75b8f0d4…`) et `mangosd.exe` / `realmd.exe` / extracteurs recompilés (`80eb02f4…`) copiés, empreintes
  vérifiées ; launcher 1.0.0 et serveur 1.0.0 (`a2994a6e…`) conservés dans `Build\tmp\sauvegarde-1.0.0`.
- `Build\files-manifest.json` régénéré (931 fichiers ; le chemin `Launcher\target\release\…` est absent de ce dossier).
- Démarrage de contrôle `--start` : **NON FAIT** — MariaDB n'a pas pu ouvrir le port 3317, déjà occupé par une autre
  MariaDB étrangère à HomeCraft (`H:\Wilds Star\Server\Database\mariadb\bin\mariadbd.exe`, lancée à 17:28:55), qui n'a pas
  été arrêtée. Aucun service de l'installation n'a démarré ; la base de l'utilisateur n'a pas été modifiée. Le journal de
  MariaDB signale une récupération après un arrêt non propre antérieur (rejouée sans erreur avant l'échec du port).
- Le défaut de suppression (comptes, bots) était présent dans le launcher 1.0.0 de l'utilisateur : si des comptes ou les
  bots y ont été supprimés, des objets d'autres personnages ou des réapparitions de créatures ont pu être effacés.
