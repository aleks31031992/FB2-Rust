#define AppName "FB2 Rust Qt"
#define AppVersion "0.9.0"

[Setup]
AppId={{1F91AC2E-3F54-4F86-9B9F-4528A760C15D}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher=FB2 Rust
DefaultDirName={localappdata}\Programs\FB2 Rust Qt
DefaultGroupName=FB2 Rust Qt
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64
ArchitecturesInstallIn64BitMode=x64
OutputDir=.
OutputBaseFilename=FB2-Rust-Qt-Setup-Windows-x64
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
UninstallDisplayIcon={app}\fb2-rust-qt.exe
SetupLogging=yes
DefaultLanguage=russian

[Languages]
Name: "russian"; MessagesFile: "compiler:Languages\Russian.isl"

[Tasks]
Name: "desktopicon"; Description: "Создать ярлык на рабочем столе"; GroupDescription: "Дополнительные ярлыки:"; Flags: unchecked

[Files]
Source: "..\FB2-Rust-Qt-Windows-x64\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{group}\FB2 Rust Qt"; Filename: "{app}\fb2-rust-qt.exe"
Name: "{autodesktop}\FB2 Rust Qt"; Filename: "{app}\fb2-rust-qt.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\fb2-rust-qt.exe"; Description: "Запустить FB2 Rust Qt"; Flags: postinstall nowait skipifsilent
