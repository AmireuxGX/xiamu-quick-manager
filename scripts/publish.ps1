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
## v0.2.1

- AI-written project categories, summaries and generated READMEs follow the interface language (English UI → English text)
- New installs start with **no project categories**: the AI builds them from your own projects on first organize
- The selected model is saved immediately; the first-run wizard now shows the fetched model list
- Tray menu follows the interface language
- Search results have a proper right-click menu (launch / reveal / VS Code / terminal)

Download `XiamuQuick-windows-x64.zip`, extract, run `XiamuQuick.exe`.

---

- AI 生成的分类、摘要和 README 跟随界面语言
- 新用户默认没有项目分类，第一次 AI 整理时按自己的项目自动创建
- 模型选择立即保存；首次向导会直接列出拉取到的模型
- 托盘菜单跟随界面语言；搜索结果有了自己的右键菜单
'@

  Write-Host 'Creating release...'
  $releaseBody = @{
    tag_name         = $Tag
    target_commitish = 'main'
    name             = $Tag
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
