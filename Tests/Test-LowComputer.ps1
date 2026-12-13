<#
.SYNOPSIS
    Mode Low Computer de bout en bout : le serveur est démarré par le launcher en mode normal puis en mode Low Computer ;
    on vérifie les fichiers générés (mangosd.conf, aiplayerbot.conf, my.ini), le journal (pont IA non démarré), et on
    mesure la durée du démarrage et la mémoire de mangosd et de MariaDB après 2 minutes.
.DESCRIPTION
    Installation de test isolée (Tests\New-TestCopy.ps1). Ne pas lancer pendant que le launcher de l'utilisateur tourne.
    Les réglages de l'installation de test sont rétablis à la fin.
#>
[CmdletBinding()]
param(
    [string]$Root = (Join-Path $env:USERPROFILE 'HomeCraftTests\bc'),
    [int]$SettleSec = 120
)
$ErrorActionPreference = 'Stop'
$exe = Join-Path $Root 'HomeCraft Edition BC.exe'
$log = Join-Path $Root 'Logs\launcher.log'
if (Get-Process -Name 'HomeCraft Edition*', 'homecraft-bc-launcher', 'vanilla-solo-launcher' -ErrorAction SilentlyContinue | Where-Object { -not $_.Path -or -not $_.Path.StartsWith((Join-Path $env:USERPROFILE 'HomeCraftTests'), [StringComparison]::OrdinalIgnoreCase) }) { throw "un launcher HomeCraft est ouvert : le fermer avant le test" }
$results = [ordered]@{}
function Step { param([string]$m) Write-Host "[$(Get-Date -Format HH:mm:ss)] $m" }
function Record { param([string]$Name, [bool]$Ok) $script:results[$Name] = $Ok; Step ("   {0} {1}" -f $(if ($Ok) { 'OK' } else { 'ÉCHEC' }), $Name) }
function Server-Processes { @(Get-Process mangosd, realmd, mariadbd -ErrorAction SilentlyContinue | Where-Object { $_.Path -and $_.Path.StartsWith($Root, [StringComparison]::OrdinalIgnoreCase) }) }
function Mo { param($p) if ($p) { [math]::Round($p.WorkingSet64 / 1MB) } else { 0 } }
function Start-Launcher { param([int]$TimeoutSec = 3600)
    $script:mark = if (Test-Path $log) { @(Get-Content $log).Count } else { 0 }
    # Racine forcée : un HOMECRAFT_BC_ROOT hérité ferait piloter une autre installation (incident du 2026-11-01).
    $env:HOMECRAFT_BC_ROOT = $Root
    $script:launcher = Start-Process -FilePath $exe -ArgumentList @('--start', '--quit-after', 7200) -WorkingDirectory $Root -PassThru
    $sw = [Diagnostics.Stopwatch]::StartNew()
    while ($sw.Elapsed.TotalSeconds -lt $TimeoutSec -and -not $script:launcher.HasExited) {
        Start-Sleep 1
        $text = (@(Get-Content $log -Encoding UTF8 -ErrorAction SilentlyContinue | Select-Object -Skip $script:mark) -join "`n")
        if ($text -match 'monde opérationnel') { return [math]::Round($sw.Elapsed.TotalSeconds) }
        if ($text -match 'ERREUR') { return -1 }
    }
    return -1
}
function Stop-Launcher {
    $p = $script:launcher
    $sw = [Diagnostics.Stopwatch]::StartNew()
    while ($p -and -not $p.HasExited -and $sw.Elapsed.TotalSeconds -lt 180) { $p.Refresh(); $p.CloseMainWindow() | Out-Null; $p.WaitForExit(5000) | Out-Null }
    if ($p -and -not $p.HasExited) { $p.Kill(); return $false }
    Start-Sleep 2
    return $true
}
function Conf { param([string]$File, [string]$Key)
    $l = Get-Content (Join-Path $Root $File) | Where-Object { $_ -match "^$([regex]::Escape($Key))\s*=" } | Select-Object -Last 1
    if ($l) { ($l -split '=', 2)[1].Trim() } else { '' }
}
$sf = Join-Path $Root 'UserData\settings.json'
$saved = [IO.File]::ReadAllText($sf)
function Restore { [IO.File]::WriteAllText($sf, $saved, (New-Object Text.UTF8Encoding $false)) }
trap { Stop-Launcher | Out-Null; Restore; Step "TEST INTERROMPU : $_"; exit 1 }
if ((Server-Processes).Count -gt 0) { throw "des processus serveur de l'installation de test tournent déjà" }

$measures = @{}
foreach ($low in $false, $true) {
    $name = if ($low) { 'Low Computer' } else { 'normal' }
    $s = $saved.TrimStart([char]0xFEFF) | ConvertFrom-Json
    $s | Add-Member -NotePropertyName low_computer -NotePropertyValue $low -Force
    [IO.File]::WriteAllText($sf, ($s | ConvertTo-Json -Depth 20), (New-Object Text.UTF8Encoding $false))
    Step "mode $name : démarrage du serveur"
    $secs = Start-Launcher
    Record "$name : monde opérationnel ($secs s)" ($secs -ge 0)
    if ($secs -lt 0) { break }
    $text = (@(Get-Content $log -Encoding UTF8 | Select-Object -Skip $script:mark) -join "`n")
    $mi = Conf 'Server\Config\mangosd.conf' 'MapUpdateInterval'
    $gc = Conf 'Server\Config\mangosd.conf' 'GridCleanUpDelay'
    $vc = Conf 'Server\Config\mangosd.conf' 'Visibility.Distance.Continents'
    $vi = Conf 'Server\Config\mangosd.conf' 'Visibility.Distance.Instances'
    $vb = Conf 'Server\Config\mangosd.conf' 'Visibility.Distance.BGArenas'
    $bots = Conf 'Server\Config\aiplayerbot.conf' 'AiPlayerbot.Enabled'
    $pool = ((Get-Content (Join-Path $Root 'Server\Config\my.ini')) -match '^innodb_buffer_pool_size') -join ''
    Step "   mangosd.conf : MapUpdateInterval = $mi ; GridCleanUpDelay = $gc ; Visibility.Distance = $vc / $vi / $vb"
    Step "   aiplayerbot.conf : AiPlayerbot.Enabled = $bots ; my.ini : $pool"
    if ($low) {
        Record "$name : valeurs allégées dans mangosd.conf" (($mi -eq '200') -and ($gc -eq '60000') -and ($vc -eq '60') -and ($vi -eq '100') -and ($vb -eq '200'))
        Record "$name : PlayerBots désactivés" ($bots -eq '0')
        Record "$name : MariaDB 128M" ($pool -eq 'innodb_buffer_pool_size=128M')
        Record "$name : pont IA non démarré, journal explicite" (($text -match 'mode Low Computer : serveur allégé, PlayerBots et pont IA désactivés') -and ($text -notmatch 'pont IA opérationnel'))
        Record "$name : module de bots désactivé par mangosd" (($text -match 'AI Playerbot is Disabled in aiplayerbot.conf') -and ($text -notmatch 'AI Playerbot initialized'))
    } else {
        Record "$name : valeurs du modèle dans mangosd.conf" (($mi -eq '100') -and ($gc -eq '300000') -and ($vc -eq '100') -and ($vi -eq '170') -and ($vb -eq '533'))
        Record "$name : MariaDB 256M" ($pool -eq 'innodb_buffer_pool_size=256M')
        Record "$name : module de bots initialisé" ($text -match 'AI Playerbot initialized')
    }
    Step "   attente de $SettleSec s"
    Start-Sleep $SettleSec
    $m = Server-Processes | Where-Object { $_.ProcessName -eq 'mangosd' } | Select-Object -First 1
    $d = Server-Processes | Where-Object { $_.ProcessName -eq 'mariadbd' } | Select-Object -First 1
    $cpu1 = $m.TotalProcessorTime.TotalSeconds; Start-Sleep 10; $m.Refresh(); $cores = [math]::Round(($m.TotalProcessorTime.TotalSeconds - $cpu1) / 10, 2)
    $measures[$name] = "démarrage $secs s ; après $SettleSec s : mangosd $(Mo $m) Mo, mariadbd $(Mo $d) Mo, mangosd $cores cœur(s)"
    Step "   $($measures[$name])"
    Record "$name : arrêt propre" (Stop-Launcher)
    Record "$name : aucun processus serveur restant" ((Server-Processes).Count -eq 0)
}
Restore
Step "bilan des mesures :"
$measures.Keys | Sort-Object | ForEach-Object { Step "   $_ : $($measures[$_])" }
$ok = -not ($results.Values -contains $false)
Step $(if ($ok) { "TEST RÉUSSI ($($results.Count) vérifications)" } else { "TEST EN ÉCHEC" })
if ($ok) { exit 0 } else { exit 1 }
