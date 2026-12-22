# Installs AION into a temporary folder and removes it again. It changes the
# PATH of the user while it runs, so it is meant for CI.
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..")

function Get-RawPath {
    $keep = [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames
    $key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey("Environment")
    [string]$key.GetValue("Path", "", $keep)
}
function Assert([bool]$Condition, [string]$Message) {
    if (-not $Condition) { throw "FAILED: $Message" }
}

$env:AION_HOME = Join-Path ([IO.Path]::GetTempPath()) "aion test $PID"
$bin = Join-Path $env:AION_HOME "bin"
$key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey("Environment", $true)
$original = Get-RawPath
$start = "%USERPROFILE%\kept;C:\also kept"
$key.SetValue("Path", $start, [Microsoft.Win32.RegistryValueKind]::ExpandString)
try {
    ./install.ps1 -NoPath
    Assert ((Get-RawPath) -eq $start) "-NoPath must not change PATH"
    ./install.ps1
    ./install.ps1
    Assert ((Get-RawPath) -eq "$bin;$start") "PATH must gain one entry and keep the rest"

    $output = & (Join-Path $bin "aion.exe") run examples/hello.aion
    Assert ($output -eq "Hello, AION!") "the installed aion must work"

    ./install.ps1 -Uninstall
    Assert ((Get-RawPath) -eq $start) "uninstalling must restore PATH"
    Assert (-not (Test-Path -LiteralPath $env:AION_HOME)) "uninstalling must remove the folder"
} finally {
    $key.SetValue("Path", $original, [Microsoft.Win32.RegistryValueKind]::ExpandString)
}
Write-Host "The installer works."
