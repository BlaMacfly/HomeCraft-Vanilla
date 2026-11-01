<#
.SYNOPSIS
    Crée une copie isolée de l'édition WoTLK pour les tests qui démarrent des services (multisession, réseau, IA,
    profils) : vos personnages, vos réglages et votre client ne sont jamais touchés.

.DESCRIPTION
    Dossier cible : %USERPROFILE%\HomeCraftTests\<Name> (Name = wotlk par défaut ; une seconde copie, ex.
    -Name wotlk-invite -BaseOnly, sert d'invité au test réseau).
    -Source : installation dont on copie les binaires et la base (par défaut celle qui contient ce script ; depuis un
    worktree de développement, désigner le dossier d'installation qui contient Server\acore et UserData).
    - COPIÉS : Server\acore (binaires ; les .conf y sont générés), Tools\*.ps1, Tests (scripts + client de test compilé
      de ce dépôt), le launcher (-Launcher, par défaut Launcher\target\release\homecraft-wotlk-launcher.exe de ce dépôt),
      LICENCE.txt, UserData\db-credentials.json et la base MySQL (UserData\Database, copie complète : la base de la
      source doit être arrêtée), un settings.json de test (mmaps et sauvegarde automatiques désactivées).
    - JONCTIONS (lecture seule pour les tests) : Server\Data, Server\Database\mysql, Server\Database\sql,
      Server\Database\custom, Tools\HeidiSQL, Tools\Keira3.
    - JAMAIS : Client\ (le client de l'utilisateur), UserData\Sauvegardes, profiles.json, ai-settings.json, network.json.
    -BaseOnly : sans base de données (copie « invité », qui n'héberge pas de serveur).
    Refuse d'écraser une copie existante sans -Force (la copie est alors supprimée d'abord, jonctions détachées avant).
#>
[CmdletBinding()]
param(
    [string]$Name = 'wotlk',
    [string]$Source = '',
    [string]$Launcher = '',
    [switch]$BaseOnly,
    [switch]$Force
)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\..\Tools\Common.ps1"

if (-not $Source) { $Source = $ProjectRoot }
$Source = (Resolve-Path $Source).Path
function Get-SourcePath([string]$Relative) { return Join-Path $Source $Relative }
if (-not (Test-Path (Get-SourcePath 'Server\acore\worldserver.exe'))) { throw "$Source ne contient pas Server\acore\worldserver.exe : indiquer l'installation avec -Source" }
$srcDb = Get-SourcePath 'UserData\Database'
$dest = Join-Path (Join-Path $env:USERPROFILE 'HomeCraftTests') $Name
if (-not $Launcher) { $Launcher = Get-ProjectPath 'Launcher\target\release\homecraft-wotlk-launcher.exe' }
if (-not (Test-Path $Launcher)) { throw "Launcher introuvable : $Launcher (cargo build --release dans Launcher)" }
$client = Get-ProjectPath 'Tests\wowclient\target\release\hc-wowclient.exe'
if (-not (Test-Path $client)) { throw "Client de test introuvable : $client (cargo build --release dans Tests\wowclient)" }

# La base source doit être arrêtée pour une copie cohérente.
$mysqld = @(Get-Process -Name mysqld -ErrorAction SilentlyContinue | Where-Object { $_.Path -and $_.Path.StartsWith($Source, [StringComparison]::OrdinalIgnoreCase) })
if (-not $BaseOnly -and $mysqld.Count -gt 0) { throw "MySQL de l'installation source tourne (PID $($mysqld[0].Id)) : arrêtez le launcher ou le serveur d'abord." }

if (Test-Path $dest) {
    if (-not $Force) { throw "$dest existe déjà (relancer avec -Force pour la recréer)" }
    $running = @(Get-Process | Where-Object { $_.Path -and $_.Path.StartsWith($dest, [StringComparison]::OrdinalIgnoreCase) })
    if ($running.Count -gt 0) { throw "des processus tournent depuis $dest : $($running.ProcessName -join ', ')" }
    # Jonctions d'abord (Remove-Item -Recurse sur une jonction peut effacer la cible) : rmdir ne retire que le lien.
    Get-ChildItem $dest -Recurse -Attributes ReparsePoint -Directory -ErrorAction SilentlyContinue | ForEach-Object { cmd /c "rmdir `"$($_.FullName)`"" }
    Remove-Item -Recurse -Force $dest
}
Write-Step "copie isolée : $dest (source : $Source)"
New-Item -ItemType Directory -Force $dest | Out-Null

function New-Junction([string]$Link, [string]$Target) {
    if (-not (Test-Path $Target)) { Write-Step "  (absent, non lié) $Target"; return }
    New-Item -ItemType Directory -Force (Split-Path $Link) | Out-Null
    cmd /c "mklink /J `"$Link`" `"$Target`" >nul 2>&1"
    if ($LASTEXITCODE -ne 0) { throw "jonction impossible : $Link -> $Target" }
}

# Binaires du serveur (les .conf sont générés dans ce dossier par le launcher : jamais une jonction)
robocopy (Get-SourcePath 'Server\acore') (Join-Path $dest 'Server\acore') /E /NFL /NDL /NJH /NJS /NP | Out-Null
if ($LASTEXITCODE -ge 8) { throw "copie de Server\acore en échec (robocopy $LASTEXITCODE)" }
New-Item -ItemType Directory -Force (Join-Path $dest 'Server\Config') | Out-Null
New-Junction (Join-Path $dest 'Server\Data') (Get-SourcePath 'Server\Data')
foreach ($d in 'mysql', 'sql', 'custom') { New-Junction (Join-Path $dest "Server\Database\$d") (Get-SourcePath "Server\Database\$d") }

# Outils et tests (ceux de ce dépôt)
New-Item -ItemType Directory -Force (Join-Path $dest 'Tools'), (Join-Path $dest 'Tests\wowclient\target\release') | Out-Null
Copy-Item (Get-ProjectPath 'Tools\*.ps1') (Join-Path $dest 'Tools')
foreach ($t in 'HeidiSQL', 'Keira3') { New-Junction (Join-Path $dest "Tools\$t") (Get-SourcePath "Tools\$t") }
Copy-Item (Join-Path $PSScriptRoot '*.ps1') (Join-Path $dest 'Tests')
Copy-Item $client (Join-Path $dest 'Tests\wowclient\target\release')
Copy-Item $Launcher (Join-Path $dest 'HomeCraft Edition WoTLK.exe')
if (Test-Path (Get-ProjectPath 'LICENCE.txt')) { Copy-Item (Get-ProjectPath 'LICENCE.txt') $dest }

# Données : identifiants SQL et base copiés (jamais les sauvegardes, profils, clés ni réglages réseau)
$ud = Join-Path $dest 'UserData'
New-Item -ItemType Directory -Force $ud | Out-Null
[System.IO.File]::WriteAllText((Join-Path $ud 'settings.json'), '{ "auto_mmaps": false, "auto_backup": false }', (New-Object System.Text.UTF8Encoding($false)))
if (-not $BaseOnly) {
    Copy-Item (Get-SourcePath 'UserData\db-credentials.json') $ud
    Write-Step "copie de la base MySQL ($([int]((Get-ChildItem $srcDb -Recurse -File | Measure-Object Length -Sum).Sum / 1MB)) Mo)…"
    robocopy $srcDb (Join-Path $ud 'Database') /E /NFL /NDL /NJH /NJS /NP /XF mysqld.pid | Out-Null
    if ($LASTEXITCODE -ge 8) { throw "copie de la base en échec (robocopy $LASTEXITCODE)" }
}
Write-Step "copie prête : $dest"
