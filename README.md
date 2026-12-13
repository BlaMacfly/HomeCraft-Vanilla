<p align="center">
  <img src="Documentation/images/logo.png" alt="HomeCraft Edition BC" width="200">
</p>

<h1 align="center">HomeCraft Edition BC</h1>

<p align="center">
  <strong>World of Warcraft: The Burning Crusade 2.4.3 en solo, hors ligne, en français.</strong><br>
  Un serveur local automatisé, des compagnons et des bots contrôlés par l'ordinateur, un launcher à un seul bouton.
</p>

Édition personnelle de **World of Warcraft: The Burning Crusade 2.4.3** (client build 8606, frFR) jouable en solo,
avec un launcher Windows écrit en Rust qui démarre et surveille tout le serveur local : MariaDB portable, serveur
d'authentification et serveur monde **CMaNGOS mangos-tbc**, compagnons et bots du module **PlayerBots**, hôtel des
ventes approvisionné (AHBot), interface et textes en français. Tout fonctionne sur 127.0.0.1, sans compilation ni
installation côté joueur.

**Version 1.0.0** (mêmes fonctions que HomeCraft Edition Vanilla 1.0.0) : multijoueur intégré au launcher (liaison
chiffrée Noise, invitations révocables, UPnP, perçage de NAT), plusieurs personnages d'un même compte en même temps
(multiboxing) et pas d'expulsion AFK (correctifs du serveur), profils de lancement (compte prérempli, personnage
présélectionné, mot de passe chiffré), IA des bots par un modèle de langage (7 fournisseurs, clé chiffrée), interface
en français ou en anglais. **1.0.1** : bouton « Low Computer » (serveur allégé sans bots pour les PC de 4 Go), premier
démarrage patient mais jamais bloqué indéfiniment, mot de passe des profils tapé quand l'écran de connexion est prêt.
Manuel : `Documentation/Manuel-Utilisateur.md` ; état réel de chaque fonction : `docs/IMPLEMENTATION_VALIDATION.md`.

Branche sœur de [HomeCraft Edition Vanilla](https://github.com/BlaMacfly/HomeCraft-Vanilla) (branche `main`, 1.12.1
sur VMaNGOS) : même launcher, même disposition, adapté à TBC.

![Accueil du launcher](Documentation/images/launcher-home.png)

## Contenu de cette branche

| Dossier | Contenu |
|---|---|
| `Launcher/` | launcher Rust (eframe/egui 0.32, client MySQL pur Rust), un seul exécutable |
| `Tools/` | scripts PowerShell d'exploitation (MariaDB, import des bases, configurations, extraction des données du client, harnais serveur) ; `Tools/Localisation/` : outils de mesure et de complément des traductions françaises |
| `Build/` | manifeste des composants figés (URL, commit, SHA-256), téléchargement, compilation du serveur (`Build-Cmangos.ps1` + `cmangos-patches/`), signature, manifeste de fichiers, packaging portable |
| `Server/Database/custom/` | compléments appliqués après l'import de TBC-DB : correctif de schéma `locales_gameobject`, traductions françaises |
| `Tests/` | tests d'intégration rejouables (fiabilité, package), tests de bout en bout 1.0 (`Test-Multisession`, `Test-Network`, `Test-AI`, `Test-Profiles`, `Test-LowComputer`, `Test-GmFly`), `Test-Integration` (base neuve) et `Test-Dependencies` sur le package, sur une copie isolée (`New-TestCopy.ps1`), client de test du protocole 2.4.3 (`wowclient`, Rust) |
| `Documentation/` | audit, construction, adaptation du launcher, inventaire de la localisation |

Ne sont **jamais** versionnés : le client du jeu, les données extraites du client, les données personnelles
(`UserData/`), les journaux, ni les binaires tiers (récupérés par `Build/Get-Components.ps1` d'après
`Build/manifest.json`).

## Composants (figés dans `Build/manifest.json`)

CMaNGOS mangos-tbc (commit 15b6ddb4, GPL-2) et module playerbots (commit 81fea4c), **compilés par
`Build/Build-Cmangos.ps1`** avec les correctifs `Build/cmangos-patches/homecraft.patch` (sessions multiples, AFK) et
`playerbots.patch` (pont IA) ; Boost 1.87 et zlib 1.3.2 (compilation) ; TBC-DB (GPL-3) ; MariaDB 11.8.9 (GPL-2) ;
HeidiSQL 12.21 (GPL-2). Le build officiel « with-all » reste dans le manifeste (extracteurs de référence).

## Licence

Launcher, scripts et documentation : licence propriétaire HomeCraft (`LICENCE.txt` : usage personnel, lecture du
code autorisée). Les composants tiers et les compléments de base de données dérivés de projets GPL restent sous leurs
licences. World of Warcraft et The Burning Crusade sont des marques de Blizzard Entertainment, Inc. ; HomeCraft est
une création indépendante, sans lien avec Blizzard.
