# Installs MarkFast per-user, no admin rights needed:
# - copies the release exe to %LOCALAPPDATA%\Programs\MarkFast
# - registers it as the default app for .md and .markdown files (HKCU)
# - adds it to the "Open with" menu for those extensions
# - tells Explorer the associations changed
#
# Usage:  powershell -File scripts\install.ps1
# Undo with scripts\uninstall.ps1.

$ErrorActionPreference = 'Stop'

$exe = Join-Path $PSScriptRoot '..\target\release\markfast.exe'
if (-not (Test-Path $exe)) {
    throw "markfast.exe not found at $exe - run 'cargo build --release' first."
}

# 1. The install folder, like the other per-user apps use.
$installDir = Join-Path $env:LOCALAPPDATA 'Programs\MarkFast'
New-Item -ItemType Directory -Force -Path $installDir | Out-Null
Copy-Item $exe (Join-Path $installDir 'markfast.exe') -Force
$installed = Join-Path $installDir 'markfast.exe'
Write-Output "installed: $installed"

# 2. The file type: what Explorer calls it, its icon, and what "Open" runs.
$progId = 'MarkFast.Markdown'
$classes = 'HKCU:\Software\Classes'
New-Item -Path "$classes\$progId" -Force | Out-Null
Set-ItemProperty -Path "$classes\$progId" -Name '(default)' -Value 'Markdown Document (MarkFast)'
New-Item -Path "$classes\$progId\DefaultIcon" -Force | Out-Null
Set-ItemProperty -Path "$classes\$progId\DefaultIcon" -Name '(default)' -Value $installed
New-Item -Path "$classes\$progId\shell\open\command" -Force | Out-Null
Set-ItemProperty -Path "$classes\$progId\shell\open\command" -Name '(default)' -Value "`"$installed`" `"%1`""

# 3. The extensions: MarkFast in the "Open with" menu, and as the
# double-click default (per-user; only effective where Windows has no
# explicit user choice yet).
foreach ($ext in '.md', '.markdown') {
    New-Item -Path "$classes\$ext" -Force | Out-Null
    New-Item -Path "$classes\$ext\OpenWithProgids" -Force | Out-Null
    Set-ItemProperty -Path "$classes\$ext\OpenWithProgids" -Name $progId -Value ''
    if (-not (Get-ItemProperty -Path "$classes\$ext" -Name '(default)' -ErrorAction SilentlyContinue)) {
        Set-ItemProperty -Path "$classes\$ext" -Name '(default)' -Value $progId
        Write-Output "default for $ext -> $progId"
    } else {
        Write-Output "$ext already had a default; MarkFast added to 'Open with'. Pick it once via right-click > Open with > Choose another app > Always."
    }
}

# 4. Let Explorer (and everything reading associations) know, without a
# reboot or a logoff.
Add-Type -Name ShellNotify -Namespace MarkFast -MemberDefinition '
[DllImport("shell32.dll")]
public static extern void SHChangeNotify(int eventId, int flags, IntPtr item1, IntPtr item2);
'
[MarkFast.ShellNotify]::SHChangeNotify(0x08000000, 0, [IntPtr]::Zero, [IntPtr]::Zero)  # SHCNE_ASSOCCHANGED

Write-Output 'done - double-click a .md file to try it.'
