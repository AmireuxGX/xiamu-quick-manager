# 把编译好的 exe 装到 E:\Tools\XiamuQuick，并在桌面和开始菜单建快捷方式
param(
  [string]$Target = "$env:LOCALAPPDATA\Programs\XiamuQuick"
)

$ErrorActionPreference = 'Stop'
$root = $PSScriptRoot
$exe = Join-Path $root 'src-tauri\target\release\xiamu_quick_manager.exe'
if (-not (Test-Path $exe)) { throw "还没编译：$exe 不存在" }

New-Item -ItemType Directory -Force -Path $Target | Out-Null
$dest = Join-Path $Target '夏木快捷管理器.exe'

# 先结束正在运行的实例，避免文件占用
Get-Process -Name 'xiamu_quick_manager','夏木快捷管理器' -ErrorAction SilentlyContinue |
  Where-Object { $_.Path -eq $dest } |
  ForEach-Object { try { $_.Kill(); $_.WaitForExit(3000) } catch {} }

Copy-Item -LiteralPath $exe -Destination $dest -Force
Write-Host "已复制到 $dest"

$ws = New-Object -ComObject WScript.Shell
$desktop = [Environment]::GetFolderPath('Desktop')
$lnk = $ws.CreateShortcut((Join-Path $desktop '夏木快捷管理器.lnk'))
$lnk.TargetPath = $dest
$lnk.WorkingDirectory = $Target
$lnk.IconLocation = "$dest,0"
$lnk.Description = '软件启动台 + 项目库'
$lnk.Save()

$startMenu = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\夏木快捷管理器.lnk'
$lnk2 = $ws.CreateShortcut($startMenu)
$lnk2.TargetPath = $dest
$lnk2.WorkingDirectory = $Target
$lnk2.IconLocation = "$dest,0"
$lnk2.Save()

Write-Host "快捷方式已创建：桌面 + 开始菜单"
Write-Host "数据目录：$Target\data"
