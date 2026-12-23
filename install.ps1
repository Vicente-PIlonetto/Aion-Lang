# Installs the AION compiler for the current user, on Windows.
#
#   .\install.ps1              install or update, and add it to PATH
#   .\install.ps1 -NoPath      leave PATH alone
#   .\install.ps1 -Uninstall   remove it, and the PATH entry
#
# AION_HOME chooses the folder. It is .aion in your user folder by default.
param([switch]$NoPath, [switch]$Uninstall)
$ErrorActionPreference = "Stop"

$repository = "https://github.com/Vicente-PIlonetto/Aion-Lang"
$aionHome = if ($env:AION_HOME) { $env:AION_HOME } else { Join-Path $HOME ".aion" }
$aionHome = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($aionHome)
$bin = Join-Path $aionHome "bin"
$aion = Join-Path $bin "aion.exe"

# Puts the folder at the start of the user's PATH, or takes it out.
function Set-UserPath([bool]$Include) {
    # Read from the registry, as other functions replace %NAME% by its value.
    $key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey("Environment", $true)
    try {
        $keep = [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames
        $old = [string]$key.GetValue("Path", "", $keep)
        $entries = @($old -split ";" | Where-Object { $_ -and $_ -ne $bin })
        if ($Include) { $entries = @($bin) + $entries }
        $new = $entries -join ";"
        if ($new -eq $old) { return }
        $key.SetValue("Path", $new, [Microsoft.Win32.RegistryValueKind]::ExpandString)
    } finally {
        $key.Close()
    }
    # Changing any variable this way tells running programs to look again.
    [Environment]::SetEnvironmentVariable("AION_INSTALLER", "1", "User")
    [Environment]::SetEnvironmentVariable("AION_INSTALLER", $null, "User")
}

# Windows does not let a program that runs be replaced, such as the one that an editor talks to,
# but lets it be renamed. Returns the new path, or nothing if there is no program yet.
function Move-Aside {
    if (-not (Test-Path -LiteralPath $aion)) { return }
    foreach ($number in @("") + 1..99) {
        $old = Join-Path $bin "aion.old$number.exe"
        if (Test-Path -LiteralPath $old) { Remove-Item -LiteralPath $old -ErrorAction SilentlyContinue }
        if (-not (Test-Path -LiteralPath $old)) {
            Move-Item -LiteralPath $aion -Destination $old
            return $old
        }
    }
    throw "Close the editors and programs that use AION, then run this again."
}

if ($Uninstall) {
    $old = @(Get-ChildItem -Path $bin -Filter "aion.old*.exe" -ErrorAction SilentlyContinue | ForEach-Object { $_.FullName })
    foreach ($file in @($aion) + $old + @((Join-Path $aionHome ".crates.toml"), (Join-Path $aionHome ".crates2.json"))) {
        if (Test-Path -LiteralPath $file) { Remove-Item -LiteralPath $file }
    }
    # These stay if they hold anything else.
    foreach ($folder in $bin, $aionHome) {
        if ((Test-Path -LiteralPath $folder) -and -not (Get-ChildItem -LiteralPath $folder -Force)) {
            Remove-Item -LiteralPath $folder
        }
    }
    Set-UserPath $false
    Write-Host "Removed AION from $aionHome and from PATH."
    return
}

if ($aionHome.Contains(";")) { throw "AION_HOME cannot contain semicolons." }
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    throw "Rust is needed to build AION. Get it from https://rustup.rs, then run this again in a new terminal."
}
$clang = if ($env:AION_CLANG) { $env:AION_CLANG } else { "clang" }
if (-not (Get-Command $clang -ErrorAction SilentlyContinue)) {
    throw "clang is needed to compile AION programs. Run: winget install LLVM.LLVM. Then add C:\Program Files\LLVM\bin to PATH, or set AION_CLANG to the path of clang.exe."
}

$aside = Move-Aside
if ($PSScriptRoot -and (Test-Path -LiteralPath (Join-Path $PSScriptRoot "crates\aion-cli\Cargo.toml"))) {
    # Inside the folder, so that its choice of Rust version applies.
    Push-Location -LiteralPath $PSScriptRoot
    try {
        cargo install --locked --force --path crates/aion-cli --root $aionHome
    } finally {
        Pop-Location
    }
} else {
    cargo install --locked --force --git $repository --root $aionHome aion-cli
}
if ($LASTEXITCODE -ne 0) {
    if ($aside -and -not (Test-Path -LiteralPath $aion)) { Move-Item -LiteralPath $aside -Destination $aion }
    throw "cargo could not build AION."
}
if ($aside) { Remove-Item -LiteralPath $aside -ErrorAction SilentlyContinue }

$version = & $aion --version
Write-Host ""
Write-Host "Installed $version in $bin."
if ($NoPath) {
    Write-Host "Run it as $aion, or add that folder to PATH."
} else {
    Set-UserPath $true
    Write-Host "Added it to PATH. Open a new terminal, then try: aion --version"
}
