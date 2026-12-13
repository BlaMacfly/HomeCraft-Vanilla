<#
.SYNOPSIS
    Mesure l'arrivée de l'écran de connexion du client 2.4.3 : apparition de la fenêtre, écriture de Logs\SESound.log
    (signal utilisé par le launcher pour taper le mot de passe d'un profil), une capture réduite par seconde.
.DESCRIPTION
    -Client : client de TEST (copie isolée). Le client est fermé de force à la fin. Ne démarre aucun service.
    Preuve : docs/preuves/ecran-connexion-243.txt.
#>
param([string]$Client, [string]$Out, [int]$Seconds = 40)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type -Namespace M -Name W -MemberDefinition @'
[DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
[DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr hdc, uint flags);
public struct RECT { public int Left, Top, Right, Bottom; }
'@
New-Item -ItemType Directory -Force $Out | Out-Null
$snd = Join-Path $Client 'Logs\SESound.log'
$launched = Get-Date
$p = Start-Process -FilePath (Join-Path $Client 'Wow.exe') -WorkingDirectory $Client -PassThru
$events = New-Object System.Collections.Generic.List[string]
$sw = [Diagnostics.Stopwatch]::StartNew()
$lastLen = -1; $win = $false; $nextShot = 0.0
while ($sw.Elapsed.TotalSeconds -lt $Seconds -and -not $p.HasExited) {
    $t = [math]::Round($sw.Elapsed.TotalSeconds, 2)
    $p.Refresh()
    if (-not $win -and $p.MainWindowHandle -ne [IntPtr]::Zero) { $win = $true; $events.Add("$t fenêtre") }
    if (Test-Path $snd) {
        $fi = Get-Item $snd
        if ($fi.LastWriteTime -ge $launched -and $fi.Length -ne $lastLen) {
            $lastLen = $fi.Length
            $tail = (Get-Content $snd -Tail 1)
            $events.Add("$t SESound.log $($fi.Length) o, dernière ligne : $tail")
        }
    }
    if ($win -and $t -ge $nextShot) {
        $h = $p.MainWindowHandle; $r = New-Object M.W+RECT
        [M.W]::GetWindowRect($h, [ref]$r) | Out-Null
        $w = $r.Right - $r.Left; $hh = $r.Bottom - $r.Top
        if ($w -gt 0 -and $hh -gt 0) {
            $bmp = New-Object Drawing.Bitmap $w, $hh
            $g = [Drawing.Graphics]::FromImage($bmp); $hdc = $g.GetHdc()
            [M.W]::PrintWindow($h, $hdc, 2) | Out-Null
            $g.ReleaseHdc($hdc); $g.Dispose()
            $small = New-Object Drawing.Bitmap $bmp, 400, ([int](400 * $hh / $w))
            $small.Save((Join-Path $Out ('t{0:000}.png' -f [int]$t)), [Drawing.Imaging.ImageFormat]::Png)
            $small.Dispose(); $bmp.Dispose()
        }
        $nextShot = [math]::Floor($t) + 1
    }
    Start-Sleep -Milliseconds 200
}
if (-not $p.HasExited) { Stop-Process -Id $p.Id -Force }
$events | Set-Content (Join-Path $Out 'events.txt') -Encoding utf8
$events
