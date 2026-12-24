# Installs a packed AION and `aion-setup.exe` from build\release, updates them and removes them again.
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
    $info = New-Object System.Diagnostics.ProcessStartInfo $aion, "lsp"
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
$temp = Join-Path ([IO.Path]::GetTempPath()) "aion release $PID"
$env:AION_HOME = Join-Path $temp "home"
$aion = Join-Path $env:AION_HOME "bin\aion.exe"
$release = Get-Address (Join-Path (Get-Location) "build\release")

# A newer release. Its program is the same one, so that it does not have the version it should.
$newer = Join-Path $temp "newer"
New-Item -ItemType Directory $newer | Out-Null
Copy-Item build/release/aion-windows-x86_64.zip $newer
Set-Content (Join-Path $newer "version.txt") "999.0.0"

$original = Get-RawPath
$start = "%USERPROFILE%\kept;C:\also kept"
$key.SetValue("Path", $start, [Microsoft.Win32.RegistryValueKind]::ExpandString)
try {
    # As with `irm ... | iex`, there is no source next to the script.
    $install = [scriptblock]::Create((Get-Content install.ps1 -Raw))
    $env:AION_RELEASES = Get-Address (Join-Path $temp "none")
    $message = try { & $install; "" } catch { "$_" }
    Assert ($message -like "*-Source*") "it must need a release, but said: $message"
    Assert (-not (Test-Path -LiteralPath $env:AION_HOME)) "a failed download must leave nothing"

    $env:AION_RELEASES = $release
    & $install
    $server = Start-Server
    & $install
    Assert ((Get-RawPath) -eq "$(Split-Path $aion);$start") "PATH must gain one entry and keep the rest"
    Assert ("$(& $aion --version)" -eq "aion $version") "it must install the release"
    Assert ("$(& $aion run examples/hello.aion)" -eq "Hello, AION!") "the installed aion must work"
    Assert ("$(& $aion update)" -like "*up to date*") "it must know that it is up to date"
    $env:AION_RELEASES = Get-Address $newer
    Assert ("$(& $aion update --check)" -like "*newer aion: 999.0.0*") "it must find the newer version"
    $ErrorActionPreference = "Continue"
    & $aion update 2>$null
    $code = $LASTEXITCODE
    $ErrorActionPreference = "Stop"
    Assert ($code -ne 0) "it must need the version that it asked for"
    Assert ("$(& $aion --version)" -eq "aion $version") "another version must change nothing"

    # Clang is found where LLVM installs it.
    $path = $env:Path
    if (Test-Path "$env:ProgramFiles\LLVM\bin\clang.exe") {
        $env:Path = "$env:SystemRoot\System32"
        Assert ("$(& $aion run examples/hello.aion)" -eq "Hello, AION!") "it must find clang on its own"
        $env:Path = $path
    } else { Write-Host "There is no LLVM in its usual folder, so this was not tested." }
    Stop-Server $server
    & $install -Uninstall
    Assert ((Get-RawPath) -eq $start) "uninstalling must restore PATH"
    Assert (-not (Test-Path -LiteralPath $env:AION_HOME)) "uninstalling must remove the folder"
    Write-Host "The release works."

    $setup = Join-Path (Get-Location) "build\release\aion-setup.exe"
    $options = "/DIR=`"$env:AION_HOME`"", "/TASKS=`"path,files`""
    Invoke-Setup $setup $options
    $server = Start-Server
    Invoke-Setup $setup $options
    Assert ((Get-RawPath) -eq "$(Split-Path $aion);$start") "aion-setup.exe must add one entry to PATH"
    Assert ("$(& $aion --version)" -eq "aion $version") "aion-setup.exe must install aion"
    Assert ("$(& $aion run examples/hello.aion)" -eq "Hello, AION!") "that aion must work"
    Assert ("$(& $aion update --check)" -like "*newer aion*") "that aion must find updates"
    $class = "HKCU:\Software\Classes\.aion"
    Assert ((Get-ItemProperty $class)."(default)" -eq "AION.File") ".aion files must have an icon"
    $message = try { & $install -Uninstall; "" } catch { "$_" }
    Assert ($message -like "*aion-setup.exe*") "install.ps1 must leave this to Windows"
    Stop-Server $server
    Invoke-Setup (Join-Path $env:AION_HOME "unins000.exe") @()
    # The program that removes itself ends a moment later.
    foreach ($i in 1..40) { if (Test-Path -LiteralPath $env:AION_HOME) { Start-Sleep -Milliseconds 250 } }
    Assert (-not (Test-Path -LiteralPath $env:AION_HOME)) "it must remove the folder, but left: $(Get-ChildItem -Recurse -Name $env:AION_HOME -ErrorAction SilentlyContinue)"
    Assert ((Get-RawPath) -eq $start) "it must restore PATH"
    Assert (-not (Test-Path $class)) "it must remove the icon"
    Write-Host "The graphical installer works."
} finally {
    $key.SetValue("Path", $original, [Microsoft.Win32.RegistryValueKind]::ExpandString)
    $key.Close()
}
