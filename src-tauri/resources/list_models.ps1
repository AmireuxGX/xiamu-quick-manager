# 拉取模型列表：GET {baseUrl}/models
param(
  [Parameter(Mandatory = $true)][string]$ReqFile,
  [Parameter(Mandatory = $true)][string]$OutFile
)

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
[System.Net.ServicePointManager]::SecurityProtocol = [System.Net.SecurityProtocolType]::Tls12 -bor [System.Net.SecurityProtocolType]::Tls11

$utf8 = New-Object System.Text.UTF8Encoding($false)

function Write-Result($obj) {
  [System.IO.File]::WriteAllText($OutFile, ($obj | ConvertTo-Json -Depth 6 -Compress), $utf8)
}

function Read-AllText($stream) {
  $reader = New-Object System.IO.StreamReader($stream, [System.Text.Encoding]::UTF8)
  try { return $reader.ReadToEnd() } finally { $reader.Dispose() }
}

try {
  $raw = [System.IO.File]::ReadAllText($ReqFile, [System.Text.Encoding]::UTF8)
  $req = $raw | ConvertFrom-Json

  $uri = ([string]$req.baseUrl).TrimEnd('/') + '/models'
  $http = [System.Net.HttpWebRequest]::Create($uri)
  $http.Method = 'GET'
  $http.Accept = 'application/json'
  $http.Headers.Add('Authorization', 'Bearer ' + [string]$req.apiKey)
  $http.Timeout = 30000

  try {
    $resp = $http.GetResponse()
  } catch [System.Net.WebException] {
    $errResp = $_.Exception.Response
    $detail = ''
    if ($errResp) { $detail = Read-AllText $errResp.GetResponseStream() }
    Write-Result @{ ok = $false; error = ($_.Exception.Message + ' | ' + $detail) }
    exit 0
  }

  $text = Read-AllText $resp.GetResponseStream()
  $resp.Close()
  $data = $text | ConvertFrom-Json

  $models = @()
  foreach ($m in @($data.data)) {
    if ($m -and $m.id) {
      $label = if ($m.name) { [string]$m.name } else { [string]$m.id }
      $models += [pscustomobject]@{ id = [string]$m.id; name = $label }
    }
  }

  Write-Result @{ ok = $true; models = @($models) }
} catch {
  Write-Result @{ ok = $false; error = $_.Exception.Message }
}
