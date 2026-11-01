<#
.SYNOPSIS
    Compile CMaNGOS mangos-tbc avec le module playerbots (et l'AHBot) depuis les sources locales figées
    (Build\downloads, SHA-256 du manifeste), avec les correctifs HomeCraft (Build\cmangos-patches).
.DESCRIPTION
    - homecraft.patch : sessions multiples par compte (HomeCraft.AllowMultipleSessionsPerAccount,
      HomeCraft.MaxSessionsPerAccount), pas d'expulsion AFK (HomeCraft.DisableAfkKick), option -p de mangosd prise
      en compte, démarrage sans mmaps. Porté du correctif Vanilla (CMaNGOS Classic).
    - playerbots.patch : repli et intentions du pont IA (PlayerbotLLMInterface), « rndbot reload » en console.
    Boost 1.87 précompilé : archive Build\downloadsoost-1.87.0-windows-2022-msvc-static-x86.tar.gz (copie locale
    de celle du Vanilla, même SHA-256). Travail dans Build	mp (ignoré par git). ÉTAT : écrit, NON EXÉCUTÉ.
#>
[CmdletBinding()]
param([switch]$NoInstall, [string]$InstallTo = '')
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\..\Tools\Common.ps1"
$downloads = Join-Path $PSScriptRoot 'downloads'
$work = Join-Path $PSScriptRoot 'tmp'
$src = Join-Path $work 'cmangos-src'
$bots = Join-Path $src 'src\modules\PlayerBots'
$build = Join-Path $work 'cmangos-build'
$boost = Join-Path $work 'boost'
$cmake = 'C:\BuildTools\Common7\IDE\CommonExtensions\Microsoft\CMake\CMakein\cmake.exe'
$msbuild = 'C:\BuildTools\MSBuild\Current\Bin\MSBuild.exe'
foreach ($t in $cmake, $msbuild) { if (-not (Test-Path $t)) { throw "introuvable : $t (Build Tools 2022 avec les outils CMake)" } }
$manifest = Get-Content (Join-Path $PSScriptRoot 'manifest.json') -Raw -Encoding UTF8 | ConvertFrom-Json

function Get-Verified([string]$id) {
    $c = @($manifest.components) + @($manifest.sources) | Where-Object { $_.id -eq $id } | Select-Object -First 1
    if (-not $c) { throw "composant $id absent du manifeste" }
    $f = Join-Path $downloads $c.file
    if (-not (Test-Path $f)) { throw "absent : $f (aucun téléchargement automatique : demander l'accord)" }
    $sha = (Get-FileHash -Algorithm SHA256 $f).Hash.ToLowerInvariant()
    if ($sha -ne $c.sha256) { throw "$($c.file) : SHA-256 $sha, attendu $($c.sha256)" }
    return $f
}

# 1. Boost
if (-not (Test-Path (Join-Path $boost 'lib\cmake\Boost-1.87.0\BoostConfig.cmake'))) {
    $archive = Get-Verified 'boost-prebuilt'
    New-Item -ItemType Directory -Force $boost | Out-Null
    cmd /c "tar -xzf `"$archive`" -C `"$boost`" >nul 2>&1"
    if (-not (Test-Path (Join-Path $boost 'lib\cmake\Boost-1.87.0\BoostConfig.cmake'))) { throw "extraction de Boost incomplète" }
}

# 2. Sources neuves + correctifs (git apply hors dépôt, sans conversion des fins de ligne)
if (Test-Path $src) { Remove-Item -Recurse -Force $src }
New-Item -ItemType Directory -Force $src, $bots | Out-Null
$tar = Join-Path $env:SystemRoot 'System32	ar.exe'
cmd /c "`"$tar`" -xf `"$(Get-Verified 'mangos-tbc-source')`" --strip-components=1 -C `"$src`" >nul 2>&1"
cmd /c "`"$tar`" -xf `"$(Get-Verified 'cmangos-playerbots-source')`" --strip-components=1 -C `"$bots`" >nul 2>&1"
foreach ($p in @(@($src, 'homecraft.patch'), @($bots, 'playerbots.patch'))) {
    $patch = Join-Path $PSScriptRoot "cmangos-patches\$($p[1])"
    Push-Location $p[0]
    try { cmd /c "git -c core.autocrlf=false apply --whitespace=nowarn `"$patch`"" } finally { Pop-Location }
    if ($LASTEXITCODE -ne 0) { throw "$($p[1]) ne s'applique pas" }
}
if (-not (Select-String -Path (Join-Path $src 'src\game\World\World.cpp') -Pattern 'HomeCraft.AllowMultipleSessionsPerAccount' -Quiet)) { throw "correctif multisession absent" }
Write-Step "sources mangos-tbc + playerbots + correctifs HomeCraft"

# 3. Compilation (FetchContent pointé sur le module local : rien n'est téléchargé)
New-Item -ItemType Directory -Force $build | Out-Null
$botsCMake = $bots -replace '\', '/'
$boostCMake = $boost -replace '\', '/'
cmd /c "`"$cmake`" -S `"$src`" -B `"$build`" -G `"Visual Studio 17 2022`" -A x64 -DBUILD_PLAYERBOTS=ON -DBUILD_AHBOT=ON -DBUILD_EXTRACTORS=ON -DFETCHCONTENT_FULLY_DISCONNECTED=ON -DFETCHCONTENT_SOURCE_DIR_PLAYERBOTS=`"$botsCMake`" -DBOOST_ROOT=`"$boostCMake`" -DBoost_ROOT=`"$boostCMake`" > `"$build\cmake.log`" 2>&1"
if ($LASTEXITCODE -ne 0) { throw "configuration CMake échouée (voir $build\cmake.log)" }
$sln = Get-ChildItem $build -Filter '*.sln' | Select-Object -First 1
Write-Step "compilation de $($sln.Name)"
cmd /c "`"$msbuild`" `"$($sln.FullName)`" /p:Platform=x64 /p:Configuration=Release /m /v:minimal /nologo > `"$build\msbuild.log`" 2>&1"
if ($LASTEXITCODE -ne 0) { throw "compilation échouée (voir $build\msbuild.log)" }
Write-Step "compilation terminée"
if ($NoInstall) { return }

# 4. Installation (par défaut Server\mangos-tbc ; l'ancien dossier est renommé, jamais supprimé)
$out = if ($InstallTo) { $InstallTo } else { $script:Layout.ServerBin }
if (Test-Path (Join-Path $out 'mangosd.exe')) { Rename-Item $out ("$(Split-Path -Leaf $out).avant-" + (Get-Date -Format yyyyMMdd-HHmmss)) }
$bin = Join-Path $build 'bind_Release'
New-Item -ItemType Directory -Force (Join-Path $out 'Extractors') | Out-Null
Copy-Item (Join-Path $bin '*') $out -Recurse -Force -Exclude '*.pdb'
Write-Step "installé dans $out (SHA-256 mangosd : $((Get-FileHash -Algorithm SHA256 (Join-Path $out 'mangosd.exe')).Hash.ToLowerInvariant()))"
