# Littera installer for Windows.
# https://github.com/Abyssus-Corporation/Littera
#
# Install (PowerShell):
#   irm https://raw.githubusercontent.com/Abyssus-Corporation/Littera/main/scripts/install.ps1 | iex
# Uninstall:
#   & ([scriptblock]::Create((irm <the same URL>))) -Uninstall
#
# Downloads the latest release from GitHub, checks it against the release's
# SHA256SUMS, installs to %LOCALAPPDATA%\Programs\Littera and adds a Start menu
# shortcut. No administrator rights. Accounts and cached mail are never touched.
#
# For testing: $env:LITTERA_BASE is a folder holding the release files, and
# $env:LITTERA_APP_DIR replaces the install folder.
#
# Kept ASCII, and never calls "exit": under iex that would close the window.
param([switch]$Uninstall)

& {
    param([bool]$Remove)

    $ErrorActionPreference = 'Stop'
    $ProgressPreference = 'SilentlyContinue'
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12

    $repo = 'https://github.com/Abyssus-Corporation/Littera'
    $script = 'https://raw.githubusercontent.com/Abyssus-Corporation/Littera/main/scripts/install.ps1'
    $zip = 'Littera-windows-x64.zip'
    $dir = if ($env:LITTERA_APP_DIR) { $env:LITTERA_APP_DIR } else { Join-Path $env:LOCALAPPDATA 'Programs\Littera' }
    $exe = Join-Path $dir 'Littera.exe'
    $shortcut = Join-Path ([Environment]::GetFolderPath('Programs')) 'Littera.lnk'

    function Art([int[]]$codes) { -join ($codes | ForEach-Object { [char]$_ }) }
    $h = Art @(0x2500) * 7
    $v = Art 0x2502

    function Header($version) {
        Write-Host ''
        Write-Host ('  ' + (Art 0x256D) + $h + (Art 0x256E)) -ForegroundColor DarkYellow
        Write-Host ('  ' + $v + ' ' + (Art 0x2572) + '   ' + (Art 0x2571) + ' ' + $v) -ForegroundColor DarkYellow -NoNewline
        Write-Host "   Littera $version" -ForegroundColor White
        Write-Host ('  ' + $v + '   ' + $v + '   ' + $v) -ForegroundColor DarkYellow -NoNewline
        Write-Host '   a native mail client, no webview' -ForegroundColor DarkGray
        Write-Host ('  ' + (Art 0x2570) + $h + (Art 0x256F)) -ForegroundColor DarkYellow
        Write-Host ''
    }

    function Step($label, $detail) {
        Write-Host ('  ' + (Art 0x2713) + '  ') -ForegroundColor DarkYellow -NoNewline
        Write-Host ('{0,-14} ' -f $label) -ForegroundColor White -NoNewline
        Write-Host $detail -ForegroundColor DarkGray
    }

    function RequireClosed {
        $running = Get-Process -Name littera -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $exe }
        if ($running) {
            throw 'Littera is running. Quit it first (account menu, Settings, Quit Littera), then run the same line again.'
        }
    }

    function Fetch($base, $name, $to) {
        $target = Join-Path $to $name
        if ($env:LITTERA_BASE) { Copy-Item (Join-Path $base $name) $target }
        else { Invoke-WebRequest -UseBasicParsing -Uri "$base/$name" -OutFile $target }
        $target
    }

    $temp = $null
    try {
        if ($Remove) {
            Header ''
            RequireClosed
            if (-not (Test-Path $exe)) {
                Write-Host "  Nothing to remove: no Littera in $dir."
                return
            }
            Remove-Item -Force $exe
            if (-not (Get-ChildItem $dir)) { Remove-Item $dir }
            Remove-Item -Force $shortcut -ErrorAction SilentlyContinue
            if (-not $env:LITTERA_APP_DIR) {
                Remove-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' -Name Littera -ErrorAction SilentlyContinue
                Remove-Item 'HKCU:\Software\Classes\AppUserModelId\com.abyssus.littera' -Recurse -ErrorAction SilentlyContinue
            }
            Step 'Uninstalled' $dir
            Write-Host ''
            Write-Host '     Your settings, cached mail and saved passwords were kept.' -ForegroundColor DarkGray
            Write-Host ''
            return
        }

        if ($env:LITTERA_BASE) {
            $base = $env:LITTERA_BASE
            $version = ''
        }
        else {
            $latest = Invoke-RestMethod -UseBasicParsing -Uri 'https://api.github.com/repos/Abyssus-Corporation/Littera/releases/latest'
            $version = $latest.tag_name.TrimStart('v')
            $base = "$repo/releases/download/$($latest.tag_name)"
        }
        Header $version
        RequireClosed

        $temp = Join-Path ([IO.Path]::GetTempPath()) ('littera-' + [IO.Path]::GetRandomFileName())
        New-Item -ItemType Directory $temp | Out-Null

        $archive = Fetch $base $zip $temp
        $sums = Fetch $base 'SHA256SUMS' $temp
        Step 'Downloaded' ('{0:N1} MB' -f ((Get-Item $archive).Length / 1MB))

        $line = Get-Content $sums | Where-Object { ($_ -split '\s+')[1] -eq $zip }
        $actual = (Get-FileHash -Algorithm SHA256 $archive).Hash.ToLower()
        if (-not $line -or ($line -split '\s+')[0] -ne $actual) {
            throw 'Checksum mismatch: the download does not match the release. Nothing was installed.'
        }
        Step 'Verified' ('sha-256 ' + $actual.Substring(0, 16))

        Expand-Archive -Path $archive -DestinationPath (Join-Path $temp 'files')
        $label = if (Test-Path $exe) { 'Updated' } else { 'Installed' }
        New-Item -ItemType Directory -Force $dir | Out-Null
        Copy-Item -Force (Join-Path $temp 'files\littera.exe') $exe

        $link = (New-Object -ComObject WScript.Shell).CreateShortcut($shortcut)
        $link.TargetPath = $exe
        $link.WorkingDirectory = $dir
        $link.Save()
        Step $label $exe

        Write-Host ''
        Write-Host '  Open        Start menu, Littera'
        Write-Host "  Uninstall   & ([scriptblock]::Create((irm $script))) -Uninstall"
        Write-Host ''
    }
    catch {
        Write-Host ''
        Write-Host ('  ' + (Art 0x2715) + '  ' + $_.Exception.Message) -ForegroundColor Red
        Write-Host "     $repo/releases" -ForegroundColor DarkGray
        Write-Host ''
        # Lets CI and scripts see the failure.
        $global:LASTEXITCODE = 1
    }
    finally {
        if ($temp) { Remove-Item -Recurse -Force $temp -ErrorAction SilentlyContinue }
    }
} $Uninstall.IsPresent
