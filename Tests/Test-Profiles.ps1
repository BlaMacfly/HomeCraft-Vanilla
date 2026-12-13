<#
.SYNOPSIS
    Profils de lancement de bout en bout avec un vrai client : le launcher lance le client avec le profil (comme son
    bouton) ; on vérifie sur le serveur que le compte s'est authentifié sans saisie humaine (et, avec Benilla, que le
    personnage préféré est entré en jeu), que le mot de passe n'est écrit en clair nulle part.
    Client 2.4.3 : accountName et lastCharacterIndex dans Config.wtf, mot de passe saisi dans la fenêtre du client.
.DESCRIPTION
    -Client : dossier d'un client de test isolé (copie : MPQ en liens physiques ; par défaut le Client de l'installation
    de test, créé par Tests\New-TestCopy.ps1). Le client s'affiche à l'écran pendant le test ; il est fermé à la fin.
    Ne pas lancer pendant que le launcher de l'utilisateur tourne.
#>
[CmdletBinding()]
param(
    [string]$Root = (Join-Path $env:USERPROFILE 'HomeCraftTests\bc'),
    [string]$Client = (Join-Path $env:USERPROFILE 'HomeCraftTests\bc\Client'),
    # Build annoncé par le client du protocole à l'étape 1 : 8610 comme le Wow.exe 2.4.3 repackagé fourni (2026-12-13)
    [int]$Build = 8610
)
$ErrorActionPreference = 'Stop'
$dev = Split-Path -Parent $PSScriptRoot
$wc = Join-Path $dev 'Tests\wowclient\target\release\hc-wowclient.exe'
$exe = Join-Path $Root 'HomeCraft Edition BC.exe'
$log = Join-Path $Root 'Logs\launcher.log'
if (Get-Process -Name 'HomeCraft Edition*', 'homecraft-bc-launcher', 'vanilla-solo-launcher' -ErrorAction SilentlyContinue | Where-Object { -not $_.Path -or -not $_.Path.StartsWith((Join-Path $env:USERPROFILE 'HomeCraftTests'), [StringComparison]::OrdinalIgnoreCase) }) { throw "un launcher HomeCraft est ouvert : le fermer avant le test" }
. (Join-Path $Root 'Tools\Common.ps1')
Add-Type -AssemblyName System.Security
$results = [ordered]@{}
function Step { param([string]$m) Write-Host "[$(Get-Date -Format HH:mm:ss)] $m" }
function Record { param([string]$Name, [bool]$Ok) $script:results[$Name] = $Ok; Step ("   {0} {1}" -f $(if ($Ok) { 'OK' } else { 'ÉCHEC' }), $Name) }
# Requête SQL (root, lecture) : sortie et erreurs du client mariadb complètes (sous PowerShell 5.1, Invoke-Sql ne
# remonterait que la première ligne d'erreur, par exemple « -------------- »).
function Sql { param($q)
    $cli = Join-Path $Root 'Server\Database\mariadb\bin\mariadb.exe'
    $env:MYSQL_PWD = (Get-DbCredentials).rootPassword
    try {
        $err = Join-Path $env:TEMP "hc-sql-$PID.err"
        $o = @(cmd /c "`"$cli`" --host=127.0.0.1 --port=3317 --protocol=TCP --user=root --batch --skip-column-names --execute=`"$q`" 2>`"$err`"")
        if ($LASTEXITCODE -ne 0) { throw "SQL : $((Get-Content $err -ErrorAction SilentlyContinue) -join ' ')" }
    } finally { Remove-Item Env:MYSQL_PWD; Remove-Item $err -ErrorAction SilentlyContinue }
    ($o -join "`n").Trim()
}
function Start-Launcher { param([string[]]$Extra = @(), [string]$Until, [int]$TimeoutSec = 900)
    $mark = if (Test-Path $log) { @(Get-Content $log).Count } else { 0 }
    # Racine forcée : un HOMECRAFT_BC_ROOT hérité de la session ferait piloter une AUTRE installation au launcher
    # (incident du 2026-11-01 : l'installation de l'utilisateur a été démarrée par un test).
    $env:HOMECRAFT_BC_ROOT = $Root
    $script:launcher = Start-Process -FilePath $exe -ArgumentList (@('--start') + $Extra + @('--quit-after', 3600)) -WorkingDirectory $Root -PassThru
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
    $sw = [Diagnostics.Stopwatch]::StartNew()
    while ($p -and -not $p.HasExited -and $sw.Elapsed.TotalSeconds -lt 180) { $p.Refresh(); $p.CloseMainWindow() | Out-Null; $p.WaitForExit(5000) | Out-Null }
    if ($p -and -not $p.HasExited) { $p.Kill() }
    Start-Sleep 2
}
# Client lancé par ce test : reconnu par son dossier, ou, pour WoW.exe (32 bits, chemin illisible), par son heure de lancement.
$testStart = Get-Date
# Wow.exe est un processus 32 bits : Get-Process ne donne ni son chemin ni son heure de démarrage ; CIM donne l'heure.
function Stop-TestClient {
    Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.Path -and $_.Path.StartsWith($Client, [StringComparison]::OrdinalIgnoreCase) } | Stop-Process -Force
    Get-CimInstance Win32_Process -Filter "Name='Wow.exe'" | Where-Object { $_.CreationDate -ge $testStart } | ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }
}
function Protect { param([string]$Plain)
    $e = [Text.Encoding]::UTF8.GetBytes('HomeCraft Edition BC / secret local v1')
    $b = [Security.Cryptography.ProtectedData]::Protect([Text.Encoding]::UTF8.GetBytes($Plain), $e, 'CurrentUser')
    -join ($b | ForEach-Object { $_.ToString('x2') })
}
$sf = Join-Path $Root 'UserData\settings.json'
$pf = Join-Path $Root 'UserData\profiles.json'
$savedSettings = [IO.File]::ReadAllText($sf)
$savedProfiles = if (Test-Path $pf) { [IO.File]::ReadAllText($pf) } else { $null }
function Restore { [IO.File]::WriteAllText($sf, $savedSettings, (New-Object Text.UTF8Encoding $false)); if ($null -ne $savedProfiles) { [IO.File]::WriteAllText($pf, $savedProfiles, (New-Object Text.UTF8Encoding $false)) } else { Remove-Item $pf -ErrorAction SilentlyContinue } }
trap { Stop-TestClient; Stop-Launcher; Restore; Step "TEST INTERROMPU : $_"; exit 1 }

$benilla = $false
$kind = 'client 2.4.3'
$pass = -join ((48..57) + (65..90) | Get-Random -Count 12 | ForEach-Object { [char]$_ })
$acct = 'PROF' + (-join ((65..90) | Get-Random -Count 4 | ForEach-Object { [char]$_ }))
$char = 'Prof' + (-join ((97..122) | Get-Random -Count 5 | ForEach-Object { [char]$_ }))

# ---- 1. Compte et personnage du profil (créé par le client de test du protocole)
Step "1. compte $acct et personnage $char ($kind ; client du protocole en build $Build)"
$s = $savedSettings | ConvertFrom-Json
$s | Add-Member -Force -NotePropertyName client_dir -NotePropertyValue $Client
[IO.File]::WriteAllText($sf, ($s | ConvertTo-Json -Depth 6), (New-Object Text.UTF8Encoding $false))
if (-not (Start-Launcher -Extra @('--do', 'acccreate', $acct, $pass, '0') -Until "compte $acct créé")) { throw "serveur ou compte : échec" }
$env:HC_TEST_PASS = $pass
$c = Start-Process -FilePath $wc -ArgumentList @('--account', $acct, '--password-env', 'HC_TEST_PASS', '--char', $char, '--stay', '3', '--build', $Build) -NoNewWindow -PassThru
$null = $c.Handle
$c.WaitForExit(90000) | Out-Null
Remove-Item Env:HC_TEST_PASS
Record "1. compte et personnage prêts (build $Build accepté par realmd et mangosd)" ($c.ExitCode -eq 0)
Stop-Launcher

# ---- 2. Profil enregistré avec mot de passe chiffré, lancé comme par son bouton
Step "2. lancement du client par le profil (mot de passe enregistré, chiffré DPAPI)"
$prof = [ordered]@{ default_id = 'ptest'; list = @([ordered]@{ id = 'ptest'; name = 'TestProfil'; account = $acct; password = (Protect $pass); character = $char; extra_args = '' }) }
[IO.File]::WriteAllText($pf, ($prof | ConvertTo-Json -Depth 5), (New-Object Text.UTF8Encoding $false))
$t0 = [DateTimeOffset]::Now.ToUnixTimeSeconds()
$ok = Start-Launcher -Extra @('--do', 'playprofile', 'TestProfil') -Until 'jeu lancé'
$charLog = Join-Path $Root 'Logs\server\Char.log'
$marker = if (Test-Path $charLog) { @(Get-Content $charLog).Count } else { 0 }
$authed = $false; $inWorld = $false
$sw = [Diagnostics.Stopwatch]::StartNew()
while ($sw.Elapsed.TotalSeconds -lt 150) {
    Start-Sleep 3
    $ll = [int64](Sql "SELECT IFNULL(MAX(UNIX_TIMESTAMP(l.loginTime)),0) FROM tbcrealmd.account_logons l JOIN tbcrealmd.account a ON a.id=l.accountId WHERE a.username='$acct'")
    if ($ll -ge $t0) { $authed = $true }
    $inWorld = (@(Get-Content $charLog -ErrorAction SilentlyContinue | Select-Object -Skip $marker) -join "`n") -match "Login Character:\[$char\]"
    if ($authed -and ($inWorld -or -not $benilla)) { break }
}
$llog = Get-Content $log -Raw -Encoding UTF8
# Le client 2.4.3 s'ouvre sur son contrat de licence tant que le joueur ne l'a pas accepté (readEULA / readTOS de
# Config.wtf) : le launcher ne tape alors pas le mot de passe, et ce test ne l'accepte jamais à la place du joueur.
$cfg0 = Get-Content (Join-Path $Client 'WTF\Config.wtf') -Raw
# Même chose tant que les cinématiques d'introduction n'ont pas été vues (movie / expansionMovie à 0) : elles passent
# avant l'écran de connexion (client::login_screen_direct).
$accepted = ($cfg0 -match '(?m)^SET readEULA "1"') -and ($cfg0 -match '(?m)^SET readTOS "1"') -and ($cfg0 -match '(?m)^SET movie "0"') -and ($cfg0 -match '(?m)^SET expansionMovie "0"')
if ($accepted) {
    Record "2. client lancé par le profil, compte authentifié sans saisie ($kind)" ($ok -and $authed)
    Record "2a. journal : mot de passe saisi par le launcher" ($llog -match 'mot de passe saisi')
} else {
    Step "   contrat de licence non accepté dans ce client : la saisie automatique du mot de passe ne peut pas être testée (BLOQUÉ)"
    Record "2. contrats non acceptés : mot de passe NON saisi, journal explicite, aucune connexion" ($ok -and -not $authed -and ($llog -match 'mot de passe NON saisi : contrat de licence'))
}
if ($benilla) {
    Record "2b. personnage préféré entré en jeu (WOW_CHAR)" $inWorld
    Record "2c. compte mémorisé dans benilla-config\account" (((Get-Content (Join-Path $Client 'benilla-config\account') -Raw).Trim()) -eq $acct)
    Record "2d. journal : connexion automatique et personnage, sans mot de passe" (($llog -match 'profil « TestProfil » : compte prérempli, connexion automatique, personnage présélectionné') -and -not $llog.Contains($pass))
} else {
    $cfg = Get-Content (Join-Path $Client 'WTF\Config.wtf') -Raw
    Record "2b. accountName écrit dans Config.wtf" ($cfg -match "SET accountName `"$acct`"")
    # Seul personnage du compte : position 0 dans la liste du serveur
    # Le client réécrit Config.wtf (en quittant, ou une fois connecté) et omet lastCharacterIndex quand il vaut 0, sa
    # valeur par défaut (constaté le 2026-12-13) : absent = 0. Que le launcher l'ait bien écrit, c'est 2d (journal).
    Record "2c. personnage préféré présélectionné (lastCharacterIndex = 0)" (($cfg -match 'SET lastCharacterIndex "0"') -or ($cfg -notmatch 'lastCharacterIndex'))
    Record "2d. journal : personnage présélectionné, mot de passe jamais écrit" (($llog -match 'personnage présélectionné') -and -not $llog.Contains($pass))
}

# Fermeture du client de test puis du launcher
Stop-TestClient
Stop-Launcher

# ---- 3. Le mot de passe n'est en clair nulle part
Step "3. recherche du mot de passe en clair"
$files = @(Get-ChildItem (Join-Path $Root 'Logs'), (Join-Path $Root 'UserData'), (Join-Path $Client 'WTF'), (Join-Path $Client 'benilla-config') -Recurse -File -ErrorAction SilentlyContinue | Where-Object { $_.Length -lt 50MB -and $_.FullName -notmatch '\\Database\\' })
$hits = @($files | Where-Object { (Get-Content $_.FullName -Raw -ErrorAction SilentlyContinue) -match [regex]::Escape($pass) } | ForEach-Object { $_.FullName })
Record "3. mot de passe introuvable en clair dans $($files.Count) fichiers" ($hits.Count -eq 0)
if ($hits) { $hits | ForEach-Object { Step "   trouvé dans $_" } }

Restore
$failed = 0
foreach ($k in $results.Keys) { if (-not $results[$k]) { $failed++ } }
if ($failed) { Write-Host "$failed échec(s)"; exit 1 }
Write-Host "Profils ($kind) : tout est conforme"
