<#
.SYNOPSIS
    Régénère Documentation\Commandes-GM.md depuis la table acore_world.command (nom, niveau, aide d'AzerothCore).
.DESCRIPTION
    AzerothCore déclare ses commandes dans le code (*_commandscript.cpp, ChatCommandTable) et leur aide et niveau dans la
    table `command` de la base monde : c'est elle qui fait foi en jeu (`.help`). La base doit être en service
    (launcher démarré, ou Tools\Start-Database.ps1). -Root : installation dont on lit la base (par défaut celle du script).
#>
[CmdletBinding()]
param([string]$Root = '')
$ErrorActionPreference = 'Stop'
if (-not $Root) { $Root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot) }
. (Join-Path $Root 'Tools\Common.ps1')
if (-not (Test-DbAlive)) { throw "base de $Root injoignable sur le port $($Layout.DbPort)" }
$raw = Invoke-Sql -AsRoot -Database acore_world -Query "SELECT name, security, REPLACE(REPLACE(help, '\r', ''), '\n', ' ') FROM command ORDER BY name"
$rows = $raw | ForEach-Object { $f = $_ -split "`t", 3; [pscustomobject]@{ Name = $f[0]; Sec = [int]$f[1]; Help = ($f[2] -replace '\|', '\|' -replace '\s+', ' ').Trim() } }
$lv = @{ 0 = 'joueur'; 1 = 'modérateur'; 2 = 'MJ'; 3 = 'admin'; 4 = 'console' }
$sb = New-Object Text.StringBuilder
[void]$sb.AppendLine('# Commandes MJ — HomeCraft Edition WoTLK (AzerothCore, fork Sylvania)')
[void]$sb.AppendLine('')
[void]$sb.AppendLine("Liste générée le $(Get-Date -Format yyyy-MM-dd) depuis la table ``acore_world.command`` de la base livrée ($($rows.Count) commandes ; l'aide est celle d'AzerothCore, en anglais). À taper dans le chat du jeu, précédées d'un point (``.server info``), ou sans le point dans l'onglet Journaux (console du serveur, tous droits). Niveau requis : 0 joueur, 1 modérateur, 2 maître de jeu, 3 administrateur, 4 console seulement ; un compte reçoit son niveau dans l'onglet Comptes.")
[void]$sb.AppendLine('')
[void]$sb.AppendLine("Commandes déclarées dans le code mais absentes de cette table (sans aide en base) : celles de modules, en particulier ``.playerbots`` (mod-playerbots : ``.playerbots bot add <nom>``, ``.playerbots bot addclass <rôle|classe>``, ``.playerbots bot init <nom>``, voir l'onglet PlayerBots du launcher). Regénération : ``Build\doc-tools\New-GmCommandList.ps1``.")
[void]$sb.AppendLine('')
foreach ($g in ($rows | Group-Object { ($_.Name -split ' ')[0] } | Sort-Object Name)) {
    [void]$sb.AppendLine("## .$($g.Name)")
    [void]$sb.AppendLine('')
    [void]$sb.AppendLine('| Commande | Niveau | Aide |')
    [void]$sb.AppendLine('|---|---|---|')
    foreach ($r in $g.Group) { [void]$sb.AppendLine("| ``.$($r.Name)`` | $($r.Sec) ($($lv[$r.Sec])) | $($r.Help -replace '^Syntax: *', '') |") }
    [void]$sb.AppendLine('')
}
$out = Join-Path (Split-Path -Parent (Split-Path -Parent $PSScriptRoot)) 'Documentation\Commandes-GM.md'
[IO.File]::WriteAllText($out, $sb.ToString(), (New-Object Text.UTF8Encoding $false))
Write-Step "$($rows.Count) commandes écrites dans $out"
