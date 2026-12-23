# Installs AION into a temporary folder and removes it again. It changes the
# PATH of the user while it runs, so it is meant for CI.
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "../..")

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

    # An editor keeps the language server running, also while there is a new version.
    $info = New-Object System.Diagnostics.ProcessStartInfo (Join-Path $bin "aion.exe"), "lsp"
    $info.UseShellExecute = $false
    $info.RedirectStandardInput = $true
    $server = [System.Diagnostics.Process]::Start($info)
    ./install.ps1
    Assert (-not $server.HasExited) "the server must go on"
    Assert ((Get-RawPath) -eq "$bin;$start") "PATH must gain one entry and keep the rest"

    $output = & (Join-Path $bin "aion.exe") run examples/hello.aion
    Assert ($output -eq "Hello, AION!") "the installed aion must work"

    # Updates from a repository made of the current commit.
    $source = Join-Path ([IO.Path]::GetTempPath()) "aion-source-$PID"
    New-Item -ItemType Directory $source | Out-Null
    git archive -o "$source.tar" HEAD
    tar -xf "$source.tar" -C $source
    git -C $source init -q -b main
    git -C $source -c core.autocrlf=false -c core.safecrlf=false add .
    git -C $source -c user.name=test -c user.email=test@example.com commit -qm test
    $env:AION_UPDATE_REPOSITORY = "file:///" + $source.Replace("\", "/")
    $aion = Join-Path $bin "aion.exe"
    Assert ("$(& $aion update --check)" -like "*newer aion*") "it must find the new version"
    & $aion update
    Assert ($LASTEXITCODE -eq 0) "it must update"
    Assert ("$(& $aion update)" -like "*up to date*") "it must know that it is up to date"
    Assert ("$(& $aion run examples/hello.aion)" -eq "Hello, AION!") "the new aion must work"

    Assert (-not $server.HasExited) "the server must go on after the update"
    $server.StandardInput.Close()
    $server.WaitForExit()

    ./install.ps1 -Uninstall
    Assert ((Get-RawPath) -eq $start) "uninstalling must restore PATH"
    Assert (-not (Test-Path -LiteralPath $env:AION_HOME)) "uninstalling must remove the folder"
} finally {
    $key.SetValue("Path", $original, [Microsoft.Win32.RegistryValueKind]::ExpandString)
}
Write-Host "The installer works."
