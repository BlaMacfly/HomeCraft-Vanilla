# Historique — HomeCraft Edition WoTLK

## 1.0.3 (correctif, 2026-12-30)

- **Corrigé : le serveur de jeu ne démarrait pas sur une installation neuve de la 1.0.2** (« Chargement du monde : le
  serveur de jeu ne répond pas dans le délai imparti », une seconde après le lancement). La base `acore_playerbots`
  n'est pas livrée en dump : worldserver la crée au premier démarrage avec les SQL de mod-playerbots. Ces fichiers
  n'étaient pas dans le package, et `SourceDirectory` vide renvoyait au chemin des sources compilé dans le binaire
  (`C:/hc10`, poste de build) : « Could not populate the Playerbots database », arrêt immédiat. Ça ne se voyait pas sur
  le poste de développement, où ce chemin existe.
  - Le package livre `Server\Database\source\modules\mod-playerbots\data\sql\playerbots` (base, mises à jour) ; le
    launcher l'indique toujours au serveur (`SourceDirectory`, jamais vide) et active l'updater sur `acore_playerbots`
    seulement (les autres bases viennent des dumps et des migrations).
  - `Playerbots.Updates.EnableDatabases` est écrit dans `playerbots.conf` : le modèle du module, chargé après
    `worldserver.conf`, écrasait la valeur du launcher.
  - Le poste de développement n'utilise plus d'office les sources de `Build\src` ou `C:\hc` (variable
    `HOMECRAFT_WOTLK_CORE_SOURCE` à déclarer) : il démarre comme une installation d'utilisateur.
- **Diagnostic d'un démarrage raté** : le launcher distingue un worldserver arrêté (code de sortie, plantage) d'un
  worldserver qui ne finit pas de charger, reconnaît les causes connues (fichiers SQL absents, base vide, schéma
  incompatible, connexion MySQL, données du client, port occupé) et joint les 15 dernières lignes de sa console ; ces
  lignes sont écrites dans le journal avant l'erreur. Une base PlayerBots vide sans fichiers d'installation est
  signalée avant le lancement.
- **Corrigé : extraction refusée avec un client frFR modifié** (« Les DBC extraits de ce client ne sont pas au niveau
  3.3.5a (Map.dbc sans le sanctum Rubis) »). Certains clients frFR n'ont leurs DBC 3.3.5a que dans des patchs ajoutés
  (`Data\frFR\patch-frfr-q.mpq` contient Map.dbc 3.3.5a, alors que `patch-frFR-3.MPQ` n'en a pas). Le jeu charge ces
  archives, l'extracteur d'AzerothCore les ignorait.
  - `map_extractor` (cœur, `Build/azerothcore-patches/client-modifie.patch`) lit aussi `Data\patch-<4-9,a-z>.MPQ` et
    `Data\<locale>\patch-<locale>-<a-z>.MPQ`, dans l'ordre du jeu, pour les DBC, les caméras et les cartes : il extrait
    ce que voit le client. Sans ces archives (client d'origine), rien ne change.
  - **Sanctum Rubis jouable** avec ces clients : leurs archives n'ont ni la zone 4987 (AreaTable) ni les difficultés de
    la carte 724 (MapDifficulty 750 à 753). Ces cinq lignes sont ajoutées par la base
    (`Server\Database\migrations\acore_world\2026_12_31_homecraft_ruby_sanctum_dbc.sql`, tables `areatable_dbc` et
    `mapdifficulty_dbc` qu'AzerothCore fusionne avec les DBC). `vmap4_extractor` lit lui aussi les patchs ajoutés
    (collisions de la carte 724), et une installation existante refait une fois ses collisions et ses cartes de
    déplacement si le terrain du sanctum est présent sans elles. Sans le correctif SQL, le serveur n'émet qu'un
    avertissement pour la zone 4987 au lieu de refuser de démarrer.
  - Le launcher applique les mêmes contrôles que le serveur et nomme les fichiers trop anciens.
  - Corrigé : fermer le launcher pendant la génération des cartes de déplacement laissait `mmaps_generator` en marche.
- Mise à niveau : installer la 1.0.3 par-dessus la 1.0.2 suffit (UserData est conservé) ; la base PlayerBots vide est
  remplie au premier démarrage.

## 1.0.2 (en cours de validation, 2026-12-14)

- **Défis Sylvania à jour** : `mod-challenge-modes` et le nouveau module **`mod-survival`** viennent du dépôt
  `BlaMacfly/Sylvania-Challenges` v1.0.0-beta.2 (commit `545def6c`, épinglé dans `Build/manifest.json`, installé dans les
  sources du cœur par `Build/Update-SylvaniaChallenges.ps1`). Le module embarqué jusqu'ici était l'état de production du
  2026-10-15 (Martyr déjà présent, sans Survival). Dix défis à l'autel des zones de départ, dont **Survival** (faim,
  soif, froid ; version de test du dépôt). Survival apparaît dans l'onglet Modules (activé à la première génération).
- **Addon Sylvania Survival 0.2.0** livré avec le launcher (`Server\AddOns`) et copié dans `Interface\AddOns` du client
  3.3.5a à chaque lancement s'il manque ou a changé (les autres addons ne sont pas touchés).
- **Correctifs SQL appliqués une fois par base, même sur une installation existante** : `Server\Database\migrations\<base>`
  (colonne `account.vp`, tables `character_challenges` et `character_martyr_mode`, autel 254605, aura de faim 900101),
  suivis dans la table `homecraft_migrations` de chaque base ; fichiers idempotents ; un échec est journalisé sans bloquer
  le démarrage.
- **Corrigé : défis perdus à la reconnexion** : `EnablePlayerSettings` valait 0 (modèle du cœur), donc
  `character_settings`, où les défis enregistrent le choix de chaque personnage, n'était ni chargé ni enregistré
  (`Player::_LoadCharacterSettings` et `_SavePlayerSettings` sortent aussitôt, `PlayerSettings.cpp` du cœur). Le
  launcher force désormais `EnablePlayerSettings = 1` (et `AddonChannel = 1`, nécessaire aux jauges de l'addon).
- Client de test du protocole : téléportation proche acquittée, utilisation d'un objet et choix d'une option de dialogue
  (`--gossip-go`), messages répétables (`--say`, `--after-say`) ; Test-Integration active Survival à l'autel.

## 1.0.1 (en cours de validation, 2026-12-13)

Reprend les apports de HomeCraft Edition Vanilla 1.0.1 et 1.0.2 (section 9 du cahier `12-Portage-Fonctions-1.0.md`) ;
la 1.0.0 de cette édition n'a pas été publiée et en fait partie.

- **Bouton « Low Computer »** (accueil) pour les PC modestes : serveur allégé (`MapUpdateInterval` 50, visibilité
  60/100/150, `Instance.UnloadDelay` 5 min : clés relevées dans le `worldserver.conf.dist` du cœur), PlayerBots coupés
  (`AiPlayerbot.Enabled = 0`, la valeur de l'onglet Modules est rétablie à la sortie du mode), MySQL réduit
  (`innodb_buffer_pool_size` 128 Mo, `performance_schema` coupé), pont IA non démarré ; onglet PlayerBots grisé avec
  l'infobulle « Option non disponible en mode Low Computer ».
  Mesuré (Test-LowComputer 10/10) : worldserver 4 057 → 2 247 Mo, MySQL 1 045 → 405 Mo, monde prêt 117 → 43 s.
- **Premier démarrage patient** : une étape longue et muette connue du module playerbots (`server::LONG_STEPS`) repousse
  l'échéance de l'attente du monde (une heure au plus) et l'accueil l'annonce.
- **Profils** : le mot de passe est tapé quand l'écran de connexion est prêt (signal du client 3.3.5a : `Logs\SESound.log`
  « Game Sound is ready » et `Logs\GlueXML.log`, plus 3 s ; secours 30 s) au lieu d'un délai fixe de 8 s.
- **Port du multijoueur : 11011** (au lieu de 11012, déjà pris par l'édition BC : Vanilla 11010, WoTLK 11011, BC 11012,
  comme les ponts IA 15910/15911/15912) : un joueur peut héberger une partie BC et une partie WoTLK en même temps.
- **Corrigé : suppression d'un compte serveur arrêté** : elle effaçait les lignes de toute table de `acore_characters`
  ayant une colonne `guid`, dont `item_instance` (objets d'autres joueurs), `creature_respawn`, `gameobject_respawn`,
  `groups`, `lfg_data`, `pet_*`. Chaque table est désormais désignée par la colonne qui porte vraiment le numéro du
  personnage (`delete_characters`, repris de Vanilla, colonnes relevées sur le schéma AzerothCore).
- **Corrigé : aucun bot sur une installation neuve** : le dump `acore_characters` n'a que le schéma et marque déjà
  appliqués les fichiers de mod-playerbots, donc `playerbots_names` restait vide (« No more unused names left ») et le
  module ne créait aucun personnage. Le package livre ces noms (bots, guildes, équipes d'arène) dans
  `Server\Database\custom\acore_characters\`, importés avec les bases.
- **Corrigé : démarrage impossible après une fermeture forcée du launcher** (« le port 3725 est déjà utilisé ») :
  authserver et worldserver restés en marche depuis cette installation sont arrêtés au démarrage suivant, et MySQL
  restée en marche est reprise en main (repris de Vanilla ; chemins comparés canonisés à cause de la jonction `C:\hcw`).
- **Launcher sans dépendance au runtime Visual C++** (CRT liée statiquement) ; le package livre le runtime redistribuable
  à côté du serveur et de MySQL (Test-Dependencies).
- **Version portable** : `Build\New-Package.ps1` (sans client, sans `Server\Data`, sans `UserData`, sans `.conf` générés ;
  dumps compressés seulement, MySQL sans symboles de débogage), `LISEZMOI.txt`, `Tests\Test-Integration.ps1` (base neuve),
  `Tests\Test-Dependencies.ps1`, `Tests\Test-LowComputer.ps1` ; le client de test journalise l'autorisation de vol (`.gm fly`).

## 1.0.0 (non publiée, intégrée à la 1.0.1 ; 2026-11-01)

Portage des fonctions de HomeCraft Edition Vanilla 1.0. Statut de chaque fonction : `docs/IMPLEMENTATION_VALIDATION.md`.

- **Multijoueur intégré** : partie privée entre amis dans le launcher (Noise sur TCP, invitations `HC2-` révocables, UPnP,
  perçage de NAT STUN/QUIC avec code de réponse `HCR-`), port 11011 ; seuls l'authentification et le monde de l'hôte sont
  joignables ; l'invité joue « en local » par 127.0.0.1:3725/8086 (client 3.3.5a, ou HermesProxy pour le 3.4.3).
- **Multiboxing** et **pas de déconnexion pour inactivité** : options `HomeCraft.AllowMultipleSessionsPerAccount`,
  `HomeCraft.MaxSessionsPerAccount`, `HomeCraft.DisableAfkKick` (onglet Monde, groupe Sessions), correctif du cœur
  `Build/azerothcore-patches/homecraft.patch`.
- **Profils de lancement** : compte (`SET accountName`) et personnage (`SET lastCharacterIndex`) préremplis, mot de passe
  chiffré DPAPI tapé dans la fenêtre du jeu ; un client par profil ; JOUER disponible pendant le jeu.
- **IA des bots** : pont local (127.0.0.1:15911) vers 7 fournisseurs, clé chiffrée, intentions en liste blanche, repli vers
  les réponses classiques ; interface LLM ajoutée à mod-playerbots (`playerbots-llm.patch`).
- **Interface en français ou en anglais** (Paramètres).
- **Ports propres à l'édition** : MySQL 3316, authserver 3725, worldserver 8086 (HermesProxy : instance 8096).
- Corrigé : `acore_auth.build_info` vide dans la base du royaume (tout client 3.3.5a refusé, code 9) ; mots de passe des
  comptes écrits en clair dans `Logs/launcher.log` à leur création ; garde-fou des tests trompé par d'autres serveurs
  nommés `authserver`/`worldserver`.
- Manuel d'utilisation avec schémas, liste des 699 commandes MJ, client de test du protocole 3.3.5a (`Tests/wowclient`),
  tests `Test-Multisession`, `Test-Network`, `Test-AI`, `Test-Profiles`, copie isolée `Tests/New-TestCopy.ps1`.

## 0.1.0 (2026-10-16 → 10-18)

Première version de la branche : launcher Rust (fork de l'édition Vanilla) pour AzerothCore (fork Sylvania) + mod-playerbots,
onglet Modules, Keira3, sauvegarde à l'arrêt (`saveall`), 1 000 bots au plus, bots visibles dans /qui.
