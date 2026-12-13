# HomeCraft Edition WoTLK 1.0 — rapport de validation

Portage des fonctions de HomeCraft Edition Vanilla 1.0 (cahier des charges : `../HomeCraft/Documentation/12-Portage-Fonctions-1.0.md`).
Branche `claude/wotlk-1.0` (base `HomeCraft-WoTLK`). Dernière mise à jour : 2026-11-01.

Statuts : **VALIDÉ** (exécuté, preuve conservée) · **ÉCHEC** (exécuté, résultat faux) · **PARTIEL** (une partie exécutée) ·
**NON TESTÉ** (écrit, pas exécuté) · **BLOQUÉ** (ne peut pas être exécuté sans une condition extérieure, indiquée).
Écrit ≠ compilé ≠ testé ≠ opérationnel : chaque ligne dit jusqu'où elle est allée.

Environnement des tests : copie isolée `%USERPROFILE%\HomeCraftTests\wotlk` créée par `Tests\New-TestCopy.ps1` (binaires et
base copiés, données du client en jonctions en lecture seule ; ni le client ni `UserData` de l'utilisateur ne sont touchés).

## 0. Version 1.0.1 (2026-12-13) : apports de Vanilla 1.0.1 et 1.0.2 (section 9 du cahier)

| Fonction | Statut | Commande | Preuve |
|---|---|---|---|
| Launcher 1.0.1 (CRT liée statiquement) | **compilé** ; 27/27 tests unitaires (dont 3 nouveaux : Low Computer coupe puis rétablit les bots, respecte un module déjà coupé, clés présentes dans le `worldserver.conf.dist` du cœur) | `cargo test --release --offline` | `docs/preuves/tests-unitaires-launcher-1.0.1.txt` |
| Low Computer (serveur allégé, bots coupés, MySQL 128 Mo, pont IA arrêté, journal) | **VALIDÉ** 10/10 ; mesuré 3 min après le démarrage : worldserver 4 057 → 2 247 Mo, MySQL 1 045 → 405 Mo, monde prêt 117 → 43 s (40 bots en mode normal, 0 en Low Computer) | `Tests\Test-LowComputer.ps1` (copie isolée) | `docs/preuves/test-lowcomputer-1.0.1.txt` |
| Onglet PlayerBots grisé avec infobulle, bouton à bascule sur l'accueil | **écrit, compilé** ; non vérifié à l'écran | — | — |
| Premier démarrage patient (`server::LONG_STEPS`, échéance repoussée jusqu'à 1 h, message d'accueil) | **PARTIEL** : liste remplie d'après la mesure d'un premier démarrage sur base neuve (plus long silence 66 s après « No guilds found… », chargement de mod-playerbots ; monde prêt en 393 s) ; l'échéance n'a pas eu à être repoussée sur ce PC (attente de base 20 min), le prolongement et le message d'accueil ne sont donc **pas exercés** | `Tests\Test-Integration.ps1` (étape 1, écarts de la console) | `docs/preuves/test-integration-1.0.1.txt` |
| Profils avec le vrai client 3.3.5a (wowdecomp x64, miroir) : compte prérempli, personnage présélectionné, mot de passe tapé quand l'écran de connexion est prêt, authentification côté serveur | **VALIDÉ** 6/6 (2026-12-13 19:10-19:12) : client lancé 19:12:13, « Game Sound is ready » 19:12:15.5, connexion commencée 19:12:19 (signal + 3 s, pas le délai de secours de 30 s) ; `last_login` mis à jour ; écran de sélection du personnage atteint ; mot de passe absent de 125 fichiers ; le client annonce bien `3.3.5 (12340)` | `Tests\Test-Profiles.ps1 -ClientSource <client>` (copie isolée) | `docs/preuves/test-profiles-1.0.1.txt` |
| Profils : mot de passe tapé quand l'écran de connexion est prêt (détail de la mise en œuvre) | **VALIDÉ** (ligne ci-dessus) ; signal relevé sur le vrai client wowdecomp 12340 (`Logs\SESound.log` « Game Sound is ready », `Logs\GlueXML.log` 10 ms après ; le client 3.3.5a n'écrit pas de `Sound.log`) ; non testé avec le client | `Tests\Test-Profiles.ps1 -ClientSource <client>` | — |
| Multijoueur inchangé depuis 1.0.0 (`network.rs`, `nat.rs`, `profiles.rs` identiques à Vanilla HEAD hors adaptations ; aucun commit Vanilla sur ces fichiers après 9ce3938) ; **port passé à 11011** (11012 = BC) | **VALIDÉ** 8/8 (TCP) et 9/9 (QUIC seul), sur une machine | `Tests\Test-Network.ps1`, `-QuicOnly` | `docs/preuves/test-network-1.0.1.txt`, `test-network-quic-1.0.1.txt` |
| `.gm fly` en 3.3.5 | **VALIDÉ** avec le client de test du protocole (compte MJ niveau 3 : `.gm fly on` → `SMSG_MOVE_SET_CAN_FLY`) ; non vérifié avec le vrai client | `Tests\Test-Integration.ps1` | `docs/preuves/test-integration-1.0.1.txt` |
| Version portable sans client (`Build\New-Package.ps1`) | **VALIDÉ** (construction) : 464 fichiers, 888 Mo ; garde-fou : ni client, ni `Server\Data`, ni `UserData`, ni `.conf` générés ; aucun secret dans les `.conf.dist` | `Build\New-Package.ps1 -Install <installation> -CoreBin <bin du cœur 1.0>` | `docs/preuves/package-1.0.1.txt` |
| Aucune dépendance au runtime Visual C++ installé | **VALIDÉ** 73 fichiers, après correction (premier passage : 120 dépendances manquantes pour MySQL et AzerothCore, puis le launcher) | `Tests\Test-Dependencies.ps1` | `docs/preuves/test-dependencies-1.0.1.txt` |
| Multisession et absence de 17 min sans expulsion (cœur 1.0) | **VALIDÉ** 10/10 : 4 sessions, 5ᵉ refusée (code 7) sans couper les autres, reconnexion après coupure brutale, sauvegarde, déconnexion « absent » refusée, 17 min sans expulsion | `Tests\Test-Multisession.ps1 -Afk` (copie isolée) | `docs/preuves/test-multisession-afk-1.0.1.txt` |
| Intégration de bout en bout sur base neuve (package copié) | **ÉCHEC** au premier passage (2026-12-13 17:58), trois défauts du produit et deux du script trouvés et corrigés : (1) aucun bot sur base neuve (`playerbots_names` vide) ; (2) fermeture forcée : serveurs restés en marche, démarrage suivant refusé (port 3725) ; (3) suppression hors ligne d'un compte effaçant des données d'autres joueurs (signalé par la session BC) ; script : faux positif « mot de passe dans les journaux » (`Select-String -Quiet` sur plusieurs fichiers) et `.gm fly on` découpé par `Start-Process`. Second passage : voir ligne suivante | `Tests\Test-Integration.ps1` | `docs/preuves/test-integration-1.0.1-echec1.txt` |
| Intégration de bout en bout sur base neuve, après corrections | **VALIDÉ** 33/33 (2026-12-13 18:47-19:06) : premier démarrage 393 s, 54 comptes de bots et 40 en ligne, `.gm fly on` autorise le vol (`SMSG_MOVE_SET_CAN_FLY` reçu par le client de test), suppression hors ligne sans toucher aux données d'autres joueurs, bots qui progressent (expérience 21 607 → 32 461 en 5 min), redémarrage après fermeture forcée (serveur resté en marche arrêté, MySQL reprise en main), suppression puis recréation des bots (540 personnages), aucun mot de passe ni ERREUR dans les journaux | `Tests\Test-Integration.ps1` (copie du package dans `%USERPROFILE%\HomeCraftTests\wotlk-integration`) | `docs/preuves/test-integration-1.0.1.txt` |
| Incident de test (2026-12-13 17:40-17:55) | un premier lancement a démarré l'installation de l'utilisateur (variable `HOMECRAFT_WOTLK_ROOT` héritée par le launcher de la copie) et y a créé un compte de test ; arrêté proprement, compte supprimé avec l'accord de l'utilisateur après sauvegarde ; le script retire désormais la variable et s'arrête si le launcher n'écrit pas dans la copie | — | — |

## 1. Ce qui est compilé

| Élément | État | Commande | Preuve |
|---|---|---|---|
| Launcher 1.0.0 (Rust, hors ligne, crates du cache local) | **compilé** (0 erreur, 23 avertissements de code mort) | `cargo build --release --offline` (Launcher) | binaire `Launcher\target\release\homecraft-wotlk-launcher.exe` |
| Client de test 3.3.5a `Tests\wowclient` | **compilé** (0 avertissement) | `cargo build --release --offline` (Tests\wowclient) | `hc-wowclient.exe` |
| Correctif cœur `Build\azerothcore-patches\homecraft.patch` (6 fichiers, +113/−21) | **compilé** (0 erreur, 0 avertissement dans les fichiers modifiés) ; s'applique sur `homecraft-playerbots` | `git apply --check` (code 0) ; `Build\Build-Core.ps1 -SourceDir … -Junction C:\hc10 -Configure` (21 min) | `docs/preuves/compilation-coeur-1.0.txt` ; worktree `Build\src\sylvaniacore-wotlk-1.0`, branche `homecraft-1.0` (non commitée) |
| Correctif module `Build\azerothcore-patches\playerbots-llm.patch` (4 fichiers, +476) | **compilé** (même compilation) ; s'applique | idem | idem |

Compilation autorisée par l'utilisateur le 2026-11-01 (build séparé `C:\hc10\b`, l'arbre `C:\hc` et `Server\acore` de l'utilisateur intacts) ; binaires installés dans la copie isolée seulement.

## 2. Tests automatiques

| Test | Statut | Commande | Preuve |
|---|---|---|---|
| Tests unitaires du launcher (24) : DPAPI, profils (mot de passe jamais en clair, arguments), i18n (mêmes entrées FR/EN), catalogue traduit, pont IA (nettoyage, intentions, consignes), réseau (tunnel Noise 200 Ko, clé fausse, révocation, expiration, type inconnu, en-tête invalide, port occupé, code de réponse signé, chemin QUIC complet), NAT (STUN, HMAC RFC 4231, tuyau QUIC, empreinte fausse), console sans mot de passe, modules traduits | **VALIDÉ** 24/24 | `cargo test --release --offline` | `docs/preuves/tests-unitaires-launcher.txt` |
| Client de test : ARC4-drop1024 (RFC 6229) et HMAC-SHA1 (RFC 2202) | **VALIDÉ** 2/2 | `cargo test --release --offline` (Tests\wowclient) | `docs/preuves/tests-unitaires-wowclient.txt` |
| Démarrage/arrêt du launcher 1.0, ports 3316/3725/8086, écoute 127.0.0.1 seulement, arrêt propre (saveall), options HomeCraft.* et clés du pont écrites | **VALIDÉ** 18/18 (cœur actuel) | `Tests\Test-Launcher.ps1` dans la copie | `docs/preuves/test-launcher-1.0.txt` |
| Client de test de bout en bout (SRP6 12340, liste des royaumes, session chiffrée ARC4, création et entrée en jeu, messages du serveur, déconnexion) | **VALIDÉ** après correction : premier essai refusé au défi (code 9, `acore_auth.build_info` vide dans la base du royaume) ; avec `server::ensure_realm` corrigé, le client s'authentifie, crée son personnage, entre en jeu et se déconnecte proprement (à travers le tunnel multijoueur, ligne suivante) | `Tests\Test-Network.ps1` | `docs/preuves/client-test-build-info-vide.txt`, `docs/preuves/test-network.txt` |
| Multisession, contrôle sur l'ancien cœur avec les mêmes options écrites (la 2e session expulse la 1re ; déconnexion en AFK acceptée) : preuve que le test mesure bien l'effet du correctif | **VALIDÉ** 6/6 (premier passage interrompu par le garde-fou : un launcher BC d'une autre session tournait) | `Tests\Test-Multisession.ps1 -UnpatchedControl` (worldserver d'avant 1.0) | `docs/preuves/test-multisession-controle.txt` |
| Multisession avec correctif (2 puis 4 sessions du même compte, 5e refusée sans couper les 4 autres, coupure brutale et reprise du personnage, sauvegarde et temps de jeu, déconnexion en AFK refusée) | **VALIDÉ** 9/9 (cœur 1.0) — limite relevée : la 5e session est fermée sans que le client reçoive `AUTH_ALREADY_ONLINE` (le socket est fermé avant l'envoi ; un vrai client affiche « déconnecté ») | `Tests\Test-Multisession.ps1` | `docs/preuves/test-multisession.txt` |
| Multijoueur de bout en bout (hôte + invité sur ce PC, client de test à travers le tunnel, rejet d'une connexion quelconque, secrets absents des journaux, fermeture) | **VALIDÉ** 8/8 (cœur actuel ; TCP direct) | `Tests\Test-Network.ps1` | `docs/preuves/test-network.txt` |
| Multijoueur par la seule liaison QUIC (chemin du perçage de NAT ; STUN public interrogé) | **VALIDÉ** 9/9 (sur une machine) | `Tests\Test-Network.ps1 -QuicOnly` | `docs/preuves/test-network-quic.txt` |
| Pont IA de bout en bout (LM Studio, chuchotement à un bot, repli, clé absente) | **NON TESTÉ** (cœur compilé avec `playerbots-llm.patch` ; test écrit ; pas de fenêtre sans launcher HomeCraft : une autre session teste l'édition BC et relance son launcher toutes les quelques minutes ; LM Studio et le modèle `openai/gpt-oss-20b` sont présents, serveur à démarrer) | `Tests\Test-AI.ps1` | — |
| Profils avec le vrai client 3.3.5a (wowdecomp) : compte, personnage, mot de passe tapé, authentification côté serveur | **VALIDÉ** en 1.0.1 (voir §0, `docs/preuves/test-profiles-1.0.1.txt`) | `Tests\Test-Profiles.ps1 -ClientSource <client>` | — |

## 3. Fonctions du cahier des charges

| # | Fonction | Statut | Détail |
|---|---|---|---|
| 1 | Secrets DPAPI (`secret.rs`, entropie « HomeCraft Edition WoTLK / secret local v1 ») | **VALIDÉ** (unitaire) | aller-retour, masquage |
| 2 | Multijoueur intégré (Noise/TCP, invitations HC2 révocables, UPnP, STUN/QUIC, code HCR) | **PARTIEL** | modules validés par 13 tests unitaires (10 réseau, 3 NAT) ; **bout en bout validé sur une machine** (deux launchers, client 3.3.5a de test à travers la liaison, `Test-Network` 8/8) ; chemin QUIC validé de bout en bout (`-QuicOnly` 9/9) ; non testés : UPnP réel (désactivé dans le test), traversée de deux box réelles (comme en Vanilla) |
| 2b | HermesProxy de l'invité vers les redirections locales | **NON TESTÉ** | étude : HermesProxy est lancé avec `ServerAddress=127.0.0.1`, `ServerPort=3725` ; chez l'invité ce sont les redirections du launcher, le royaume annonce 127.0.0.1:8086, autre redirection : même mécanisme que le client 3.3.5a. Conflit identifié et corrigé : port d'instance par défaut de HermesProxy 8086 = port du monde → `--set InstancePort=8096` (**nom de clé à vérifier** sur la version de HermesProxy qui sera figée ; HermesProxy n'est pas installé sur ce poste) |
| 3 | Multiboxing (sessions multiples, maximum réglable, session en trop refusée sans couper les autres) | **VALIDÉ** (protocole réel, client de test) ; non vérifié avec plusieurs vrais clients 3.3.5a à l'écran | `WorldSessionMgr` en multimap, `AddSession_` sans expulsion, refus `AUTH_ALREADY_ONLINE` au-delà de `HomeCraft.MaxSessionsPerAccount`, sessions hors ligne multiples, reprise par GUID du personnage, refus d'un personnage déjà en jeu ou d'un second chargement simultané sur le compte. Les callbacks asynchrones d'AzerothCore sont liées à la session : pas d'équivalent de `FindSessionForCallback` nécessaire |
| 3b | Pas d'expulsion AFK (`HomeCraft.DisableAfkKick`) | **VALIDÉ** (1.0.1 : absence de 17 min sans expulsion, `docs/preuves/test-multisession-afk-1.0.1.txt`) — historique : refus de la demande de déconnexion d'un personnage AFK validé (reason=2, personnage resté en jeu) ; contrôle sur l'ancien cœur validé (déconnexion acceptée, reason=0) ; absence de 17 min **NON TESTÉE** (`Test-Multisession -Afk` refusé deux fois par le garde-fou : launcher BC d'une autre session) ; que le vrai client 3.3.5a envoie bien cette demande après inactivité est une hypothèse documentée, non observée | AzerothCore n'expulse pas côté serveur ; c'est le client qui demande la déconnexion : refusée tant que le personnage est AFK (logique de `PreventAFKLogout = 2`), message au joueur |
| 4 | Profils (DPAPI, préremplissage, un client par profil) | **PARTIEL** | modèle et chiffrement validés (unitaire) ; préremplissage 3.3.5a écrit : `SET accountName` et `SET lastCharacterIndex` (CVars vérifiées dans les sources de wowdecomp, `Client_CVar.cpp`), mot de passe tapé par `PostMessageW(WM_CHAR)` dans la fenêtre du jeu (dernier recours documenté) ; 3.4.3 écrit, non vérifiable ici |
| 5 | Plusieurs clients suivis (un par profil, JOUER possible pendant le jeu) | **écrit, compilé, non testé en exécution** | `GameProc`, suivi de WowClassic.exe pour le 3.4.3 |
| 6 | Pont IA (7 fournisseurs, clé chiffrée, liste blanche, repli) | **PARTIEL** | pont validé (unitaire) ; mod-playerbots **n'avait aucune interface LLM** (vérifié sur les versions d'avril et d'octobre 2026) : `PlayerbotHomeCraftLLM` ajoutée (HTTP vers 127.0.0.1 seulement, fil séparé, résultat appliqué dans la mise à jour du bot, intention à 60 m avec les droits du joueur, repli 60 s), compilée |
| 7 | Langue FR/EN | **VALIDÉ** | mécanisme et textes complets, vérifiés par test : catalogue (`memes_entrees`), réglages (`toutes_les_cles_traduites`), 24 modules (`modules_traduits`), aide-mémoire des bots et nouveaux écrans bilingues ; journaux techniques en français comme en Vanilla ; affichage anglais vérifié à l’écran : visite `--screenshots` des 10 onglets avec `language: en` (installation vide `HomeCraftTests\wotlk-ecran`, aucun service démarré), captures `docs/preuves/interface-anglaise-parametres.png` et `-multijoueur.png` |
| 8 | Manuel complet avec schémas | **écrit** | `Documentation/Manuel-Utilisateur.md` (30 sections), 8 schémas SVG adaptés (`Documentation/images/manuel/`) ; pas de captures d'écran de l'interface 1.0 |
| 9 | Commandes MJ | **VALIDÉ** (généré) | `Documentation/Commandes-GM.md` : 699 commandes de `acore_world.command` (base livrée), `Build/doc-tools/New-GmCommandList.ps1` |
| 10 | Client de test du protocole 3.3.5a (chiffrement d'en-tête ARC4) | **VALIDÉ** | vecteurs cryptographiques ; de bout en bout face au vrai worldserver (Test-Network) |

## 4. Défauts trouvés en chemin (corrigés dans cette branche)

- **`acore_auth.build_info` vide** : aucun client 3.3.5a ne pouvait s'authentifier (code 9). Corrigé : `INSERT IGNORE` de la ligne 12340
  d'AzerothCore avant chaque démarrage d'authserver.
- **Mots de passe des comptes dans `Logs/launcher.log`** : `console()` journalisait `account create <nom> <mdp>` en clair. Corrigé :
  `<masqué>` (test `console_sans_mot_de_passe`). Le journal principal de l'utilisateur n'en contenait aucun ; `Logs/server/console.in`
  (script de développement `Run-World.ps1`) en contient, comme déjà signalé dans `03-Phase2-Serveur-local.md`.
- **Port MySQL 3306 occupé par un MariaDB du système** : passage aux ports 3316/3725/8086 propres à l'édition.
- Garde-fou des tests : `authserver`/`worldserver` de RappelzCore (autre projet) le bloquaient à tort ; il vérifie désormais le
  chemin des processus et tous les launchers HomeCraft (Vanilla, BC, WoTLK).

## 5. Reste à faire avant la 1.0.0

1. ~~`Test-Multisession -Afk`~~ et ~~`Test-Profiles`~~ : validés en 1.0.1 (§0). Reste `Test-AI` (démarrer LM Studio :
   `lms server start`, `lms load openai/gpt-oss-20b` ; ~15 min), `Test-Profiles -ClientSource <client 3.3.5a>` (le jeu
   s'ouvre à l'écran), rejouer `Test-Launcher` et `Test-Phase5` avec le launcher final.
2. Installer le cœur 1.0 dans l'installation de l'utilisateur (`Server\acore`) : à décider par l'utilisateur
   (binaires dans `C:\hc10\b\bin\RelWithDebInfo`, ou recompiler `C:\hc` après avoir appliqué les deux correctifs).
3. Figer HermesProxy (téléchargement à autoriser) et vérifier `InstancePort` et le préremplissage 3.4.3.
4. Signature, manifeste des fichiers, commit de la branche et passage de « en cours de validation » à 1.0.0.