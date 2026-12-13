# HomeCraft Edition BC 1.0.0 — validation de l'implémentation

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
| E2 | profil : mot de passe tapé dans la fenêtre du client, compte authentifié sans saisie humaine | idem | BLOQUÉ : le client de la copie de test s'ouvre sur le **contrat de licence** de Blizzard, jamais accepté dans ce client ; le launcher et les tests ne l'acceptent jamais à la place de l'utilisateur. Constaté par capture de la fenêtre du jeu. Comportement vérifié à la place : **mot de passe NON saisi** tant que `readEULA`/`readTOS` ne valent pas 1, journal explicite, aucune connexion (VALIDÉ) | idem |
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
2. E2 : l'utilisateur accepte une fois le contrat de licence dans son client, puis `Tests\Test-Profiles.ps1`.
3. D2r : `Tests\Test-AI.ps1` avec LM Studio et un modèle chargé.
4. G1 : `Tests\Test-Phase5.ps1` et `Test-Package.ps1` sur le package 1.0.0.

## Installation dans l'installation de l'utilisateur (2026-11-01, avec son accord)

- Serveur compilé installé dans `Server\mangos-tbc` ; serveur officiel et launcher 0.1.0 conservés dans `Build\tmp\sauvegarde-0.1.0`.
- Launcher 1.0.0 signé (certificat auto-signé HomeCraft, horodatage DigiCert) et déployé ; `Build\files-manifest.json` régénéré (932 fichiers).
- Compte de test `AITESTWLU` supprimé (`--do accdel`, 0 personnage).
- Sauvegarde `sauvegarde-20261101-212120.zip` ; `mariadb-check` : 95 tables de `tbcrealmd` et `tbccharacters` saines (la table `account`, marquée endommagée par l'arrêt brutal, a été réparée par la récupération automatique de MariaDB).
- Démarrage de contrôle `--start` : VALIDÉ (monde prêt, PlayerBots initialisés avec la configuration lue par `-p`, arrêt propre, aucun processus restant).
- Défaut cosmétique : la bannière du mangosd installé affiche le commit du dépôt HomeCraft (`6d83461`) ; corrigé dans `Build-Cmangos.ps1` (`GIT_CEILING_DIRECTORIES`), effectif à la prochaine compilation.
