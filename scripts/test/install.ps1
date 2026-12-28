# Installs Isimud into a temporary folder and removes it again. It changes the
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

$env:ISIMUD_HOME = Join-Path ([IO.Path]::GetTempPath()) "isimud test $PID"
$bin = Join-Path $env:ISIMUD_HOME "bin"
$key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey("Environment", $true)
$original = Get-RawPath
$start = "%USERPROFILE%\kept;C:\also kept"
$key.SetValue("Path", $start, [Microsoft.Win32.RegistryValueKind]::ExpandString)
try {
    ./install.ps1 -NoPath
    Assert ((Get-RawPath) -eq $start) "-NoPath must not change PATH"
    ./install.ps1

    # An editor keeps the language server running, also while there is a new version.
    $info = New-Object System.Diagnostics.ProcessStartInfo (Join-Path $bin "isimud.exe"), "lsp"
    $info.UseShellExecute = $false
    $info.RedirectStandardInput = $true
    $server = [System.Diagnostics.Process]::Start($info)
    ./install.ps1
    Assert (-not $server.HasExited) "the server must go on"
    Assert ((Get-RawPath) -eq "$bin;$start") "PATH must gain one entry and keep the rest"

    $output = & (Join-Path $bin "isimud.exe") run examples/hello.imud
    Assert ($output -eq "Hello, Isimud!") "the installed isimud must work"

    # Updates from a repository made of the current commit.
    $source = Join-Path ([IO.Path]::GetTempPath()) "isimud-source-$PID"
    New-Item -ItemType Directory $source | Out-Null
    git archive -o "$source.tar" HEAD
    tar -xf "$source.tar" -C $source
    git -C $source init -q -b main
    git -C $source -c core.autocrlf=false -c core.safecrlf=false add .
    git -C $source -c user.name=test -c user.email=test@example.com commit -qm test
    $env:ISIMUD_UPDATE_REPOSITORY = "file:///" + $source.Replace("\", "/")
    $isimud = Join-Path $bin "isimud.exe"
    Assert ("$(& $isimud update --check)" -like "*newer isimud*") "it must find the new version"
    & $isimud update
    Assert ($LASTEXITCODE -eq 0) "it must update"
    Assert ("$(& $isimud update)" -like "*up to date*") "it must know that it is up to date"
    Assert ("$(& $isimud run examples/hello.imud)" -eq "Hello, Isimud!") "the new isimud must work"

    Assert (-not $server.HasExited) "the server must go on after the update"
    $server.StandardInput.Close()
    $server.WaitForExit()

    ./install.ps1 -Uninstall
    Assert ((Get-RawPath) -eq $start) "uninstalling must restore PATH"
    Assert (-not (Test-Path -LiteralPath $env:ISIMUD_HOME)) "uninstalling must remove the folder"
} finally {
    $key.SetValue("Path", $original, [Microsoft.Win32.RegistryValueKind]::ExpandString)
}
Write-Host "The installer works."
