# HomeCraft Edition WoTLK — Manuel d'utilisation

Version du manuel : 1.0 (1er novembre 2026), pour le launcher **1.0.0** (cœur AzerothCore du royaume « The Kingdom of
Sylvania » + mod-playerbots).

HomeCraft Edition WoTLK vous permet de jouer à World of Warcraft: Wrath of the Lich King (3.3.5a) **sur votre propre
ordinateur**, seul ou avec quelques amis, dans un monde peuplé de bots qui jouent comme des joueurs. Tout est piloté par
une seule fenêtre : le **launcher**.

> **En trois phrases.** Copiez le dossier, mettez votre client 3.3.5a dans `Client\`, ouvrez `HomeCraft Edition WoTLK.exe`
> et cliquez sur **JOUER**. Le premier démarrage prépare tout (de quelques minutes à une demi-heure, une seule fois).
> Ensuite, un clic suffit.

> **État de cette version.** Les fonctions marquées ⚙ ci-dessous (plusieurs personnages par compte, pas de déconnexion
> pour inactivité, IA des bots) demandent le **serveur HomeCraft 1.0**, c'est-à-dire le cœur compilé avec les correctifs
> `Build\azerothcore-patches\homecraft.patch` et `playerbots-llm.patch`. Avec un serveur antérieur, le launcher écrit
> bien les réglages, mais le serveur les ignore. Le rapport `docs\IMPLEMENTATION_VALIDATION.md` dit, fonction par
> fonction, ce qui a été vérifié et comment.

---

## Sommaire

1. Ce que c'est, ce que ce n'est pas · 2. Comment ça marche · 3. Prérequis · 4. Installation · 5. Premier démarrage ·
6. La fenêtre du launcher · 7. Accueil · 8. Profils de lancement · 9. Comptes · 10. Jouer avec les bots ·
11. Plusieurs personnages à la fois et absence (AFK) ⚙ · 12. PlayerBots · 12 bis. Low Computer (PC modeste) · 13. IA des bots ⚙ · 14. Monde · 15. Modules · 15 bis. Défis Sylvania et Survival ·
16. Patchs et AddOns · 17. Paramètres et langue · 18. HomeCraft Multijoueur · 19. Sauvegardes · 20. Base de données ·
21. Journaux et console · 22. Vérifier et réparer · 23. Mettre à jour, déplacer, désinstaller · 24. Sécurité et vie privée ·
25. Dépannage · 26. Où sont mes fichiers ? · 27. Ports utilisés · 28. Options de la ligne de commande ·
29. Commandes MJ · 30. Mentions légales

---

## 1. Ce que c'est, ce que ce n'est pas

**C'est** un serveur de jeu complet (**AzerothCore**, version du royaume « The Kingdom of Sylvania », avec le module
**mod-playerbots**), une base de données (**MySQL 8.4**) et un programme de pilotage (le **launcher**), réunis dans un seul
dossier, sans rien installer dans Windows.

**Ce n'est pas** le jeu lui-même. Le client World of Warcraft appartient à Blizzard Entertainment et **n'est jamais
fourni** : vous apportez le vôtre. HomeCraft n'est pas un service en ligne ni un serveur public, et n'a aucun lien avec
Blizzard.

| Domaine | Ce que vous obtenez |
|---|---|
| Monde vivant | des bots (jusqu'à 1 000) qui questent, voyagent, vont en donjon et en champ de bataille, forment des groupes et des guildes |
| Compagnons | des bots qui rejoignent votre groupe et obéissent à vos ordres (`.playerbots bot add …`) |
| IA des bots ⚙ | (facultatif) des bots qui vous répondent avec un modèle de langage local ou en ligne |
| Lancement | profils : un clic pour lancer le jeu avec votre compte et votre personnage préféré |
| Multiboxing ⚙ | plusieurs personnages d'un même compte connectés en même temps |
| Multijoueur | une partie privée avec vos amis, sans serveur central ni programme à installer |
| Données | sauvegardes vérifiées, automatiques à chaque fermeture du jeu ; restauration en un clic |
| Entretien | vérification, réparation, explorateur de base, Keira3 (éditeur de la base monde), patchs et AddOns, modules |
| Langue | interface du launcher en français ou en anglais |

## 2. Comment ça marche

![Ce qui tourne sur votre PC quand vous jouez](images/manuel/architecture.svg)

- Le **launcher** démarre et arrête dans le bon ordre la base de données (**MySQL**), le serveur d'authentification
  (**authserver**) et le serveur du monde (**worldserver**, avec les bots), puis lance votre **client** déjà configuré.
- Client **3.3.5a** : connexion directe. Client **WotLK Classic 3.4.3** : le launcher démarre en plus **HermesProxy**, qui
  traduit le protocole 3.4.3 vers 3.3.5a, et lance le jeu par **Arctium WoW Launcher**.
- Tout le serveur écoute **uniquement sur votre machine** (127.0.0.1) : personne sur le réseau ne peut s'y connecter.
- Deux fonctions facultatives sortent de votre PC, seulement si vous les activez : l'**IA des bots** avec un fournisseur
  en ligne (§13) et le **multijoueur** (§18). Détail au §24.

## 3. Prérequis

| Élément | Minimum |
|---|---|
| Système | Windows 10 ou 11, 64 bits |
| Processeur | 4 cœurs conseillés (serveur, base, bots et jeu tournent en même temps) |
| Mémoire | 8 Go ; **16 Go conseillés** (worldserver : 3 à 4 Go avec quelques dizaines de bots) |
| Disque | environ **8 Go** pour HomeCraft (base ≈ 2,5 Go, données extraites et cartes de déplacement ≈ 3,8 Go) en plus du client |
| Client | World of Warcraft **3.3.5a** (build 12340), d'origine (`Wow.exe`) ou décompilé open source **wowdecomp** (`WowClient64.exe`, `Wow64.exe`), ou **WotLK Classic 3.4.3.54261** avec Arctium WoW Launcher (et HermesProxy dans `Tools\HermesProxy`) |
| Droits | un dossier où vous pouvez écrire (pas `C:\Program Files`, pas OneDrive) ; **aucun droit administrateur** |
| Réseau | aucun pour jouer seul |

Les données du serveur (cartes, collisions) s'extraient d'un client **3.3.5a** : avec un client 3.4.3 seul, fournissez un
dossier `Server\Data` complet.

## 4. Installation

HomeCraft est **portable** : un dossier à copier, sans installateur.

1. Copiez le dossier sur votre disque, par exemple `C:\Jeux\HomeCraft Edition WoTLK\`.
2. Placez votre client dans `Client\` (ou indiquez son dossier dans Paramètres). Le launcher ne le modifie qu'à deux
   endroits : `Data\<langue>\realmlist.wtf` (l'original est gardé en `.orig`) et `WTF\Config.wtf` (quelques réglages :
   adresse du serveur, mode fenêtré, compte d'un profil). Conseil : utilisez une copie dédiée du client
   (`Tools\New-ClientMirror.ps1` en fait une sans occuper d'espace disque, archives en liens physiques).
3. Ouvrez `HomeCraft Edition WoTLK.exe`.

![Le dossier HomeCraft](images/manuel/dossiers.svg)

**« Éditeur inconnu »** : Windows SmartScreen l'affiche pour un exécutable signé d'un certificat personnel ; « Informations
complémentaires » puis « Exécuter quand même ». **Une seule fenêtre par installation.**

## 5. Premier démarrage

![Premier démarrage pas à pas](images/manuel/premier-demarrage.svg)

1. L'accueil affiche l'état des composants (client, base, serveur, PlayerBots, HermesProxy pour le 3.4.3).
2. Cliquez sur **JOUER**. Le launcher enchaîne : création de la base MySQL dans `UserData\Database` (identifiants
   aléatoires), import du royaume, extraction des données de votre client si `Server\Data` est incomplet, démarrage
   d'authserver puis de worldserver, préparation des bots (comptes et personnages, une seule fois), connexion des bots.
   Mesure sur un PC récent avec 40 bots : environ 7 minutes de la première ouverture au monde prêt (dont plus d'une minute
   sans message pendant le chargement de PlayerBots) ; les démarrages suivants sont plus courts.
3. À l'état **PRÊT**, le jeu s'ouvre, déjà réglé sur le serveur local.
4. Créez votre compte dans l'onglet **Comptes** (ou un **profil**, §8), connectez-vous, créez un personnage.

**En fin de partie** : quittez le jeu ; le launcher fait une sauvegarde automatique. Fermez le launcher : il sauvegarde
tous les personnages (`saveall`), arrête le serveur proprement puis la base (quelques secondes ; ne forcez pas).

## 6. La fenêtre du launcher

En haut, les onglets : Accueil, Comptes, PlayerBots, Modules, Monde, Patchs, Base de données, Sauvegardes, **Multijoueur**,
Paramètres, Journaux. En bas, l'état (NON INSTALLÉ, INSTALLÉ, DÉMARRAGE…, PRÊT, JEU EN COURS, ARRÊT EN COURS, ERREUR) et le
message de l'étape en cours.

## 7. Accueil

- **JOUER** : démarre ce qui manque, puis lance le client. Pendant le jeu, JOUER reste disponible : chaque clic ouvre un
  **client de plus** (multiboxing, §11).
- **DÉMARRER LE SERVEUR** / **ARRÊTER LE SERVEUR**, **FERMER LE JEU** (fermeture forcée de tous les clients ouverts).
- **Profils** : un bouton par profil (§8) ; « Clients ouverts » liste les jeux lancés par le launcher.
- **Low Computer** : bouton à bascule pour les PC modestes (§12 bis).
- VÉRIFIER, RÉPARER, SAUVEGARDER, RESTAURER, et un diagnostic (dossier, version, client, cartes de déplacement,
  personnages en ligne).

## 8. Profils de lancement

![Profils de lancement](images/manuel/profils.svg)

Un profil = un nom, un compte, un mot de passe facultatif, un personnage préféré facultatif et des arguments du client.
« Gérer les profils… » permet de créer, modifier, supprimer et choisir le profil par défaut (★).

| Client | Ce que fait le profil |
|---|---|
| 3.3.5a (wowdecomp ou d'origine) | **compte prérempli** (`SET accountName` dans `WTF\Config.wtf`, réglage officiel du client) ; **personnage présélectionné** (`SET lastCharacterIndex`, calculé sur votre propre serveur, dans l'ordre de la liste d'AzerothCore) ; si le mot de passe est enregistré, il est **tapé dans la fenêtre du jeu** que le launcher vient d'ouvrir, **quand l'écran de connexion est prêt**, puis validé (signal du client : Logs\SESound.log « Game Sound is ready » et Logs\GlueXML.log, écrits juste avant l'écran de connexion, plus 3 s ; sans ce signal, 30 s après le lancement) |
| 3.4.3 (Arctium + HermesProxy) | même principe dans `_classic_\WTF\Config.wtf`, mot de passe tapé dans la fenêtre de WowClassic.exe — **non vérifié** avec ce client |

- **Le mot de passe** est chiffré pour votre session Windows (DPAPI) dans `UserData\profiles.json`, jamais écrit en
  clair, jamais journalisé, jamais envoyé sur le réseau ; il n'existe en clair que le temps du lancement.
- **Un client par profil** : cliquer un profil déjà ouvert ne fait rien. Plusieurs profils ouverts = plusieurs
  personnages en même temps.
- La saisie automatique du mot de passe est un **dernier recours** (le client 3.3.5a ne sait pas recevoir de mot de passe) :
  elle vise uniquement la fenêtre du jeu lancé ; si vous changez de fenêtre pendant le chargement, rien n'est tapé ailleurs,
  mais la saisie peut échouer — tapez alors le mot de passe vous-même. Le son du jeu désactivé dans le client supprime le
  signal « écran prêt » : le mot de passe est alors tapé au bout de 30 s.
- Il n'y a pas d'entrée directe en jeu : la sélection du personnage reste à valider dans le client.

## 9. Comptes

Créer un compte (identifiant, mot de passe, niveau GM 0 à 3), changer un mot de passe, changer le niveau GM, supprimer un
compte (avec tous ses personnages, après confirmation). Le serveur doit être en marche pour créer un compte. Un compte ne
peut pas être supprimé tant qu'un de ses personnages est en jeu ; un autre compte, si. Les mots de passe ne sont jamais
écrits dans les journaux (`<masqué>`). Les comptes de bots (RNDBOT…) ne sont pas listés.

## 10. Jouer avec les bots

Les bots aléatoires peuplent le monde dès le démarrage. Dans le jeu : `.playerbots bot add <nom>` invite un bot (ou un de
vos personnages hors ligne), `.playerbots bot addclass tank|heal|dps|<classe>` invite un bot de ce rôle, puis vous lui
parlez par chuchotement (`follow`, `stay`, `attack`, `summon`…). L'onglet PlayerBots rappelle les commandes.

## 11. Plusieurs personnages à la fois (multiboxing) et absence (AFK) ⚙

Onglet **Monde**, groupe **Sessions** :

| Réglage | Défaut HomeCraft | Effet |
|---|---|---|
| Plusieurs personnages d'un même compte en même temps | activé | ouvrez plusieurs fois le jeu et connectez dans chacun un personnage différent du même compte |
| Sessions simultanées par compte | 4 (1 à 10) | une connexion de plus est **refusée** (ce client est déconnecté, sans message particulier) **sans toucher aux autres** |
| Pas de déconnexion pour inactivité | activé | après une longue absence, le client 3.3.5a demande lui-même la déconnexion : le serveur la refuse tant que le personnage est absent |

- Un même personnage ne peut pas être joué dans deux clients ; et deux clients du même compte ne chargent pas un
  personnage au même instant (le second reçoit « connexion impossible » : recommencez une seconde plus tard).
- **Pour vous déconnecter en étant absent**, quittez d'abord le mode absent (`/afk` ou un déplacement) ; le serveur vous
  le rappelle dans le chat.
- **Connexion réellement perdue** (jeu fermé de force, coupure) : le serveur la détecte toujours ; reconnectez le même
  personnage, il reprend sa place ; les autres sessions du compte ne sont pas touchées.
- En multijoueur, ce sont les réglages de l'**hôte**.

## 12. PlayerBots

Nombre de bots aléatoires connectés en permanence (0 à 1 000 ; 20 à 60 conviennent à un PC de jeu), comptes et
personnages de bots existants (suppression possible serveur arrêté), et les réglages du module par thème (bots
aléatoires, compagnons, performance), chacun avec sa valeur par défaut. Appliqués au prochain démarrage du serveur. En
haut de l'onglet : **IA des bots** (§13).

## 12 bis. Low Computer (PC modeste)

Pour un PC de 4 Go de mémoire ou au processeur lent : si le jeu se ferme pendant le chargement du monde, ou si tout est très
lent, cliquez sur **Low Computer** sur l'accueil, puis démarrez (ou redémarrez) le serveur. Un second clic revient au mode
normal ; le réglage est enregistré (`settings.json`) et pris en compte au démarrage suivant du serveur.

| Ce qui change | Mode normal | Low Computer |
|---|---|---|
| PlayerBots | actifs (nombre de l'onglet PlayerBots) | **désactivés** (`AiPlayerbot.Enabled = 0`), onglet PlayerBots grisé (« Option non disponible en mode Low Computer ») |
| IA des bots | selon l'onglet PlayerBots | pont IA non démarré |
| Mise à jour des cartes (`MapUpdateInterval`) | 10 ms | 50 ms |
| Distance de visibilité (`Visibility.Distance.Continents / Instances / BGArenas`) | 100 / 170 / 250 m | 60 / 100 / 150 m |
| Instances vides déchargées (`Instance.UnloadDelay`) | 30 min | 5 min |
| Base de données (`innodb_buffer_pool_size`, `performance_schema`) | 1 Go, actif | 128 Mo, coupé |

Mesuré le 2026-12-13 (3 min après le démarrage, Tests\Test-LowComputer.ps1) : worldserver **4 057 Mo** en mode normal avec 40 bots, **2 247 Mo** en Low Computer ; MySQL 1 045 Mo → 405 Mo ; monde prêt en 117 s → 43 s. Le serveur reste lourd (≈ 2,6 Go au total) : sur 4 Go, fermez les autres programmes.

Vos personnages, comptes et réglages ne sont pas touchés. La valeur choisie pour le module playerbots dans l'onglet
Modules est rétablie à la sortie du mode. Le jeu reste complet (quêtes, donjons, modules) : seuls les bots manquent.

## 13. IA des bots (modèle de langage) ⚙

![IA des bots](images/manuel/pont-ia.svg)

Les bots répondent aux **vrais joueurs** qui leur parlent (chuchotement, groupe, ou en les nommant) avec un modèle de
langage. `mod-playerbots` n'ayant pas d'interface LLM, HomeCraft en ajoute une (`playerbots-llm.patch`) : le serveur
n'appelle jamais le fournisseur, il s'adresse au **pont local du launcher** (127.0.0.1:15911, jeton local), qui ajoute la
personnalité et les consignes, appelle le fournisseur, nettoie la réponse et ne laisse passer qu'**une intention** de la
liste blanche.

| Réglage | Rôle |
|---|---|
| Activer l'IA | désactivée par défaut |
| Fournisseur | **LM Studio** ou **Ollama** (locaux, rien ne sort du PC), **OpenAI**, **Anthropic**, **Mistral**, **OpenRouter**, ou un service **compatible OpenAI** |
| Adresse, Modèle | « Rechercher les modèles » liste ceux du fournisseur ; **rien n'est téléchargé** |
| Clé d'API | chiffrée (DPAPI), jamais réaffichée (aperçu masqué) |
| Température, jetons de réponse, délai maximal, générations simultanées | comme en Vanilla ; gardez au moins 300 jetons pour les modèles « à raisonnement » |
| Intentions de jeu | une action au plus par réponse : suivre, rester, attaquer, saluer, s'incliner, acclamer, rire, salut militaire |
| Langue des réponses, personnalité commune | français ou anglais ; une phrase de caractère pour tous les bots |

« Tester » envoie une phrase d'essai au fournisseur ; « Enregistrer » relance le pont et fait relire sa configuration au
serveur s'il tourne. **Repli** : si le pont ou le fournisseur ne répond pas (ou trop de générations sont en cours), le bot
donne sa réponse classique, et les réponses classiques sont utilisées pendant 60 secondes avant un nouvel essai. Une
intention n'est exécutée que si vous êtes à moins de 60 m du bot, avec vos propres droits (comme un ordre chuchoté). Les
paroles spontanées des bots (édition Vanilla) n'existent pas dans cette édition.

## 14. Monde

Les réglages utiles de `worldserver.conf` par thème (règles, expérience, butin, difficulté, factions, **Sessions**, maître
de jeu, technique), chacun avec sa valeur par défaut et la mention « modifié ». Appliqués au prochain démarrage.

## 15. Modules

Les 25 modules du cœur Sylvania (transmog, autobalance, solocraft, mythic+, AHBot, défis Sylvania…) s'activent ou se
désactivent un par un ; « Ouvrir » affiche leur fichier de configuration, « Modèle » le rétablit.

## 15 bis. Défis Sylvania et Survival

Les défis du royaume Sylvania (dépôt `BlaMacfly/Sylvania-Challenges`, version 1.0.0-beta.2) se choisissent **par
personnage, au niveau 1**, à l'**autel des défis** (« Shrine of Challenge ») placé dans chaque zone de départ. Chaque
choix est **définitif**. Dix défis :

| Défi | Effet |
|---|---|
| Hardcore | Une seule vie : la mort est définitive. |
| Semi-Hardcore | À la mort, perte de l'équipement porté et de l'argent transporté. |
| Auto-artisanat | Équipement fabriqué par le personnage uniquement. |
| Qualité d'objet limitée | Équipement gris ou blanc uniquement. |
| XP lente / très lente | Expérience × 0,5 / × 0,25. |
| XP de quêtes uniquement | Expérience obtenue seulement par les quêtes. |
| Iron Man | Mort définitive, équipement gris/blanc, restrictions de talents, enchantements, métiers, consommables et groupes. |
| Martyr | Chaque mort retire 10 % de l'expérience du niveau suivant (perte de niveau possible, jamais sous 1). |
| **Survival** | Nourriture, hydratation et froid à gérer jusqu'au niveau 80 (pas pour les chevaliers de la mort). |

**Survival** : mangez et buvez **assis** ; nourriture vide = −50 % aux cinq caractéristiques ; hydratation vide = vie
plafonnée progressivement jusqu'à 1 % (jamais mortel en soi) ; le froid monte dehors dans les zones froides (Dun Morogh,
Désolation des dragons, pics Foudroyés, Couronne de glace, Berceau-de-l'Hiver) et se soigne à l'abri ou près d'un feu de
cuisine ; la chaleur (Terres ingrates, Steppes ardentes, Gorge des Vents brûlants, Tanaris, péninsule des Flammes
infernales) double la soif. `.survival` affiche les réserves. L'addon **Sylvania Survival** (jauges, malus expliqués au
survol) est copié par le launcher dans `Interface\AddOns` du client à chaque lancement ; cochez-le dans la liste des
addons au premier lancement. `/survivalui test` ouvre un aperçu de 60 secondes sans toucher au personnage ; `lock`,
`unlock`, `scale 80–160` règlent l'affichage.

Survival est une **version de test** du dépôt Sylvania : il est activé dans l'onglet Modules à la première génération
des configurations (le joueur reste libre de ne pas le choisir à l'autel) ; le décocher retire l'option de l'autel.
Les données des défis sont enregistrées dans `character_settings` (option serveur `EnablePlayerSettings`, forcée à 1
par le launcher). Les tables et l'aura propres aux défis sont ajoutées une seule fois à vos bases, même anciennes
(`Server\Database\migrations`, suivi dans la table `homecraft_migrations` de chaque base).

## 16. Patchs et AddOns

Patchs MPQ du client 3.3.5a (activer, désactiver, ajouter, supprimer ; sans effet sur le serveur) et AddOns depuis une
archive zip (Interface 30300 pour le 3.3.5a, 30403 pour le 3.4.3). Rien n'est téléchargé ; seul l'addon Sylvania
Survival est fourni avec le launcher (§ 15 bis), recopié s'il manque ou a changé, sans toucher aux autres addons.

## 17. Paramètres et langue

**Langue de l'interface** (en haut) : Français ou English, appliquée immédiatement et enregistrée (`settings.json`). Les
journaux techniques et le jeu gardent leur langue. Ensuite : dossier et type de client, mode fenêtré, nom du royaume,
AHBot, arguments de HermesProxy, mmaps en arrière-plan, sauvegarde automatique.

## 18. HomeCraft Multijoueur

![Multijoueur](images/manuel/multijoueur.svg)

Jouer à plusieurs sur le serveur de l'un d'entre vous, l'**hôte**, par une liaison **intégrée au launcher** (aucun
programme externe, aucun serveur intermédiaire), **chiffrée et authentifiée** (Noise : X25519, ChaCha20-Poly1305,
BLAKE2s). Pour le serveur de l'hôte, chaque invité est un joueur local.

**Héberger** : démarrez votre serveur, créez un compte par ami (Comptes, GM 0), onglet Multijoueur → **Ouvrir ma partie**
(port **11011**, ouvert automatiquement sur la box par UPnP si elle le permet), nom de l'ami → **Créer une invitation** →
copiez le code `HC2-…` et envoyez-le **en privé** avec ses identifiants. **Révoquer** coupe ce joueur et invalide son code ;
**Fermer la partie** invalide tout.

**Rejoindre** : arrêtez votre propre serveur, collez le code, **Rejoindre** ; à « Relié à l'hôte », **Jouer sur la partie de
l'hôte** (ou un profil) avec le compte créé par l'hôte. Votre launcher écoute alors sur 127.0.0.1:3725 et :8086 et y
relie votre client. **Client 3.4.3** : HermesProxy de l'invité se connecte à ces mêmes adresses, exactement comme à un
serveur local (non testé : HermesProxy n'est pas encore figé dans ce package).

**Sans redirection de port** : 1) UPnP ; 2) **perçage de NAT** : l'invité qui reste « à la recherche de l'hôte » envoie
le code de réponse `HCR-…` affiché chez lui, l'hôte le colle et clique **Relier** ; 3) en dernier recours, redirection
manuelle du port 11011 (TCP) vers le PC de l'hôte. Le perçage échoue derrière les NAT « symétriques » (certaines box
4G/5G, réseaux d'entreprise, CGNAT).

![Perçage de NAT](images/manuel/percage-nat.svg)

**Sécurité** : une invitation ne mène **qu'à l'authentification et au monde** de l'hôte (jamais à MySQL, à la console ni
au reste du PC) ; toute connexion sans invitation valide est fermée sans réponse ; l'IA tourne chez l'hôte seulement ;
tous les invités apparaissent en 127.0.0.1 : bannissez par compte, pas par adresse. Journal :
`Logs\network\homecraft-network.log` (jamais de clé ni de code).

Réglages (repliables) : votre nom, port d'écoute, adresse publique annoncée, validité des invitations (1 à 720 h), UPnP.

## 19. Sauvegardes

![Sauvegardes](images/manuel/sauvegardes.svg)

Chaque sauvegarde (`UserData\Sauvegardes\sauvegarde-AAAAMMJJ-HHMMSS.zip`) contient `acore_characters.sql`, `acore_auth.sql`,
vos réglages et un manifeste d'empreintes. Automatique à chaque fermeture du jeu (rotation réglable), manuelle à tout
moment (jeu en cours : `saveall` d'abord). **Restaurer** remplace personnages et comptes après une sauvegarde de sécurité.

## 20. Base de données

Explorateur intégré (tables, filtre, tri, modification de cellule, insertion, suppression, requêtes SQL, chaque écriture
journalisée), **HeidiSQL** et **Keira3** (éditeur de la base monde). Connexion : 127.0.0.1, **port 3316**, root (Keira3
propose 3306 : saisissez 3316 une fois).

## 21. Journaux et console

Journal du launcher et console de worldserver (commandes sans le point, tous droits). Fichiers : `Logs\launcher.log`,
`Logs\server\*.log`, `Logs\ai-bridge.log`, `Logs\network\homecraft-network.log`.

## 22. Vérifier et réparer

VÉRIFIER compare les fichiers gérés au manifeste (SHA-256) ; RÉPARER régénère les configurations, réimporte les bases
manquantes (jamais les personnages) et réextrait les données du client si nécessaire.

## 23. Mettre à jour, déplacer, désinstaller

Remplacez tout sauf `UserData\` et `Client\` ; déplacez le dossier entier ; désinstallez en le supprimant (sauvegardez
`UserData\Sauvegardes` d'abord).

## 24. Sécurité et vie privée

| Fonction | Envoyé à | Quoi |
|---|---|---|
| IA, fournisseur en ligne | le fournisseur choisi | contexte du bot, messages des joueurs auxquels il répond, votre clé d'API |
| IA, LM Studio / Ollama | votre PC | — |
| Multijoueur | les autres participants | trafic de jeu chiffré |
| Multijoueur, UPnP | votre box | ouverture et fermeture du port 11011 |
| Multijoueur, perçage de NAT | serveurs STUN publics (Google, Cloudflare, Nextcloud) | une requête qui révèle votre adresse IP et un port |

Mots de passe des profils et clé d'API : chiffrés DPAPI, jamais en clair ni journalisés. Mots de passe des comptes :
masqués dans les journaux. En solo, rien n'écoute sur le réseau.

## 25. Dépannage

| Symptôme | Cause et remède |
|---|---|
| « port 3316 / 3725 / 8086 déjà utilisé » | un autre programme occupe le port : fermez-le (une autre installation WoTLK ouverte ?) |
| Le client affiche « version invalide » à la connexion | table `build_info` vide (base d'un package antérieur) : le launcher 1.0 la complète à chaque démarrage ; redémarrez le serveur |
| Keira3 ne se connecte pas | port 3316, pas 3306 |
| Plusieurs personnages du même compte impossibles | serveur antérieur à la 1.0 (correctif absent) ou option désactivée (Monde → Sessions) |
| Les bots ne répondent pas par l'IA | IA désactivée, pont arrêté (`Logs\ai-bridge.log`), fournisseur injoignable (réponses classiques 60 s), ou serveur sans `playerbots-llm.patch` |
| L'invité reste « à la recherche de l'hôte » | perçage de NAT (code de réponse) ou redirection du port 11011 chez l'hôte |
| Le mot de passe d'un profil n'est pas tapé | fenêtre du jeu changée pendant le chargement, ou son du jeu désactivé (saisie au bout de 30 s) : tapez-le vous-même |
| **Le jeu se ferme pendant le chargement du monde**, ou tout est très lent | mémoire insuffisante (serveur, base et jeu sur un PC de 4 Go) : activez **Low Computer** sur l'accueil puis redémarrez le serveur (§12 bis) ; fermez aussi les autres programmes |
| Le premier démarrage semble bloqué sur « préparation des bots » | une étape longue et muette du module playerbots, une seule fois : le launcher patiente jusqu'à une heure ; ne fermez pas la fenêtre |

## 26. Où sont mes fichiers ?

`UserData\` (base, identifiants, réglages, profils, réseau, IA, sauvegardes : à conserver), `Logs\`, `Server\acore\configs\`
(configurations générées à chaque démarrage), `Client\` (votre client, jamais redistribué).

## 27. Ports utilisés

| Port | Service | Écoute |
|---|---|---|
| 3316 | MySQL | 127.0.0.1 |
| 3725 | authserver | 127.0.0.1 |
| 8086 | worldserver | 127.0.0.1 |
| 15911 | pont IA (si activé) | 127.0.0.1 |
| 1119, 8081, 8084, 8096 | HermesProxy (client 3.4.3) | 127.0.0.1 |
| 11011 TCP et UDP | multijoueur (partie ouverte seulement) | toutes interfaces |

Les éditions Vanilla (3315/3724/8085) et BC (3726/8087) peuvent tourner en même temps.

## 28. Options de la ligne de commande

`--start`, `--play`, `--quit-after N`, `--tab <onglet>` (dont `multiplayer`), `--do backup|verify|repair|diagnostic|restore <zip>|botdel|reimportworld|mmaps|modon|modoff|modreset <id>|acccreate <compte> <mdp> [gm]|console <commande>|playprofile <profil>`,
`--net host|join <fichier>|leave`, `--invite <libellé>` (tests ; `HOMECRAFT_NET_CODE_DIR` reçoit les codes),
`--install-to <dossier>`, `--screenshots <dossier>`.

## 29. Commandes MJ

La liste complète (699 commandes d'AzerothCore, avec niveau requis et aide) est dans
[Commandes-GM.md](Commandes-GM.md), générée depuis la base livrée (`Build\doc-tools\New-GmCommandList.ps1`).

## 30. Mentions légales

HomeCraft Edition WoTLK © 2026 BlaMacfly, licence propriétaire (`LICENCE.txt`). AzerothCore : GPL v2 ; mod-playerbots : AGPL v3
(les correctifs HomeCraft du module suivent cette licence) ; MySQL Community : GPL v2 ; HermesProxy : GPL v3 ; Keira3 : AGPL v3.
World of Warcraft est une marque de Blizzard Entertainment, sans lien avec ce projet.
