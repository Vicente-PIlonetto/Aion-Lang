# Installs the AION compiler for the current user, on Windows.
#
#   .\install.ps1              install or update, and add it to PATH
#   .\install.ps1 -Source      build it from the source on GitHub, which needs Rust
#   .\install.ps1 -NoPath      leave PATH alone
#   .\install.ps1 -Uninstall   remove it, and the PATH entry
#
# In a copy of the repository it builds that. Anywhere else, as after `irm ... | iex`, it gets the
# newest release. AION_HOME chooses the folder. It is .aion in your user folder by default.
param([switch]$Source, [switch]$NoPath, [switch]$Uninstall)
$ErrorActionPreference = "Stop"

$repository = "https://github.com/Vicente-PIlonetto/Aion-Lang"
# Another place with releases, for the tests.
$releases = if ($env:AION_RELEASES) { $env:AION_RELEASES } else { "$repository/releases/latest/download" }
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

# Whether there is a clang where AION looks for it.
function Test-Clang {
    if ($env:AION_CLANG) { return [bool](Get-Command $env:AION_CLANG -ErrorAction SilentlyContinue) }
    if (Get-Command clang -ErrorAction SilentlyContinue) { return $true }
    return Test-Path -LiteralPath (Join-Path $env:ProgramFiles "LLVM\bin\clang.exe")
}

if ($Uninstall) {
    if (Test-Path -LiteralPath (Join-Path $aionHome "unins000.exe")) {
        throw "AION was installed with aion-setup.exe. Remove it in the settings of Windows, under Apps."
    }
    $old = @(Get-ChildItem -Path $bin -Filter "aion.old*.exe" -ErrorAction SilentlyContinue | ForEach-Object { $_.FullName })
    foreach ($file in @($aion) + $old + @((Join-Path $aionHome "release.txt"), (Join-Path $aionHome ".crates.toml"), (Join-Path $aionHome ".crates2.json"))) {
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
$hasSource = $PSScriptRoot -and (Test-Path -LiteralPath (Join-Path $PSScriptRoot "crates\aion-cli\Cargo.toml"))
if ($hasSource -or $Source) {
    if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
        throw "Rust is needed to build AION. Get it from https://rustup.rs, then run this again in a new terminal."
    }
    $aside = Move-Aside
    if ($hasSource) {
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
    Remove-Item -LiteralPath (Join-Path $aionHome "release.txt") -ErrorAction SilentlyContinue
} else {
    if (-not [Environment]::Is64BitOperatingSystem) { throw "AION needs a 64-bit Windows." }
    $new = Join-Path $aionHome "new-$PID"
    New-Item -ItemType Directory -Force $new, $bin | Out-Null
    try {
        Write-Host "Downloading AION from $releases"
        $archive = Join-Path $new "aion.zip"
        # Both come with Windows. Another tar in PATH may not read zip files.
        & "$env:SystemRoot\System32\curl.exe" --proto "=https,file" --fail --silent --show-error --location --output $archive "$releases/aion-windows-x86_64.zip"
        if ($LASTEXITCODE -ne 0) { throw "The release could not be downloaded. To build AION from the source, use -Source." }
        & "$env:SystemRoot\System32\tar.exe" -xf $archive -C $new
        if ($LASTEXITCODE -ne 0) { throw "The release could not be unpacked." }
        $unpacked = Join-Path $new "aion\bin\aion.exe"
        $version = & $unpacked --version
        if ($LASTEXITCODE -ne 0) { throw "The release does not run on this system." }
        $aside = Move-Aside
        Move-Item -LiteralPath $unpacked -Destination $aion
        # `aion update` looks for this.
        Set-Content -LiteralPath (Join-Path $aionHome "release.txt") -Value ($version -replace "^aion ") -Encoding ascii
        Remove-Item -Path (Join-Path $aionHome ".crates.toml"), (Join-Path $aionHome ".crates2.json") -ErrorAction SilentlyContinue
    } finally {
        Remove-Item -LiteralPath $new -Recurse -Force -ErrorAction SilentlyContinue
        # These stay if they hold anything.
        foreach ($folder in $bin, $aionHome) {
            if (-not (Get-ChildItem -LiteralPath $folder -Force)) { Remove-Item -LiteralPath $folder }
        }
    }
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
if (-not (Test-Clang)) {
    Write-Host "AION also needs clang to compile programs. Run: winget install LLVM.LLVM"
}
