<#
.SYNOPSIS
    Multiboxing et anti-AFK (édition WoTLK, AzerothCore + Build\azerothcore-patches\homecraft.patch) avec de vrais clients
    du protocole 3.3.5a (Tests\wowclient) : plusieurs personnages d'un même compte en même temps, limite de sessions,
    coupure brutale et reconnexion, sauvegarde, refus de la déconnexion demandée en mode absent.
.DESCRIPTION
    Travaille sur une copie isolée (Tests\New-TestCopy.ps1), jamais sur l'installation de l'utilisateur.
    -UnpatchedControl : contrôle sur un cœur SANS le correctif (ou options HomeCraft.* à 0) : la deuxième session du
      compte doit expulser la première, et la déconnexion en mode absent doit être acceptée. Prouve que le test détecte
      bien ce qu'il mesure, et valide le client de test de bout en bout.
    -Afk : ajoute l'absence de 17 minutes sans expulsion (le serveur AzerothCore n'expulse pas lui-même : contrôle de
      non-régression, l'expulsion venant du client, mesurée par la demande de déconnexion en mode absent).
    Ne pas lancer pendant qu'un launcher HomeCraft tourne.
#>
[CmdletBinding()]
param(
    [string]$Root = (Join-Path $env:USERPROFILE 'HomeCraftTests\wotlk'),
    [switch]$UnpatchedControl,
    [switch]$Afk
)
$ErrorActionPreference = 'Stop'
$wc = Join-Path $Root 'Tests\wowclient\target\release\hc-wowclient.exe'
$exe = Join-Path $Root 'HomeCraft Edition WoTLK.exe'
$log = Join-Path $Root 'Logs\launcher.log'
$out = Join-Path $Root 'Logs\multisession'
foreach ($p in $wc, $exe) { if (-not (Test-Path $p)) { throw "absent : $p" } }
. (Join-Path $Root 'Tests\Common-Tests.ps1')
Assert-ServicesStopped
New-Item -ItemType Directory -Force $out | Out-Null
$results = [ordered]@{}
function Record { param([string]$Name, [bool]$Ok) $script:results[$Name] = $Ok; Write-Step ("   {0} {1}" -f $(if ($Ok) { 'OK' } else { 'ÉCHEC' }), $Name) }
function Sql { param($q) "$(Invoke-Sql -AsRoot -Query $q)".Trim() }

# Mot de passe du compte de test : aléatoire, transmis aux clients par l'environnement, jamais affiché ni journalisé.
$tag = -join ((97..122) | Get-Random -Count 3 | ForEach-Object { [char]$_ })
$acct = "MBOX$($tag.ToUpper())"
$CN = @{}; foreach ($l in 'A', 'B', 'C', 'D', 'E') { $CN[$l] = "Mb$tag$($l.ToLower())" }
$env:HC_TEST_PASS = -join ((48..57) + (65..90) | Get-Random -Count 12 | ForEach-Object { [char]$_ })

function Start-Launcher { param([string[]]$Extra = @(), [string]$Until, [int]$TimeoutSec = 1200)
    $mark = if (Test-Path $log) { @(Get-Content $log -Encoding UTF8).Count } else { 0 }
    $script:launcher = Start-Process -FilePath $exe -ArgumentList (@('--start') + $Extra + @('--quit-after', 14400)) -WorkingDirectory $Root -PassThru
    $sw = [Diagnostics.Stopwatch]::StartNew()
    while ($sw.Elapsed.TotalSeconds -lt $TimeoutSec -and -not $script:launcher.HasExited) {
        Start-Sleep 2
        $text = (@(Get-Content $log -Encoding UTF8 -ErrorAction SilentlyContinue | Select-Object -Skip $mark) -join "`n")
        if ($text -match $Until) { return $true }
        if ($text -match 'ERREUR') { return $false }
    }
    return $false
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
trap { if (Get-Command Stop-Launcher -ErrorAction SilentlyContinue) { Stop-Launcher }; Remove-Item Env:HC_TEST_PASS -ErrorAction SilentlyContinue; Write-Step "TEST INTERROMPU : $_"; exit 1 }

# Client de test en arrière-plan ; sa sortie (lignes EVENT) va dans Logs\multisession\<nom>.log
function Start-Client { param([string]$Name, [int]$Race = 1, [int]$Class = 1, [int]$Stay = 60, [string[]]$More = @())
    $f = Join-Path $out "$Name.log"
    if (Test-Path $f) { Move-Item -Force $f (Join-Path $out ("$Name-" + (Get-Date -Format HHmmss) + '.log')) }
    $cargs = @('--account', $acct, '--password-env', 'HC_TEST_PASS', '--char', $Name, '--race', $Race, '--class', $Class, '--stay', $Stay) + $More
    # Handle lu tout de suite : sinon, sous PowerShell 5.1, ExitCode reste vide une fois le processus terminé.
    $p = Start-Process -FilePath $wc -ArgumentList $cargs -NoNewWindow -PassThru -RedirectStandardOutput $f -RedirectStandardError (Join-Path $out "$Name.err")
    $null = $p.Handle
    $p
}
function Wait-Event { param([string]$Name, [string]$Event, [int]$TimeoutSec = 90)
    $f = Join-Path $out "$Name.log"
    $sw = [Diagnostics.Stopwatch]::StartNew()
    while ($sw.Elapsed.TotalSeconds -lt $TimeoutSec) {
        if ((Test-Path $f) -and ((Get-Content $f -Raw -ErrorAction SilentlyContinue) -match "EVENT \S+ $Event")) { return $true }
        Start-Sleep 1
    }
    return $false
}
function Client-Ok { param($Proc, [string]$Name, [int]$TimeoutSec = 1500)
    # Délai supérieur à la durée de présence demandée (--stay) : sinon la déconnexion due à l'arrêt serait mal attribuée.
    if (-not $Proc.WaitForExit($TimeoutSec * 1000)) { Write-Step "   $Name toujours en jeu après $TimeoutSec s"; return $false }
    $t = Get-Content (Join-Path $out "$Name.log") -Raw -ErrorAction SilentlyContinue
    return ($Proc.ExitCode -eq 0 -and $t -match 'EVENT \S+ in_world' -and $t -match 'EVENT \S+ stayed')
}
function Online { param([string[]]$Names) [int](Sql "SELECT COUNT(*) FROM acore_characters.characters WHERE online=1 AND name IN ('$($Names -join "','")')") }

# ---- 0. Serveur et compte
Write-Step "0. démarrage du serveur de test et création du compte $acct"
$ok = Start-Launcher -Extra @('--do', 'acccreate', $acct, $env:HC_TEST_PASS, '0') -Until 'monde opérationnel'
if (-not $ok) { throw "serveur : échec (voir $log)" }
$deadline = (Get-Date).AddSeconds(30)
while ((Get-Date) -lt $deadline -and (Sql "SELECT COUNT(*) FROM acore_auth.account WHERE username='$acct'") -ne '1') { Start-Sleep 2 }
Record "0. compte de test créé par la console" ((Sql "SELECT COUNT(*) FROM acore_auth.account WHERE username='$acct'") -eq '1')
$conf = Get-Content (Join-Path $Root 'Server\acore\configs\worldserver.conf')
Record '0. options écrites (multi-sessions 1, max 4, anti-AFK 1)' ((($conf -match '^HomeCraft.AllowMultipleSessionsPerAccount = 1$').Count -eq 1) -and (($conf -match '^HomeCraft.MaxSessionsPerAccount = 4$').Count -eq 1) -and (($conf -match '^HomeCraft.DisableAfkKick = 1$').Count -eq 1))

if ($UnpatchedControl) {
    # ---- C1. Cœur non corrigé : la deuxième session du compte expulse la première
    Write-Step "C1. contrôle : deux sessions du même compte sur un cœur sans correctif"
    $a = Start-Client $CN.A 1 1 120; $inA = Wait-Event $CN.A in_world 120
    $b = Start-Client $CN.B 3 1 30; $inB = Wait-Event $CN.B in_world 120
    $a.WaitForExit(60000) | Out-Null
    $kicked = $a.HasExited -and $a.ExitCode -eq 5
    $okB = Client-Ok $b $CN.B
    Record 'C1. client de test : authentification, création et entrée en jeu (3.3.5a)' ($inA -and $inB)
    Record 'C1. contrôle : la 2e session du compte déconnecte la 1re (code 5)' ($kicked -and $okB)
    # ---- C2. Déconnexion demandée en mode absent : acceptée sans le correctif
    Write-Step "C2. contrôle : demande de déconnexion en mode absent"
    $k = Start-Client $CN.A 1 1 5 @('--afk', '--logout-while-afk')
    $k.WaitForExit(120000) | Out-Null
    $kt = Get-Content (Join-Path $out "$($CN.A).log") -Raw -ErrorAction SilentlyContinue
    Record 'C2. contrôle : déconnexion en mode absent acceptée (reason=0)' (($kt -match 'logout_response reason=0') -and ($kt -match 'logout_complete'))
} else {
    # ---- 1. Deux personnages du même compte en même temps
    Write-Step "1. deux sessions simultanées ($($CN.A), $($CN.B))"
    $a = Start-Client $CN.A 1 1 45; Start-Sleep 5; $b = Start-Client $CN.B 3 1 45
    $both = (Wait-Event $CN.A in_world 120) -and (Wait-Event $CN.B in_world 120)
    Start-Sleep 5
    $on2 = Online @($CN.A, $CN.B)
    $okA = Client-Ok $a $CN.A; $okB = Client-Ok $b $CN.B
    Record '1. deux personnages du même compte en jeu ensemble (online=2)' ($both -and $on2 -eq 2 -and $okA -and $okB)

    # ---- 2. Quatre personnages (connexions espacées : une seule connexion de personnage à la fois par compte)
    Write-Step "2. quatre sessions simultanées"
    $names = $CN.A, $CN.B, $CN.C, $CN.D
    $procs = @{}
    $races = @{ $CN.A = 1; $CN.B = 3; $CN.C = 4; $CN.D = 7 }
    foreach ($n in $names) { $procs[$n] = Start-Client $n $races[$n] 1 90; [void](Wait-Event $n in_world 120) }
    $all = $true; foreach ($n in $names) { if (-not (Wait-Event $n in_world 5)) { $all = $false } }
    Start-Sleep 3
    $on4 = Online $names
    # ---- 3. Limite : cinquième session refusée (code 7), les quatre autres restent
    Write-Step "3. cinquième session (au-delà de MaxSessionsPerAccount = 4)"
    $e = Start-Client $CN.E 1 1 20
    $e.WaitForExit(90000) | Out-Null
    $eLog = Get-Content (Join-Path $out "$($CN.E).log") -Raw -ErrorAction SilentlyContinue
    $refused = ($e.ExitCode -eq 7) -and ($eLog -notmatch 'EVENT \S+ in_world')
    Start-Sleep 3
    $stillOn = Online $names
    $ok4 = $true; foreach ($n in $names) { if (-not (Client-Ok $procs[$n] $n)) { $ok4 = $false } }
    Record '2. quatre personnages du même compte en jeu ensemble (online=4)' ($all -and $on4 -eq 4 -and $ok4)
    Record '3. cinquième session refusée (code 7), les quatre autres non déconnectées' ($refused -and $stillOn -eq 4)

    # ---- 4. Coupure brutale d'un client puis reconnexion, l'autre session continue
    Write-Step "4. coupure brutale (processus tué) et reconnexion de $($CN.A) pendant que $($CN.B) joue"
    $b = Start-Client $CN.B 3 1 150; [void](Wait-Event $CN.B in_world 120)
    $a = Start-Client $CN.A 1 1 300
    $in = (Wait-Event $CN.A in_world 120) -and (Wait-Event $CN.B in_world 5)
    Start-Sleep 5
    $a.Kill(); $a.WaitForExit()
    Start-Sleep 3
    Move-Item -Force (Join-Path $out "$($CN.A).log") (Join-Path $out "$($CN.A)-coupe.log")
    $a2 = Start-Client $CN.A 1 1 20
    $back = Wait-Event $CN.A in_world 120
    $okA = Client-Ok $a2 $CN.A; $okB = Client-Ok $b $CN.B
    Record '4. reconnexion après coupure brutale, autre session non affectée' ($in -and $back -and $okA -and $okB)

    # ---- 5. Sauvegarde : tous hors ligne, temps de jeu enregistré
    Write-Step "5. sauvegarde à la déconnexion"
    Start-Sleep 10
    $off = Online $names
    $played = [int](Sql "SELECT COUNT(*) FROM acore_characters.characters WHERE totaltime > 0 AND name IN ('$($names -join "','")')")
    Record '5. personnages hors ligne et temps de jeu enregistré pour les 4' (($off -eq 0) -and ($played -eq 4))

    # ---- 6. Déconnexion demandée en mode absent : refusée (HomeCraft.DisableAfkKick = 1), le personnage reste en jeu
    Write-Step "6. demande de déconnexion en mode absent (ce que fait le client après une longue absence)"
    $k = Start-Client $CN.A 1 1 20 @('--afk', '--logout-while-afk')
    $okK = Client-Ok $k $CN.A 180
    $kt = Get-Content (Join-Path $out "$($CN.A).log") -Raw -ErrorAction SilentlyContinue
    Record '6. déconnexion en mode absent refusée (reason<>0), personnage resté en jeu' ($okK -and ($kt -match 'logout_response reason=[1-9]'))
}

if ($Afk) {
    Write-Step "7. absence de 17 minutes, ping toutes les 30 s (attente)"
    $k = Start-Client $CN.A 1 1 1020 @('--afk')
    $afkSet = Wait-Event $CN.A afk_set 120; $okK = Client-Ok $k $CN.A 1300
    Record '7. AFK 17 min : pas d''expulsion par le serveur' ($afkSet -and $okK)
}

Stop-Launcher
$left = @(Get-ServerProcesses).Count
Record 'arrêt sans processus résiduel' ($left -eq 0)
Remove-Item Env:HC_TEST_PASS
$failed = 0
foreach ($k in $results.Keys) { $v = $results[$k]; if (-not $v) { $failed++ }; Write-Host ("{0,-8} {1}" -f $(if ($v) { 'OK' } else { 'ÉCHEC' }), $k) }
Write-Host "Journaux des clients : $out"
if ($failed) { Write-Host "$failed échec(s)"; exit 1 }
Write-Host "Multisession : tout est conforme"
