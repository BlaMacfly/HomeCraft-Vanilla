<#
.SYNOPSIS
    Fournisseur de modèle de langage SIMULÉ, compatible OpenAI (GET /v1/models, POST /v1/chat/completions), sur
    127.0.0.1 seulement, pour Tests\Test-AI.ps1 -Mock quand aucun vrai fournisseur (LM Studio…) n'est disponible.
.DESCRIPTION
    Répond toujours la même phrase suivie de l'intention « [hc:follow] ». Il ne prouve que la chaîne technique
    (module playerbots -> pont du launcher -> fournisseur -> réponse et intention), jamais la qualité d'un vrai modèle.
    Journal (-Log) : une ligne par requête (chemin, présence de la clé attendue, taille des consignes), jamais la clé.
    La clé attendue est lue dans la variable d'environnement HC_MOCK_KEY (facultative).
#>
[CmdletBinding()]
param([int]$Port = 18234, [Parameter(Mandatory)][string]$Log, [int]$Seconds = 7200)
$ErrorActionPreference = 'Stop'
$expected = $env:HC_MOCK_KEY
$enc = New-Object Text.UTF8Encoding $false
function Write-Log([string]$m) { [IO.File]::AppendAllText($Log, "$(Get-Date -Format HH:mm:ss) $m`r`n", $enc) }
$listener = New-Object Net.Sockets.TcpListener ([Net.IPAddress]::Loopback, $Port)
$listener.Start()
Write-Log "fournisseur simulé à l'écoute sur 127.0.0.1:$Port"
$deadline = (Get-Date).AddSeconds($Seconds)
while ((Get-Date) -lt $deadline) {
    if (-not $listener.Pending()) { Start-Sleep -Milliseconds 100; continue }
    $c = $listener.AcceptTcpClient()
    try {
        $s = $c.GetStream(); $s.ReadTimeout = 10000
        $buf = New-Object byte[] 262144; $n = 0
        # En-têtes puis corps (Content-Length)
        do { $r = $s.Read($buf, $n, $buf.Length - $n); $n += $r; $text = $enc.GetString($buf, 0, $n) } while ($r -gt 0 -and $text.IndexOf("`r`n`r`n") -lt 0)
        $sep = $text.IndexOf("`r`n`r`n")
        $head = $text.Substring(0, $sep)
        $len = 0; if ($head -match '(?im)^content-length:\s*(\d+)') { $len = [int]$Matches[1] }
        $bodyStart = $enc.GetByteCount($text.Substring(0, $sep + 4))
        while ($n - $bodyStart -lt $len) { $r = $s.Read($buf, $n, $buf.Length - $n); if ($r -le 0) { break }; $n += $r }
        $body = $enc.GetString($buf, $bodyStart, [Math]::Max(0, $n - $bodyStart))
        $line = ($head -split "`r`n")[0]
        $auth = if ($head -match '(?im)^authorization:\s*Bearer\s+(\S+)') { $Matches[1] } else { '' }
        $keyState = if (-not $expected) { 'non contrôlée' } elseif ($auth -eq $expected) { 'clé attendue reçue' } elseif ($auth) { 'AUTRE clé reçue' } else { 'aucune clé' }
        if ($line -match '^GET /v1/models') {
            $resp = '{"object":"list","data":[{"id":"hc-simule","object":"model"}]}'
        } elseif ($line -match '^POST /v1/chat/completions') {
            $j = $body | ConvertFrom-Json
            $sys = ($j.messages | Where-Object role -eq 'system' | Select-Object -First 1).content
            Write-Log "génération demandée : modèle $($j.model), consignes $($sys.Length) caractères, $keyState"
            $content = "Avec plaisir, je te suis !`n[hc:follow]"
            $resp = (@{ id = 'hc-sim'; object = 'chat.completion'; choices = @(@{ index = 0; message = @{ role = 'assistant'; content = $content }; finish_reason = 'stop' }) } | ConvertTo-Json -Depth 6 -Compress)
        } else {
            $resp = '{"error":{"message":"chemin inconnu"}}'
        }
        Write-Log "$line -> $($resp.Length) octets ($keyState)"
        $out = $enc.GetBytes($resp)
        $hdr = $enc.GetBytes("HTTP/1.1 200 OK`r`nContent-Type: application/json`r`nContent-Length: $($out.Length)`r`nConnection: close`r`n`r`n")
        $s.Write($hdr, 0, $hdr.Length); $s.Write($out, 0, $out.Length); $s.Flush()
    } catch {
        Write-Log "requête en erreur : $($_.Exception.Message)"
    } finally { $c.Close() }
}
$listener.Stop()
