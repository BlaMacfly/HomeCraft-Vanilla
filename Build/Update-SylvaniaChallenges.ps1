<#
.SYNOPSIS
    Remplace, dans les sources du cœur, les modules de défis du fork par ceux du dépôt Sylvania-Challenges épinglé
    dans Build/manifest.json (composant « sylvania-challenges ») : mod-challenge-modes (version avec Martyr et l'appel
    à Survival) et mod-survival. Le dossier d'origine du fork est remplacé en entier : une seule copie active du
    module, comme l'exige le guide d'installation du dépôt.

    Les SQL des deux modules ne sont pas appliqués ici : le launcher les applique une fois par base
    (Server/Database/migrations, voir Build/New-Package.ps1). Après ce script : reconfigurer CMake et recompiler
    (Build/Build-Core.ps1 -Configure), le chargeur de modules devant découvrir mod-survival.
.PARAMETER CoreSource       Racine des sources du cœur (défaut : Build/src/sylvaniacore-wotlk-1.0).
.PARAMETER ChallengesSource Clone de Sylvania-Challenges (défaut : Build/src/sylvania-challenges), extrait au commit
                            du manifeste ; le script refuse un autre commit ou une empreinte différente.
#>
[CmdletBinding()]
param(
    [string]$CoreSource = '',
    [string]$ChallengesSource = ''
)
$ErrorActionPreference = 'Stop'
$buildDir = Split-Path -Parent $MyInvocation.MyCommand.Path
if (-not $CoreSource) { $CoreSource = Join-Path $buildDir 'src\sylvaniacore-wotlk-1.0' }
if (-not $ChallengesSource) { $ChallengesSource = Join-Path $buildDir 'src\sylvania-challenges' }

$manifest = Get-Content (Join-Path $buildDir 'manifest.json') -Raw -Encoding UTF8 | ConvertFrom-Json
$comp = $manifest.components | Where-Object { $_.id -eq 'sylvania-challenges' }
if (-not $comp) { throw "Composant sylvania-challenges absent de Build/manifest.json" }

$head = (& git -C $ChallengesSource rev-parse HEAD).Trim()
if ($LASTEXITCODE -ne 0) { throw "$ChallengesSource n'est pas un clone git" }
if ($head -ne $comp.commit) { throw "Sylvania-Challenges est au commit $head, le manifeste attend $($comp.commit)" }
foreach ($p in $comp.files.PSObject.Properties) {
    $f = Join-Path $ChallengesSource $p.Name
    $h = (Get-FileHash $f -Algorithm SHA256).Hash.ToLower()
    if ($h -ne $p.Value) { throw "Empreinte différente pour $($p.Name) : $h (manifeste : $($p.Value))" }
}

$modules = Join-Path $CoreSource 'modules'
if (-not (Test-Path (Join-Path $modules 'mod-playerbots'))) { throw "$modules ne ressemble pas aux modules du cœur" }
foreach ($name in 'mod-challenge-modes', 'mod-survival') {
    $src = Join-Path $ChallengesSource "modules\$name"
    $dst = Join-Path $modules $name
    if (Test-Path $dst) { Remove-Item $dst -Recurse -Force }
    Copy-Item $src $dst -Recurse
    Write-Host "$name <- Sylvania-Challenges $($comp.tag) ($($head.Substring(0, 9)))"
}
Write-Host "Terminé. Reconfigurer et recompiler : Build\Build-Core.ps1 -Configure"
