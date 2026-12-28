; The graphical installer for Windows, made with Inno Setup 6.4 or newer:
;
;   cargo build --release --locked
;   iscc packaging\windows\isimud.iss
;
; This writes build\release\isimud-setup.exe. The installer needs no administrator, and uses the same
; folder as install.ps1, so either can update what the other installed.

#define Root SourcePath + "..\..\"
#ifndef Executable
  #define Executable Root + "target\release\isimud.exe"
#endif
#define Version ReadIni(Root + "Cargo.toml", "workspace.package", "version")
#if Version == ""
  #error Cargo.toml does not say the version
#endif
#define Site "https://vicente-pilonetto.github.io/Isimud"

[Setup]
AppId={{6C1B7B0E-5B0C-4E0B-9C57-3E2F0E6B7A41}
AppName=Isimud
AppVersion={#Version}
AppVerName=Isimud {#Version}
AppPublisher=Vicente PIlonetto
AppPublisherURL={#Site}
AppSupportURL=https://github.com/Vicente-PIlonetto/Isimud/issues
DefaultDirName={%USERPROFILE}\.isimud
DisableDirPage=no
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
ChangesEnvironment=yes
ChangesAssociations=yes
; An editor can keep the language server running. The old program is moved aside instead.
CloseApplications=no
LicenseFile={#Root}LICENSE-MIT
SetupIconFile={#Root}assets\branding\icons\windows\isimud.ico
UninstallDisplayIcon={app}\isimud.ico
WizardStyle=modern
WizardImageFile={#Root}assets\branding\installer\large.bmp
WizardSmallImageFile={#Root}assets\branding\installer\small.bmp
OutputDir={#Root}build\release
OutputBaseFilename=isimud-setup

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "pt"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"

[CustomMessages]
en.PathTask=Add the isimud command to PATH
pt.PathTask=Adicionar o comando isimud ao PATH
en.FilesTask=Show the icon of Isimud on .izu files
pt.FilesTask=Mostrar o ícone do Isimud nos arquivos .izu
en.NeededGroup=Isimud needs these to compile programs. Another window will open for each:
pt.NeededGroup=O Isimud precisa disto para compilar programas. Uma janela será aberta para cada um:
en.ClangTask=Install clang (LLVM)
pt.ClangTask=Instalar o clang (LLVM)
en.ToolsTask=Install the C++ tools of Visual Studio (several GB)
pt.ToolsTask=Instalar as ferramentas de C++ do Visual Studio (vários GB)
en.Installing=Installing what Isimud needs...
pt.Installing=Instalando o que o Isimud precisa...
en.FirstSteps=Open the first steps in the browser
pt.FirstSteps=Abrir os primeiros passos no navegador
en.InUse=Close the editors and programs that use Isimud, then try again.
pt.InUse=Feche os editores e programas que usam o Isimud e tente de novo.

[Tasks]
Name: "path"; Description: "{cm:PathTask}"
Name: "files"; Description: "{cm:FilesTask}"
Name: "clang"; Description: "{cm:ClangTask}"; GroupDescription: "{cm:NeededGroup}"; Check: NeedsClang
Name: "tools"; Description: "{cm:ToolsTask}"; GroupDescription: "{cm:NeededGroup}"; Check: NeedsTools

[Files]
Source: "{#Executable}"; DestDir: "{app}\bin"; DestName: "isimud.exe"; Flags: ignoreversion
Source: "{#Root}LICENSE-MIT"; DestDir: "{app}"
Source: "{#Root}LICENSE-APACHE"; DestDir: "{app}"
Source: "{#Root}assets\branding\icons\windows\isimud.ico"; DestDir: "{app}"
Source: "{#Root}assets\branding\icons\windows\isimud-file.ico"; DestDir: "{app}"

[InstallDelete]
; What cargo wrote for a compiler that was built here.
Type: files; Name: "{app}\.crates.toml"
Type: files; Name: "{app}\.crates2.json"
; Until version 0.9 the language was called AION, and an update stays in its folder.
Type: files; Name: "{app}\bin\aion*.exe"
Type: files; Name: "{app}\aion*.ico"

[Registry]
Root: HKCU; Subkey: "Software\Classes\AION.File"; Flags: deletekey
Root: HKCU; Subkey: "Software\Classes\.aion\OpenWithProgids"; ValueType: none; ValueName: "AION.File"; Flags: deletevalue
Root: HKCU; Subkey: "Software\Classes\.izu\OpenWithProgids"; ValueType: string; ValueName: "Isimud.File"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: files
Root: HKCU; Subkey: "Software\Classes\.izu"; ValueType: string; ValueData: "Isimud.File"; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: files
Root: HKCU; Subkey: "Software\Classes\Isimud.File"; ValueType: string; ValueData: "Isimud"; Flags: uninsdeletekey; Tasks: files
Root: HKCU; Subkey: "Software\Classes\Isimud.File\DefaultIcon"; ValueType: string; ValueData: "{app}\isimud-file.ico"; Tasks: files

[Run]
Filename: "{code:Winget}"; Parameters: "install --exact --id LLVM.LLVM"; StatusMsg: "{cm:Installing}"; Tasks: clang
Filename: "{code:Winget}"; Parameters: "install --exact --id Microsoft.VisualStudio.2022.BuildTools --override ""--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"""; StatusMsg: "{cm:Installing}"; Tasks: tools
Filename: "{#Site}/first-program.html"; Description: "{cm:FirstSteps}"; Flags: postinstall shellexec nowait skipifsilent unchecked

[UninstallDelete]
Type: files; Name: "{app}\release.txt"
Type: files; Name: "{app}\bin\isimud.old*.exe"
Type: dirifempty; Name: "{app}\bin"
Type: dirifempty; Name: "{app}"

[Code]
const
  Environment = 'Environment';

var
  Aside: String;

function Winget(Param: String): String;
begin
  Result := ExpandConstant('{localappdata}\Microsoft\WindowsApps\winget.exe');
end;

// Looks where the compiler does.
function NeedsClang: Boolean;
begin
  Result := FileExists(Winget('')) and (GetEnv('ISIMUD_CLANG') = '') and
    (FileSearch('clang.exe', GetEnv('PATH')) = '') and
    not FileExists(ExpandConstant('{commonpf64}\LLVM\bin\clang.exe'));
end;

// Clang takes the linker and the libraries of Windows from Visual Studio or its Build Tools.
function NeedsTools: Boolean;
var
  Finder: String;
  Output: TExecOutput;
  Code: Integer;
begin
  Result := FileExists(Winget(''));
  Finder := ExpandConstant('{commonpf32}\Microsoft Visual Studio\Installer\vswhere.exe');
  if Result and FileExists(Finder) then
    try
      if ExecAndCaptureOutput(Finder, '-products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath',
        '', SW_HIDE, ewWaitUntilTerminated, Code, Output) then
        Result := GetArrayLength(Output.StdOut) = 0;
    except
      Log(GetExceptionMessage);
    end;
end;

// Windows does not let a program that runs be replaced, but lets it be renamed.
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Current, Name: String;
  Number: Integer;
begin
  Current := ExpandConstant('{app}\bin\isimud.exe');
  if not FileExists(Current) then
    Exit;
  for Number := 0 to 99 do
  begin
    Name := ExpandConstant('{app}\bin\isimud.old') + IntToStr(Number) + '.exe';
    DeleteFile(Name);
    if not FileExists(Name) and RenameFile(Current, Name) then
    begin
      Aside := Name;
      Exit;
    end;
  end;
  Result := CustomMessage('InUse');
end;

// PATH without the folder of Isimud, and with it at the start if it is wanted.
function PathWith(Path, Folder: String; IsWanted: Boolean): String;
var
  Entry: String;
  Place: Integer;
begin
  Result := '';
  while Path <> '' do
  begin
    Place := Pos(';', Path);
    if Place = 0 then
      Place := Length(Path) + 1;
    Entry := Copy(Path, 1, Place - 1);
    Delete(Path, 1, Place);
    if (Entry <> '') and (CompareText(Entry, Folder) <> 0) then
    begin
      if Result <> '' then
        Result := Result + ';';
      Result := Result + Entry;
    end;
  end;
  if IsWanted then
  begin
    if Result <> '' then
      Result := ';' + Result;
    Result := Folder + Result;
  end;
end;

procedure SetPath(IsWanted: Boolean);
var
  Old, New: String;
begin
  if not RegQueryStringValue(HKCU, Environment, 'Path', Old) then
    Old := '';
  New := PathWith(Old, ExpandConstant('{app}\bin'), IsWanted);
  if New <> Old then
    if not RegWriteExpandStringValue(HKCU, Environment, 'Path', New) then
      Log('PATH could not be changed');
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssPostInstall then
  begin
    // `isimud update` looks for this.
    SaveStringToFile(ExpandConstant('{app}\release.txt'), '{#Version}' + #13#10, False);
    if WizardIsTaskSelected('path') then
      SetPath(True);
  end;
end;

procedure DeinitializeSetup;
begin
  if Aside = '' then
    Exit;
  // Goes back to its place if nothing took it. One that still runs is removed next time.
  if FileExists(ExtractFilePath(Aside) + 'isimud.exe') then
    DeleteFile(Aside)
  else
    RenameFile(Aside, ExtractFilePath(Aside) + 'isimud.exe');
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usUninstall then
    SetPath(False);
end;
