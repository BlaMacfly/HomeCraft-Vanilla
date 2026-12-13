<#
.SYNOPSIS
    Compile CMaNGOS mangos-tbc avec le module playerbots (et l'AHBot) depuis les sources locales figées
    (Build\downloads, SHA-256 du manifeste), avec les correctifs HomeCraft (Build\cmangos-patches), et installe
    serveur, extracteurs et DLL dans Server\mangos-tbc.
.DESCRIPTION
    - homecraft.patch (GPL-2.0 comme CMaNGOS) : sessions multiples par compte (HomeCraft.AllowMultipleSessionsPerAccount,
      HomeCraft.MaxSessionsPerAccount), pas d'expulsion AFK (HomeCraft.DisableAfkKick), option -p de mangosd prise en
      compte, démarrage sans mmaps, build 8610 accepté (Wow.exe 2.4.3 repackagé). Porté du correctif de l'édition Vanilla
      (CMaNGOS Classic).
    - playerbots.patch : repli et intentions du pont IA (PlayerbotLLMInterface), « rndbot reload » en console.
    Boost 1.87 précompilé : Build\downloads\boost-1.87.0-windows-2022-msvc-static-x86.tar.gz (copie locale de l'archive
    du Vanilla, même SHA-256), nécessaire à la compilation uniquement. Aucun téléchargement : un fichier absent arrête
    le script. Travail dans Build\tmp (ignoré par git).
.PARAMETER WorkDir
    Dossier de travail (sources et compilation). Un chemin court est préférable : MSBuild et les sources de
    recastnavigation dépassent 260 caractères depuis un dossier profond.
.PARAMETER InstallTo
    Dossier d'installation (défaut Server\mangos-tbc). Un serveur déjà présent est renommé, jamais supprimé.
#>
[CmdletBinding()]
param([switch]$NoInstall, [string]$InstallTo = '', [string]$Downloads = '', [string]$WorkDir = '')
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\..\Tools\Common.ps1"
$downloads = if ($Downloads) { $Downloads } else { Join-Path $PSScriptRoot 'downloads' }
$work = if ($WorkDir) { $WorkDir } else { Join-Path $PSScriptRoot 'tmp' }
$src = Join-Path $work 'cmangos-src'
$bots = Join-Path $src 'src\modules\PlayerBots'
$build = Join-Path $work 'cmangos-build'
$boost = Join-Path $work 'boost'
$cmake = 'C:\BuildTools\Common7\IDE\CommonExtensions\Microsoft\CMake\CMake\bin\cmake.exe'
$msbuild = 'C:\BuildTools\MSBuild\Current\Bin\MSBuild.exe'
$tar = Join-Path $env:SystemRoot 'System32\tar.exe'
foreach ($t in $cmake, $msbuild) { if (-not (Test-Path $t)) { throw "introuvable : $t (Build Tools 2022 avec les outils CMake)" } }
$manifest = Get-Content (Join-Path $PSScriptRoot 'manifest.json') -Raw -Encoding UTF8 | ConvertFrom-Json

function Get-Verified([string]$id) {
    $c = @($manifest.components) + @($manifest.sources) | Where-Object { $_.id -eq $id } | Select-Object -First 1
    if (-not $c) { throw "composant $id absent du manifeste" }
    $f = Join-Path $downloads $c.file
    if (-not (Test-Path $f)) { throw "absent : $f (aucun téléchargement automatique : demander l'accord de l'utilisateur)" }
    $sha = (Get-FileHash -Algorithm SHA256 $f).Hash.ToLowerInvariant()
    if ($sha -ne $c.sha256) { throw "$($c.file) : SHA-256 $sha, attendu $($c.sha256)" }
    return $f
}

# 1. Boost
if (-not (Test-Path (Join-Path $boost 'lib\cmake\Boost-1.87.0\BoostConfig.cmake'))) {
    $archive = Get-Verified 'boost-prebuilt'
    New-Item -ItemType Directory -Force $boost | Out-Null
    Write-Step "extraction de Boost 1.87"
    # tar signale deux entrées sans nom dans l'archive (code 1) : seul le fichier de configuration fait foi.
    cmd /c "`"$tar`" -xzf `"$archive`" --strip-components=1 -C `"$boost`" >nul 2>&1"
    if (-not (Test-Path (Join-Path $boost 'lib\cmake\Boost-1.87.0\BoostConfig.cmake'))) { throw "extraction de Boost incomplète" }
}

# 2. Sources neuves + correctifs. git apply hors dépôt et sans conversion des fins de ligne (PlayerbotAI.cpp est en CRLF).
if (Test-Path $src) { Remove-Item -Recurse -Force $src }
New-Item -ItemType Directory -Force $src, $bots | Out-Null
cmd /c "`"$tar`" -xf `"$(Get-Verified 'mangos-tbc-source')`" --strip-components=1 -C `"$src`" >nul 2>&1"
if (-not (Test-Path (Join-Path $src 'CMakeLists.txt'))) { throw "extraction des sources mangos-tbc échouée" }
cmd /c "`"$tar`" -xf `"$(Get-Verified 'cmangos-playerbots-source')`" --strip-components=1 -C `"$bots`" >nul 2>&1"
if (-not (Test-Path (Join-Path $bots 'CMakeLists.txt'))) { throw "extraction des sources playerbots échouée" }
# Le dossier de travail peut se trouver dans un dépôt git (Build\tmp du projet) : git apply y appliquerait les chemins
# par rapport à la racine de ce dépôt et ignorerait tout sans erreur. GIT_CEILING_DIRECTORIES l'empêche de le trouver.
$ceiling = $env:GIT_CEILING_DIRECTORIES
$env:GIT_CEILING_DIRECTORIES = $work
try {
    foreach ($p in @(@($src, 'homecraft.patch'), @($bots, 'playerbots.patch'))) {
        $patch = Join-Path $PSScriptRoot "cmangos-patches\$($p[1])"
        Push-Location $p[0]
        try { cmd /c "git -c core.autocrlf=false apply --whitespace=nowarn `"$patch`"" } finally { Pop-Location }
        if ($LASTEXITCODE -ne 0) { throw "$($p[1]) ne s'applique pas" }
    }
} finally { $env:GIT_CEILING_DIRECTORIES = $ceiling }
if (-not (Select-String -Path (Join-Path $src 'src\game\World\World.cpp') -Pattern 'HomeCraft.AllowMultipleSessionsPerAccount' -Quiet)) { throw "correctif multisession absent" }
if (-not (Select-String -Path (Join-Path $bots 'playerbot\PlayerbotLLMInterface.cpp') -Pattern 'TakeIntents' -Quiet)) { throw "correctif playerbots absent" }
Write-Step "sources mangos-tbc + playerbots + homecraft.patch + playerbots.patch"

# 3. zlib v1.3.2 (FetchContent de dep/src/CMakeLists.txt) : clone local au commit figé du manifeste, jamais téléchargé ici
# (copie du clone fait par la compilation de l'édition Vanilla : Build\tmp\...\zlib-src).
$zlib = Join-Path $work 'zlib-src'
$zlibCommit = (@($manifest.sources) | Where-Object { $_.id -eq 'zlib-source' }).commit
$head = if (Test-Path (Join-Path $zlib '.git')) { (cmd /c "git -C `"$zlib`" rev-parse HEAD 2>nul") } else { '' }
if ($head -ne $zlibCommit) { throw "zlib absent ou à un autre commit dans $zlib (attendu $zlibCommit, trouvé « $head »)" }

# 4. Compilation. FetchContent pointé sur les sources locales : CMaNGOS ne télécharge rien.
New-Item -ItemType Directory -Force $build | Out-Null
$botsCMake = $bots -replace '\\', '/'
$boostCMake = $boost -replace '\\', '/'
$zlibCMake = $zlib -replace '\\', '/'
# Le dossier de travail peut être dans un dépôt git (Build\tmp du projet) : sans plafond, CMaNGOS y lirait le commit du
# dépôt HomeCraft pour la bannière de mangosd (« Using commit hash » faux, constaté le 2026-11-01).
$env:GIT_CEILING_DIRECTORIES = $work
cmd /c "`"$cmake`" -S `"$src`" -B `"$build`" -G `"Visual Studio 17 2022`" -A x64 -DBUILD_PLAYERBOTS=ON -DBUILD_AHBOT=ON -DBUILD_EXTRACTORS=ON -DFETCHCONTENT_FULLY_DISCONNECTED=ON -DFETCHCONTENT_SOURCE_DIR_PLAYERBOTS=`"$botsCMake`" -DFETCHCONTENT_SOURCE_DIR_ZLIB=`"$zlibCMake`" -DBOOST_ROOT=`"$boostCMake`" -DBoost_ROOT=`"$boostCMake`" > `"$build\cmake.log`" 2>&1"
if ($LASTEXITCODE -ne 0) { throw "configuration CMake échouée (voir $build\cmake.log)" }
$sln = Get-ChildItem $build -Filter '*.sln' | Select-Object -First 1
if (-not $sln) { throw "solution Visual Studio absente de $build" }
Write-Step "compilation de $($sln.Name) (15 à 30 minutes)"
cmd /c "`"$msbuild`" `"$($sln.FullName)`" /p:Platform=x64 /p:Configuration=Release /m /v:minimal /nologo > `"$build\msbuild.log`" 2>&1"
if ($LASTEXITCODE -ne 0) { Get-Content "$build\msbuild.log" | Select-String ' error ' | Select-Object -First 10 | ForEach-Object { Write-Host $_ }; throw "compilation échouée (voir $build\msbuild.log)" }
Remove-Item Env:GIT_CEILING_DIRECTORIES -ErrorAction SilentlyContinue
Write-Step "compilation terminée"
if ($NoInstall) { return }

# 5. Installation
$out = if ($InstallTo) { $InstallTo } else { $script:Layout.ServerBin }
if (Test-Path (Join-Path $out 'mangosd.exe')) {
    $old = "$out.avant-$(Get-Date -Format yyyyMMdd-HHmmss)"
    Rename-Item $out (Split-Path -Leaf $old)
    Write-Step "ancien serveur conservé dans $old"
}
$bin = Join-Path $build 'bin\x64_Release'
$files = @('mangosd.exe', 'realmd.exe', 'libmysql.dll', 'libcrypto-3-x64.dll', 'libssl-3-x64.dll', 'legacy.dll',
    'mangosd.conf.dist', 'realmd.conf.dist', 'aiplayerbot.conf.dist', 'ahbot.conf.dist', 'anticheat.conf.dist',
    'Extractors\ad.exe', 'Extractors\vmap_extractor.exe', 'Extractors\vmap_assembler.exe', 'Extractors\MoveMapGen.exe',
    'Extractors\offmesh.txt', 'Extractors\config.json')
New-Item -ItemType Directory -Force (Join-Path $out 'Extractors') | Out-Null
foreach ($f in $files) {
    $s = Join-Path $bin $f
    if (-not (Test-Path $s)) { throw "fichier compilé absent : $s" }
    Copy-Item $s (Join-Path $out $f) -Force
}
if (Test-Path (Join-Path $bin 'warden_modules')) { Copy-Item (Join-Path $bin 'warden_modules') $out -Recurse -Force }
# Runtime Visual C++ 2015-2022 à côté des programmes : celui livré avec MariaDB (composant figé du manifeste), comme
# en Vanilla ; le serveur démarre ainsi sur un Windows sans « Redistributable » installé.
# (dossier d'installation <racine>\Server\mangos-tbc : MariaDB est dans <racine>\Server\Database\mariadb\bin)
$mdb = Join-Path (Split-Path -Parent $out) 'Database\mariadb\bin'
foreach ($d in $out, (Join-Path $out 'Extractors')) {
    foreach ($f in 'vcruntime140.dll', 'vcruntime140_1.dll', 'msvcp140.dll', 'msvcp140_1.dll', 'msvcp140_2.dll', 'msvcp140_atomic_wait.dll', 'msvcp140_codecvt_ids.dll', 'concrt140.dll') {
        $s = Join-Path $mdb $f
        if (Test-Path $s) { Copy-Item $s (Join-Path $d $f) -Force }
    }
}
Write-Step "installé dans $out (SHA-256 mangosd : $((Get-FileHash -Algorithm SHA256 (Join-Path $out 'mangosd.exe')).Hash.ToLowerInvariant()))"
