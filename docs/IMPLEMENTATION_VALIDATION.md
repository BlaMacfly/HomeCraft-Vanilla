# HomeCraft Edition WoTLK 1.0 — rapport de validation

Portage des fonctions de HomeCraft Edition Vanilla 1.0 (cahier des charges : `../HomeCraft/Documentation/12-Portage-Fonctions-1.0.md`).
Branche `claude/wotlk-1.0` (base `HomeCraft-WoTLK`). Dernière mise à jour : 2026-11-01.

Statuts : **VALIDÉ** (exécuté, preuve conservée) · **ÉCHEC** (exécuté, résultat faux) · **PARTIEL** (une partie exécutée) ·
**NON TESTÉ** (écrit, pas exécuté) · **BLOQUÉ** (ne peut pas être exécuté sans une condition extérieure, indiquée).
Écrit ≠ compilé ≠ testé ≠ opérationnel : chaque ligne dit jusqu'où elle est allée.

Environnement des tests : copie isolée `%USERPROFILE%\HomeCraftTests\wotlk` créée par `Tests\New-TestCopy.ps1` (binaires et
base copiés, données du client en jonctions en lecture seule ; ni le client ni `UserData` de l'utilisateur ne sont touchés).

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
| Profils avec le vrai client 3.3.5a (wowdecomp) : compte, personnage, mot de passe tapé, authentification côté serveur | **NON TESTÉ** (écrit ; même raison ; ouvre le jeu à l'écran pendant le test) | `Tests\Test-Profiles.ps1 -ClientSource <client>` | — |

## 3. Fonctions du cahier des charges

| # | Fonction | Statut | Détail |
|---|---|---|---|
| 1 | Secrets DPAPI (`secret.rs`, entropie « HomeCraft Edition WoTLK / secret local v1 ») | **VALIDÉ** (unitaire) | aller-retour, masquage |
| 2 | Multijoueur intégré (Noise/TCP, invitations HC2 révocables, UPnP, STUN/QUIC, code HCR) | **PARTIEL** | modules validés par 13 tests unitaires (10 réseau, 3 NAT) ; **bout en bout validé sur une machine** (deux launchers, client 3.3.5a de test à travers la liaison, `Test-Network` 8/8) ; chemin QUIC validé de bout en bout (`-QuicOnly` 9/9) ; non testés : UPnP réel (désactivé dans le test), traversée de deux box réelles (comme en Vanilla) |
| 2b | HermesProxy de l'invité vers les redirections locales | **NON TESTÉ** | étude : HermesProxy est lancé avec `ServerAddress=127.0.0.1`, `ServerPort=3725` ; chez l'invité ce sont les redirections du launcher, le royaume annonce 127.0.0.1:8086, autre redirection : même mécanisme que le client 3.3.5a. Conflit identifié et corrigé : port d'instance par défaut de HermesProxy 8086 = port du monde → `--set InstancePort=8096` (**nom de clé à vérifier** sur la version de HermesProxy qui sera figée ; HermesProxy n'est pas installé sur ce poste) |
| 3 | Multiboxing (sessions multiples, maximum réglable, session en trop refusée sans couper les autres) | **VALIDÉ** (protocole réel, client de test) ; non vérifié avec plusieurs vrais clients 3.3.5a à l'écran | `WorldSessionMgr` en multimap, `AddSession_` sans expulsion, refus `AUTH_ALREADY_ONLINE` au-delà de `HomeCraft.MaxSessionsPerAccount`, sessions hors ligne multiples, reprise par GUID du personnage, refus d'un personnage déjà en jeu ou d'un second chargement simultané sur le compte. Les callbacks asynchrones d'AzerothCore sont liées à la session : pas d'équivalent de `FindSessionForCallback` nécessaire |
| 3b | Pas d'expulsion AFK (`HomeCraft.DisableAfkKick`) | **PARTIEL** : refus de la demande de déconnexion d'un personnage AFK validé (reason=2, personnage resté en jeu) ; contrôle sur l'ancien cœur validé (déconnexion acceptée, reason=0) ; absence de 17 min **NON TESTÉE** (`Test-Multisession -Afk` refusé deux fois par le garde-fou : launcher BC d'une autre session) ; que le vrai client 3.3.5a envoie bien cette demande après inactivité est une hypothèse documentée, non observée | AzerothCore n'expulse pas côté serveur ; c'est le client qui demande la déconnexion : refusée tant que le personnage est AFK (logique de `PreventAFKLogout = 2`), message au joueur |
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

1. Dans une fenêtre sans aucun launcher HomeCraft : `Test-Multisession -Afk` (~30 min), `Test-AI` (démarrer LM Studio :
   `lms server start`, `lms load openai/gpt-oss-20b` ; ~15 min), `Test-Profiles -ClientSource <client 3.3.5a>` (le jeu
   s'ouvre à l'écran), rejouer `Test-Launcher` et `Test-Phase5` avec le launcher final.
2. Installer le cœur 1.0 dans l'installation de l'utilisateur (`Server\acore`) : à décider par l'utilisateur
   (binaires dans `C:\hc10\b\bin\RelWithDebInfo`, ou recompiler `C:\hc` après avoir appliqué les deux correctifs).
3. Figer HermesProxy (téléchargement à autoriser) et vérifier `InstancePort` et le préremplissage 3.4.3.
4. Signature, manifeste des fichiers, commit de la branche et passage de « en cours de validation » à 1.0.0.