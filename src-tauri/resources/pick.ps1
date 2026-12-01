param(
  [string]$Mode = 'folder',
  [Parameter(Mandatory = $true)][string]$OutFile,
  [string]$Initial = ''
)

Add-Type -AssemblyName System.Windows.Forms | Out-Null
Add-Type -AssemblyName System.Drawing | Out-Null
[System.Windows.Forms.Application]::EnableVisualStyles()

$owner = New-Object System.Windows.Forms.Form
$owner.TopMost = $true
$owner.WindowState = 'Minimized'
$owner.ShowInTaskbar = $false
$owner.Show()

$path = ''
try {
  if ($Mode -eq 'folder') {
    $dlg = New-Object System.Windows.Forms.FolderBrowserDialog
    $dlg.Description = '选择目录'
    $dlg.ShowNewFolderButton = $true
    if ($Initial -and (Test-Path -LiteralPath $Initial)) { $dlg.SelectedPath = $Initial }
    if ($dlg.ShowDialog($owner) -eq [System.Windows.Forms.DialogResult]::OK) {
      $path = $dlg.SelectedPath
    }
  } else {
    $dlg = New-Object System.Windows.Forms.OpenFileDialog
    $dlg.Title = '选择程序'
    $dlg.Filter = '程序 (*.exe;*.lnk;*.bat;*.cmd)|*.exe;*.lnk;*.bat;*.cmd|所有文件 (*.*)|*.*'
    $dlg.CheckFileExists = $true
    if ($Initial -and (Test-Path -LiteralPath $Initial)) {
      $dlg.InitialDirectory = if ((Get-Item -LiteralPath $Initial).PSIsContainer) { $Initial } else { Split-Path -Parent $Initial }
    }
    if ($dlg.ShowDialog($owner) -eq [System.Windows.Forms.DialogResult]::OK) {
      $path = $dlg.FileName
    }
  }
} finally {
  $owner.Close()
}

$utf8 = New-Object System.Text.UTF8Encoding($false)
[System.IO.File]::WriteAllText($OutFile, $path, $utf8)
