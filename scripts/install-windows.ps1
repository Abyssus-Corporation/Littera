# Builds Littera and installs it for the current user, with a Start menu shortcut.
$ErrorActionPreference = 'Stop'
Set-Location (Join-Path $PSScriptRoot '..')

cargo build --release
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$dir = Join-Path $env:LOCALAPPDATA 'Programs\Littera'
New-Item -ItemType Directory -Force $dir | Out-Null
$exe = Join-Path $dir 'Littera.exe'
# Fails while Littera is running: quit it first.
Copy-Item -Force 'target\release\littera.exe' $exe

$menu = [Environment]::GetFolderPath('Programs')
$shortcut = (New-Object -ComObject WScript.Shell).CreateShortcut((Join-Path $menu 'Littera.lnk'))
$shortcut.TargetPath = $exe
$shortcut.WorkingDirectory = $dir
$shortcut.Save()

Write-Host "Installed $exe"
