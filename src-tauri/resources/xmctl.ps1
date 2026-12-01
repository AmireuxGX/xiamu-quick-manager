param(
  [Parameter(Mandatory = $true, Position = 0)][string]$Op,
  [Parameter(Position = 1)][string]$Payload = '{}',
  [int]$Timeout = 120
)

$ErrorActionPreference = 'Stop'
$utf8 = New-Object System.Text.UTF8Encoding($false)

$dataDir = $env:XQM_DATA_DIR
if ([string]::IsNullOrWhiteSpace($dataDir)) {
  $dataDir = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
}
if (-not (Test-Path $dataDir)) { throw "找不到数据目录：$dataDir" }

$inbox = Join-Path $dataDir 'ai-inbox'
$outbox = Join-Path $dataDir 'ai-outbox'
New-Item -ItemType Directory -Force -Path $inbox, $outbox | Out-Null

$id = [guid]::NewGuid().ToString('N').Substring(0, 12)
try {
  $payloadObj = $Payload | ConvertFrom-Json
} catch {
  throw "payload 不是合法 JSON：$Payload"
}

$cmd = @{ id = $id; op = $Op; payload = $payloadObj } | ConvertTo-Json -Depth 10 -Compress
[System.IO.File]::WriteAllText((Join-Path $inbox "$id.json"), $cmd, $utf8)

$deadline = (Get-Date).AddSeconds($Timeout)
$outFile = Join-Path $outbox "$id.json"
while ((Get-Date) -lt $deadline) {
  if (Test-Path $outFile) {
    Start-Sleep -Milliseconds 80
    $text = [System.IO.File]::ReadAllText($outFile, [System.Text.Encoding]::UTF8)
    Remove-Item $outFile -Force -ErrorAction SilentlyContinue
    Write-Output $text
    exit 0
  }
  Start-Sleep -Milliseconds 250
}

Write-Output '{"ok":false,"error":"超时：夏木快捷管理器没有在运行，或 AI 桥接未启动"}'
exit 1
