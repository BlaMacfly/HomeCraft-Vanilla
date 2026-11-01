<#
.SYNOPSIS
    Pont IA des bots de bout en bout (édition WoTLK) : mod-playerbots (correctif Build\azerothcore-patches\playerbots-llm.patch)
    -> pont local du launcher (127.0.0.1:15911) -> fournisseur (LM Studio local), avec un vrai client du protocole 3.3.5a
    qui chuchote à un bot. Vérifie la configuration générée (le module ne voit que le pont), le refus sans jeton local,
    la réponse du bot, l'intention éventuelle, le repli vers les réponses classiques quand le fournisseur est injoignable,
    et l'absence de la clé d'API (factice, chiffrée DPAPI) dans les fichiers et journaux.
.DESCRIPTION
    Prérequis : LM Studio lancé sur 127.0.0.1:1234 avec le modèle -Model chargé (rien n'est téléchargé), copie isolée
    (Tests\New-TestCopy.ps1) avec un cœur compilé AVEC playerbots-llm.patch. Ne pas lancer pendant qu'un launcher HomeCraft
    tourne.
#>
[CmdletBinding()]
param(
    [string]$Root = (Join-Path $env:USERPROFILE 'HomeCraftTests\wotlk'),
    [string]$Model = 'openai/gpt-oss-20b'
)
$ErrorActionPreference = 'Stop'
$wc = Join-Path $Root 'Tests\wowclient\target\release\hc-wowclient.exe'
$exe = Join-Path $Root 'HomeCraft Edition WoTLK.exe'
$log = Join-Path $Root 'Logs\launcher.log'
$work = Join-Path $Root 'Logs\ai-test'
foreach ($p in $wc, $exe) { if (-not (Test-Path $p)) { throw "absent : $p" } }
. (Join-Path $Root 'Tests\Common-Tests.ps1')
Assert-ServicesStopped
Remove-Item -Recurse -Force $work -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force $work | Out-Null
Add-Type -AssemblyName System.Security
$results = [ordered]@{}
function Record { param([string]$Name, [bool]$Ok) $script:results[$Name] = $Ok; Write-Step ("   {0} {1}" -f $(if ($Ok) { 'OK' } else { 'ÉCHEC' }), $Name) }
function Sql { param($q) "$(Invoke-Sql -AsRoot -Query $q)".Trim() }
function Start-Launcher { param([string[]]$Extra = @(), [int]$TimeoutSec = 1200)
    $mark = if (Test-Path $log) { @(Get-Content $log -Encoding UTF8).Count } else { 0 }
    $script:launcher = Start-Process -FilePath $exe -ArgumentList (@('--start') + $Extra + @('--quit-after', 7200)) -WorkingDirectory $Root -PassThru
    $sw = [Diagnostics.Stopwatch]::StartNew()
    while ($sw.Elapsed.TotalSeconds -lt $TimeoutSec -and -not $script:launcher.HasExited) {
        Start-Sleep 2
        $text = (@(Get-Content $log -Encoding UTF8 -ErrorAction SilentlyContinue | Select-Object -Skip $mark) -join "`n")
        if ($text -match 'monde opérationnel') { return $true }
        if ($text -match 'ERREUR') { return $false }
    }
    return $false
}
function Stop-Launcher {
    $p = $script:launcher
    if (-not $p) { return }
    $sent = $false
    $sw = [Diagnostics.Stopwatch]::StartNew()
    while (-not $p.HasExited -and $sw.Elapsed.TotalSeconds -lt 400) { if (-not $sent) { $sent = Close-LauncherWindow -ProcessId $p.Id }; $p.WaitForExit(5000) | Out-Null }
    if (-not $p.HasExited) { $p.Kill() }
    $script:launcher = $null
    Start-Sleep 2
}
# Même chiffrement que le launcher (secret.rs) : DPAPI, portée utilisateur, entropie de l'édition, hexadécimal.
function Protect { param([string]$Plain)
    $e = [Text.Encoding]::UTF8.GetBytes('HomeCraft Edition WoTLK / secret local v1')
    $b = [Security.Cryptography.ProtectedData]::Protect([Text.Encoding]::UTF8.GetBytes($Plain), $e, 'CurrentUser')
    -join ($b | ForEach-Object { $_.ToString('x2') })
}
function Write-AiSettings { param([string]$Url)
    $s = [ordered]@{ enabled = $true; provider = 'lmstudio'; model = $Model; base_url = $Url; api_key = (Protect $fakeKey); temperature = 0.7; max_tokens = 400; timeout_secs = 120; concurrency = 2; spontaneous = 0; personality = 'Tu es un aventurier chaleureux.'; intents = $true; language = 'fr' }
    [IO.File]::WriteAllText((Join-Path $Root 'UserData\ai-settings.json'), ($s | ConvertTo-Json), (New-Object Text.UTF8Encoding $false))
}
function Start-Client { param([string]$Name, [string[]]$CArgs)
    $p = Start-Process -FilePath $wc -ArgumentList (@('--account', $acct, '--password-env', 'HC_TEST_PASS', '--char', $char) + $CArgs) -NoNewWindow -PassThru -RedirectStandardOutput (Join-Path $work "$Name.log") -RedirectStandardError (Join-Path $work "$Name.err")
    $null = $p.Handle
    $p
}
$saved = if (Test-Path (Join-Path $Root 'UserData\ai-settings.json')) { [IO.File]::ReadAllText((Join-Path $Root 'UserData\ai-settings.json')) } else { $null }
trap { if (Get-Command Stop-Launcher -ErrorAction SilentlyContinue) { Stop-Launcher }; Remove-Item Env:HC_TEST_PASS -ErrorAction SilentlyContinue; Write-Step "TEST INTERROMPU : $_"; exit 1 }

$fakeKey = 'sk-homecraft-test-' + (-join ((48..57) + (97..122) | Get-Random -Count 24 | ForEach-Object { [char]$_ }))
$env:HC_TEST_PASS = -join ((48..57) + (65..90) | Get-Random -Count 12 | ForEach-Object { [char]$_ })
$acct = 'AITEST' + (-join ((65..90) | Get-Random -Count 3 | ForEach-Object { [char]$_ }))
$char = 'Aia' + (-join ((97..122) | Get-Random -Count 5 | ForEach-Object { [char]$_ }))
$botQuery = "SELECT c.name FROM acore_characters.characters c JOIN acore_auth.account a ON a.id=c.account WHERE a.username LIKE 'RNDBOT%' AND c.online=1 ORDER BY c.level DESC LIMIT 1"

# ---- 0. Fournisseur local disponible (aucun téléchargement)
Write-Step "0. LM Studio et modèle $Model"
$models = try { (Invoke-RestMethod -Uri 'http://127.0.0.1:1234/v1/models' -TimeoutSec 10).data.id } catch { @() }
Record "0. LM Studio répond et propose $Model" ($models -contains $Model)

# ---- 1. Configuration générée et pont démarré
Write-Step "1. démarrage avec l'IA activée"
Write-AiSettings ''
$ok = Start-Launcher -Extra @('--do', 'acccreate', $acct, $env:HC_TEST_PASS, '3')
$conf = Get-Content (Join-Path $Root 'Server\acore\configs\modules\playerbots.conf') -Raw
Record '1. pont IA démarré avant worldserver' ($ok -and ((Get-Content $log -Raw -Encoding UTF8) -match 'pont IA opérationnel sur 127\.0\.0\.1:15911'))
Record '1b. playerbots.conf : pont local seulement (port, chemin, jeton), jamais la clé ni l''adresse du fournisseur' (($conf -match '(?m)^AiPlayerbot\.HomeCraftLLM\.Enabled = 1') -and ($conf -match '(?m)^AiPlayerbot\.HomeCraftLLM\.Port = 15911') -and -not $conf.Contains($fakeKey) -and -not $conf.Contains('1234'))
$health = try { (Invoke-RestMethod -Uri 'http://127.0.0.1:15911/homecraft/health' -TimeoutSec 5).ok } catch { $false }
$unauth = try { Invoke-WebRequest -Uri 'http://127.0.0.1:15911/homecraft/generate' -Method Post -Body '{}' -UseBasicParsing -TimeoutSec 5 | Out-Null; 'accepté' } catch { [int]$_.Exception.Response.StatusCode }
Record '1c. pont : santé OK, demande sans jeton local refusée (401)' ($health -eq $true -and $unauth -eq 401)
$deadline = (Get-Date).AddSeconds(60)
while ((Get-Date) -lt $deadline -and (Sql "SELECT COUNT(*) FROM acore_auth.account WHERE username='$acct'") -ne '1') { Start-Sleep 2 }

# ---- 2. Un joueur chuchote à un bot connecté ; réponse générée par le modèle
$bot = Sql $botQuery
Write-Step "2. $char chuchote à $bot (après .appear pour être à côté)"
$c = Start-Client 'client-ia' @('--say', ".appear $bot", '--whisper', $bot, 'Salut ! Tu veux bien me suivre, s''il te plaît ?', '--expect-reply-from', $bot, '--stay', '180')
$c.WaitForExit(400000) | Out-Null
$cl = Get-Content (Join-Path $work 'client-ia.log') -Raw -ErrorAction SilentlyContinue
$bridgeLog = Get-Content (Join-Path $Root 'Logs\ai-bridge.log') -Raw -Encoding UTF8 -ErrorAction SilentlyContinue
$answered = $bridgeLog -match "$bot : réponse en \d+ ms"
Record "2. le pont a appelé le modèle pour $bot et le bot a répondu en chuchotant" ($c.ExitCode -eq 0 -and $answered -and $cl -match 'chat type=7 ')
$intent = [regex]::Match($bridgeLog, "$bot : réponse en \d+ ms \(\d+ caractères\), intention \[hc:(\w+)\]").Groups[1].Value
$srv = (Get-ChildItem (Join-Path $Root 'Logs\server') -File -Filter '*.log' | ForEach-Object { Get-Content $_.FullName -Raw -Encoding UTF8 }) -join "`n"
$executed = $srv -match "HomeCraftLLM: intent '$intent' from $char executed by $bot"
Write-Step ("   intention proposée par le modèle : " + $(if ($intent) { "[hc:$intent], exécutée : $executed" } else { 'aucune' }))
Copy-Item (Join-Path $Root 'Logs\ai-bridge.log') (Join-Path $work 'ai-bridge.log') -ErrorAction SilentlyContinue
Stop-Launcher

# ---- 3. Repli : fournisseur injoignable -> réponses classiques des bots
Write-Step "3. repli : fournisseur injoignable (port fermé)"
Write-AiSettings 'http://127.0.0.1:9/v1'
$ok = Start-Launcher
Start-Sleep 5
$bot = Sql $botQuery
$c2 = Start-Client 'client-repli' @('--whisper', $bot, 'Salut, ça va ?', '--expect-reply-from', $bot, '--stay', '60')
$c2.WaitForExit(180000) | Out-Null
$bl = Get-Content (Join-Path $Root 'Logs\ai-bridge.log') -Raw -Encoding UTF8
$srv = (Get-ChildItem (Join-Path $Root 'Logs\server') -File -Filter '*.log' | ForEach-Object { Get-Content $_.FullName -Raw -Encoding UTF8 }) -join "`n"
Record '3. fournisseur injoignable : échec journalisé par le pont, le module bascule' (($bl -match 'échec en \d+ ms — fournisseur injoignable') -and ($srv -match 'HomeCraftLLM: generation failed'))
Record '3b. réponse classique du bot reçue pendant le repli' ($c2.ExitCode -eq 0)
Stop-Launcher

# ---- 4. Clé d'API factice : jamais en clair
Write-Step "4. recherche de la clé d'API dans les fichiers et journaux"
$files = @(Get-ChildItem (Join-Path $Root 'Logs'), (Join-Path $Root 'Server\acore\configs'), (Join-Path $Root 'UserData') -Recurse -File -ErrorAction SilentlyContinue | Where-Object { $_.Length -lt 50MB -and $_.FullName -notmatch '\\Database\\' })
$hits = @($files | Where-Object { (Get-Content $_.FullName -Raw -ErrorAction SilentlyContinue) -match [regex]::Escape($fakeKey) } | ForEach-Object { $_.FullName })
Record "4. clé d'API introuvable en clair dans $($files.Count) fichiers (journaux, configuration, UserData)" ($hits.Count -eq 0)
if ($hits) { $hits | ForEach-Object { Write-Step "   trouvée dans $_" } }

if ($null -ne $saved) { [IO.File]::WriteAllText((Join-Path $Root 'UserData\ai-settings.json'), $saved, (New-Object Text.UTF8Encoding $false)) } else { Remove-Item (Join-Path $Root 'UserData\ai-settings.json') }
Remove-Item Env:HC_TEST_PASS
$failed = 0
foreach ($k in $results.Keys) { $v = $results[$k]; if (-not $v) { $failed++ }; Write-Host ("{0,-8} {1}" -f $(if ($v) { 'OK' } else { 'ÉCHEC' }), $k) }
Write-Host "Dossier du test : $work"
if ($failed) { Write-Host "$failed échec(s)"; exit 1 }
Write-Host "IA : tout est conforme"
