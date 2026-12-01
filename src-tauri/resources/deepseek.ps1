# 夏木快捷管理器 - DeepSeek 调用代理
# 直接用 HttpWebRequest 读原始字节并按 UTF-8 解码：
# Windows PowerShell 5.1 的 Invoke-RestMethod 在响应头没有 charset 时会按 Latin-1 解码，中文会变乱码。
param(
  [Parameter(Mandatory = $true)][string]$ReqFile,
  [Parameter(Mandatory = $true)][string]$OutFile
)

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
[System.Net.ServicePointManager]::SecurityProtocol = [System.Net.SecurityProtocolType]::Tls12 -bor [System.Net.SecurityProtocolType]::Tls11

$utf8 = New-Object System.Text.UTF8Encoding($false)

function Write-Result($obj) {
  $json = $obj | ConvertTo-Json -Depth 8 -Compress
  [System.IO.File]::WriteAllText($OutFile, $json, $utf8)
}

function Read-AllText($stream) {
  $reader = New-Object System.IO.StreamReader($stream, [System.Text.Encoding]::UTF8)
  try { return $reader.ReadToEnd() } finally { $reader.Dispose() }
}

try {
  $raw = [System.IO.File]::ReadAllText($ReqFile, [System.Text.Encoding]::UTF8)
  $req = $raw | ConvertFrom-Json

  $body = @{
    model       = [string]$req.model
    messages    = $req.messages
    temperature = 0.2
    max_tokens  = 4096
  } | ConvertTo-Json -Depth 12 -Compress

  $uri = ([string]$req.baseUrl).TrimEnd('/') + '/chat/completions'
  $bytes = [System.Text.Encoding]::UTF8.GetBytes($body)

  $http = [System.Net.HttpWebRequest]::Create($uri)
  $http.Method = 'POST'
  $http.ContentType = 'application/json; charset=utf-8'
  $http.Accept = 'application/json'
  $http.Headers.Add('Authorization', 'Bearer ' + [string]$req.apiKey)
  $http.Timeout = 180000
  $http.ReadWriteTimeout = 180000

  $rs = $http.GetRequestStream()
  $rs.Write($bytes, 0, $bytes.Length)
  $rs.Close()

  try {
    $resp = $http.GetResponse()
  } catch [System.Net.WebException] {
    $errResp = $_.Exception.Response
    $detail = ''
    if ($errResp) {
      $errText = Read-AllText $errResp.GetResponseStream()
      $detail = $errText
      try {
        $errJson = $errText | ConvertFrom-Json
        if ($errJson.error.message) { $detail = [string]$errJson.error.message }
      } catch { }
    }
    Write-Result @{ ok = $false; error = ($_.Exception.Message + ' | ' + $detail) }
    exit 0
  }

  $text = Read-AllText $resp.GetResponseStream()
  $resp.Close()
  $data = $text | ConvertFrom-Json

  $content = ''
  if ($data.choices -and $data.choices.Count -gt 0) {
    $content = [string]$data.choices[0].message.content
  }

  Write-Result @{
    ok      = $true
    content = $content
    usage   = $data.usage
  }
  exit 0
} catch {
  Write-Result @{ ok = $false; error = $_.Exception.Message }
  exit 0
}
