# Takes the Windows pictures of the gallery from the window's own pixels (PrintWindow), so nothing else on the screen is
# in them. Run it in the signed-in person's session: over ssh, through Task Scheduler with /IT. Writes target\shots.
$ErrorActionPreference = 'Stop'
Set-Location (Join-Path $PSScriptRoot '..')
Add-Type -AssemblyName System.Drawing
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class Shot {
    [StructLayout(LayoutKind.Sequential)] public struct Rect { public int Left, Top, Right, Bottom; }
    [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr value);
    [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr window, out Rect rect);
    [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr window, IntPtr hdc, uint flags);
}
'@
# Per-monitor aware, so the client rectangle is in the screen's pixels and the picture is not scaled.
[Shot]::SetProcessDpiAwarenessContext([IntPtr]::new(-4)) | Out-Null
# PW_CLIENTONLY | PW_RENDERFULLCONTENT: the inside of the window, as its renderer drew it.
$clientOnlyFullContent = 3

cargo build --locked -p saseon-gallery
# Absolute: .NET resolves a relative path from the process's directory, not PowerShell's.
$out = Join-Path $PWD.Path 'target\shots'
New-Item -ItemType Directory -Force $out | Out-Null
foreach ($look in 'light', 'dark') {
    $env:SASEON_APPEARANCE = $look
    $app = Start-Process -PassThru 'target\debug\saseon-gallery.exe'
    try {
        $deadline = (Get-Date).AddSeconds(30)
        while ($app.MainWindowHandle -eq 0 -and (Get-Date) -lt $deadline) {
            Start-Sleep -Milliseconds 250
            $app.Refresh()
        }
        Start-Sleep -Seconds 3
        $rect = New-Object Shot+Rect
        [Shot]::GetClientRect($app.MainWindowHandle, [ref]$rect) | Out-Null
        $picture = New-Object System.Drawing.Bitmap ($rect.Right - $rect.Left), ($rect.Bottom - $rect.Top)
        $graphics = [System.Drawing.Graphics]::FromImage($picture)
        $hdc = $graphics.GetHdc()
        [Shot]::PrintWindow($app.MainWindowHandle, $hdc, $clientOnlyFullContent) | Out-Null
        $graphics.ReleaseHdc($hdc)
        $picture.Save((Join-Path $out "windows-$look.png"), [System.Drawing.Imaging.ImageFormat]::Png)
        $graphics.Dispose()
        $picture.Dispose()
    } finally {
        Stop-Process -Id $app.Id
    }
}
