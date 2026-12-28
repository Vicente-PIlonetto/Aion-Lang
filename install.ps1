# Installs the Isimud compiler for the current user, on Windows.
#
#   .\install.ps1              install or update, and add it to PATH
#   .\install.ps1 -Source      build it from the source on GitHub, which needs Rust
#   .\install.ps1 -NoPath      leave PATH alone
#   .\install.ps1 -Uninstall   remove it, and the PATH entry
#
# In a copy of the repository it builds that. Anywhere else, as after `irm ... | iex`, it gets the
# newest release. ISIMUD_HOME chooses the folder. It is .isimud in your user folder by default.
param([switch]$Source, [switch]$NoPath, [switch]$Uninstall)
$ErrorActionPreference = "Stop"

$repository = "https://github.com/Vicente-PIlonetto/Isimud"
# Another place with releases, for the tests.
$releases = if ($env:ISIMUD_RELEASES) { $env:ISIMUD_RELEASES } else { "$repository/releases/latest/download" }
$isimudHome = if ($env:ISIMUD_HOME) { $env:ISIMUD_HOME } else { Join-Path $HOME ".isimud" }
$isimudHome = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($isimudHome)
$bin = Join-Path $isimudHome "bin"
$isimud = Join-Path $bin "isimud.exe"

# Until version 0.9 the language was called AION. Isimud takes its place.
$oldHome = if ($env:AION_HOME) { $env:AION_HOME } else { Join-Path $HOME ".aion" }
$oldBin = Join-Path $oldHome "bin"

# Puts the folder at the start of the user's PATH, or takes it out.
function Set-UserPath([bool]$Include) {
    # Read from the registry, as other functions replace %NAME% by its value.
    $key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey("Environment", $true)
    try {
        $keep = [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames
        $old = [string]$key.GetValue("Path", "", $keep)
        $entries = @($old -split ";" | Where-Object { $_ -and $_ -ne $bin -and -not ($removedOld -and $_ -eq $oldBin) })
        if ($Include) { $entries = @($bin) + $entries }
        $new = $entries -join ";"
        if ($new -eq $old) { return }
        $key.SetValue("Path", $new, [Microsoft.Win32.RegistryValueKind]::ExpandString)
    } finally {
        $key.Close()
    }
    # Changing any variable this way tells running programs to look again.
    [Environment]::SetEnvironmentVariable("ISIMUD_INSTALLER", "1", "User")
    [Environment]::SetEnvironmentVariable("ISIMUD_INSTALLER", $null, "User")
}

# Windows does not let a program that runs be replaced, such as the one that an editor talks to,
# but lets it be renamed. Returns the new path, or nothing if there is no program yet.
function Move-Aside {
    if (-not (Test-Path -LiteralPath $isimud)) { return }
    foreach ($number in @("") + 1..99) {
        $old = Join-Path $bin "isimud.old$number.exe"
        if (Test-Path -LiteralPath $old) { Remove-Item -LiteralPath $old -ErrorAction SilentlyContinue }
        if (-not (Test-Path -LiteralPath $old)) {
            Move-Item -LiteralPath $isimud -Destination $old
            return $old
        }
    }
    throw "Close the editors and programs that use Isimud, then run this again."
}

# Removes AION and returns whether an installer had put it there. The graphical installer updates its
# own folder.
function Remove-Old {
    $program = Join-Path $oldBin "aion.exe"
    if ($oldHome -eq $isimudHome -or -not (Test-Path -LiteralPath $program)) { return $false }
    if (Test-Path -LiteralPath (Join-Path $oldHome "unins000.exe")) { return $false }
    $marks = @("release.txt", ".crates.toml", ".crates2.json") | ForEach-Object { Join-Path $oldHome $_ }
    if (-not ($marks | Where-Object { Test-Path -LiteralPath $_ })) { return $false }
    $programs = @(Get-ChildItem -Path $oldBin -Filter "*.exe" | Where-Object { $_.Name -match "^(aion|isimud)(\.old\d*)?\.exe$" } | ForEach-Object { $_.FullName })
    # One that an editor still talks to stays.
    foreach ($file in $programs + $marks) { Remove-Item -LiteralPath $file -ErrorAction SilentlyContinue }
    foreach ($folder in $oldBin, $oldHome) {
        if ((Test-Path -LiteralPath $folder) -and -not (Get-ChildItem -LiteralPath $folder -Force)) {
            Remove-Item -LiteralPath $folder
        }
    }
    Write-Host "Removed AION from $oldHome, as this is its new version."
    return $true
}

# Whether there is a clang where Isimud looks for it.
function Test-Clang {
    if ($env:ISIMUD_CLANG) { return [bool](Get-Command $env:ISIMUD_CLANG -ErrorAction SilentlyContinue) }
    if (Get-Command clang -ErrorAction SilentlyContinue) { return $true }
    return Test-Path -LiteralPath (Join-Path $env:ProgramFiles "LLVM\bin\clang.exe")
}

if ($Uninstall) {
    if (Test-Path -LiteralPath (Join-Path $isimudHome "unins000.exe")) {
        throw "Isimud was installed with isimud-setup.exe. Remove it in the settings of Windows, under Apps."
    }
    $old = @(Get-ChildItem -Path $bin -Filter "isimud.old*.exe" -ErrorAction SilentlyContinue | ForEach-Object { $_.FullName })
    foreach ($file in @($isimud) + $old + @((Join-Path $isimudHome "release.txt"), (Join-Path $isimudHome ".crates.toml"), (Join-Path $isimudHome ".crates2.json"))) {
        if (Test-Path -LiteralPath $file) { Remove-Item -LiteralPath $file }
    }
    # These stay if they hold anything else.
    foreach ($folder in $bin, $isimudHome) {
        if ((Test-Path -LiteralPath $folder) -and -not (Get-ChildItem -LiteralPath $folder -Force)) {
            Remove-Item -LiteralPath $folder
        }
    }
    Set-UserPath $false
    Write-Host "Removed Isimud from $isimudHome and from PATH."
    return
}

if ($isimudHome.Contains(";")) { throw "ISIMUD_HOME cannot contain semicolons." }
$hasSource = $PSScriptRoot -and (Test-Path -LiteralPath (Join-Path $PSScriptRoot "crates\isimud-cli\Cargo.toml"))
if ($hasSource -or $Source) {
    if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
        throw "Rust is needed to build Isimud. Get it from https://rustup.rs, then run this again in a new terminal."
    }
    $aside = Move-Aside
    if ($hasSource) {
        # Inside the folder, so that its choice of Rust version applies.
        Push-Location -LiteralPath $PSScriptRoot
        try {
            cargo install --locked --force --path crates/isimud-cli --root $isimudHome
        } finally {
            Pop-Location
        }
    } else {
        cargo install --locked --force --git $repository --root $isimudHome isimud-cli
    }
    if ($LASTEXITCODE -ne 0) {
        if ($aside -and -not (Test-Path -LiteralPath $isimud)) { Move-Item -LiteralPath $aside -Destination $isimud }
        throw "cargo could not build Isimud."
    }
    Remove-Item -LiteralPath (Join-Path $isimudHome "release.txt") -ErrorAction SilentlyContinue
} else {
    if (-not [Environment]::Is64BitOperatingSystem) { throw "Isimud needs a 64-bit Windows." }
    $new = Join-Path $isimudHome "new-$PID"
    New-Item -ItemType Directory -Force $new, $bin | Out-Null
    try {
        Write-Host "Downloading Isimud from $releases"
        $archive = Join-Path $new "isimud.zip"
        # Both come with Windows. Another tar in PATH may not read zip files.
        & "$env:SystemRoot\System32\curl.exe" --proto "=https,file" --fail --silent --show-error --location --output $archive "$releases/isimud-windows-x86_64.zip"
        if ($LASTEXITCODE -ne 0) { throw "The release could not be downloaded. To build Isimud from the source, use -Source." }
        & "$env:SystemRoot\System32\tar.exe" -xf $archive -C $new
        if ($LASTEXITCODE -ne 0) { throw "The release could not be unpacked." }
        $unpacked = Join-Path $new "isimud\bin\isimud.exe"
        $version = & $unpacked --version
        if ($LASTEXITCODE -ne 0) { throw "The release does not run on this system." }
        $aside = Move-Aside
        Move-Item -LiteralPath $unpacked -Destination $isimud
        # `isimud update` looks for this.
        Set-Content -LiteralPath (Join-Path $isimudHome "release.txt") -Value ($version -replace "^isimud ") -Encoding ascii
        Remove-Item -Path (Join-Path $isimudHome ".crates.toml"), (Join-Path $isimudHome ".crates2.json") -ErrorAction SilentlyContinue
    } finally {
        Remove-Item -LiteralPath $new -Recurse -Force -ErrorAction SilentlyContinue
        # These stay if they hold anything.
        foreach ($folder in $bin, $isimudHome) {
            if (-not (Get-ChildItem -LiteralPath $folder -Force)) { Remove-Item -LiteralPath $folder }
        }
    }
}
if ($aside) { Remove-Item -LiteralPath $aside -ErrorAction SilentlyContinue }

$version = & $isimud --version
Write-Host ""
# The two faces and the first commands, for someone who looks.
if (-not [Console]::IsOutputRedirected) { & $isimud }
Write-Host "Installed $version in $bin."
$removedOld = Remove-Old
if ($NoPath) {
    Write-Host "Run it as $isimud, or add that folder to PATH."
} else {
    Set-UserPath $true
    Write-Host "Added it to PATH. Open a new terminal, then try: isimud --version"
}
if (-not (Test-Clang)) {
    Write-Host "Isimud also needs clang to compile programs. Run: winget install LLVM.LLVM"
}
