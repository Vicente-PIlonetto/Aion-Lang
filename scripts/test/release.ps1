# Installs a packed Isimud and `isimud-setup.exe` from build\release, updates them and removes them again.
# It changes the PATH of the user while it runs, so it is meant for CI.
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "../..")

$key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey("Environment", $true)
function Get-RawPath {
    [string]$key.GetValue("Path", "", [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames)
}
function Assert([bool]$Condition, [string]$Message) {
    if (-not $Condition) { throw "FAILED: $Message" }
}
function Get-Address([string]$Folder) { "file:///" + $Folder.Replace("\", "/").Replace(" ", "%20") }
# As an editor does, which keeps the language server running.
function Start-Server {
    $info = New-Object System.Diagnostics.ProcessStartInfo $isimud, "lsp"
    $info.UseShellExecute = $false
    $info.RedirectStandardInput = $true
    [System.Diagnostics.Process]::Start($info)
}
function Stop-Server($Server) {
    Assert (-not $Server.HasExited) "the server must go on"
    $Server.StandardInput.Close()
    $Server.WaitForExit()
}
function Invoke-Setup([string]$Program, [string[]]$Options) {
    $process = Start-Process $Program -ArgumentList (@("/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART") + $Options) -Wait -PassThru
    Assert ($process.ExitCode -eq 0) "$Program ended with $($process.ExitCode)"
}

$version = (Get-Content build/release/version.txt -Raw).Trim()
$temp = Join-Path ([IO.Path]::GetTempPath()) "isimud release $PID"
$env:ISIMUD_HOME = Join-Path $temp "home"
$isimud = Join-Path $env:ISIMUD_HOME "bin\isimud.exe"
$release = Get-Address (Join-Path (Get-Location) "build\release")

# A newer release. Its program is the same one, so that it does not have the version it should.
$newer = Join-Path $temp "newer"
New-Item -ItemType Directory $newer | Out-Null
Copy-Item build/release/isimud-windows-x86_64.zip $newer
Set-Content (Join-Path $newer "version.txt") "999.0.0"

$original = Get-RawPath
$start = "%USERPROFILE%\kept;C:\also kept"
$key.SetValue("Path", $start, [Microsoft.Win32.RegistryValueKind]::ExpandString)
try {
    # As with `irm ... | iex`, there is no source next to the script.
    $install = [scriptblock]::Create((Get-Content install.ps1 -Raw))
    $env:ISIMUD_RELEASES = Get-Address (Join-Path $temp "none")
    $message = try { & $install; "" } catch { "$_" }
    Assert ($message -like "*-Source*") "it must need a release, but said: $message"
    Assert (-not (Test-Path -LiteralPath $env:ISIMUD_HOME)) "a failed download must leave nothing"

    $env:ISIMUD_RELEASES = $release
    & $install
    $server = Start-Server
    & $install
    Assert ((Get-RawPath) -eq "$(Split-Path $isimud);$start") "PATH must gain one entry and keep the rest"
    Assert ("$(& $isimud --version)" -eq "isimud $version") "it must install the release"
    Assert ("$(& $isimud run examples/hello.imud)" -eq "Hello, Isimud!") "the installed isimud must work"
    Assert ("$(& $isimud update)" -like "*up to date*") "it must know that it is up to date"
    $env:ISIMUD_RELEASES = Get-Address $newer
    Assert ("$(& $isimud update --check)" -like "*newer isimud: 999.0.0*") "it must find the newer version"
    $ErrorActionPreference = "Continue"
    & $isimud update 2>$null
    $code = $LASTEXITCODE
    $ErrorActionPreference = "Stop"
    Assert ($code -ne 0) "it must need the version that it asked for"
    Assert ("$(& $isimud --version)" -eq "isimud $version") "another version must change nothing"

    # Clang is found where LLVM installs it.
    $path = $env:Path
    if (Test-Path "$env:ProgramFiles\LLVM\bin\clang.exe") {
        $env:Path = "$env:SystemRoot\System32"
        Assert ("$(& $isimud run examples/hello.imud)" -eq "Hello, Isimud!") "it must find clang on its own"
        $env:Path = $path
    } else { Write-Host "There is no LLVM in its usual folder, so this was not tested." }
    Stop-Server $server
    & $install -Uninstall
    Assert ((Get-RawPath) -eq $start) "uninstalling must restore PATH"
    Assert (-not (Test-Path -LiteralPath $env:ISIMUD_HOME)) "uninstalling must remove the folder"
    Write-Host "The release works."

    $setup = Join-Path (Get-Location) "build\release\isimud-setup.exe"
    $options = "/DIR=`"$env:ISIMUD_HOME`"", "/TASKS=`"path,files`""
    Invoke-Setup $setup $options
    $server = Start-Server
    Invoke-Setup $setup $options
    Assert ((Get-RawPath) -eq "$(Split-Path $isimud);$start") "isimud-setup.exe must add one entry to PATH"
    Assert ("$(& $isimud --version)" -eq "isimud $version") "isimud-setup.exe must install isimud"
    Assert ("$(& $isimud run examples/hello.imud)" -eq "Hello, Isimud!") "that isimud must work"
    Assert ("$(& $isimud update --check)" -like "*newer isimud*") "that isimud must find updates"
    $class = "HKCU:\Software\Classes\.imud"
    Assert ((Get-ItemProperty $class)."(default)" -eq "Isimud.File") ".imud files must have an icon"
    $message = try { & $install -Uninstall; "" } catch { "$_" }
    Assert ($message -like "*isimud-setup.exe*") "install.ps1 must leave this to Windows"
    Stop-Server $server
    Invoke-Setup (Join-Path $env:ISIMUD_HOME "unins000.exe") @()
    # The program that removes itself ends a moment later.
    foreach ($i in 1..40) { if (Test-Path -LiteralPath $env:ISIMUD_HOME) { Start-Sleep -Milliseconds 250 } }
    Assert (-not (Test-Path -LiteralPath $env:ISIMUD_HOME)) "it must remove the folder, but left: $(Get-ChildItem -Recurse -Name $env:ISIMUD_HOME -ErrorAction SilentlyContinue)"
    Assert ((Get-RawPath) -eq $start) "it must restore PATH"
    Assert (-not (Test-Path $class)) "it must remove the icon"
    Write-Host "The graphical installer works."
} finally {
    $key.SetValue("Path", $original, [Microsoft.Win32.RegistryValueKind]::ExpandString)
    $key.Close()
}
