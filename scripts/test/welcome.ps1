# Runs `isimud` in a real Windows console and reads what the console shows.
# Needs a debug build. Works in Windows PowerShell 5.1 and later.

$ErrorActionPreference = 'Stop'
$root = Split-Path (Split-Path $PSScriptRoot)
$isimud = Join-Path $root 'target\debug\isimud.exe'
$folder = Join-Path ([IO.Path]::GetTempPath()) "isimud-welcome-$PID"
New-Item -ItemType Directory $folder | Out-Null

# The console of a CI job is a pipe, so this part runs in a window of its own. `cmd` starts
# `isimud`, and leaves the console as a user would have it.
$inside = @'
param($Isimud, $Columns, $Out, $NoColor)
try {
    if ($NoColor) { $env:NO_COLOR = '1' }
    cmd /d /c "mode con cols=$Columns lines=60"
    Clear-Host
    & $Isimud
    if ($LASTEXITCODE -ne 0) { throw "isimud ended with $LASTEXITCODE" }
    $ui = $Host.UI.RawUI
    $area = New-Object System.Management.Automation.Host.Rectangle 0, 0, ($Columns - 1), 40
    $cells = $ui.GetBufferContents($area)
    $rows = foreach ($y in 0..40) {
        (-join (0..($Columns - 1) | ForEach-Object { $cells[$y, $_].Character })).TrimEnd()
    }
    $colors = @($cells | ForEach-Object { $_.ForegroundColor } | Sort-Object -Unique).Count
    [IO.File]::WriteAllLines($Out, @("colors $colors") + $rows)
} catch {
    [IO.File]::WriteAllText($Out, "failed: $_")
}
'@
$script = Join-Path $folder 'inside.ps1'
[IO.File]::WriteAllText($script, $inside)

function Test-Console($columns, $art, $noColor) {
    $out = Join-Path $folder "$art-$noColor.txt"
    $arguments = "-NoProfile -ExecutionPolicy Bypass -File `"$script`" -Isimud `"$isimud`" -Columns $columns -Out `"$out`""
    if ($noColor) { $arguments += ' -NoColor 1' }
    $process = Start-Process conhost.exe "powershell.exe $arguments" -PassThru
    if (-not $process.WaitForExit(60000)) { $process.Kill(); throw 'the console did not end' }
    $shown = [IO.File]::ReadAllLines($out)
    $text = $shown -join "`n"
    $rows = [IO.File]::ReadAllLines((Join-Path $root "assets\branding\terminal\$art.txt"))
    foreach ($row in $rows) {
        if (-not $text.Contains($row)) { throw "$columns columns: no $art in:`n$text" }
    }
    if ($text.Contains([string][char]27) -or $text.Contains('[38;2')) { throw "shows color codes:`n$text" }
    $hasColors = $shown[0] -ne 'colors 1'
    if ($hasColors -eq [bool]$noColor) { throw "NO_COLOR is '$noColor', but $($shown[0])" }
}

try {
    Test-Console 120 'full-blocks' $false
    Test-Console 80 'compact-blocks' $false
    Test-Console 80 'compact-blocks' $true
    Write-Output 'The welcome screen is fine'
} finally {
    Remove-Item -Recurse -Force $folder
}
