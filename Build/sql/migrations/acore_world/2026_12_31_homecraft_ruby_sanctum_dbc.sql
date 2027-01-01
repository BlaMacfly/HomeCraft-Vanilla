-- HomeCraft Edition WoTLK 1.0.3 (2026-12-31) : sanctum Rubis jouable avec les clients frFR modifiés.
-- Certains clients frFR (wowdecomp x64) n'ont, dans aucune de leurs archives, ni la zone 4987 (AreaTable.dbc) ni les
-- difficultés de la carte 724 (MapDifficulty.dbc) ; le serveur extrait ses DBC de ce client. AzerothCore fusionne au
-- chargement les lignes de ces tables `*_dbc` avec les fichiers (DBCStores.cpp, LOAD_DBC) : ces cinq lignes complètent
-- les DBC du serveur. Valeurs relevées dans les DBC 3.3.5a (enUS) : AreaTable 4987 et MapDifficulty 750 à 753.
-- Idempotent (REPLACE) ; sans effet si le client possède déjà ces entrées (mêmes valeurs).
-- Appliqué une fois par base par le launcher (Server/Database/migrations, table homecraft_migrations).

REPLACE INTO `areatable_dbc` (`ID`, `ContinentID`, `ParentAreaID`, `AreaBit`, `Flags`, `SoundProviderPref`,
    `SoundProviderPrefUnderwater`, `AmbienceID`, `ZoneMusic`, `IntroSound`, `ExplorationLevel`,
    `AreaName_Lang_enUS`, `AreaName_Lang_frFR`, `AreaName_Lang_Mask`, `FactionGroupMask`,
    `LiquidTypeID_1`, `LiquidTypeID_2`, `LiquidTypeID_3`, `LiquidTypeID_4`, `MinElevation`, `Ambient_Multiplier`, `Lightid`)
VALUES (4987, 724, 0, 3617, 0, 0, 0, 363, 566, 0, 0, 'The Ruby Sanctum', 'Le sanctum Rubis', 16712190, 0, 0, 0, 0, 0, -500, 1, 0);

REPLACE INTO `mapdifficulty_dbc` (`ID`, `MapID`, `Difficulty`, `Message_Lang_enUS`, `Message_Lang_frFR`,
    `Message_Lang_Mask`, `RaidDuration`, `MaxPlayers`, `Difficultystring`)
VALUES
    (750, 724, 0, 'You must be level 80 and in a raid group to enter.', 'Vous devez être de niveau 80 et dans un groupe de raid pour entrer.', 16712190, 604800, 10, 'RAID_DIFFICULTY_10PLAYER'),
    (751, 724, 1, 'You must be level 80 and in a raid group to enter.', 'Vous devez être de niveau 80 et dans un groupe de raid pour entrer.', 16712190, 604800, 25, 'RAID_DIFFICULTY_25PLAYER'),
    (752, 724, 2, 'You must be level 80 and in a raid group to enter.', 'Vous devez être de niveau 80 et dans un groupe de raid pour entrer.', 16712190, 604800, 10, 'RAID_DIFFICULTY_10PLAYER'),
    (753, 724, 3, 'You must be level 80 and in a raid group to enter.', 'Vous devez être de niveau 80 et dans un groupe de raid pour entrer.', 16712190, 604800, 25, 'RAID_DIFFICULTY_25PLAYER');
