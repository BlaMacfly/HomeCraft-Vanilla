<#
.SYNOPSIS
    Mode « Low Computer » (1.0.1) : compare la mémoire du serveur en mode normal (PlayerBots actifs) et en mode allégé, et
    vérifie les fichiers générés (worldserver.conf, playerbots.conf, my.ini) et le journal du launcher.
.DESCRIPTION
    Travaille sur une copie isolée (Tests\New-TestCopy.ps1), jamais sur l'installation de l'utilisateur. Pour chaque mode :
    démarrage par le launcher (--start), attente du monde, $SettleMinutes minutes de fonctionnement (connexion des bots en
    mode normal), relevé de la mémoire de worldserver et mysqld (ensemble de travail et mémoire privée), arrêt propre.
    settings.json de la copie est restauré à la fin. Ne pas lancer pendant qu'un launcher HomeCraft tourne.
#>
[CmdletBinding()]
param(
    [string]$Root = (Join-Path $env:USERPROFILE 'HomeCraftTests\wotlk'),
    [int]$SettleMinutes = 3,
    [int]$Bots = 40,
    [switch]$LowOnly
)
$ErrorActionPreference = 'Stop'
$exe = Join-Path $Root 'HomeCraft Edition WoTLK.exe'
$log = Join-Path $Root 'Logs\launcher.log'
$settingsPath = Join-Path $Root 'UserData\settings.json'
if (-not (Test-Path $exe)) { throw "absent : $exe" }
. (Join-Path $Root 'Tests\Common-Tests.ps1')
Assert-ServicesStopped
Set-TestSettings
$savedSettings = [IO.File]::ReadAllText($settingsPath)
$results = [ordered]@{}
$measures = [ordered]@{}
function Record { param([string]$Name, [bool]$Ok) $script:results[$Name] = $Ok; Write-Step ("   {0} {1}" -f $(if ($Ok) { 'OK' } else { 'ÉCHEC' }), $Name) }

function Set-Mode { param([bool]$Low)
    $obj = $savedSettings -replace '^﻿', '' | ConvertFrom-Json
    foreach ($kv in @{ low_computer = $Low; random_bots = $Bots }.GetEnumerator()) {
        if ($obj.PSObject.Properties[$kv.Key]) { $obj.($kv.Key) = $kv.Value } else { $obj | Add-Member -NotePropertyName $kv.Key -NotePropertyValue $kv.Value }
    }
    [IO.File]::WriteAllText($settingsPath, ($obj | ConvertTo-Json -Depth 5), (New-Object Text.UTF8Encoding($false)))
}
function Start-Launcher { param([int]$TimeoutSec = 1800)
    $script:mark = if (Test-Path $log) { @(Get-Content $log -Encoding UTF8).Count } else { 0 }
    $script:launcher = Start-Process -FilePath $exe -ArgumentList @('--start', '--quit-after', 7200) -WorkingDirectory $Root -PassThru
    $sw = [Diagnostics.Stopwatch]::StartNew()
    while ($sw.Elapsed.TotalSeconds -lt $TimeoutSec -and -not $script:launcher.HasExited) {
        Start-Sleep 2
        $text = (@(Get-Content $log -Encoding UTF8 -ErrorAction SilentlyContinue | Select-Object -Skip $script:mark) -join "`n")
        if ($text -match 'monde opérationnel') { return $sw.Elapsed.TotalSeconds }
        if ($text -match 'ERREUR') { return -1 }
    }
    return -1
}
function Stop-Launcher {
    $p = $script:launcher
    if (-not $p) { return }
    $sw = [Diagnostics.Stopwatch]::StartNew()
    $sent = $false
    while (-not $p.HasExited -and $sw.Elapsed.TotalSeconds -lt 400) {
        if (-not $sent) { $sent = Close-LauncherWindow -ProcessId $p.Id }
        $p.WaitForExit(5000) | Out-Null
    }
    if (-not $p.HasExited) { $p.Kill() }
    $script:launcher = $null
    Start-Sleep 2
}
function Get-Mem { param([int]$Port)
    # Processus identifié par son port d'écoute (le dossier MySQL de la copie est une jonction : son chemin ne désigne pas la copie).
    $owner = @(Get-NetTCPConnection -LocalPort $Port -State Listen -ErrorAction SilentlyContinue | Select-Object -ExpandProperty OwningProcess -Unique) | Select-Object -First 1
    $p = if ($owner) { Get-Process -Id $owner -ErrorAction SilentlyContinue } else { $null }
    if (-not $p) { return [pscustomobject]@{ WorkingSetMo = -1; PriveeMo = -1 } }
    $p.Refresh()
    [pscustomobject]@{ WorkingSetMo = [math]::Round($p.WorkingSet64 / 1MB); PriveeMo = [math]::Round($p.PrivateMemorySize64 / 1MB) }
}
function Conf-Value { param([string]$File, [string]$Key)
    $m = Select-String -Path (Join-Path $Root $File) -Pattern "^\s*$([regex]::Escape($Key))\s*=\s*(.*)$" | Select-Object -Last 1
    if ($m) { $m.Matches[0].Groups[1].Value.Trim() } else { $null }
}
trap { if (Get-Command Stop-Launcher -ErrorAction SilentlyContinue) { Stop-Launcher }; if ($savedSettings) { [IO.File]::WriteAllText($settingsPath, $savedSettings, (New-Object Text.UTF8Encoding($false))) }; Write-Step "TEST INTERROMPU : $_"; exit 1 }

$modes = if ($LowOnly) { @($true) } else { @($false, $true) }
foreach ($low in $modes) {
    $name = if ($low) { 'Low Computer' } else { "normal ($Bots bots)" }
    Write-Step "== mode $name"
    Set-Mode $low
    $t = Start-Launcher
    Record "$name : monde opérationnel" ($t -ge 0)
    if ($t -lt 0) { Stop-Launcher; continue }
    Write-Step ("   monde opérationnel en {0:N0} s ; attente de {1} min" -f $t, $SettleMinutes)
    Start-Sleep ($SettleMinutes * 60)
    $w = Get-Mem $Layout.WorldPort; $d = Get-Mem $Layout.DbPort
    $online = "$(Invoke-Sql -AsRoot -Query 'SELECT COUNT(*) FROM acore_characters.characters WHERE online=1')".Trim()
    $measures[$name] = [ordered]@{ demarrage_s = [math]::Round($t); worldserver = $w; mysqld = $d; personnages_en_ligne = $online }
    Write-Step ("   après {0} min : worldserver {1} Mo (privée {2} Mo), mysqld {3} Mo (privée {4} Mo), personnages en ligne {5}" -f $SettleMinutes, $w.WorkingSetMo, $w.PriveeMo, $d.WorkingSetMo, $d.PriveeMo, $online)
    $text = (@(Get-Content $log -Encoding UTF8 | Select-Object -Skip $script:mark) -join "`n")
    $pool = (Select-String -Path (Join-Path $Root 'Server\Config\my.ini') -Pattern '^innodb_buffer_pool_size=(.*)$').Matches[0].Groups[1].Value
    $mui = Conf-Value 'Server\acore\configs\worldserver.conf' 'MapUpdateInterval'
    $vis = Conf-Value 'Server\acore\configs\worldserver.conf' 'Visibility.Distance.Continents'
    $bot = Conf-Value 'Server\acore\configs\modules\playerbots.conf' 'AiPlayerbot.Enabled'
    Write-Step "   my.ini : innodb_buffer_pool_size=$pool ; worldserver.conf : MapUpdateInterval=$mui, Visibility.Distance.Continents=$vis ; playerbots.conf : AiPlayerbot.Enabled=$bot"
    if ($low) {
        Record 'Low Computer : journal « mode Low Computer »' ($text -match 'mode Low Computer : serveur allégé')
        Record 'Low Computer : MapUpdateInterval 50, visibilité 60' ($mui -eq '50' -and $vis -eq '60')
        Record 'Low Computer : AiPlayerbot.Enabled = 0' ($bot -eq '0')
        Record 'Low Computer : innodb_buffer_pool_size = 128M' ($pool -eq '128M')
        Record 'Low Computer : pont IA non démarré' (-not (Test-Port 15911))
        Record 'Low Computer : aucun bot en ligne' ($online -eq '0')
    } else {
        Record 'normal : AiPlayerbot.Enabled = 1, cache InnoDB 1G' ($bot -eq '1' -and $pool -eq '1G')
    }
    Stop-Launcher
}

[IO.File]::WriteAllText($settingsPath, $savedSettings, (New-Object Text.UTF8Encoding($false)))
$left = @(Get-ServerProcesses).Count
Record 'arrêt sans processus résiduel' ($left -eq 0)
Write-Host ($measures | ConvertTo-Json -Depth 4)
if (-not (Write-Results $results)) { exit 1 }
Write-Host 'Low Computer : tout est conforme'
