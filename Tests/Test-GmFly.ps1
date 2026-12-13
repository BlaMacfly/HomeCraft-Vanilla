<#
.SYNOPSIS
    Vérifie que « .gm fly on » marche avec le core de l'édition (client 2.4.3 : vol natif) : un compte MJ de niveau 3
    est créé par le launcher, le client de test du protocole (Tests\wowclient) entre en jeu, envoie la commande et doit
    recevoir SMSG_MOVE_SET_CAN_FLY et le message de confirmation du serveur. Le compte de test est supprimé à la fin.
.DESCRIPTION
    Installation de test isolée (Tests\New-TestCopy.ps1). Ne pas lancer pendant que le launcher de l'utilisateur tourne.
#>
[CmdletBinding()]
param([string]$Root = (Join-Path $env:USERPROFILE 'HomeCraftTests\bc'))
$ErrorActionPreference = 'Stop'
$dev = Split-Path -Parent $PSScriptRoot
$wc = Join-Path $dev 'Tests\wowclient\target\release\hc-wowclient.exe'
$exe = Join-Path $Root 'HomeCraft Edition BC.exe'
$log = Join-Path $Root 'Logs\launcher.log'
if (Get-Process -Name 'HomeCraft Edition*', 'homecraft-bc-launcher', 'vanilla-solo-launcher' -ErrorAction SilentlyContinue | Where-Object { -not $_.Path -or -not $_.Path.StartsWith((Join-Path $env:USERPROFILE 'HomeCraftTests'), [StringComparison]::OrdinalIgnoreCase) }) { throw "un launcher HomeCraft est ouvert : le fermer avant le test" }
if (-not (Test-Path $wc)) { throw "client de test non compilé : $wc" }
function Step { param([string]$m) Write-Host "[$(Get-Date -Format HH:mm:ss)] $m" }
$results = [ordered]@{}
$account = 'FLYTEST'
# Mot de passe aléatoire, passé par variable d'environnement : jamais sur une ligne de commande ni dans un journal.
$env:HC_FLY_PW = -join ((1..12) | ForEach-Object { [char](Get-Random -Minimum 97 -Maximum 123) })
$mark = if (Test-Path $log) { @(Get-Content $log).Count } else { 0 }
$env:HOMECRAFT_BC_ROOT = $Root
$p = Start-Process -FilePath $exe -ArgumentList @('--start', '--do', 'acccreate', $account, $env:HC_FLY_PW, '3', '--quit-after', 1800) -WorkingDirectory $Root -PassThru
function Close-Launcher { $sw = [Diagnostics.Stopwatch]::StartNew(); while (-not $p.HasExited -and $sw.Elapsed.TotalSeconds -lt 180) { $p.Refresh(); $p.CloseMainWindow() | Out-Null; $p.WaitForExit(5000) | Out-Null }; if (-not $p.HasExited) { $p.Kill() } }
trap { Close-Launcher; Remove-Item Env:HC_FLY_PW -ErrorAction SilentlyContinue; Step "TEST INTERROMPU : $_"; exit 1 }
$sw = [Diagnostics.Stopwatch]::StartNew()
$text = ''
while ($sw.Elapsed.TotalSeconds -lt 1200 -and -not $p.HasExited) {
    Start-Sleep 2
    $text = (@(Get-Content $log -Encoding UTF8 -ErrorAction SilentlyContinue | Select-Object -Skip $mark) -join "`n")
    if ($text -match "compte $account créé|création du compte impossible|ERREUR") { break }
}
$results["compte $account créé (MJ 3)"] = $text -match "compte $account créé \(niveau GM 3"
Step "client de test : entrée en jeu, « .gm fly on »"
$out = & $wc --account $account --password-env HC_FLY_PW --char Volant --race 1 --class 1 --say '.gm fly on' --stay 5 2>&1 | ForEach-Object { "$_" }
$out | ForEach-Object { Step "   $_" }
$results['personnage en jeu'] = [bool]($out -match '^EVENT \d+ in_world')
$results['SMSG_MOVE_SET_CAN_FLY reçu (vol activé par le serveur)'] = [bool]($out -match '^EVENT \d+ can_fly')
$results['message système de confirmation reçu'] = [bool]($out -match '^EVENT \d+ chat type=0 .*Fly Mode')
Close-Launcher
Remove-Item Env:HC_FLY_PW -ErrorAction SilentlyContinue
Step "suppression du compte de test, serveur arrêté"
$mark = @(Get-Content $log).Count
$p = Start-Process -FilePath $exe -ArgumentList @('--do', 'accdel', $account, '--quit-after', 120) -WorkingDirectory $Root -PassThru
$sw = [Diagnostics.Stopwatch]::StartNew()
while ($sw.Elapsed.TotalSeconds -lt 110 -and -not $p.HasExited) {
    Start-Sleep 2
    $text = (@(Get-Content $log -Encoding UTF8 -ErrorAction SilentlyContinue | Select-Object -Skip $mark) -join "`n")
    if ($text -match "compte $account supprimé|Suppression impossible") { break }
}
Close-Launcher
$results['compte de test supprimé'] = $text -match "compte $account supprimé"
$results['aucun processus serveur restant'] = -not (Get-Process mangosd, realmd, mariadbd -ErrorAction SilentlyContinue | Where-Object { $_.Path -and $_.Path.StartsWith($Root, [StringComparison]::OrdinalIgnoreCase) })
$ok = -not ($results.Values -contains $false)
foreach ($k in $results.Keys) { Step ("{0,-58} {1}" -f $k, $(if ($results[$k]) { 'OK' } else { 'ÉCHEC' })) }
Step $(if ($ok) { 'TEST RÉUSSI' } else { 'TEST EN ÉCHEC' })
if ($ok) { exit 0 } else { exit 1 }
