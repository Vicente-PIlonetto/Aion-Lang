# Types into a real Windows console and checks what `read_line` gives a program.
# Needs a debug build. Works in Windows PowerShell 5.1 and later.

$ErrorActionPreference = 'Stop'
$root = Split-Path (Split-Path $PSScriptRoot)
$isimud = Join-Path $root 'target\debug\isimud.exe'
$folder = Join-Path ([IO.Path]::GetTempPath()) "isimud-console-$PID"
New-Item -ItemType Directory $folder | Out-Null

$program = @'
import std.io
lines = [io.read_line(), io.read_line()]
try: lines.append(io.read_line())
except error: lines.append(error)
io.write_file("read.txt", "{lines}")
'@
[IO.File]::WriteAllText((Join-Path $folder 'read.imud'), $program)

# Puts keys in the input of its console, as if they were typed, and starts the program.
$inside = @'
param($Folder)
Set-Location $Folder
try {
    Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class Keys {
    [StructLayout(LayoutKind.Explicit, Size = 20, CharSet = CharSet.Unicode)]
    public struct Record {
        [FieldOffset(0)] public short Type;
        [FieldOffset(4)] public int Down;
        [FieldOffset(8)] public short Repeat;
        [FieldOffset(10)] public short Key;
        [FieldOffset(14)] public char Character;
    }
    [DllImport("kernel32.dll")] static extern IntPtr GetStdHandle(int which);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern bool WriteConsoleInputW(IntPtr input, Record[] records, int count, out int written);
    public static void Type(string text) {
        var records = new Record[text.Length];
        for (int i = 0; i < text.Length; i++) {
            records[i] = new Record { Type = 1, Down = 1, Repeat = 1, Character = text[i] };
            if (text[i] == '\r') records[i].Key = 13;
        }
        int written;
        if (!WriteConsoleInputW(GetStdHandle(-10), records, records.Length, out written)
            || written != records.Length) throw new Exception("cannot type");
    }
}
"@
    $letters = 'a' + [char]0xE7 + [char]0xE3 + 'o ' + [char]0x65E5 + [char]0xD83E + [char]0xDD80
    [Keys]::Type("$letters`rtwo`r" + [char]26 + "`r")
    & .\read.exe
    if ($LASTEXITCODE -ne 0) { throw "the program ended with $LASTEXITCODE" }
} catch {
    [IO.File]::WriteAllText((Join-Path $Folder 'read.txt'), "failed: $_")
}
'@
$script = Join-Path $folder 'inside.ps1'
[IO.File]::WriteAllText($script, $inside)

try {
    & $isimud build (Join-Path $folder 'read.imud') -o (Join-Path $folder 'read.exe')
    if ($LASTEXITCODE -ne 0) { throw 'the program was not built' }
    $arguments = "-NoProfile -ExecutionPolicy Bypass -File `"$script`" -Folder `"$folder`""
    $process = Start-Process conhost.exe "powershell.exe $arguments" -PassThru
    if (-not $process.WaitForExit(60000)) { $process.Kill(); throw 'the console did not end' }
    $read = [IO.File]::ReadAllText((Join-Path $folder 'read.txt'))
    $letters = 'a' + [char]0xE7 + [char]0xE3 + 'o ' + [char]0x65E5 + [char]0xD83E + [char]0xDD80
    $wanted = "[`"$letters`", `"two`", `"there is no more input`"]"
    if ($read -cne $wanted) { throw "read $read instead of $wanted" }
    Write-Output 'The console is read well'
} finally {
    Remove-Item -Recurse -Force $folder
}
