<#
.SYNOPSIS
    Crée une installation de test isolée de HomeCraft Edition BC à partir d'une installation existante, pour les tests
    de bout en bout (Test-Multisession, Test-Network, Test-AI, Test-Profiles). L'installation source n'est jamais
    modifiée.
.DESCRIPTION
    - Server\Data (dbc, maps, vmaps, mmaps) et les archives MPQ du client : liens physiques (lecture seule pour le
      serveur et le jeu, aucun espace disque supplémentaire) ; même volume obligatoire.
    - Client : arborescence recopiée (WTF, realmlist.wtf, Interface… modifiés par les tests restent propres à la copie).
    - UserData : la base MariaDB et les identifiants sont copiés (la base doit être arrêtée), sauf -FreshUserData
      (première installation complète : import des bases et cache d'équipement des bots, 10 à 15 minutes).
    - Server\mangos-tbc : remplacé par le serveur compilé (-ServerBuild : dossier bin\x64_Release de Build-Cmangos.ps1)
      si indiqué, avec le runtime Visual C++ de MariaDB.
    - Le launcher indiqué par -Launcher (exécutable compilé) est copié sous le nom « HomeCraft Edition BC.exe ».
    Rien n'est démarré. Refus si un launcher HomeCraft ou le serveur de la source tourne.
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Source,
    [string]$Dest = (Join-Path $env:USERPROFILE 'HomeCraftTests\bc'),
    [Parameter(Mandatory)][string]$Launcher,
    [string]$ServerBuild = '',
    [switch]$FreshUserData,
    [switch]$Force
)
$ErrorActionPreference = 'Stop'
function Step { param([string]$m) Write-Host "[$(Get-Date -Format HH:mm:ss)] $m" }
# Seuls les launchers de copies de test (HomeCraftTests, autres éditions : autres ports) sont tolérés.
if (Get-Process -Name 'HomeCraft Edition*', 'homecraft-bc-launcher', 'vanilla-solo-launcher' -ErrorAction SilentlyContinue | Where-Object { -not $_.Path -or -not $_.Path.StartsWith((Join-Path $env:USERPROFILE 'HomeCraftTests'), [StringComparison]::OrdinalIgnoreCase) }) { throw "un launcher HomeCraft est ouvert : le fermer avant de créer la copie" }
$busy = @(Get-Process mangosd, realmd, mariadbd -ErrorAction SilentlyContinue | Where-Object { $_.Path -and $_.Path.StartsWith($Source, [StringComparison]::OrdinalIgnoreCase) })
if ($busy.Count) { throw "des services de l'installation source tournent ($($busy.ProcessName -join ', ')) : les arrêter d'abord" }
foreach ($p in (Join-Path $Source 'Server\mangos-tbc\mangosd.exe'), $Launcher) { if (-not (Test-Path $p)) { throw "absent : $p" } }
if (Test-Path $Dest) {
    if (-not $Force) { throw "$Dest existe déjà (utiliser -Force pour le remplacer)" }
    $run = @(Get-Process mangosd, realmd, mariadbd -ErrorAction SilentlyContinue | Where-Object { $_.Path -and $_.Path.StartsWith($Dest, [StringComparison]::OrdinalIgnoreCase) })
    if ($run.Count) { throw "des services de la copie tournent : les arrêter d'abord" }
    Remove-Item -Recurse -Force $Dest
}
if ((Split-Path -Qualifier $Source) -ne (Split-Path -Qualifier ([IO.Path]::GetFullPath($Dest)))) { throw "la copie doit être sur le même volume que la source (liens physiques)" }

Add-Type -Namespace HC -Name Native -MemberDefinition '[DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)] public static extern bool CreateHardLink(string lpFileName, string lpExistingFileName, IntPtr lpSecurityAttributes);'
function Copy-Tree { param([string]$From, [string]$To, [switch]$HardLink, [scriptblock]$LinkIf = { $true }, [string[]]$Skip = @())
    $n = 0
    foreach ($f in Get-ChildItem -LiteralPath $From -Recurse -File -Force) {
        $rel = $f.FullName.Substring($From.Length).TrimStart('\')
        if ($Skip | Where-Object { $rel -like $_ }) { continue }
        $dst = Join-Path $To $rel
        $dir = Split-Path -Parent $dst
        if (-not (Test-Path -LiteralPath $dir)) { New-Item -ItemType Directory -Force $dir | Out-Null }
        if ($HardLink -and (& $LinkIf $f)) {
            if (-not [HC.Native]::CreateHardLink($dst, $f.FullName, [IntPtr]::Zero)) { throw "lien physique impossible : $rel" }
        } else {
            Copy-Item -LiteralPath $f.FullName -Destination $dst -Force
        }
        $n++
    }
    $n
}

New-Item -ItemType Directory -Force $Dest | Out-Null
Step "Server (Data en liens physiques)"
$n = Copy-Tree (Join-Path $Source 'Server\Data') (Join-Path $Dest 'Server\Data') -HardLink
Step "   Server\Data : $n fichiers"
foreach ($d in 'Server\Database', 'Server\Config', 'Tools') {
    $n = Copy-Tree (Join-Path $Source $d) (Join-Path $Dest $d) -HardLink -LinkIf { param($f) $f.Length -gt 50MB }
    Step "   $d : $n fichiers"
}
if ($ServerBuild) {
    Step "Server\mangos-tbc : serveur compilé ($ServerBuild)"
    $out = Join-Path $Dest 'Server\mangos-tbc'
    New-Item -ItemType Directory -Force (Join-Path $out 'Extractors') | Out-Null
    Copy-Item (Join-Path $ServerBuild '*') $out -Recurse -Force -Exclude '*.pdb'
    $mdb = Join-Path $Dest 'Server\Database\mariadb\bin'
    foreach ($d in $out, (Join-Path $out 'Extractors')) {
        foreach ($f in 'vcruntime140.dll', 'vcruntime140_1.dll', 'msvcp140.dll', 'msvcp140_1.dll', 'msvcp140_2.dll', 'msvcp140_atomic_wait.dll', 'msvcp140_codecvt_ids.dll', 'concrt140.dll') {
            if (Test-Path (Join-Path $mdb $f)) { Copy-Item (Join-Path $mdb $f) (Join-Path $d $f) -Force }
        }
    }
} else {
    $n = Copy-Tree (Join-Path $Source 'Server\mangos-tbc') (Join-Path $Dest 'Server\mangos-tbc') -Skip @('Crashes\*', 'aiplayerbot.conf')
    Step "   Server\mangos-tbc (serveur de la source) : $n fichiers"
}
Step "Client (archives MPQ en liens physiques)"
$n = Copy-Tree (Join-Path $Source 'Client') (Join-Path $Dest 'Client') -HardLink -LinkIf { param($f) $f.Extension -eq '.MPQ' -or $f.Length -gt 50MB } -Skip @('Cache\*', 'Logs\*', 'Errors\*')
Step "   Client : $n fichiers"
if ($FreshUserData) {
    New-Item -ItemType Directory -Force (Join-Path $Dest 'UserData') | Out-Null
    Step "UserData : vide (première installation)"
} else {
    $n = Copy-Tree (Join-Path $Source 'UserData') (Join-Path $Dest 'UserData') -Skip @('Sauvegardes\*', 'diagnostic-*', 'extract-view\*', 'profiles.json', 'ai-settings.json', 'ai-bridge-token', 'network.json')
    Step "UserData : $n fichiers copiés (base et identifiants ; sauvegardes, profils et réglages réseau/IA exclus)"
}
New-Item -ItemType Directory -Force (Join-Path $Dest 'Logs') | Out-Null
# Réglages : le client de la copie, jamais celui de la source.
$sf = Join-Path $Dest 'UserData\settings.json'
$s = if (Test-Path $sf) { [IO.File]::ReadAllText($sf).TrimStart([char]0xFEFF) | ConvertFrom-Json } else { [pscustomobject]@{} }
$s | Add-Member -Force -NotePropertyName client_dir -NotePropertyValue ''
[IO.File]::WriteAllText($sf, ($s | ConvertTo-Json -Depth 6), (New-Object Text.UTF8Encoding $false))
Copy-Item $Launcher (Join-Path $Dest 'HomeCraft Edition BC.exe') -Force
foreach ($f in 'LICENCE.txt', 'README.md') { if (Test-Path (Join-Path $Source $f)) { Copy-Item (Join-Path $Source $f) $Dest } }
Step "copie prête : $Dest (mangosd SHA-256 $((Get-FileHash -Algorithm SHA256 (Join-Path $Dest 'Server\mangos-tbc\mangosd.exe')).Hash.ToLowerInvariant().Substring(0, 16)))"
