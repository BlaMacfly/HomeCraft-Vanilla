# Correctif 1.0.3 — le monde ne démarrait pas sur une installation neuve de la 1.0.2 (2026-12-30)

## 1. Signalement

Un utilisateur, installation `C:\Users\…\Desktop\HomeCraft-Edition-WoTLK-v1.0.2`, à chaque lancement :
« Chargement du monde : le serveur de jeu ne répond pas dans le délai imparti », malgré un nouveau téléchargement, la
réinstallation des composants et le réimport de la base monde. Son journal :

```
18:40:35 authserver opérationnel sur 127.0.0.1:3725
18:40:36 ERREUR chargement du monde : le serveur de jeu ne répond pas dans le délai imparti
18:40:36 authserver arrêté
18:40:37 MySQL arrêtée
18:40:37 [worldserver!] >> Directory "C:/hc10/modules/mod-playerbots/data/sql/playerbots/base/" not exist
18:40:37 [worldserver!] Could not populate the Playerbots database, see log for details.
```

L'erreur tombe **une seconde** après l'authserver : worldserver ne s'est pas bloqué, il s'est arrêté.

## 2. Cause (vérifiée dans le code et reproduite)

1. **La base `acore_playerbots` n'est pas livrée** : `MySql::import_dumps` la crée vide (« aucun dump, la base sera
   remplie par le serveur »). Le package 1.0.2 ne contenait aucun SQL de cette base.
2. **Le serveur la remplit depuis les sources du cœur.** `DBUpdater<Playerbots>::Populate` (src/server/database/Updater/
   DBUpdater.cpp) lit `<SourceDirectory>/modules/mod-playerbots/data/sql/playerbots/base/`. Le launcher écrivait
   `SourceDirectory = ""` hors poste de développement ; vide, `BuiltInConfig::GetSourceDirectory` prend le chemin des
   sources **compilé dans le binaire** : `C:/hc10` (jonction du poste de build). Absent chez l'utilisateur : « Could not
   populate the Playerbots database », `DatabaseLoader::Load` échoue, worldserver se termine (code 1).
3. **Le réglage censé l'empêcher était écrasé.** Le launcher écrivait `Playerbots.Updates.EnableDatabases = 0` à la fin
   de `worldserver.conf` ; mod-playerbots le lit (Playerbots.cpp, défaut vrai) après le chargement de `playerbots.conf`,
   dont le modèle porte `= 1` : la valeur 1 l'emportait.
4. **Invisible sur le poste de développement** : `core_source_dir()` détectait d'office `Build/src/sylvaniacore-wotlk`
   ou `C:\hc`, et `C:\hc10` existe ; la base s'y remplissait toujours. Tous les tests passaient.
5. **Message trompeur** : la boucle d'attente du monde (orchestrator.rs) appelle `wait_ready` par tranches de 500 ms ;
   quand le processus était mort, elle affichait le texte « délai imparti » de la dernière tranche. Les lignes de la
   console n'étaient écrites dans le journal qu'après l'erreur.

Hors cause : le chemin de travail, les arguments (`-c` via la racine courte), le PID, MySQL et authserver étaient
corrects ; leur arrêt après l'échec est normal (worldserver était déjà arrêté). Les tables PlayerBots de la base monde
(`charsections_dbc`, `emotetextsound_dbc`, `playerbots_rpg_races`) sont dans le dump ; les noms des bots
(`acore_characters`) sont livrés dans `Server/Database/custom`.

## 3. Corrections

| Fichier | Modification |
|---|---|
| `Build/New-Package.ps1` | livre `Server/Database/source/modules/mod-playerbots/data/sql/playerbots/{base,updates,custom,archive}` (29 + 20 fichiers) ; échoue si moins de 20 fichiers de base |
| `Launcher/src/paths.rs` | `core_source_dir()` sur déclaration explicite seulement (`HOMECRAFT_WOTLK_CORE_SOURCE`) ; `bundled_sql_source()`, `sql_source()`, `playerbots_base_sql()`, `playerbots_sql_available()` |
| `Launcher/src/server.rs` | `SourceDirectory` jamais vide (arbre livré via la racine sans espace, ou sources déclarées) ; updater sur `acore_playerbots` seulement hors développement (`Updates.EnableDatabases` du cœur = 0) ; `Playerbots.Updates.EnableDatabases` écrit dans **playerbots.conf** ; `WorldServer::failure_report` (arrêt et code de sortie ou chargement inachevé, cause reconnue, 15 dernières lignes) ; `diagnose_world_console` (fichiers SQL absents ou fichier en échec, mise à jour échouée, schéma, connexion MySQL, DBC, cartes, port) ; tests unitaires |
| `Launcher/src/orchestrator.rs` | contrôle avant lancement : base PlayerBots vide sans fichiers d'installation → message clair, worldserver non lancé ; boucle d'attente : rapport détaillé, console vidée dans le journal avant l'erreur |
| `Launcher/src/db.rs` | `table_count` |
| `Launcher/Cargo.toml`, `CHANGELOG.md`, `CLAUDE.md` | version 1.0.3 ; historique ; règles (base PlayerBots, sources déclarées, tests avec jonctions masquées) |

Mise à niveau : installer la 1.0.3 par-dessus la 1.0.2 suffit (UserData conservé) ; la base vide est remplie au
démarrage suivant.

## 4. Tests réellement exécutés (2026-12-30, jonctions `C:\hc` et `C:\hc10` masquées pendant les tests)

Installations de test dans `%USERPROFILE%\HomeCraftTests\` (chemins avec espaces), données du client en jonction vers
`Server/Data` du projet ; aucun launcher de l'utilisateur ouvert, ports libres avant chaque test.

| # | Scénario | Résultat |
|---|---|---|
| 1 | package 1.0.2 livré, installation neuve (`wotlk 1.0.3 repro`) | **échec reproduit à l'identique** : erreur 1 s après authserver, `C:/hc10/… not exist`, `Could not populate` |
| 2 | 1.0.3 copié par-dessus l'installation 1 (UserData conservé, base PlayerBots vide : cas de l'utilisateur) | base remplie (49 fichiers appliqués), monde opérationnel en 2 min 08 après authserver, arrêt propre avec sauvegarde, aucun processus restant ; `SourceDirectory = "<nom court de %USERPROFILE%\\HomeCraftTests\\wotlk 1.0.3 repro>/Server/Database/source"`, `Updates.EnableDatabases = 0`, `Playerbots.Updates.EnableDatabases = 1` (playerbots.conf) |
| 3 | 1.0.3, installation neuve (`wotlk 1.0.3 neuve`) | import des dumps, base créée par le serveur : 29 tables, 20 mises à jour enregistrées, 1 744 textes, 3 781 nœuds ; monde opérationnel 68 s après authserver ; **40/40 bots en ligne** ; arrêt propre |
| 4 | 1.0.3 sans `Server/Database/source` | contrôle avant lancement : « la base acore_playerbots est vide et ses fichiers d'installation sont absents (…) » ; worldserver non lancé ; services arrêtés |
| 5 | 1.0.3 avec un SQL de base abîmé | « worldserver s'est arrêté au bout de 10 s (code 1) », cause « le fichier d'installation « ai_playerbot_texts.sql » n'a pas pu être appliqué », 15 dernières lignes de console, écrites avant l'arrêt des autres services |
| — | `cargo test --release` | 30 tests, 0 échec (dont 2 nouveaux sur le diagnostic) |

Les tests 2 et 3 ont tourné avec l'exécutable d'avant l'affinage du texte du diagnostic (test 5, second passage) ; le
package final `Build/package/HomeCraft-Edition-WoTLK-v1.0.3(.zip)` contient l'exécutable final (empreinte vérifiée).

## 5. Restes et points à vérifier

- Les scripts `Tools/*.ps1` livrés dans le package restent des outils de développement (`C:\hc`, `C:\hcw` par défaut ;
  `New-ServerConfig.ps1` écrit encore `Playerbots.Updates.EnableDatabases` dans worldserver.conf seulement). Le launcher
  ne les utilise pas ; à rendre portables ou à retirer du package.
- Le contrôle avant lancement a lieu après le démarrage de l'authserver (sans conséquence : tout est arrêté ensuite).
- Non testé : le jeu en client réel sur l'installation corrigée ; l'installation de l'utilisateur elle-même (à lui de
  confirmer avec la 1.0.3).

## 6. Second signalement : extraction refusée avec un client frFR modifié (2026-12-31)

Même utilisateur, une fois la base PlayerBots réglée : « Les DBC extraits de ce client ne sont pas au niveau 3.3.5a
(Map.dbc sans le sanctum Rubis) : ce client frFR a été recomposé avec des données 3.3.3a ». Consigne de l'utilisateur :
l'extraction doit fonctionner depuis ce client modifié (wowdecomp x64 frFR, celui de `Client/`), sans DBC venus d'ailleurs.

### Mesures (outil d'inspection MPQ, crate wow-mpq 0.7.0)

Archive par archive, dernière entrée 3.3.5a exigée par le cœur (`DBCStores.cpp`) :

| Archive | Contenu utile |
|---|---|
| `frFR/patch-frFR.MPQ` | GemProperties 3.3.5a ; le reste plus ancien |
| `frFR/patch-frFR-2.MPQ` | CharTitles 3.3.5a ; Map max 718, AreaTable max 4910 |
| `frFR/patch-frFR-3.MPQ` | Item, ItemExtendedCost, Spell 3.3.5a ; **ni Map ni AreaTable** |
| `frFR/patch-frfr-q.mpq` (ajoutée) | **Map.dbc 3.3.5a** (max 724) |
| aucune | AreaTable avec la zone 4987, MapDifficulty du sanctum Rubis |

L'extracteur (`map_extractor`, `System.cpp`) n'ouvre que les noms officiels (`locale-`, `patch-<locale>`, `-2`…`-9`,
`patch`, `patch-2`…`-5`) ; le jeu charge aussi les patchs ajoutés. Ensemble des DBC reconstitué dans l'ordre du jeu et
comparé aux DBC de référence du poste (ceux du royaume, enUS 3.3.5a **modifiés pour le module ARAC** : 222 équipements
de départ au lieu des 126 standard) : 218 identiques, Map et CharBaseInfo identiques grâce aux patchs ajoutés ; écarts
restants : AreaTable (zone 4987), MapDifficulty (sanctum Rubis), CharStartOutfit (standard, sans les combinaisons ARAC),
CharVariations absent (non chargé par le serveur), et une vingtaine de DBC graphiques modifiés par les patchs du client.

### Corrections

- `Build/azerothcore-patches/client-modifie.patch` (cœur, worktree `homecraft-1.0`) :
  - `map_extractor` : `LoadAddedPatchMPQFiles` ouvre, après les archives officielles, `Data/patch-<4-9,a-z>.MPQ` puis
    `Data/<locale>/patch-<locale>-<a-z>.MPQ` (consultées en premier : la dernière l'emporte), pour les DBC, les caméras
    et les cartes ; chaque archive ajoutée est journalisée. Sans ces archives, sortie inchangée.
  - `DBCStores.cpp` : AreaTable 4987 absente → avertissement (sanctum Rubis indisponible) ; les six autres contrôles
    restent bloquants.
- Launcher (`repair.rs`) : `DBC_335_CHECKS` = les six contrôles bloquants du serveur ; `dbc_outdated` nomme les fichiers
  trop anciens dans `MSG_DBC_OUTDATED` (FR/EN). Recompilation incrémentale de `map_extractor` et `worldserver`
  (`Build/Build-Core.ps1 -SourceDir …1.0 -Junction C:\hc10 -Target …`), package reconstruit avec `-CoreBin`.

Vérifié sans service : le nouveau `map_extractor -e 2` sur ce client donne 247 DBC, Map.dbc identique à la référence.

### Tests (2026-12-31, jonctions `C:\hc` et `C:\hc10` masquées, aucun launcher de l'utilisateur ouvert)

| Scénario | Résultat |
|---|---|
| `map_extractor -e 2` seul sur le client modifié | 247 DBC ; Map.dbc et CharBaseInfo.dbc identiques à la référence ; chaque archive ajoutée journalisée |
| package 1.0.3, installation neuve (`wotlk 1.0.3 client modifie`), client modifié en miroir, **sans** `Server/Data` | extraction complète par le launcher (247 DBC, 5 828 tuiles, 12 504 vmaps, archive `patch-frFR-q.MPQ` ouverte), bases importées, base PlayerBots créée (29 tables, 20 mises à jour), monde opérationnel, **40/40 bots en ligne** |
| même installation, binaires finaux | avertissement visible « DBC: AreaTable.dbc entry 4987 (The Ruby Sanctum) not found… that raid is unavailable, everything else works » ; trois quêtes du sanctum Rubis signalées sans zone ; monde opérationnel ; arrêt propre |
| fermeture pendant la génération des mmaps | **défaut trouvé et corrigé** : `mmaps_generator` restait orphelin (le fil principal quittait 200 ms après la commande d'arrêt, l'orchestrateur étant encore occupé) ; désormais mmaps interrompues d'abord et `main` attend la fin de l'orchestrateur (20 s au plus) : « génération des mmaps interrompue par la fermeture du launcher », aucun processus restant |
| `cargo test --release` | 30 tests, 0 échec |

Restes : le sanctum Rubis n'est pas jouable avec ce client (ni zone ni difficultés dans ses archives, terrain non vérifié) ;
le client lui-même ne le connaît pas. Non testé : une partie en jeu avec ce client sur l'installation corrigée.

## 7. Sanctum Rubis jouable avec ces clients (2026-12-31, demande de l'utilisateur)

Ce qui manquait côté serveur une fois les DBC extraits du client modifié :

| Élément | État avant | Correction |
|---|---|---|
| AreaTable 4987 (zone) | absente de toutes les archives du client | ligne dans `acore_world.areatable_dbc` |
| MapDifficulty 750-753 (10/25, normal/héroïque) | absentes | lignes dans `acore_world.mapdifficulty_dbc` |
| terrain de la carte 724 | extrait (16 tuiles) grâce à `map_extractor` | — |
| collisions (vmaps) de la carte 724 | absentes : `vmap4_extractor` ne lisait pas les patchs lettrés | `scan_letter_patches` (client-modifie.patch) |
| cartes de déplacement (mmaps) 724 | absentes | régénérées (règle de `repair::data_status`) |

- Lignes relevées dans les DBC 3.3.5a de référence (AreaTable 4987 « The Ruby Sanctum », carte 724, AreaBit 3617,
  ambiance 363, musique 566 ; MapDifficulty 750 à 753, 10/25 joueurs, verrou de 7 jours) ; noms et message en français
  ajoutés (« Le sanctum Rubis »). Fichier `Build/sql/migrations/acore_world/2026_12_31_homecraft_ruby_sanctum_dbc.sql`,
  livré dans `Server/Database/migrations` (appliqué une fois par base, REPLACE : idempotent, sans effet si le client a
  déjà ces entrées). AzerothCore fusionne ces tables avec les fichiers au chargement (`LOAD_DBC(…, "areatable_dbc")`).
- `repair::data_status` : terrain 724 présent mais `vmaps/724.vmtree` ou `mmaps/724*.mmtile` absents → collisions ou
  cartes de déplacement à refaire (installations extraites avant la 1.0.3, une fois).
- Client de test du protocole (`Tests/wowclient`) : changement de carte (`SMSG_NEW_WORLD`, accusé
  `MSG_MOVE_WORLDPORT_ACK`), événements `transfer_pending`, `new_world`, `transfer_aborted`.

Tests (installation `wotlk 1.0.3 client modifie`, jonctions masquées) :

- redémarrage après mise à jour : collisions refaites automatiquement (`724.vmtree` et 4 tuiles), correctif SQL appliqué,
  plus d'avertissement sur la zone 4987, monde opérationnel, 40 bots en ligne ;
- compte MJ créé par `--do acccreate`, client de test : `.gm on` puis `.tele TheRubySanctumInstance` →
  `transfer_pending map=724`, `new_world map=724 x=3274.0 y=533.5 z=87.7`, accusé envoyé, message de SoloCraft
  « Rubistest entered Le sanctum Rubis », 25 s dans l'instance, déconnexion normale ; arrêt propre, aucun processus
  restant.

Non testé : les rencontres du raid (scripts des boss), le passage par le portail du sanctum obsidien en jeu réel, et
l'affichage côté client (son AreaTable ne connaît pas la zone : nom de zone et carte du raid probablement vides dans
l'interface du jeu ; on ne modifie pas le client).
