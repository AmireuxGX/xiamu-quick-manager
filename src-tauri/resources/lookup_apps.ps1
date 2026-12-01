# 夏木快捷管理器 - 软件信息补全
# 读取 exe 版本信息 + 卸载注册表项；可选联网用 Bing RSS 搜官网介绍，帮助 AI 判断用途。
param(
  [Parameter(Mandatory = $true)][string]$ReqFile,
  [Parameter(Mandatory = $true)][string]$OutFile,
  [switch]$WithWeb
)

$ErrorActionPreference = 'SilentlyContinue'
$ProgressPreference = 'SilentlyContinue'
$utf8 = New-Object System.Text.UTF8Encoding($false)

$req = [System.IO.File]::ReadAllText($ReqFile, [System.Text.Encoding]::UTF8) | ConvertFrom-Json
if ($null -eq $req) { $req = @() }

# 卸载项一次性收集，用于匹配发布者 / 官网
$uninstall = @()
foreach ($p in @(
    'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*',
    'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*',
    'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*'
  )) {
  $uninstall += Get-ItemProperty $p -ErrorAction SilentlyContinue | Where-Object { $_.DisplayName }
}

function Get-WebHits([string]$name) {
  $hits = @()
  try {
    $q = "$name 官网 软件介绍"
    $u = 'https://cn.bing.com/search?q=' + [uri]::EscapeDataString($q) + '&format=rss&setlang=zh-CN&count=6'
    $r = Invoke-WebRequest -Uri $u -UseBasicParsing -TimeoutSec 12 `
      -Headers @{ 'User-Agent' = 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/120 Safari/537.36' }
    $text = [System.Text.Encoding]::UTF8.GetString($r.RawContentStream.ToArray())
    [xml]$xml = $text
    foreach ($it in ($xml.rss.channel.item | Select-Object -First 4)) {
      $hits += [pscustomobject]@{
        title   = [string]$it.title
        snippet = ([string]$it.description -replace '\s+', ' ')
        url     = [string]$it.link
      }
    }
  } catch { }
  return $hits
}

$result = @()
foreach ($item in @($req)) {
  $path = [string]$item.path
  $name = [string]$item.name
  $product = ''; $desc = ''; $company = ''
  try {
    $vi = [System.Diagnostics.FileVersionInfo]::GetVersionInfo($path)
    $product = [string]$vi.ProductName
    $desc = [string]$vi.FileDescription
    $company = [string]$vi.CompanyName
  } catch { }

  $publisher = ''; $homepower = ''
  $dir = ''
  try { $dir = [System.IO.Path]::GetDirectoryName($path) } catch { }
  if ($dir) {
    $dirLower = $dir.ToLowerInvariant()
    $hit = $uninstall | Where-Object {
      ($_.InstallLocation -and $dirLower.StartsWith(([string]$_.InstallLocation).TrimEnd('\').ToLowerInvariant())) -or
      ($_.DisplayName -eq $name)
    } | Select-Object -First 1
    if ($hit) {
      $publisher = [string]$hit.Publisher
      $homepower = [string]$hit.URLInfoAbout
    }
  }

  $webHits = @()
  if ($WithWeb) { $webHits = @(Get-WebHits $name) }

  $result += [pscustomobject]@{
    id          = [string]$item.id
    productName = $product
    description = $desc
    company     = $company
    publisher   = $publisher
    homepage    = $homepower
    web         = $webHits
  }
}

$json = ConvertTo-Json -InputObject @{ items = @($result) } -Depth 6 -Compress
[System.IO.File]::WriteAllText($OutFile, $json, $utf8)
