# Undoes scripts\install.ps1: removes the file association and the installed
# exe. Leaves the app's settings and logs (%APPDATA%\markfast) alone.
$ErrorActionPreference = 'Stop'

$progId = 'MarkFast.Markdown'
$classes = 'HKCU:\Software\Classes'

foreach ($ext in '.md', '.markdown') {
    if (Test-Path "$classes\$ext\OpenWithProgids") {
        Remove-ItemProperty -Path "$classes\$ext\OpenWithProgids" -Name $progId -ErrorAction SilentlyContinue
    }
    if ((Get-ItemProperty -Path "$classes\$ext" -Name '(default)' -ErrorAction SilentlyContinue).'(default)' -eq $progId) {
        Set-ItemProperty -Path "$classes\$ext" -Name '(default)' -Value ''
    }
}
Remove-Item -Path "$classes\$progId" -Recurse -Force -ErrorAction SilentlyContinue

$installDir = Join-Path $env:LOCALAPPDATA 'Programs\MarkFast'
if (Test-Path $installDir) {
    Remove-Item $installDir -Recurse -Force
    Write-Output "removed: $installDir"
}

Add-Type -Name ShellNotify -Namespace MarkFast -MemberDefinition '
[DllImport("shell32.dll")]
public static extern void SHChangeNotify(int eventId, int flags, IntPtr item1, IntPtr item2);
'
[MarkFast.ShellNotify]::SHChangeNotify(0x08000000, 0, [IntPtr]::Zero, [IntPtr]::Zero)

Write-Output 'uninstalled.'
