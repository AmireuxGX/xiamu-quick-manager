# 打包：编译 + 输出便携 zip（可选 NSIS 安装包）
param(
  [string]$Target = "$env:LOCALAPPDATA\Programs\XiamuQuick",
  [switch]$SkipBuild,
  [switch]$Installer
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$exe = Join-Path $root 'src-tauri\target\release\xiamu_quick_manager.exe'

if (-not $SkipBuild) {
  Write-Host 'Building frontend...'
  Push-Location $root
  node node_modules/vite/bin/vite.js build
  Pop-Location

  Write-Host 'Building app...'
  Push-Location (Join-Path $root 'src-tauri')
  cargo build --release
  Pop-Location
}

if (-not (Test-Path $exe)) { throw "Missing build output: $exe" }

$out = Join-Path $root 'dist-portable'
if (Test-Path $out) { Remove-Item $out -Recurse -Force }
New-Item -ItemType Directory -Force -Path $out | Out-Null

$stage = Join-Path $out 'XiamuQuick'
New-Item -ItemType Directory -Force -Path $stage | Out-Null
Copy-Item $exe (Join-Path $stage 'XiamuQuick.exe')
Copy-Item (Join-Path $root 'LICENSE') $stage
Copy-Item (Join-Path $root 'README.md') $stage
Copy-Item (Join-Path $root 'README.zh-CN.md') $stage

$zip = Join-Path $out 'XiamuQuick-windows-x64.zip'
Compress-Archive -Path (Join-Path $stage '*') -DestinationPath $zip -Force
Write-Host "Portable package: $zip"

if ($Installer) {
  Write-Host 'Building NSIS installer (requires tauri-cli)...'
  Push-Location $root
  pnpm tauri build
  Pop-Location
}

