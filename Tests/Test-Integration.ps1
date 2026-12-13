<#
.SYNOPSIS
    Test d'intégration de bout en bout sur une copie du package, base de données NEUVE (HomeCraft Edition BC) : premier
    démarrage (initialisation de MariaDB, import des bases TBC-DB, création des bots aléatoires, construction du cache
    d'équipement des bots : étape longue et muette du premier démarrage), création de compte MJ, suppression de compte
    hors ligne sans toucher aux données d'un autre compte, vie des bots (expérience), suppression des bots puis
    recréation au démarrage suivant, arrêt sans processus résiduel. Adapté de Tests\Test-Integration.ps1 du Vanilla.
.DESCRIPTION
    Le package doit avoir été construit (Build\New-Package.ps1). Les données du serveur (dbc, maps, vmaps, mmaps) et les
    archives du client sont des liens physiques vers -DataDir et -ClientDir : rien n'y est écrit (l'extraction est
    couverte par Tests\Test-Package.ps1). Ne pas lancer pendant que le launcher de l'utilisateur tourne (mêmes ports).
    Pas de section « réglages appliqués à chaud » : le launcher BC n'a pas cette fonction (réglages pris en compte au
    démarrage suivant).
#>
[CmdletBinding()]
param(
    [string]$Root = (Join-Path $env:TEMP 'hc-bc-integration'),
    [string]$DataDir = (Join-Path $env:USERPROFILE 'HomeCraftTests\bc\Server\Data'),
    [string]$ClientDir = (Join-Path $env:USERPROFILE 'HomeCraftTests\bc\Client'),
    [switch]$Keep
)
$ErrorActionPreference = 'Stop'
$dev = Split-Path -Parent $PSScriptRoot
$version = ((Get-Content (Join-Path $dev 'Launcher\Cargo.toml')) -match '^version' | Select-Object -First 1) -replace '.*"(.*)".*', '$1'
$pkg = Join-Path $dev "Build\package\HomeCraft-Edition-BC-v$version"
if (-not (Test-Path $pkg)) { throw "package v$version absent : lancer Build\New-Package.ps1 d'abord" }
# Données complètes au sens du launcher (repair::data_status) : sinon il relancerait une extraction qui écrirait à
# travers les liens physiques, donc dans -DataDir (lui-même souvent lié à une autre installation). Refus dans ce cas.
foreach ($m in @(@('dbc', 180), @('maps', 3000), @('vmaps', 5000), @('mmaps', 1000))) {
    $n = @(Get-ChildItem (Join-Path $DataDir $m[0]) -File -ErrorAction SilentlyContinue).Count
    if ($n -lt $m[1]) { throw "données serveur incomplètes dans $DataDir ($($m[0]) : $n fichiers, $($m[1]) attendus)" }
}
if (Test-Path (Join-Path $DataDir 'mmaps\.generation-en-cours')) { throw "génération de mmaps inachevée dans $DataDir" }
if (-not (Test-Path (Join-Path $ClientDir 'Wow.exe'))) { throw "client introuvable : $ClientDir" }
if (Get-Process -Name 'HomeCraft Edition*', 'homecraft-bc-launcher', 'vanilla-solo-launcher' -ErrorAction SilentlyContinue) { throw "un launcher HomeCraft est ouvert : le fermer avant le test" }
function Test-Port { param([int]$Port) try { $c = New-Object Net.Sockets.TcpClient; $c.Connect('127.0.0.1', $Port); $c.Close(); return $true } catch { return $false } }
foreach ($p in 3317, 3726, 8087) { if (Test-Port $p) { throw "port $p occupé : arrêter le serveur HomeCraft BC d'abord" } }
function Step { param([string]$m) Write-Host "[$(Get-Date -Format HH:mm:ss)] $m" }

Add-Type -Namespace HcTest -Name Native -MemberDefinition '[DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)] public static extern bool CreateHardLink(string lpFileName, string lpExistingFileName, IntPtr lpSecurityAttributes);'
function Link-Tree { param([string]$Src, [string]$Dst, [string[]]$SkipDirs = @(), [switch]$CopySmall)
    Get-ChildItem $Src -Recurse -File -Force | Where-Object { $rel = $_.FullName.Substring($Src.Length).TrimStart('\'); -not ($SkipDirs | Where-Object { $rel -like "$_\*" }) } | ForEach-Object {
        $to = Join-Path $Dst $_.FullName.Substring($Src.Length).TrimStart('\')
        $dir = Split-Path $to
        if (-not (Test-Path $dir)) { New-Item -ItemType Directory -Force $dir | Out-Null }
        # Fichiers du client autres que les archives : copiés (le launcher peut les réécrire, ex. Config.wtf).
        if ($CopySmall -and $_.Extension -ne '.MPQ') { Copy-Item $_.FullName $to }
        elseif (-not [HcTest.Native]::CreateHardLink($to, $_.FullName, [IntPtr]::Zero)) { Copy-Item $_.FullName $to }
    }
}

# ---- Installation de test
if (Test-Path $Root) {
    if (-not (Test-Path (Join-Path $Root '.hc-integration'))) { throw "$Root existe et n'est pas un dossier de test : refus de le supprimer" }
    Remove-Item $Root -Recurse -Force
}
Step "copie du package v$version vers $Root"
robocopy $pkg $Root /E /NFL /NDL /NJH /NJS /NP | Out-Null
if ($LASTEXITCODE -ge 8) { throw "robocopy : code $LASTEXITCODE" }
Set-Content (Join-Path $Root '.hc-integration') 'dossier de test' -Encoding UTF8
Step "liens physiques vers les données serveur ($DataDir) et le client ($ClientDir)"
Link-Tree $DataDir (Join-Path $Root 'Server\Data')
Link-Tree $ClientDir (Join-Path $Root 'Client') -SkipDirs @('WTF', 'Cache', 'Logs', 'Screenshots') -CopySmall
New-Item -ItemType Directory -Force (Join-Path $Root 'UserData') | Out-Null
[IO.File]::WriteAllText((Join-Path $Root 'UserData\settings.json'), '{"windowed":true,"auto_backup":false}', (New-Object Text.UTF8Encoding $false))

$exe = Join-Path $Root 'HomeCraft Edition BC.exe'
$log = Join-Path $Root 'Logs\launcher.log'
$scripts = Join-Path $Root 'Tools\Scripts'
. (Join-Path $scripts 'Common.ps1')
$R = $Databases.realmd; $C = $Databases.characters
$results = [ordered]@{}
$q = { param($sql) [int]("$(Invoke-Sql -AsRoot -Query $sql)".Trim()) }
$botAccounts = "$R.account a WHERE a.username REGEXP '^RNDBOT[0-9]+`$'"
$botChars = "FROM $C.characters c JOIN $R.account a ON a.id=c.account WHERE a.username REGEXP '^RNDBOT[0-9]+`$'"

function Remaining-Processes {
    @(Get-Process mangosd, realmd, mariadbd -ErrorAction SilentlyContinue | Where-Object { $_.Path -and $_.Path.StartsWith($Root, [StringComparison]::OrdinalIgnoreCase) }).Count
}
# Lance le launcher, attend que le journal contienne $Until (ou ERREUR), puis le laisse tourner $ExtraSec secondes.
function Run-Launcher { param([string[]]$LauncherArgs, [string]$Until, [int]$TimeoutSec = 900, [int]$ExtraSec = 0)
    $mark = if (Test-Path $log) { @(Get-Content $log).Count } else { 0 }
    # Racine forcée : un HOMECRAFT_BC_ROOT hérité ferait piloter une autre installation (incident du 2026-11-01).
    $env:HOMECRAFT_BC_ROOT = $Root
    $p = Start-Process -FilePath $exe -ArgumentList ($LauncherArgs + @('--quit-after', ($TimeoutSec + $ExtraSec + 120))) -WorkingDirectory $Root -PassThru
    $sw = [Diagnostics.Stopwatch]::StartNew()
    $text = ''
    while ($sw.Elapsed.TotalSeconds -lt $TimeoutSec -and -not $p.HasExited) {
        Start-Sleep 2
        $text = (@(Get-Content $log -Encoding UTF8 -ErrorAction SilentlyContinue | Select-Object -Skip $mark) -join "`n")
        if ($text -match $Until -or $text -match 'ERREUR') { break }
    }
    if ($ExtraSec -gt 0 -and $text -notmatch 'ERREUR') { Start-Sleep $ExtraSec }
    $script:lastProcess = $p
    return (@(Get-Content $log -Encoding UTF8 -ErrorAction SilentlyContinue | Select-Object -Skip $mark) -join "`n")
}
function Close-Launcher {
    $p = $script:lastProcess
    $sw = [Diagnostics.Stopwatch]::StartNew()
    while (-not $p.HasExited -and $sw.Elapsed.TotalSeconds -lt 180) { $p.Refresh(); $p.CloseMainWindow() | Out-Null; $p.WaitForExit(5000) | Out-Null }
    if (-not $p.HasExited) { $p.Kill(); return $false }
    Start-Sleep 2
    return $true
}
trap {
    if ($script:lastProcess -and -not $script:lastProcess.HasExited) { $script:lastProcess.CloseMainWindow() | Out-Null; $script:lastProcess.WaitForExit(180000) | Out-Null }
    Step "TEST INTERROMPU : $_ (dossier conservé : $Root)"
    exit 1
}

# ---- 1. Premier démarrage sur base neuve : import, bots aléatoires, cache d'équipement, compte joueur MJ
Step "1. premier démarrage sur base neuve et création du compte AUDITA (MJ 3)"
$sw = [Diagnostics.Stopwatch]::StartNew()
$t = Run-Launcher -LauncherArgs @('--start', '--do', 'acccreate', 'AUDITA', 'Motdepasse1', '3') -Until 'compte AUDITA créé|création du compte impossible' -TimeoutSec 5400 -ExtraSec 180
Step ("   premier démarrage et création du compte : {0:N0} min" -f $sw.Elapsed.TotalMinutes)
$results['1. bases importées (base neuve)'] = $t -match 'bases importées : tbcrealmd, tbccharacters, tbcmangos, tbclogs'
$results['1. étape longue du premier démarrage annoncée'] = $t -match 'premier démarrage : préparation de l''équipement des bots'
$results['1. cache d''équipement construit'] = $t -match 'Building equipment cache'
$results['1. monde opérationnel au premier démarrage'] = $t -match 'monde opérationnel'
$results['1. serveur resté en service 3 min avec les bots'] = $t -notmatch 'service interrompu'
$results['1. compte créé avec le niveau 3'] = $t -match 'compte AUDITA créé \(niveau GM 3, extension TBC\)'
$results['1. niveau 3 et extension TBC en base'] = ((& $q "SELECT gmlevel FROM $R.account WHERE username='AUDITA'") -eq 3) -and ((& $q "SELECT expansion FROM $R.account WHERE username='AUDITA'") -eq 1)
$builds = "$(Invoke-Sql -AsRoot -Query "SELECT realmbuilds FROM $R.realmlist WHERE id=1")".Trim()
$results["1. builds clients 8606 et 8610 dans le royaume ($builds)"] = (($builds -split '\s+') -contains '8606') -and (($builds -split '\s+') -contains '8610')
$results['1. aucun compte de démonstration'] = (& $q "SELECT COUNT(*) FROM $R.account WHERE username IN ('ADMINISTRATOR','GAMEMASTER','MODERATOR','PLAYER')") -eq 0
$accounts = & $q "SELECT COUNT(*) FROM $botAccounts"
$results["1. comptes de bots créés par le serveur ($accounts, attendu 6 pour 50 bots)"] = $accounts -eq 6
$online = & $q "SELECT COUNT(*) $botChars AND c.online=1"
$results["1. bots aléatoires connectés ($online)"] = $online -ge 15
$results['1. aiplayerbot.conf lu (option -p)'] = ($t -match 'AI Playerbot initialized') -and ($t -notmatch 'Unable to open configuration file aiplayerbot.conf')
$results['1. arrêt propre à la fermeture'] = Close-Launcher
$results['1. aucun processus serveur restant'] = (Remaining-Processes) -eq 0
$results['1. mot de passe absent du journal'] = -not (Select-String -Path $log -Pattern 'Motdepasse1' -SimpleMatch -Quiet)

# ---- 2. Suppression de compte serveur arrêté : seules les données du compte disparaissent
Step "2. suppression hors ligne du compte AUDITA, données d'un autre compte intactes"
& (Join-Path $scripts 'Start-MariaDB.ps1') | Out-Null
$cols = 'guid, account, name, race, class, gender, level, position_x, position_y, position_z, map, orientation, taximask, exploredZones, equipmentCache, taxi_path, knownTitles, zone'
$row = { param($g, $acc, $n) "($g,(SELECT id FROM $R.account WHERE username='$acc'),'$n',1,1,0,10,-8949,-132,83,0,0,'','','','','',12)" }
Invoke-Sql -AsRoot -Query "INSERT INTO $R.account (username, v, s) VALUES ('AUDITB','00','00')"
Invoke-Sql -AsRoot -Query "INSERT INTO $C.characters ($cols) VALUES $(& $row 90001 'AUDITA' 'Auditun'), $(& $row 90002 'AUDITB' 'Auditdeux')"
$item = { param($g, $owner) "($g,$owner,25,0,0,1,0,'0 0 0 0 0 ',0,'$('0 ' * 33)',0,20,0)" }
# L'objet 90001 appartient à AUDITB mais porte le numéro du personnage de AUDITA : il ne doit pas être effacé.
Invoke-Sql -AsRoot -Query "INSERT INTO $C.item_instance (guid, owner_guid, itemEntry, creatorGuid, giftCreatorGuid, count, duration, charges, flags, enchantments, randomPropertyId, durability, itemTextId) VALUES $(& $item 90001 90002), $(& $item 90500 90001)"
Invoke-Sql -AsRoot -Query "INSERT INTO $C.character_inventory (guid, bag, slot, item, item_template) VALUES (90002,0,23,90001,25),(90001,0,23,90500,25)"
Invoke-Sql -AsRoot -Query "INSERT INTO $C.creature_respawn (guid, respawntime, instance) VALUES (90001, 0, 0)"
& (Join-Path $scripts 'Stop-MariaDB.ps1') | Out-Null
$t = Run-Launcher -LauncherArgs @('--do', 'accdel', 'AUDITA') -Until 'compte AUDITA supprimé|Suppression impossible' -TimeoutSec 120
Close-Launcher | Out-Null
$results['2. compte supprimé (1 personnage)'] = $t -match 'compte AUDITA supprimé \(1 personnage'
& (Join-Path $scripts 'Start-MariaDB.ps1') | Out-Null
$results['2. personnage et objet de AUDITA supprimés'] = ((& $q "SELECT COUNT(*) FROM $C.characters WHERE guid=90001") -eq 0) -and ((& $q "SELECT COUNT(*) FROM $C.item_instance WHERE guid=90500") -eq 0)
$results['2. personnage de AUDITB intact'] = (& $q "SELECT COUNT(*) FROM $C.characters WHERE guid=90002") -eq 1
$results['2. objet de AUDITB (numéro 90001) intact'] = ((& $q "SELECT COUNT(*) FROM $C.item_instance WHERE guid=90001 AND owner_guid=90002") -eq 1) -and ((& $q "SELECT COUNT(*) FROM $C.character_inventory WHERE guid=90002") -eq 1)
$results['2. réapparition de créature 90001 intacte'] = (& $q "SELECT COUNT(*) FROM $C.creature_respawn WHERE guid=90001") -eq 1
# Le personnage de test AUDITB n'a pas de données complètes pour le serveur : retiré avant de le relancer.
Invoke-Sql -AsRoot -Query "DELETE FROM $C.character_inventory WHERE guid=90002; DELETE FROM $C.item_instance WHERE guid=90001; DELETE FROM $C.characters WHERE guid=90002; DELETE FROM $C.creature_respawn WHERE guid=90001; DELETE FROM $R.account WHERE username='AUDITB'"
$startXp = & $q "SELECT COALESCE(SUM(c.xp),0) $botChars"
& (Join-Path $scripts 'Stop-MariaDB.ps1') | Out-Null

# ---- 3. Vie des bots : 5 minutes de jeu, puis expérience lue en base (sauvegardée à l'arrêt)
Step "3. bots aléatoires pendant 5 minutes (démarrage suivant : cache relu en base, sans étape longue)"
$sw = [Diagnostics.Stopwatch]::StartNew()
$t = Run-Launcher -LauncherArgs @('--start') -Until 'monde opérationnel' -ExtraSec 300
$results['3. démarrage suivant sans reconstruction du cache'] = ($t -match 'monde opérationnel') -and ($t -notmatch 'Building equipment cache')
$mangosd = Get-Process mangosd -ErrorAction SilentlyContinue | Where-Object { $_.Path -and $_.Path.StartsWith($Root, [StringComparison]::OrdinalIgnoreCase) } | Select-Object -First 1
$cpu1 = if ($mangosd) { $mangosd.TotalProcessorTime.TotalSeconds } else { 0 }
Start-Sleep 20
$cpu2 = if ($mangosd) { (Get-Process -Id $mangosd.Id).TotalProcessorTime.TotalSeconds } else { 0 }
$cores = [math]::Round(($cpu2 - $cpu1) / 20, 2)
$mem = if ($mangosd) { [math]::Round((Get-Process -Id $mangosd.Id).WorkingSet64 / 1MB) } else { 0 }
$results["3. serveur resté en service (charge : $cores cœur(s), $mem Mo)"] = ($null -ne $mangosd) -and -not $mangosd.HasExited -and ($t -notmatch 'service interrompu')
$results['3. arrêt propre'] = Close-Launcher
$results['3. aucun processus serveur restant'] = (Remaining-Processes) -eq 0
& (Join-Path $scripts 'Start-MariaDB.ps1') | Out-Null
$endXp = & $q "SELECT COALESCE(SUM(c.xp),0) $botChars"
$withXp = & $q "SELECT COUNT(*) $botChars AND c.xp > 0"
Step "   expérience totale des bots : $startXp -> $endXp ; bots avec de l'expérience : $withXp"
$results["3. les bots gagnent de l'expérience ($withXp bots)"] = ($endXp -gt $startXp) -and ($withXp -ge 5)
$botsBefore = & $q "SELECT COUNT(*) $botChars"
& (Join-Path $scripts 'Stop-MariaDB.ps1') | Out-Null

# ---- 4. Suppression des bots (serveur arrêté), recréation au démarrage suivant
Step "4. suppression des bots serveur arrêté, puis démarrage"
$t = Run-Launcher -LauncherArgs @('--do', 'botdel') -Until 'bot\(s\) supprimé\(s\)|ERREUR suppression des bots' -TimeoutSec 180
Close-Launcher | Out-Null
$results["4. $botsBefore personnages bots supprimés"] = $t -match "$botsBefore personnage\(s\) bot\(s\) supprimé\(s\)"
$t = Run-Launcher -LauncherArgs @('--start') -Until 'monde opérationnel' -TimeoutSec 1800 -ExtraSec 60
$results['4. serveur opérationnel après la suppression'] = $t -match 'monde opérationnel'
$results['4. bots recréés au démarrage'] = (& $q "SELECT COUNT(*) $botChars") -gt 0
$results['4. aucun personnage orphelin'] = (& $q "SELECT COUNT(*) FROM $C.characters c LEFT JOIN $R.account a ON a.id=c.account WHERE a.id IS NULL") -eq 0
$results['4. arrêt propre'] = Close-Launcher
$results['4. aucun processus serveur restant'] = (Remaining-Processes) -eq 0

# ---- Bilan
$all = Get-Content $log -Encoding UTF8
$errors = @($all | Where-Object { $_ -match '\bERREUR\b' })
$results["journal sans ERREUR ($($errors.Count))"] = $errors.Count -eq 0
$ok = $true
foreach ($k in $results.Keys) { Step ("{0,-72} {1}" -f $k, $(if ($results[$k]) { 'OK' } else { 'ÉCHEC' })); if (-not $results[$k]) { $ok = $false } }
$errors | Select-Object -First 10 | ForEach-Object { Step "  $_" }
if ($ok -and -not $Keep) { Remove-Item $Root -Recurse -Force; Step "dossier de test supprimé" }
if ($ok) { Step "TEST RÉUSSI"; exit 0 } else { Step "TEST EN ÉCHEC (dossier conservé : $Root)"; exit 1 }
