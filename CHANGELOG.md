# Historique — HomeCraft Edition WoTLK

## 1.0.0 (en cours de validation, 2026-11-01)

Portage des fonctions de HomeCraft Edition Vanilla 1.0. Statut de chaque fonction : `docs/IMPLEMENTATION_VALIDATION.md`.

- **Multijoueur intégré** : partie privée entre amis dans le launcher (Noise sur TCP, invitations `HC2-` révocables, UPnP,
  perçage de NAT STUN/QUIC avec code de réponse `HCR-`), port 11012 ; seuls l'authentification et le monde de l'hôte sont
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
