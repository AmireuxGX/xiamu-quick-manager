# 发布到 GitHub：推送 main + 创建 Release + 上传便携包
# 用法:
#   $env:GH_TOKEN = 'github_pat_...'
#   ./scripts/publish.ps1 -Repo 'owner/name'
param(
  [string]$Repo = 'AmireuxGX/xiamu-quick-manager',
  [string]$Token = $env:GH_TOKEN,
  [string]$Tag = 'v0.2.0'
)

$ErrorActionPreference = 'Stop'
if (-not $Token) { throw 'GH_TOKEN is required' }
$root = Split-Path -Parent $PSScriptRoot
Push-Location $root
try {
  $zip = Join-Path $root 'dist-portable\XiamuQuick-windows-x64.zip'
  if (-not (Test-Path $zip)) { throw "Missing package: $zip (run scripts/package.ps1 first)" }

  Write-Host 'Pushing to GitHub...'
  git remote remove origin 2>$null | Out-Null
  git remote add origin "https://x-access-token:$Token@github.com/$Repo.git"
  $push = git push -u origin main 2>&1
  $pushText = ($push | Out-String) -replace [regex]::Escape($Token), '***'
  if ($LASTEXITCODE -ne 0) {
    Write-Host $pushText
    throw 'git push failed — check the token repository access and Contents permission'
  }
  git remote set-url origin "https://github.com/$Repo.git"
  Write-Host 'Push OK'

  $headers = @{
    Authorization          = "Bearer $Token"
    'User-Agent'           = 'xiamu-quick-manager'
    Accept                 = 'application/vnd.github+json'
  }

  $notes = @'
## Xiamu Quick Manager v0.2.0

First open-source release.

- Windows launcher for apps and projects, ranked by real usage
- Pinyin search across names, tags, summaries, tech stack and categories
- AI steward: identifies apps (with web lookup when unsure), reads projects, writes summaries
- Bilingual UI (English / 简体中文), follows the Windows display language
- First-run wizard, native folder pickers, model list fetching
- Portable: data lives next to the exe, falls back to %APPDATA%

Download `XiamuQuick-windows-x64.zip`, extract, run `XiamuQuick.exe`.

---

首个开源版本：软件/项目启动台、拼音搜索、AI 管家、中英双语界面、首次启动向导。
下载 `XiamuQuick-windows-x64.zip` 解压后直接运行。
'@

  Write-Host 'Creating release...'
  $releaseBody = @{
    tag_name         = $Tag
    target_commitish = 'main'
    name             = 'v0.2.0 — first open-source release'
    body             = $notes
    draft            = $false
    prerelease       = $false
  } | ConvertTo-Json

  $release = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases" `
    -Headers $headers -Method Post -Body $releaseBody -ContentType 'application/json'

  Write-Host "Uploading asset to release $($release.id)..."
  $upload = "https://uploads.github.com/repos/$Repo/releases/$($release.id)/assets?name=XiamuQuick-windows-x64.zip"
  $resp = curl.exe -sS -X POST -H "Authorization: Bearer $Token" -H "Content-Type: application/zip" --data-binary "@$zip" $upload
  Write-Host "Asset: $resp"

  try {
    Write-Host 'Setting repository topics...'
    $topics = @{ names = @('windows','tauri','launcher','deepseek','ai','desktop','productivity','rust') } | ConvertTo-Json
    Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/topics" -Headers $headers -Method Put -Body $topics -ContentType 'application/json' | Out-Null
  } catch {
    Write-Host "Topics skipped: $($_.Exception.Message)"
  }

  Write-Host "Done: https://github.com/$Repo"
} finally {
  Pop-Location
}
