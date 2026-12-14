<#
.SYNOPSIS
    Test d'intégration de bout en bout sur une copie du package (Build\New-Package.ps1), édition WoTLK (AzerothCore +
    mod-playerbots), base NEUVE : premier démarrage (création de MySQL, import des dumps compressés, création des bots
    aléatoires), mesure des étapes longues et muettes du premier démarrage, création de compte MJ, suppression de compte
    hors ligne sans toucher aux autres, vie des bots, fermeture forcée puis nettoyage au démarrage suivant, suppression des
    bots serveur arrêté, journal sans ERREUR ni mot de passe, arrêt sans processus résiduel. Porté de l'édition Vanilla.
.DESCRIPTION
    Les données du serveur (dbc, maps, vmaps, mmaps) et les archives du client sont des liens physiques vers -DataDir et
    -ClientDir : rien n'y est écrit. Le client n'est copié que pour ses petits fichiers (WTF, realmlist).
    Ne pas lancer pendant qu'un launcher HomeCraft tourne (mêmes ports).
#>
[CmdletBinding()]
param(
    [string]$Root = (Join-Path $env:USERPROFILE 'HomeCraftTests\wotlk-integration'),
    [string]$Package = '',
    [string]$DataDir = '',
    [string]$ClientDir = '',
    [int]$BotMinutes = 5,
    [switch]$Keep
)
$ErrorActionPreference = 'Stop'
$dev = Split-Path -Parent $PSScriptRoot
$install = if ($env:HOMECRAFT_WOTLK_ROOT) { $env:HOMECRAFT_WOTLK_ROOT } else { $dev }
if (-not $DataDir) { $DataDir = Join-Path $install 'Server\Data' }
if (-not $ClientDir) { $ClientDir = Join-Path $install 'Client' }
# HOMECRAFT_WOTLK_ROOT ne sert qu'à trouver les données ci-dessus : le launcher la lit aussi et travaillerait alors sur
# l'installation qu'elle désigne au lieu de la copie de test (incident du 2026-12-13 : installation de l'utilisateur
# démarrée et compte de test créé). Elle est retirée de l'environnement avant tout lancement.
Remove-Item Env:HOMECRAFT_WOTLK_ROOT -ErrorAction SilentlyContinue
$version = ((Get-Content (Join-Path $dev 'Launcher\Cargo.toml')) -match '^version' | Select-Object -First 1) -replace '.*"(.*)".*', '$1'
if (-not $Package) { $Package = Join-Path $dev "Build\package\HomeCraft-Edition-WoTLK-v$version" }
if (-not (Test-Path $Package)) { throw "package absent : $Package (Build\New-Package.ps1 d'abord)" }
foreach ($d in 'dbc', 'maps', 'vmaps', 'mmaps') { if (-not (Test-Path (Join-Path $DataDir $d))) { throw "données incomplètes : $DataDir\$d absent" } }
function Test-Port { param([int]$Port) try { $c = New-Object Net.Sockets.TcpClient; $c.Connect('127.0.0.1', $Port); $c.Close(); return $true } catch { return $false } }
foreach ($p in 3316, 3725, 8086) { if (Test-Port $p) { throw "port $p occupé : arrêter le serveur HomeCraft WoTLK d'abord" } }
if (Get-Process | Where-Object { $_.ProcessName -like 'HomeCraft Edition*' -or $_.ProcessName -like 'homecraft-*-launcher' -or $_.ProcessName -eq 'vanilla-solo-launcher' }) { throw "un launcher HomeCraft est ouvert : le fermer avant le test" }
function Step { param([string]$m) Write-Host "[$(Get-Date -Format HH:mm:ss)] $m" }

Add-Type -Namespace HcTest -Name Native -MemberDefinition '[DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)] public static extern bool CreateHardLink(string lpFileName, string lpExistingFileName, IntPtr lpSecurityAttributes);'
function Link-Tree { param([string]$Src, [string]$Dst, [string[]]$SkipDirs = @(), [switch]$CopySmall)
    $Src = (Resolve-Path $Src).Path.TrimEnd('\')
    Get-ChildItem $Src -Recurse -File -Force | Where-Object { $rel = $_.FullName.Substring($Src.Length).TrimStart('\'); -not ($SkipDirs | Where-Object { $rel -like "$_\*" }) } | ForEach-Object {
        $to = Join-Path $Dst $_.FullName.Substring($Src.Length).TrimStart('\')
        $dir = Split-Path $to
        if (-not (Test-Path $dir)) { New-Item -ItemType Directory -Force $dir | Out-Null }
        # Fichiers du client autres que les archives : copiés (le launcher peut les réécrire : realmlist.wtf, Config.wtf).
        if ($CopySmall -and $_.Extension -ne '.MPQ') { Copy-Item $_.FullName $to }
        elseif (-not [HcTest.Native]::CreateHardLink($to, $_.FullName, [IntPtr]::Zero)) { Copy-Item $_.FullName $to }
    }
}

# ---- Installation de test (base neuve : aucun UserData)
if (Test-Path $Root) {
    if (-not (Test-Path (Join-Path $Root '.hc-integration'))) { throw "$Root existe et n'est pas un dossier de test : refus de le supprimer" }
    Remove-Item $Root -Recurse -Force
}
Step "copie du package v$version vers $Root"
robocopy $Package $Root /E /NFL /NDL /NJH /NJS /NP | Out-Null
if ($LASTEXITCODE -ge 8) { throw "robocopy : code $LASTEXITCODE" }
Set-Content (Join-Path $Root '.hc-integration') 'dossier de test' -Encoding UTF8
Step "liens physiques vers les données du serveur ($DataDir) et le client ($ClientDir)"
Link-Tree $DataDir (Join-Path $Root 'Server\Data') -SkipDirs @('Buildings', 'Cameras-tmp')
Link-Tree $ClientDir (Join-Path $Root 'Client') -SkipDirs @('WTF', 'Cache', 'Logs', 'Screenshots', 'Errors') -CopySmall
New-Item -ItemType Directory -Force (Join-Path $Root 'UserData') | Out-Null
[IO.File]::WriteAllText((Join-Path $Root 'UserData\settings.json'), '{"windowed":true,"auto_backup":false,"auto_mmaps":false}', (New-Object Text.UTF8Encoding $false))

$exe = Join-Path $Root 'HomeCraft Edition WoTLK.exe'
$log = Join-Path $Root 'Logs\launcher.log'
. (Join-Path $Root 'Tools\Common.ps1')
$results = [ordered]@{}
$q = { param($sql) [int]("$(Invoke-Sql -AsRoot -Query $sql)".Trim()) }
$botChars = "FROM acore_characters.characters c JOIN acore_auth.account a ON a.id=c.account WHERE a.username LIKE 'RNDBOT%'"
function Remaining-Processes {
    @(Get-Process worldserver, authserver, mysqld, mmaps_generator -ErrorAction SilentlyContinue | Where-Object { $_.Path -and $_.Path.StartsWith($Root, [StringComparison]::OrdinalIgnoreCase) }).Count
}
function Run-Launcher { param([string[]]$LauncherArgs, [string]$Until, [int]$TimeoutSec = 900, [int]$ExtraSec = 0)
    $mark = if (Test-Path $log) { @(Get-Content $log).Count } else { 0 }
    if ($env:HOMECRAFT_WOTLK_ROOT) { throw "HOMECRAFT_WOTLK_ROOT définie : le launcher travaillerait hors de la copie de test" }
    $p = Start-Process -FilePath $exe -ArgumentList ($LauncherArgs + @('--quit-after', ($TimeoutSec + $ExtraSec + 600))) -WorkingDirectory $Root -PassThru
    $sw = [Diagnostics.Stopwatch]::StartNew()
    $text = ''
    # Garde-fou : le launcher doit écrire son journal dans la copie de test (sinon il pilote une autre installation).
    while (-not (Test-Path $log) -and $sw.Elapsed.TotalSeconds -lt 30 -and -not $p.HasExited) { Start-Sleep 1 }
    if (-not (Test-Path $log)) {
        $p.CloseMainWindow() | Out-Null; $p.WaitForExit(120000) | Out-Null
        throw "le launcher n'écrit pas dans $Root\Logs : il ne travaille pas sur la copie de test (arrêté)"
    }
    while ($sw.Elapsed.TotalSeconds -lt $TimeoutSec -and -not $p.HasExited) {
        Start-Sleep 2
        $text = (@(Get-Content $log -Encoding UTF8 -ErrorAction SilentlyContinue | Select-Object -Skip $mark) -join "`n")
        if ($text -match $Until -or $text -match '\bERREUR\b') { break }
    }
    # Durée jusqu'au monde prêt, sans la pause demandée ensuite (comparée entre démarrages).
    $script:lastReady = $sw.Elapsed.TotalSeconds
    if ($ExtraSec -gt 0 -and $text -notmatch '\bERREUR\b') { Start-Sleep $ExtraSec }
    $script:lastProcess = $p
    $script:lastElapsed = $sw.Elapsed.TotalSeconds
    return (@(Get-Content $log -Encoding UTF8 -ErrorAction SilentlyContinue | Select-Object -Skip $mark) -join "`n")
}
function Close-Launcher {
    $p = $script:lastProcess
    $sw = [Diagnostics.Stopwatch]::StartNew()
    while (-not $p.HasExited -and $sw.Elapsed.TotalSeconds -lt 400) {
        $p.Refresh()
        $p.CloseMainWindow() | Out-Null
        $p.WaitForExit(5000) | Out-Null
    }
    if (-not $p.HasExited) { $p.Kill(); return $false }
    Start-Sleep 2
    return $true
}
function Start-Db { & (Join-Path $Root 'Tools\Start-Database.ps1') | Out-Null }
function Stop-Db { & (Join-Path $Root 'Tools\Stop-Database.ps1') | Out-Null }
trap {
    if ($script:lastProcess -and -not $script:lastProcess.HasExited) { $script:lastProcess.CloseMainWindow() | Out-Null; $script:lastProcess.WaitForExit(300000) | Out-Null }
    Step "TEST INTERROMPU : $_ (dossier conservé : $Root)"
    exit 1
}

# ---- 1. Premier démarrage sur base neuve, compte MJ
$pass = -join ((48..57) + (65..90) + (97..122) | Get-Random -Count 14 | ForEach-Object { [char]$_ })
Step "1. premier démarrage sur base neuve (import, bots) et création du compte AUDITA (niveau 3)"
$t = Run-Launcher -LauncherArgs @('--start', '--do', 'acccreate', 'AUDITA', $pass, '3') -Until 'monde opérationnel' -TimeoutSec 4200 -ExtraSec 180
$first = [math]::Round($script:lastReady)
$results["1. monde opérationnel au premier démarrage ($first s)"] = $t -match 'monde opérationnel'
$results['1. base créée et dumps importés'] = ($t -match '(?i)import') -and ((& $q "SELECT COUNT(*) FROM information_schema.tables WHERE table_schema='acore_world'") -gt 100)
$results['1. build 12340 dans build_info'] = (& $q "SELECT COUNT(*) FROM acore_auth.build_info WHERE build=12340") -eq 1
$results['1. compte AUDITA niveau 3'] = (& $q "SELECT COALESCE(MAX(aa.gmlevel),0) FROM acore_auth.account a JOIN acore_auth.account_access aa ON aa.id=a.id WHERE a.username='AUDITA'") -eq 3
$results['1. serveur resté en service 3 min'] = $t -notmatch 'service interrompu|worldserver s.est arrêté'
$botAcc = & $q "SELECT COUNT(*) FROM acore_auth.account WHERE username LIKE 'RNDBOT%'"
$online = & $q "SELECT COUNT(*) $botChars AND c.online=1"
$results["1. bots créés par le serveur ($botAcc comptes, $online en ligne)"] = ($botAcc -gt 0) -and ($online -ge 10)
# Étapes longues et muettes : plus grands écarts entre deux lignes horodatées de la console du serveur.
$lines = @($t -split "`n" | Where-Object { $_ -match '^(\d\d):(\d\d):(\d\d) \[worldserver' })
$gaps = for ($i = 1; $i -lt $lines.Count; $i++) {
    $a = [TimeSpan]::Parse($lines[$i - 1].Substring(0, 8)); $b = [TimeSpan]::Parse($lines[$i].Substring(0, 8))
    $d = ($b - $a).TotalSeconds; if ($d -lt 0) { $d += 86400 }
    [pscustomobject]@{ Secondes = $d; Avant = $lines[$i - 1].Substring(9); Apres = $lines[$i].Substring(9) }
}
Step "   écarts les plus longs de la console du serveur au premier démarrage :"
$gaps | Sort-Object Secondes -Descending | Select-Object -First 8 | ForEach-Object { Step ("   {0,5} s après « {1} »" -f $_.Secondes, ($_.Avant.Substring(0, [Math]::Min(110, $_.Avant.Length)))) }
# .gm fly on en jeu (compte MJ niveau 3) avec le client de test du protocole 3.3.5a : le serveur doit autoriser le vol.
$wc = Join-Path $dev 'Tests\wowclient\target\release\hc-wowclient.exe'
if (Test-Path $wc) {
    $env:HC_TEST_PASS = $pass
    $fo = Join-Path $Root 'Logs\gmfly.log'
    $c = Start-Process -FilePath $wc -ArgumentList @('--account', 'AUDITA', '--password-env', 'HC_TEST_PASS', '--char', 'Auditvol', '--stay', '15', '--say', '".gm fly on"') -NoNewWindow -PassThru -RedirectStandardOutput $fo -RedirectStandardError (Join-Path $Root 'Logs\gmfly.err')
    $null = $c.Handle
    $c.WaitForExit(120000) | Out-Null
    Remove-Item Env:HC_TEST_PASS
    $ft = Get-Content $fo -Raw -ErrorAction SilentlyContinue
    $results['1. .gm fly on en jeu : vol autorisé (SMSG_MOVE_SET_CAN_FLY)'] = $ft -match 'can_fly on'
} else { Step "   client de test absent ($wc) : .gm fly non vérifié" }

# Défis Sylvania (Sylvania-Challenges) : module Survival chargé, correctifs SQL appliqués, activation à l'autel.
$wlog = Join-Path $Root 'Logs\server\Server.log'
$results['1. Survival chargé (enabled=true, hunger aura ready=true)'] = ($t + "`n" + (Get-Content $wlog -Raw -ErrorAction SilentlyContinue)) -match 'Sylvania Survival v0\.2 loaded: enabled=true, hunger aura ready=true'
$mig = & $q "SELECT (SELECT COUNT(*) FROM acore_auth.homecraft_migrations) + (SELECT COUNT(*) FROM acore_characters.homecraft_migrations) + (SELECT COUNT(*) FROM acore_world.homecraft_migrations)"
$results["1. correctifs SQL des défis appliqués ($mig sur 4)"] = $mig -eq 4
$results['1. aura de faim 900101, colonne account.vp, tables des défis'] = ((& $q "SELECT COUNT(*) FROM acore_world.spell_dbc WHERE ID=900101") -eq 1) -and ((& $q "SELECT COUNT(*) FROM information_schema.columns WHERE table_schema='acore_auth' AND table_name='account' AND column_name='vp'") -eq 1) -and ((& $q "SELECT COUNT(*) FROM information_schema.tables WHERE table_schema='acore_characters' AND table_name IN ('character_challenges','character_martyr_mode')") -eq 2)
$results['1. EnablePlayerSettings = 1 et Survival activé dans les .conf générés'] = ((Get-Content (Join-Path $Root 'Server\acore\configs\worldserver.conf')) -match '^EnablePlayerSettings\s*=\s*1') -and ((Get-Content (Join-Path $Root 'Server\acore\configs\modules\mod_survival.conf')) -match '^Survival\.Enabled\s*=\s*1')
if (Test-Path $wc) {
    # Personnage humain niveau 1, téléporté (.go xyz, compte MJ) devant l'autel de Comté-du-Nord (apparition 5530536),
    # qui choisit l'option Survival du dialogue puis demande son état (.survival).
    $env:HC_TEST_PASS = $pass
    $so = Join-Path $Root 'Logs\survival.log'
    $c = Start-Process -FilePath $wc -ArgumentList @('--account', 'AUDITA', '--password-env', 'HC_TEST_PASS', '--char', 'Auditsurvie', '--race', '1', '--class', '1', '--stay', '5', '--say', '".go xyz -8918 -176 80.9 0"', '--gossip-go', '254605', '5530536', 'Survival', '--after-say', '.survival') -NoNewWindow -PassThru -RedirectStandardOutput $so -RedirectStandardError (Join-Path $Root 'Logs\survival.err')
    $null = $c.Handle
    $c.WaitForExit(180000) | Out-Null
    Remove-Item Env:HC_TEST_PASS
    $st = Get-Content $so -Raw -Encoding UTF8 -ErrorAction SilentlyContinue
    $results['1. autel des défis : option Survival proposée et choisie'] = $st -match 'gossip_selected index=\d+ text="[^"]*Survival'
    $results['1. Survival activé (message du serveur et .survival : 100 %)'] = ($st -match 'Survival (activé|enabled)') -and ($st -match '(Nourriture : 100 %|Food: 100%)')
    $sg = & $q "SELECT COALESCE(MAX(guid),0) FROM acore_characters.characters WHERE name='Auditsurvie'"
    $results['1. Survival enregistré pour le personnage (character_settings)'] = (& $q "SELECT COUNT(*) FROM acore_characters.character_settings WHERE guid=$sg AND source='mod-survival'") -eq 1
} else { Step "   client de test absent ($wc) : activation de Survival non vérifiée" }
$results['1. arrêt propre à la fermeture'] = Close-Launcher
$results['1. aucun processus serveur restant'] = (Remaining-Processes) -eq 0
$results['1. mot de passe absent des journaux'] = -not (Get-ChildItem (Join-Path $Root 'Logs') -Recurse -File | Select-String -Pattern $pass -SimpleMatch -CaseSensitive | Select-Object -First 1)

# ---- 2. Suppression de compte serveur arrêté : seul ce compte disparaît
Step "2. suppression hors ligne du compte AUDITA, compte AUDITB intact"
Start-Db
Invoke-Sql -AsRoot -Query "INSERT INTO acore_auth.account (username, salt, verifier) VALUES ('AUDITB', REPEAT(0x01,32), REPEAT(0x02,32))"
# Données d'autres joueurs dont la colonne guid porte le numéro du personnage supprimé (objet, réapparition de créature) :
# elles ne doivent pas disparaître (défaut de la suppression « toute table ayant une colonne guid »).
$g = & $q "SELECT COALESCE(MAX(c.guid),0) FROM acore_characters.characters c JOIN acore_auth.account a ON a.id=c.account WHERE a.username='AUDITA'"
$results["2. personnage de AUDITA présent avant la suppression (guid $g)"] = $g -gt 0
Invoke-Sql -AsRoot -Query "INSERT IGNORE INTO acore_characters.item_instance (guid, itemEntry, owner_guid, enchantments) VALUES ($g, 25, 999999, ''); INSERT IGNORE INTO acore_characters.creature_respawn (guid, respawnTime, mapId, instanceId) VALUES ($g, 0, 0, 0)"
$foreignItem = & $q "SELECT COUNT(*) FROM acore_characters.item_instance WHERE guid=$g AND owner_guid<>$g"
$startXp = & $q "SELECT COALESCE(SUM(c.xp),0) $botChars"
$startLevels = & $q "SELECT COALESCE(SUM(c.level),0) $botChars"
Stop-Db
$t = Run-Launcher -LauncherArgs @('--do', 'accdel', 'AUDITA') -Until 'compte AUDITA supprimé|AUDITA' -TimeoutSec 180 -ExtraSec 3
Close-Launcher | Out-Null
$results['2. compte AUDITA supprimé'] = $t -match 'compte AUDITA supprimé'
Start-Db
$results['2. AUDITA absent de la base'] = (& $q "SELECT COUNT(*) FROM acore_auth.account WHERE username='AUDITA'") -eq 0
$results['2. AUDITB intact'] = (& $q "SELECT COUNT(*) FROM acore_auth.account WHERE username='AUDITB'") -eq 1
$results["2. personnage $g de AUDITA supprimé"] = (& $q "SELECT COUNT(*) FROM acore_characters.characters WHERE guid=$g") -eq 0
$results["2. objet d'un autre joueur portant le numéro $g intact"] = ($foreignItem -eq 1) -and ((& $q "SELECT COUNT(*) FROM acore_characters.item_instance WHERE guid=$g") -eq 1)
$results["2. réapparition de créature $g intacte"] = (& $q "SELECT COUNT(*) FROM acore_characters.creature_respawn WHERE guid=$g") -eq 1
Invoke-Sql -AsRoot -Query "DELETE FROM acore_characters.item_instance WHERE guid=$g AND owner_guid=999999; DELETE FROM acore_characters.creature_respawn WHERE guid=$g AND respawnTime=0 AND mapId=0"
Invoke-Sql -AsRoot -Query "DELETE FROM acore_auth.account WHERE username='AUDITB'"
Stop-Db

# ---- 3. Vie des bots
Step "3. bots aléatoires pendant $BotMinutes minutes"
$t = Run-Launcher -LauncherArgs @('--start') -Until 'monde opérationnel' -TimeoutSec 1800 -ExtraSec ($BotMinutes * 60)
$second = [math]::Round($script:lastReady)
$results["3. démarrage suivant plus court que le premier ($second s)"] = ($t -match 'monde opérationnel') -and ($second -lt $first)
$ws = Get-Process worldserver -ErrorAction SilentlyContinue | Where-Object { $_.Path -and $_.Path.StartsWith($Root, [StringComparison]::OrdinalIgnoreCase) } | Select-Object -First 1
$cpu1 = if ($ws) { $ws.TotalProcessorTime.TotalSeconds } else { 0 }
Start-Sleep 20
$cpu2 = if ($ws) { (Get-Process -Id $ws.Id).TotalProcessorTime.TotalSeconds } else { 0 }
$mem = if ($ws) { [math]::Round((Get-Process -Id $ws.Id).WorkingSet64 / 1MB) } else { 0 }
$results[("3. serveur resté en service (charge {0:N2} cœur(s), {1} Mo)" -f (($cpu2 - $cpu1) / 20), $mem)] = ($ws -ne $null) -and -not $ws.HasExited -and ($t -notmatch 'service interrompu')
$results['3. arrêt propre'] = Close-Launcher
$results['3. aucun processus serveur restant'] = (Remaining-Processes) -eq 0
Start-Db
$endXp = & $q "SELECT COALESCE(SUM(c.xp),0) $botChars"
$endLevels = & $q "SELECT COALESCE(SUM(c.level),0) $botChars"
Stop-Db
Step "   bots : expérience $startXp -> $endXp, somme des niveaux $startLevels -> $endLevels"
$results['3. les bots progressent (expérience ou niveaux)'] = ($endXp -ne $startXp) -or ($endLevels -gt $startLevels)

# ---- 3b. Fermeture forcée serveur en marche : le démarrage suivant arrête les restes
Step "3b. fermeture forcée du launcher serveur en marche"
$t = Run-Launcher -LauncherArgs @('--start') -Until 'monde opérationnel' -TimeoutSec 1800 -ExtraSec 5
$script:lastProcess.Kill(); $script:lastProcess.WaitForExit(30000) | Out-Null
Start-Sleep 2
$left = Remaining-Processes
Step "   processus serveur restés après la fermeture forcée : $left"
$t = Run-Launcher -LauncherArgs @('--start') -Until 'monde opérationnel' -TimeoutSec 1800 -ExtraSec 5
$results['3b. démarrage réussi après une fermeture forcée'] = $t -match 'monde opérationnel'
$results['3b. arrêt propre'] = Close-Launcher
$results['3b. aucun processus serveur restant'] = (Remaining-Processes) -eq 0

# ---- 4. Suppression des bots serveur arrêté, recréation au démarrage suivant
Step "4. suppression des bots (serveur arrêté) puis recréation"
Start-Db
$botsBefore = & $q "SELECT COUNT(*) $botChars"
$players = & $q "SELECT COUNT(*) FROM acore_characters.characters c JOIN acore_auth.account a ON a.id=c.account WHERE a.username NOT LIKE 'RNDBOT%'"
Stop-Db
$t = Run-Launcher -LauncherArgs @('--do', 'botdel') -Until 'personnage\(s\) de bots supprimé|suppression des bots' -TimeoutSec 600 -ExtraSec 3
Close-Launcher | Out-Null
$results["4. $botsBefore personnages bots supprimés"] = $t -match "$botsBefore personnage\(s\) de bots supprimé"
$t = Run-Launcher -LauncherArgs @('--start') -Until 'monde opérationnel' -TimeoutSec 4200 -ExtraSec 120
$results['4. serveur relancé après la suppression'] = $t -match 'monde opérationnel'
$results['4. arrêt propre'] = Close-Launcher
Start-Db
$results['4. bots recréés au redémarrage'] = (& $q "SELECT COUNT(*) $botChars") -gt 0
$results['4. personnages des joueurs intacts'] = (& $q "SELECT COUNT(*) FROM acore_characters.characters c JOIN acore_auth.account a ON a.id=c.account WHERE a.username NOT LIKE 'RNDBOT%'") -eq $players
Stop-Db
$results['4. aucun processus serveur restant'] = (Remaining-Processes) -eq 0

# ---- 5. Lancement du jeu par un profil : addon Sylvania Survival copié dans le client, correctifs SQL non rejoués
Step "5. lancement du vrai client par un profil (addon Survival, correctifs SQL déjà appliqués)"
$toc = Join-Path $Root 'Client\Interface\AddOns\SylvaniaSurvival\SylvaniaSurvival.toc'
Remove-Item (Join-Path $Root 'Client\Interface\AddOns\SylvaniaSurvival') -Recurse -Force -ErrorAction SilentlyContinue
$prof = [ordered]@{ default_id = 'paddon'; list = @([ordered]@{ id = 'paddon'; name = 'TestAddon'; account = 'TESTADDON'; password = ''; character = ''; enter_world = $false; extra_args = '' }) }
[IO.File]::WriteAllText((Join-Path $Root 'UserData\profiles.json'), ($prof | ConvertTo-Json -Depth 5), (New-Object Text.UTF8Encoding $false))
$t = Run-Launcher -LauncherArgs @('--start', '--do', 'playprofile', 'TestAddon') -Until 'jeu lancé' -TimeoutSec 1800 -ExtraSec 10
$results['5. jeu lancé par le profil'] = $t -match 'jeu lancé'
$results['5. addon SylvaniaSurvival copié dans Interface\AddOns du client'] = ($t -match 'addons installés ou mis à jour dans le client : SylvaniaSurvival') -and (Test-Path $toc) -and ((Get-FileHash $toc).Hash -eq (Get-FileHash (Join-Path $Root 'Server\AddOns\SylvaniaSurvival\SylvaniaSurvival.toc')).Hash)
Get-Process | Where-Object { $_.Path -and $_.Path.StartsWith((Join-Path $Root 'Client'), [StringComparison]::OrdinalIgnoreCase) } | Stop-Process -Force -ErrorAction SilentlyContinue
$results['5. arrêt propre'] = Close-Launcher
$results['5. aucun processus serveur restant'] = (Remaining-Processes) -eq 0
Remove-Item (Join-Path $Root 'UserData\profiles.json') -ErrorAction SilentlyContinue
$applied = @(Get-Content $log -Encoding UTF8 | Where-Object { $_ -match 'correctifs SQL appliqués' }).Count
$results["correctifs SQL appliqués une seule fois sur 6 démarrages ($applied)"] = $applied -eq 1

# ---- Bilan
$all = Get-Content $log -Encoding UTF8
$errors = @($all | Where-Object { $_ -match '\bERREUR\b' })
$results["journal sans ERREUR ($($errors.Count))"] = $errors.Count -eq 0
$results['mot de passe absent des journaux (fin)'] = -not (Get-ChildItem (Join-Path $Root 'Logs') -Recurse -File | Select-String -Pattern $pass -SimpleMatch -CaseSensitive | Select-Object -First 1)
$ok = $true
foreach ($k in $results.Keys) { Step ("{0,-75} {1}" -f $k, $(if ($results[$k]) { 'OK' } else { 'ÉCHEC' })); if (-not $results[$k]) { $ok = $false } }
$errors | Select-Object -First 10 | ForEach-Object { Step "  $_" }
if ($ok -and -not $Keep) { Remove-Item $Root -Recurse -Force; Step "dossier de test supprimé" }
if ($ok) { Step "TEST RÉUSSI"; exit 0 } else { Step "TEST EN ÉCHEC (dossier conservé : $Root)"; exit 1 }
