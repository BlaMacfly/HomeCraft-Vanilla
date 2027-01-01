<#
.SYNOPSIS
    Construit la version portable distribuable dans Build/package/HomeCraft-Edition-WoTLK-v<version>/ : launcher, serveur
    AzerothCore (avec ses modèles de configuration et extracteurs), MySQL 8.4 portable allégé, dumps compressés, HeidiSQL,
    Keira3, scripts, documentation des joueurs, licences et sources, manifeste de fichiers (empreintes) et SHA256SUMS.txt.
    Avec -Zip, produit aussi l'archive .zip. Porté de ../HomeCraft/Build/New-Package.ps1 (édition Vanilla).
.DESCRIPTION
    Jamais inclus : Client/ (client du joueur), Server/Data/ (données extraites du client : le launcher les extrait du
    client du joueur au premier lancement), UserData/ (bases, identifiants, réglages), Logs/, les .conf générés
    (identifiants SQL), Build/src (clones), symboles de débogage et bibliothèques de liaison de MySQL.
    Le launcher n'est pas signé (aucun certificat de signature de code pour l'édition WoTLK) : avertissement seulement.
#>
[CmdletBinding()]
param(
    [switch]$Zip,
    # Dossier des binaires du cœur 1.0 compilé (bin\RelWithDebInfo du dossier de build de Build-Core.ps1) : ses .exe remplacent ceux de l'installation.
    [string]$CoreBin = '',
    # Sources du cœur compilé (modules) : données de mod-playerbots à livrer pour une base neuve.
    [string]$CoreSource = '',
    # Installation qui fournit les binaires et composants tiers (gitignorés) : par défaut ce dossier, ou HOMECRAFT_WOTLK_ROOT.
    [string]$Install = $(if ($env:HOMECRAFT_WOTLK_ROOT) { $env:HOMECRAFT_WOTLK_ROOT } else { Split-Path -Parent $PSScriptRoot })
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$install = (Resolve-Path $Install).Path
if (-not (Test-Path (Join-Path $install 'Server\acore\worldserver.exe'))) { throw "installation sans serveur compilé : $install (-Install)" }
$cargo = Get-Content (Join-Path $root 'Launcher\Cargo.toml') -Raw
$version = [regex]::Match($cargo, '(?m)^version\s*=\s*"([^"]+)"').Groups[1].Value
$name = "HomeCraft-Edition-WoTLK-v$version"
$out = Join-Path $PSScriptRoot "package\$name"
$launcher = Join-Path $root 'Launcher\target\release\homecraft-wotlk-launcher.exe'
if (-not (Test-Path $launcher)) { throw "Launcher non compilé : $launcher (cargo build --release dans Launcher)" }
if (-not (Get-AuthenticodeSignature $launcher).SignerCertificate) { Write-Warning "Launcher non signé : Windows SmartScreen avertira au premier lancement." }

function Step { param($m) Write-Host "[$(Get-Date -Format HH:mm:ss)] $m" }
if (Test-Path $out) { Remove-Item -Recurse -Force $out }
New-Item -ItemType Directory -Force $out | Out-Null
function CopyTree { param($src, $dst, [string[]]$Exclude = @())
    New-Item -ItemType Directory -Force $dst | Out-Null
    $src = (Resolve-Path $src).Path.TrimEnd('\')
    Get-ChildItem $src -Recurse -File | ForEach-Object {
        $rel = $_.FullName.Substring($src.Length + 1)
        if ($Exclude | Where-Object { $rel -like $_ }) { return }
        $to = Join-Path $dst $rel
        New-Item -ItemType Directory -Force (Split-Path $to) | Out-Null
        Copy-Item $_.FullName $to
    }
}

Step "Launcher"
Copy-Item $launcher (Join-Path $out 'HomeCraft Edition WoTLK.exe')

Step "Serveur AzerothCore (binaires, modèles .conf.dist, extracteurs) — installation : $install"
$acore = Join-Path $install 'Server\acore'
foreach ($f in 'worldserver.exe', 'authserver.exe', 'map_extractor.exe', 'vmap4_extractor.exe', 'vmap4_assembler.exe', 'mmaps_generator.exe', 'configs\worldserver.conf.dist', 'configs\modules\playerbots.conf.dist') {
    if (-not (Test-Path (Join-Path $acore $f))) { throw "Server\acore\$f absent" }
}
$ws = (Get-Item (Join-Path $acore 'worldserver.exe')).VersionInfo
# Les .conf (sans .dist) sont générés par le launcher et contiennent les identifiants SQL : jamais livrés.
CopyTree $acore (Join-Path $out 'Server\acore') -Exclude @('configs\*.conf', 'configs\modules\*.conf', 'Crashes\*', '*.pdb', '*.log', '*.exe.*')
if ($CoreBin) {
    foreach ($e in Get-ChildItem $CoreBin -Filter '*.exe') { Copy-Item $e.FullName (Join-Path $out "Server\acore\$($e.Name)") -Force }
    $ws = (Get-Item (Join-Path $out 'Server\acore\worldserver.exe')).VersionInfo
}
Step "   worldserver : $($ws.ProductVersion)"
if ($ws.ProductVersion -notmatch 'homecraft-1\.0') { Write-Warning "worldserver sans les correctifs 1.0 (branche homecraft-1.0) : multisession et IA des bots indisponibles (-CoreBin)" }
New-Item -ItemType Directory -Force (Join-Path $out 'Server\Config') | Out-Null

Step "Dumps des bases (compressés uniquement)"
$sql = Join-Path $install 'Server\Database\sql'
New-Item -ItemType Directory -Force (Join-Path $out 'Server\Database\sql') | Out-Null
foreach ($f in 'acore_auth_schema.sql.gz', 'acore_characters_schema.sql.gz', 'acore_world.sql.gz') {
    if (-not (Test-Path (Join-Path $sql $f))) { throw "Server\Database\sql\$f absent" }
    Copy-Item (Join-Path $sql $f) (Join-Path $out "Server\Database\sql\$f")
}
New-Item -ItemType Directory -Force (Join-Path $out 'Server\Database\custom') | Out-Null
if (Test-Path (Join-Path $install 'Server\Database\custom')) { CopyTree (Join-Path $install 'Server\Database\custom') (Join-Path $out 'Server\Database\custom') }
# Données des modules pour acore_characters (le dump n'en a que le schéma, et sa table updates les marque appliquées :
# sans elles, mod-playerbots n'a aucun nom et ne crée aucun bot sur une base neuve ; Test-Integration du 2026-12-13).
if (-not $CoreSource) { $CoreSource = Join-Path (Split-Path -Parent $MyInvocation.MyCommand.Path) 'src\sylvaniacore-wotlk-1.0' }
$pbData = Join-Path $CoreSource 'modules\mod-playerbots\data\sql\characters\base'
if (-not (Test-Path (Join-Path $pbData 'playerbots_names.sql'))) { throw "données de mod-playerbots introuvables ($pbData) : -CoreSource" }
$cc = Join-Path $out 'Server\Database\custom\acore_characters'
New-Item -ItemType Directory -Force $cc | Out-Null
foreach ($n in 'playerbots_names.sql', 'playerbots_guild_names.sql', 'playerbots_arena_team_names.sql') { Copy-Item (Join-Path $pbData $n) (Join-Path $cc "mod-playerbots-$n") }

Step "SQL d'installation de acore_playerbots (Server\Database\source, SourceDirectory du serveur)"
# Aucun dump n'est livré pour acore_playerbots : worldserver la crée lui-même au premier démarrage (base vide) puis la
# tient à jour, avec ces fichiers. Sans eux, SourceDirectory vide renvoyait au chemin des sources compilé dans le
# binaire (C:/hc10, poste de build) : « Could not populate the Playerbots database » et arrêt immédiat du serveur chez
# tous les utilisateurs de la 1.0.2 (correctif du 2026-12-30). Disposition identique au dépôt (convention de l'updater).
$pbSrc = Join-Path $CoreSource 'modules\mod-playerbots\data\sql\playerbots'
$pbOut = Join-Path $out 'Server\Database\source\modules\mod-playerbots\data\sql\playerbots'
if (-not (Test-Path (Join-Path $pbSrc 'base\updates_include.sql'))) { throw "SQL de acore_playerbots introuvables ($pbSrc) : -CoreSource" }
foreach ($d in 'base', 'updates', 'custom', 'archive') {
    New-Item -ItemType Directory -Force (Join-Path $pbOut $d) | Out-Null
    if (Test-Path (Join-Path $pbSrc $d)) { CopyTree (Join-Path $pbSrc $d) (Join-Path $pbOut $d) }
}
$pbCount = @(Get-ChildItem (Join-Path $pbOut 'base') -Filter '*.sql').Count
if ($pbCount -lt 20) { throw "SQL de base de acore_playerbots incomplets ($pbCount fichiers dans $pbOut\base)" }
Step "   $pbCount fichiers de base, $(@(Get-ChildItem (Join-Path $pbOut 'updates') -Filter '*.sql').Count) mises à jour"

Step "Défis Sylvania (Sylvania-Challenges, Build/manifest.json) : modèles .conf.dist, correctifs SQL, addon Survival"
# Correctifs appliqués une fois par base par le launcher, y compris sur une installation existante (fichiers idempotents ;
# le nom du fichier sert de repère dans <base>.homecraft_migrations : ne jamais renommer un fichier livré).
$cm = Join-Path $CoreSource 'modules\mod-challenge-modes'
$sv = Join-Path $CoreSource 'modules\mod-survival'
if (-not (Test-Path (Join-Path $sv 'src\Survival.cpp'))) { throw "mod-survival absent de $CoreSource : Build\Update-SylvaniaChallenges.ps1" }
$migrations = @(
    @('acore_auth', "$cm\data\sql\db-auth\base\sylvania_account_vp.sql", '2026_11_08_sylvania_challenges_account_vp.sql'),
    @('acore_characters', "$cm\data\sql\db-characters\base\sylvania_challenge_tables.sql", '2026_11_08_sylvania_challenges_tables.sql'),
    @('acore_world', "$cm\data\sql\db-world\base\challenge_mode_gobject.sql", '2026_11_08_sylvania_challenges_altar.sql'),
    @('acore_world', "$sv\sql\world\2026_11_07_00_survival_hunger.sql", '2026_11_08_sylvania_survival_hunger_aura.sql')
)
foreach ($m in $migrations) {
    $d = Join-Path $out "Server\Database\migrations\$($m[0])"
    New-Item -ItemType Directory -Force $d | Out-Null
    Copy-Item $m[1] (Join-Path $d $m[2])
}
# Correctifs SQL propres à HomeCraft (Build\sql\migrations\<base>\*.sql), même mécanisme : sanctum Rubis (DBC complétés
# par la base pour les clients frFR modifiés qui n'ont ni la zone 4987 ni les difficultés de la carte 724).
$own = Join-Path $PSScriptRoot 'sql\migrations'
if (Test-Path $own) { CopyTree $own (Join-Path $out 'Server\Database\migrations') }
foreach ($dist in @(Get-ChildItem "$cm\conf", "$sv\conf" -Filter '*.conf.dist')) { Copy-Item $dist.FullName (Join-Path $out "Server\acore\configs\modules\$($dist.Name)") -Force }
CopyTree "$sv\addon\SylvaniaSurvival" (Join-Path $out 'Server\AddOns\SylvaniaSurvival')

Step "MySQL 8.4 portable allégé (sans symboles de débogage, bibliothèques de liaison ni DLL de débogage)"
CopyTree (Join-Path $install 'Server\Database\mysql') (Join-Path $out 'Server\Database\mysql') -Exclude @('*.pdb', '*.lib', 'bin\*-debug.dll', 'include\*', 'mysql-test\*', 'lib\plugin\debug\*', 'docs\*')

Step "Runtime Visual C++ 2015-2022 à côté des programmes (déploiement local autorisé par Microsoft pour Microsoft.VC143.CRT)"
# Sans lui, worldserver, authserver, les extracteurs et MySQL exigent le « Visual C++ Redistributable » installé dans
# Windows (Tests\Test-Dependencies.ps1 le détecte).
$crt = Get-ChildItem 'C:\BuildTools\VC\Redist\MSVC', 'C:\Program Files*\Microsoft Visual Studio\*\*\VC\Redist\MSVC' -Directory -ErrorAction SilentlyContinue |
    ForEach-Object { Get-ChildItem (Join-Path $_.FullName 'x64') -Directory -Filter 'Microsoft.VC14*.CRT' -ErrorAction SilentlyContinue } |
    Sort-Object { $_.Parent.Parent.Name } -Descending | Select-Object -First 1
if (-not $crt) { throw "runtime Visual C++ redistribuable introuvable (Visual Studio Build Tools 2022, dossier VC\Redist\MSVC\<version>\x64\Microsoft.VC143.CRT)" }
Step "   $($crt.FullName)"
foreach ($d in 'Server\acore', 'Server\Database\mysql\bin') {
    Get-ChildItem $crt.FullName -Filter '*.dll' | ForEach-Object { Copy-Item $_.FullName (Join-Path $out "$d\$($_.Name)") -Force }
}

Step "HeidiSQL, Keira3 (exécutable officiel compilé depuis sa balise, livré inchangé), scripts d'exploitation"
CopyTree (Join-Path $install 'Tools\HeidiSQL') (Join-Path $out 'Tools\HeidiSQL') -Exclude @('portable_settings.txt', '*.log')
CopyTree (Join-Path $install 'Tools\Keira3') (Join-Path $out 'Tools\Keira3')
Get-ChildItem (Join-Path $root 'Tools') -Filter '*.ps1' | ForEach-Object { Copy-Item $_.FullName (Join-Path $out "Tools\$($_.Name)") }

Step "Documentation des joueurs"
# Les notes de développement restent dans le dépôt. Le manifeste de fichiers (plus bas) est calculé sur ce contenu.
New-Item -ItemType Directory -Force (Join-Path $out 'Documentation') | Out-Null
foreach ($doc in 'Manuel-Utilisateur.md', 'Commandes-GM.md') { Copy-Item (Join-Path $root "Documentation\$doc") (Join-Path $out "Documentation\$doc") }
CopyTree (Join-Path $root 'Documentation\images\manuel') (Join-Path $out 'Documentation\images\manuel')
Copy-Item (Join-Path $PSScriptRoot 'package-files\LISEZMOI.txt') (Join-Path $out 'LISEZMOI.txt')
Copy-Item (Join-Path $root 'CHANGELOG.md') (Join-Path $out 'CHANGELOG.md')
New-Item -ItemType Directory -Force (Join-Path $out 'Build') | Out-Null
Copy-Item (Join-Path $PSScriptRoot 'manifest.json') (Join-Path $out 'Build\manifest.json')

Step "Licences et sources"
$lic = Join-Path $out 'LICENCES'
New-Item -ItemType Directory -Force $lic | Out-Null
Copy-Item (Join-Path $root 'LICENCE.txt') (Join-Path $out 'LICENCE.txt')
Copy-Item (Join-Path $root 'LICENCE.txt') (Join-Path $lic 'HomeCraft-Licence.txt')
foreach ($f in Get-ChildItem (Join-Path $install 'Server\Database\mysql') -File | Where-Object { $_.Name -match '^(LICENSE|README)' }) { Copy-Item $f.FullName (Join-Path $lic "MySQL-$($f.Name).txt") }
foreach ($f in 'gpl.txt', 'license.txt') { $p = Join-Path $install "Tools\HeidiSQL\$f"; if (Test-Path $p) { Copy-Item $p (Join-Path $lic "HeidiSQL-$f") } }
foreach ($f in 'LICENSE.Keira3.txt', 'LICENSE.electron.txt', 'LICENSES.chromium.html') { $p = Join-Path $install "Tools\Keira3\$f"; if (Test-Path $p) { Copy-Item $p (Join-Path $lic "Keira3-$f") } }
foreach ($f in 'LICENSE', 'LICENSE-AGPL3', 'NOTICE.md', 'AUTHORS.md') { Copy-Item (Join-Path $CoreSource "..\sylvania-challenges\$f") (Join-Path $lic "Sylvania-Challenges-$f$(if ($f -notmatch '\.') { '.txt' })") }
# Licences des crates Rust (cargo metadata)
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
$metaFile = Join-Path $env:TEMP 'homecraft-wotlk-cargo-metadata.json'
Push-Location (Join-Path $root 'Launcher')
cmd /c "cargo metadata --format-version 1 --locked --offline > `"$metaFile`" 2>nul"
Pop-Location
$meta = Get-Content $metaFile -Raw | ConvertFrom-Json
$crates = $meta.packages | Where-Object { $_.name -ne 'homecraft-wotlk-launcher' } | Sort-Object name | ForEach-Object { "| $($_.name) | $($_.version) | $($_.license) |" }
$keira = (Get-Content (Join-Path $PSScriptRoot 'manifest.json') -Raw | ConvertFrom-Json).components | Where-Object id -eq 'keira3-windows'
$challenges = (Get-Content (Join-Path $PSScriptRoot 'manifest.json') -Raw | ConvertFrom-Json).components | Where-Object id -eq 'sylvania-challenges'
$sources = @("# Sources et licences", "", "Package HomeCraft Edition WoTLK v$version généré le $(Get-Date -Format 'yyyy-MM-dd HH:mm').", "",
    "## Composants", "", "| Composant | Version / commit | Source | Licence |", "|---|---|---|---|",
    "| Serveur AzerothCore (worldserver, authserver, extracteurs), fork SylvaniaCore-WoTLK | $($ws.ProductVersion) | https://github.com/azerothcore/azerothcore-wotlk (amont) | GPL-2.0 |",
    "| Module mod-playerbots (et correctif du cœur « Playerbot ») | f76c2863 (avril 2026) | https://github.com/liyunfan1223/mod-playerbots | AGPL-3.0 |",
    "| MySQL Community Server (portable) | 8.4.9 | https://dev.mysql.com/downloads/mysql/ | GPL-2.0 avec exception FOSS universelle |",
    "| OpenSSL (libcrypto-3-x64.dll, libssl-3-x64.dll, legacy.dll) | 3.5 | https://www.openssl.org | Apache-2.0 |",
    "| HeidiSQL | portable | https://www.heidisql.com | GPL-2.0 |",
    "| Keira3 | $($keira.tag) ($($keira.commit)) | $($keira.source) | AGPL-3.0 |",
    "| Défis Sylvania : mod-challenge-modes (version Sylvania), mod-survival, addon SylvaniaSurvival (Server\AddOns) | $($challenges.tag) ($($challenges.commit)) | $($challenges.source) | MIT, en-têtes AGPL-3.0 conservés : LICENCES\Sylvania-Challenges-* |",
    "| HomeCraft Edition WoTLK (launcher, scripts, documentation, identité visuelle) | v$version | Sources\Launcher, Sources\Build, Tools (ce package) | Propriétaire : LICENCE.txt |", "",
    "Les licences des composants tiers ci-dessus s'appliquent uniquement à ces composants ; la licence HomeCraft ne les restreint pas.", "",
    "## Modifications apportées aux composants", "",
    "- **Serveur AzerothCore** : compilé par HomeCraft (Sources\Build\Build-Core.ps1, Visual Studio Build Tools 2022, Boost 1.87) depuis le fork du royaume « The Kingdom of Sylvania » avec le correctif Playerbot du cœur (Sources\Build\playerbot-core-89b810b2f.patch) et **Sources\Build\azerothcore-patches\homecraft.patch** (plusieurs sessions par compte, déconnexion en mode absent refusée : options HomeCraft.*), ainsi que **Sources\Build\azerothcore-patches\client-modifie.patch** (map_extractor lit aussi les patchs ajoutés au client comme le jeu ; zone du sanctum Rubis absente tolérée).",
    "- **Module mod-playerbots** : **Sources\Build\azerothcore-patches\playerbots-llm.patch** (interface vers le pont IA local du launcher, options AiPlayerbot.HomeCraftLLM.*).",
    "- **Keira3** : aucune modification (exécutable compilé depuis la balise indiquée, livré tel quel).", "",
    "Le code source des composants sous GPL/AGPL est disponible aux adresses ci-dessus ; les correctifs HomeCraft sont dans Sources\Build. Sur demande, l'éditeur de ce package fournit une copie complète du code source correspondant aux binaires livrés.", "",
    "## Bibliothèques Rust du launcher (licences déclarées par les auteurs)", "", "| Crate | Version | Licence |", "|---|---|---|") + $crates
[System.IO.File]::WriteAllText((Join-Path $lic 'SOURCES.md'), ($sources -join "`r`n"), (New-Object System.Text.UTF8Encoding $false))
$src = Join-Path $out 'Sources\Launcher'
CopyTree (Join-Path $root 'Launcher\src') (Join-Path $src 'src')
CopyTree (Join-Path $root 'Launcher\assets') (Join-Path $src 'assets')
foreach ($f in 'Cargo.toml', 'Cargo.lock', 'build.rs') { Copy-Item (Join-Path $root "Launcher\$f") (Join-Path $src $f) }
CopyTree $PSScriptRoot (Join-Path $out 'Sources\Build') -Exclude @('package\*', 'downloads\*', 'src\*', 'tmp\*', 'files-manifest.json', '*.log')

Step "Manifeste de fichiers et SHA256SUMS"
$files = New-Object System.Collections.Generic.List[object]
$sums = New-Object System.Collections.Generic.List[string]
Get-ChildItem $out -Recurse -File | Sort-Object FullName | ForEach-Object {
    $rel = $_.FullName.Substring($out.Length + 1)
    if ($rel -in 'Build\files-manifest.json', 'SHA256SUMS.txt') { return }
    $h = (Get-FileHash -Algorithm SHA256 $_.FullName).Hash.ToLowerInvariant()
    $files.Add([pscustomobject]@{ path = $rel; size = $_.Length; sha256 = $h })
    $sums.Add("$h  $($rel -replace '\\','/')")
}
$manifest = [pscustomobject]@{ generated = (Get-Date -Format 'yyyy-MM-dd HH:mm:ss'); version = $version; files = $files }
[System.IO.File]::WriteAllText((Join-Path $out 'Build\files-manifest.json'), ($manifest | ConvertTo-Json -Depth 4), (New-Object System.Text.UTF8Encoding $false))
[System.IO.File]::WriteAllText((Join-Path $out 'SHA256SUMS.txt'), (($sums -join "`n") + "`n"), (New-Object System.Text.UTF8Encoding $false))

# Garde-fous : rien du client, des données extraites ni des données de l'utilisateur ; aucun .conf généré.
$bad = @(Get-ChildItem $out -Recurse -File | ForEach-Object { $_.FullName.Substring($out.Length + 1) } | Where-Object {
    $_ -like 'Client\*' -or $_ -like 'Server\Data\*' -or $_ -like 'UserData\*' -or $_ -like 'Logs\*' -or $_ -match '\.(MPQ|wtf)$' -or $_ -match '^Server\\acore\\configs\\.*\.conf$' -or $_ -match '\.(pem|key|pfx)$' })
if ($bad.Count) { throw "Fichiers interdits dans le package : $($bad | Select-Object -First 10)" }

$total = (Get-ChildItem $out -Recurse -File | Measure-Object Length -Sum).Sum
Step ("Package : {0} fichiers, {1:N0} Mo -> {2}" -f $files.Count, ($total / 1MB), $out)
if ($Zip) {
    $zipPath = Join-Path $PSScriptRoot "package\$name.zip"
    if (Test-Path $zipPath) { Remove-Item $zipPath }
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    [System.IO.Compression.ZipFile]::CreateFromDirectory($out, $zipPath, [System.IO.Compression.CompressionLevel]::Optimal, $true)
    Step ("Archive : {0:N0} Mo -> {1}" -f ((Get-Item $zipPath).Length / 1MB), $zipPath)
}
