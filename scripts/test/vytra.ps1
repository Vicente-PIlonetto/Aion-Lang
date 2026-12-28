# Opens a window of `std.vytra` and presses keys in it, as `vytra.sh` does on Linux.
# Needs a debug build and WebView2. The window must be able to get the keys, so nothing else can use
# the screen meanwhile. If ISIMUD_TEST_PICTURES names a folder, it gets
# pictures of the screen.

$ErrorActionPreference = 'Stop'
$root = Split-Path (Split-Path $PSScriptRoot)
$isimud = Join-Path $root 'target\debug\isimud.exe'
$folder = Join-Path ([IO.Path]::GetTempPath()) "isimud-window-$PID"
New-Item -ItemType Directory $folder | Out-Null
$program = Join-Path $folder 'isimud-window-test.exe'
$output = Join-Path $folder 'output.txt'
$errors = Join-Path $folder 'errors.txt'

Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class Window {
    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    public static extern IntPtr FindWindowW(string kind, string title);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr window);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr window);
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
}
'@

# The program still writes to them.
function Get-Lines($path) {
    $file = [IO.File]::Open($path, 'Open', 'Read', 'ReadWrite')
    try { return ([IO.StreamReader]::new($file).ReadToEnd() -split "`r?`n") } finally { $file.Close() }
}

function Stop-Test($reason) {
    Save-Picture 'failed'
    throw "$reason`n$((Get-Lines $output) -join "`n")`n$((Get-Lines $errors) -join "`n")"
}

function Save-Picture($name) {
    if ($env:ISIMUD_TEST_PICTURES) {
        $size = [Windows.Forms.Screen]::PrimaryScreen.Bounds
        $picture = New-Object Drawing.Bitmap $size.Width, $size.Height
        [Drawing.Graphics]::FromImage($picture).CopyFromScreen($size.Location, [Drawing.Point]::Empty, $size.Size)
        $picture.Save((Join-Path $env:ISIMUD_TEST_PICTURES "$name.png"))
    }
}

function Wait-Line($line) {
    foreach ($i in 1..150) {
        if ((Get-Lines $output) -ccontains $line) { return }
        Start-Sleep -Milliseconds 100
    }
    Stop-Test "the program did not write ``$line``"
}

function Open-Window {
    foreach ($i in 1..300) {
        $window = [Window]::FindWindowW('IsimudVytra', 'Isimud test')
        if ($window -ne [IntPtr]::Zero -and [Window]::IsWindowVisible($window)) {
            [void][Window]::SetForegroundWindow($window)
            Start-Sleep -Milliseconds 700
            if ([Window]::GetForegroundWindow() -ne $window) { Stop-Test 'the window does not get the keys' }
            return
        }
        if ($process.HasExited) { break }
        Start-Sleep -Milliseconds 100
    }
    Stop-Test 'there is no window'
}

# The first dialog of a computer can take long to be ready.
function Wait-Dialog {
    $window = [Window]::FindWindowW('IsimudVytra', 'Isimud test')
    foreach ($i in 1..300) {
        $active = [Window]::GetForegroundWindow()
        if ($active -ne [IntPtr]::Zero -and $active -ne $window) {
            Start-Sleep -Seconds 4
            return
        }
        Start-Sleep -Milliseconds 100
    }
    Stop-Test 'there is no dialog'
}

function Send-Keys($keys) {
    [Windows.Forms.SendKeys]::SendWait($keys)
    Start-Sleep -Milliseconds 200
}

$process = $null
try {
    & $isimud build (Join-Path $PSScriptRoot 'window.izu') -o $program
    if ($LASTEXITCODE -ne 0) { throw 'the program was not built' }
    $process = Start-Process $program -PassThru -NoNewWindow -RedirectStandardOutput $output -RedirectStandardError $errors
    # Without this, PowerShell forgets the exit code.
    [void]$process.Handle

    # A window with every component, by the keyboard: past the parts of the sidebar, to the tabs.
    Open-Window
    Send-Keys '{TAB}{TAB}{TAB}{RIGHT}'
    Wait-Line 'tab 1'
    Send-Keys '{TAB} '
    Wait-Line 'loud true'
    # Past the choice. The view changes with the work of a thread.
    Send-Keys '{TAB}{TAB} '
    Wait-Line 'started'
    Wait-Line 'worked'
    # What is behind a question gets no keys, and the focus comes back to where it was.
    Send-Keys '{TAB} '
    Wait-Line 'asking'
    Send-Keys ' '
    Wait-Line 'yes'
    Send-Keys '{ESC}'
    Wait-Line 'gave up'
    Send-Keys '{TAB}{TAB} '
    Wait-Line 'item'
    # The toast goes away by itself.
    Wait-Line 'heard'
    $text = Join-Path $folder 'pick.txt'
    [IO.File]::WriteAllText($text, 'text')
    Send-Keys '+{TAB} '
    Wait-Dialog
    # Its line for the name has the focus.
    Send-Keys ($text -replace '([+^%~(){}\[\]])', '{$1}')
    # It may offer names below the line, which take the first Enter.
    Start-Sleep -Seconds 1
    Save-Picture 'dialog'
    Send-Keys '{ENTER}'
    Wait-Line "picked $text"
    Save-Picture 'parts'
    Send-Keys '%{F4}'
    Wait-Line 'closed parts'

    Open-Window
    Send-Keys '{TAB}'
    Send-Keys 'ana "x" \ <b>'
    Send-Keys '{ENTER}'
    Wait-Line 'name ANA "X" \ <B>'
    # F5 must not load the page again, which would lose what it shows.
    Send-Keys '{F5}'
    # The button that is off is skipped. Each of two quick presses counts.
    Send-Keys '{TAB}'
    Send-Keys '  '
    Wait-Line 'count 2'
    Send-Keys '%{F4}'
    Wait-Line 'closed 1.5'

    # A second window, whose program ends with the error of an action.
    Open-Window
    Send-Keys '{TAB}'
    Send-Keys '{TAB}'
    Send-Keys '     '
    Wait-Line 'count 5'
    if (-not $process.WaitForExit(20000)) { Stop-Test 'the program did not end' }
    if ($process.ExitCode -ne 101) { Stop-Test "an error must end the program with 101, and not $($process.ExitCode)" }
    if (-not ((Get-Lines $errors) -match 'too many')) { Stop-Test 'the error is not shown' }
    if ((Get-Lines $output) -match '^(other|off)') { Stop-Test 'the keys went to another element' }
    Write-Output 'The windows are fine'
} finally {
    if ($process -and -not $process.HasExited) { $process.Kill(); $process.WaitForExit() }
    Start-Sleep -Milliseconds 500
    Remove-Item -Recurse -Force $folder -ErrorAction SilentlyContinue
    $files = Join-Path $env:LOCALAPPDATA 'isimud-window-test.exe.WebView2'
    Remove-Item -Recurse -Force $files -ErrorAction SilentlyContinue
}
