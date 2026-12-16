#define MyAppName "KANJO RUN"
#define MyAppVersion "0.1.0"
#define MyAppExeName "kanjo-run.exe"
#define MyAppIcon "kanjo-run.ico"

[Setup]
AppId={{B1E4F87D-4C5A-4C2B-9C52-8B1E7C3A6F10}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
DefaultDirName={autopf}\KANJO RUN
DefaultGroupName={#MyAppName}
UninstallDisplayName={#MyAppName}
OutputDir=.
OutputBaseFilename=KANJO-RUN-Setup
SetupIconFile=..\dist\kanjo-run.ico
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ArchitecturesInstallIn64BitMode=x64
PrivilegesRequired=admin
Uninstallable=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; GroupDescription: "Additional shortcuts:"; Flags: checkedonce

[Files]
Source: "..\dist\kanjo-run.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\dist\assets\honda-civic-ek9.glb"; DestDir: "{app}\assets"; DestName: "honda-civic-ek9.glb"; Flags: ignoreversion
Source: "..\dist\kanjo-run.ico"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\KANJO RUN"; Filename: "{app}\{#MyAppExeName}"; WorkingDir: "{app}"; IconFilename: "{app}\{#MyAppIcon}"
Name: "{autodesktop}\KANJO RUN"; Filename: "{app}\{#MyAppExeName}"; WorkingDir: "{app}"; IconFilename: "{app}\{#MyAppIcon}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "Launch KANJO RUN"; Flags: postinstall nowait skipifsilent
