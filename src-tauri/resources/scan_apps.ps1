# 夏木快捷管理器 - 软件扫描
# 扫描开始菜单（用户+全局）与桌面上的快捷方式，解析真实目标并提取图标。
param(
  [Parameter(Mandatory = $true)][string]$OutFile,
  [Parameter(Mandatory = $true)][string]$IconDir
)

$ErrorActionPreference = 'SilentlyContinue'
$ProgressPreference = 'SilentlyContinue'
Add-Type -AssemblyName System.Drawing | Out-Null

if (-not (Test-Path $IconDir)) { New-Item -ItemType Directory -Path $IconDir -Force | Out-Null }

$roots = @(
  (Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs'),
  (Join-Path $env:ProgramData 'Microsoft\Windows\Start Menu\Programs'),
  (Join-Path $env:USERPROFILE 'Desktop'),
  (Join-Path $env:PUBLIC 'Desktop')
) | Where-Object { $_ -and (Test-Path $_) }

$skipName = '卸载|uninstall|unins\d|^read ?me|^readme|faq|frequently asked|release notes|^samples?$|^示例|documentation|^7-zip help|^help$|^license|^licence|^说明|^帮助|^更新程序|^update$'
$ws = New-Object -ComObject WScript.Shell
$shell = New-Object -ComObject Shell.Application
$seen = @{}
$result = New-Object System.Collections.ArrayList

function Get-Md5Short([string]$text) {
  $md5 = [System.Security.Cryptography.MD5]::Create()
  $bytes = [System.Text.Encoding]::UTF8.GetBytes($text)
  $hash = $md5.ComputeHash($bytes)
  return ([System.BitConverter]::ToString($hash) -replace '-', '').ToLower().Substring(0, 16)
}

function Save-Icon([string]$target, [string]$id) {
  try {
    $png = Join-Path $IconDir ($id + '.png')
    if (Test-Path $png) { return $png }
    $ext = [System.IO.Path]::GetExtension($target).ToLower()
    if ($ext -in @('.exe', '.dll', '.msi', '.ico')) {
      $ico = [System.Drawing.Icon]::ExtractAssociatedIcon($target)
      if ($ico) {
        $bmp = $ico.ToBitmap()
        $bmp.Save($png, [System.Drawing.Imaging.ImageFormat]::Png)
        $bmp.Dispose()
        $ico.Dispose()
        return $png
      }
    }
  } catch { }
  return ''
}

foreach ($root in $roots) {
  $files = Get-ChildItem -LiteralPath $root -Recurse -File -ErrorAction SilentlyContinue |
    Where-Object { $_.Extension -ieq '.lnk' -or $_.Extension -ieq '.url' }
  foreach ($f in $files) {
    $name = [System.IO.Path]::GetFileNameWithoutExtension($f.Name)
    $name = ($name -replace '\s*-\s*快捷方式$', '').Trim()
    if ([string]::IsNullOrWhiteSpace($name)) { continue }
    if ($name -match $skipName) { continue }

    $target = ''
    $args = ''
    $workdir = ''
    $ext = ''

    if ($f.Extension -ieq '.url') {
      $line = Get-Content -LiteralPath $f.FullName -TotalCount 40 -ErrorAction SilentlyContinue |
        Where-Object { $_ -match '^\s*URL\s*=' } | Select-Object -First 1
      if (-not $line) { continue }
      $target = ($line -replace '^\s*URL\s*=', '').Trim()
      if (-not $target) { continue }
      $ext = 'url'
    } else {
      $sc = $ws.CreateShortcut($f.FullName)
      if (-not $sc) { continue }
      $target = $sc.TargetPath
      $args = $sc.Arguments
      $workdir = $sc.WorkingDirectory
      if ([string]::IsNullOrWhiteSpace($target)) {
        # MSI 通告式快捷方式：回退到 Shell 扩展属性
        try {
          $folder = $shell.Namespace($f.DirectoryName)
          $item = $folder.ParseName($f.Name)
          if ($item) { $target = $item.ExtendedProperty('System.Link.TargetParsingPath') }
        } catch { }
      }
      if ([string]::IsNullOrWhiteSpace($target)) { continue }
      $tLower = $target.ToLowerInvariant()
      if ($tLower.Contains('\sdk\') -or $tLower.Contains('\documents\') -or $tLower.Contains('\shortcuts\') -or $tLower.Contains('\samples\')) { continue }
      if ($target -notmatch '^[a-zA-Z]+://') {
        if (-not (Test-Path -LiteralPath $target)) { continue }
        $ext = [System.IO.Path]::GetExtension($target).ToLower().TrimStart('.')
        if ([string]::IsNullOrWhiteSpace($workdir)) { $workdir = [System.IO.Path]::GetDirectoryName($target) }
      } else {
        $ext = 'url'
      }
    }

    $key = $target.ToLowerInvariant()
    if ($seen.ContainsKey($key)) { continue }
    $seen[$key] = $true

    $id = Get-Md5Short $key
    $icon = ''
    if ($ext -ne 'url') { $icon = Save-Icon $target $id }

    [void]$result.Add([pscustomobject]@{
        id      = $id
        name    = $name
        path    = $target
        args    = [string]$args
        workdir = [string]$workdir
        ext     = $ext
        icon    = $icon
        source  = 'scan'
      })
  }
}

$json = ConvertTo-Json -InputObject @{ items = @($result) } -Depth 4 -Compress
$utf8 = New-Object System.Text.UTF8Encoding($false)
[System.IO.File]::WriteAllText($OutFile, $json, $utf8)
