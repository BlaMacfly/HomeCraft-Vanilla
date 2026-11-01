<#
.SYNOPSIS
    Profils de lancement de bout en bout (édition WoTLK, client 3.3.5a) : le launcher lance un vrai client avec un profil
    (compte prérempli par SET accountName, personnage présélectionné par SET lastCharacterIndex, mot de passe chiffré DPAPI
    tapé dans la fenêtre du jeu) ; preuve côté serveur : acore_auth.account.last_login mis à jour après le lancement
    (authentification SRP6 réussie avec le mot de passe tapé). Mot de passe recherché en clair dans tous les fichiers.
.DESCRIPTION
    Copie isolée (Tests\New-TestCopy.ps1). Le client utilisé est un MIROIR créé dans <Root>\Client depuis -ClientSource
    (archives MPQ en liens physiques, Tools\New-ClientMirror.ps1) : le client de l'utilisateur n'est jamais modifié.
    Le jeu s'ouvre à l'écran pendant le test (une capture est enregistrée), puis il est fermé.
    L'entrée en jeu n'est pas automatisée (pas de mécanisme du client pour cela) : non couverte.
    Ne pas lancer pendant qu'un launcher HomeCraft tourne.
#>
[CmdletBinding()]
param(
    [string]$Root = (Join-Path $env:USERPROFILE 'HomeCraftTests\wotlk'),
    [Parameter(Mandatory)][string]$ClientSource
)
$ErrorActionPreference = 'Stop'
$wc = Join-Path $Root 'Tests\wowclient\target\release\hc-wowclient.exe'
$exe = Join-Path $Root 'HomeCraft Edition WoTLK.exe'
$log = Join-Path $Root 'Logs\launcher.log'
$work = Join-Path $Root 'Logs\profiles-test'
foreach ($p in $wc, $exe) { if (-not (Test-Path $p)) { throw "absent : $p" } }
. (Join-Path $Root 'Tests\Common-Tests.ps1')
Assert-ServicesStopped
Remove-Item -Recurse -Force $work -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force $work | Out-Null
Add-Type -AssemblyName System.Security
$results = [ordered]@{}
function Record { param([string]$Name, [bool]$Ok) $script:results[$Name] = $Ok; Write-Step ("   {0} {1}" -f $(if ($Ok) { 'OK' } else { 'ÉCHEC' }), $Name) }
function Sql { param($q) "$(Invoke-Sql -AsRoot -Query $q)".Trim() }
function Protect { param([string]$Plain)
    $e = [Text.Encoding]::UTF8.GetBytes('HomeCraft Edition WoTLK / secret local v1')
    $b = [Security.Cryptography.ProtectedData]::Protect([Text.Encoding]::UTF8.GetBytes($Plain), $e, 'CurrentUser')
    -join ($b | ForEach-Object { $_.ToString('x2') })
}
$script:launcher = $null
function Stop-All {
    Get-Process | Where-Object { $_.Path -and $_.Path.StartsWith((Join-Path $Root 'Client'), [StringComparison]::OrdinalIgnoreCase) } | Stop-Process -Force -ErrorAction SilentlyContinue
    $p = $script:launcher
    if ($p -and -not $p.HasExited) {
        $sent = $false
        $sw = [Diagnostics.Stopwatch]::StartNew()
        while (-not $p.HasExited -and $sw.Elapsed.TotalSeconds -lt 400) { if (-not $sent) { $sent = Close-LauncherWindow -ProcessId $p.Id }; $p.WaitForExit(5000) | Out-Null }
        if (-not $p.HasExited) { $p.Kill() }
    }
}
trap { if (Get-Command Stop-All -ErrorAction SilentlyContinue) { Stop-All }; Remove-Item Env:HC_TEST_PASS -ErrorAction SilentlyContinue; Write-Step "TEST INTERROMPU : $_"; exit 1 }

# ---- 0. Miroir du client dans la copie isolée
Write-Step "0. miroir du client ($ClientSource -> $Root\Client)"
powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $Root 'Tools\New-ClientMirror.ps1') -Source $ClientSource | Out-Null
Record '0. miroir du client créé (liens physiques)' (Test-Path (Join-Path $Root 'Client\Data\common.MPQ'))

$tag = -join ((65..90) | Get-Random -Count 3 | ForEach-Object { [char]$_ })
$acct = "PROF$tag"
$char = 'Pro' + (-join ((97..122) | Get-Random -Count 5 | ForEach-Object { [char]$_ }))
$env:HC_TEST_PASS = -join ((48..57) + (65..90) | Get-Random -Count 12 | ForEach-Object { [char]$_ })

# ---- 1. Serveur, compte et personnage (créé par le client de test)
Write-Step "1. serveur, compte $acct et personnage $char"
$mark = if (Test-Path $log) { @(Get-Content $log -Encoding UTF8).Count } else { 0 }
$script:launcher = Start-Process -FilePath $exe -ArgumentList @('--start', '--do', 'acccreate', $acct, $env:HC_TEST_PASS, '0', '--quit-after', 3600) -WorkingDirectory $Root -PassThru
$sw = [Diagnostics.Stopwatch]::StartNew()
while ($sw.Elapsed.TotalSeconds -lt 1200 -and -not ((@(Get-Content $log -Encoding UTF8 -ErrorAction SilentlyContinue | Select-Object -Skip $mark) -join "`n") -match 'monde opérationnel')) { Start-Sleep 2 }
$deadline = (Get-Date).AddSeconds(60)
while ((Get-Date) -lt $deadline -and (Sql "SELECT COUNT(*) FROM acore_auth.account WHERE username='$acct'") -ne '1') { Start-Sleep 2 }
$c = Start-Process -FilePath $wc -ArgumentList @('--account', $acct, '--password-env', 'HC_TEST_PASS', '--char', $char, '--stay', '5') -NoNewWindow -PassThru -RedirectStandardOutput (Join-Path $work 'client-creation.log') -RedirectStandardError (Join-Path $work 'client-creation.err')
$null = $c.Handle
$c.WaitForExit(180000) | Out-Null
Record '1. compte et personnage créés' ($c.ExitCode -eq 0)

# ---- 2. Profil enregistré (mot de passe chiffré), puis lancement du client par le profil
Write-Step "2. profil « TestProfil » et lancement du client"
$prof = [ordered]@{ default_id = 'ptest'; list = @([ordered]@{ id = 'ptest'; name = 'TestProfil'; account = $acct; password = (Protect $env:HC_TEST_PASS); character = $char; enter_world = $false; extra_args = '' }) }
[IO.File]::WriteAllText((Join-Path $Root 'UserData\profiles.json'), ($prof | ConvertTo-Json -Depth 5), (New-Object Text.UTF8Encoding $false))
$before = [long](Sql "SELECT COALESCE(UNIX_TIMESTAMP(last_login), 0) FROM acore_auth.account WHERE username='$acct'")
Stop-All
$mark = @(Get-Content $log -Encoding UTF8).Count
$script:launcher = Start-Process -FilePath $exe -ArgumentList @('--start', '--do', 'playprofile', 'TestProfil', '--quit-after', 3600) -WorkingDirectory $Root -PassThru
$sw = [Diagnostics.Stopwatch]::StartNew()
$launched = $false
while ($sw.Elapsed.TotalSeconds -lt 1200 -and -not $launched) { Start-Sleep 2; $launched = (@(Get-Content $log -Encoding UTF8 | Select-Object -Skip $mark) -join "`n") -match 'jeu lancé : client 3\.3\.5a, profil « TestProfil »' }
$text = @(Get-Content $log -Encoding UTF8 | Select-Object -Skip $mark) -join "`n"
Record '2. jeu lancé par le profil (journal : compte prérempli, personnage présélectionné, mot de passe saisi)' ($launched -and $text -match 'compte prérempli \(Config\.wtf\), personnage présélectionné, mot de passe saisi')
$cfg = Get-Content (Join-Path $Root 'Client\WTF\Config.wtf') -Raw
Record '2b. Config.wtf : accountName, lastCharacterIndex et realmList 127.0.0.1:3725' (($cfg -match "SET accountName `"$acct`"") -and ($cfg -match 'SET lastCharacterIndex "\d+"') -and ($cfg -match 'SET realmList "127\.0\.0\.1:3725"'))

# ---- 3. Preuve côté serveur : authentification réussie (mot de passe tapé dans la fenêtre du jeu)
Write-Step "3. attente de la connexion du client (90 s au plus)"
$deadline = (Get-Date).AddSeconds(90)
$after = $before
while ((Get-Date) -lt $deadline -and $after -le $before) { Start-Sleep 3; $after = [long](Sql "SELECT COALESCE(UNIX_TIMESTAMP(last_login), 0) FROM acore_auth.account WHERE username='$acct'") }
$game = Get-Process | Where-Object { $_.Path -and $_.Path.StartsWith((Join-Path $Root 'Client'), [StringComparison]::OrdinalIgnoreCase) } | Select-Object -First 1
if ($game) { $title = Save-WindowShot -ProcessId $game.Id -Path (Join-Path $work 'jeu-profil.png'); Write-Step "   capture : $title" }
Record '3. authentification du compte réussie après le lancement (acore_auth.account.last_login mis à jour)' ($after -gt $before)

# ---- 4. Fermeture et recherche du mot de passe en clair
Stop-All
Start-Sleep 3
$files = @(Get-ChildItem (Join-Path $Root 'Logs'), (Join-Path $Root 'UserData'), (Join-Path $Root 'Server\acore\configs'), (Join-Path $Root 'Client\WTF') -Recurse -File -ErrorAction SilentlyContinue | Where-Object { $_.Length -lt 50MB -and $_.FullName -notmatch '\\Database\\' })
$hits = @($files | Where-Object { (Get-Content $_.FullName -Raw -ErrorAction SilentlyContinue) -match [regex]::Escape($env:HC_TEST_PASS) } | ForEach-Object { $_.FullName })
Record "4. mot de passe introuvable en clair dans $($files.Count) fichiers (journaux, UserData, configurations, WTF)" ($hits.Count -eq 0)
if ($hits) { $hits | ForEach-Object { Write-Step "   trouvé dans $_" } }
Remove-Item (Join-Path $Root 'UserData\profiles.json') -ErrorAction SilentlyContinue
Remove-Item Env:HC_TEST_PASS
$failed = 0
foreach ($k in $results.Keys) { $v = $results[$k]; if (-not $v) { $failed++ }; Write-Host ("{0,-8} {1}" -f $(if ($v) { 'OK' } else { 'ÉCHEC' }), $k) }
Write-Host "Dossier du test : $work"
if ($failed) { Write-Host "$failed échec(s)"; exit 1 }
Write-Host "Profils : tout est conforme"
