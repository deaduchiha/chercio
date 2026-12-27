#ifndef AppVersion
  #define AppVersion "0.3.8"
#endif
#ifndef AppBinary
  #define AppBinary "..\..\dist\Chercio-0.3.8-windows-x64\Chercio.exe"
#endif
#ifndef AppIcon
  #define AppIcon "..\..\assets\brand\desktop\chercio.ico"
#endif
#ifndef OutDir
  #define OutDir "..\..\dist"
#endif

[Setup]
AppId={{8F6C2B9A-4E1B-4D8E-9E55-127D3B7C0101}
AppName=Chercio
AppVersion={#AppVersion}
AppPublisher=Alireza Nikzad
AppPublisherURL=https://nikzad.dev
AppSupportURL=https://github.com/deaduchiha/chercio
AppUpdatesURL=https://github.com/deaduchiha/chercio/releases
DefaultDirName={autopf}\Chercio
DefaultGroupName=Chercio
AllowNoIcons=yes
OutputDir={#OutDir}
OutputBaseFilename=Chercio-{#AppVersion}-windows-x64-setup
SetupIconFile={#AppIcon}
UninstallDisplayIcon={app}\Chercio.exe
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
CloseApplications=force
RestartApplications=no

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#AppBinary}"; DestDir: "{app}"; DestName: "Chercio.exe"; Flags: ignoreversion
Source: "{#AppIcon}"; DestDir: "{app}"; DestName: "chercio.ico"; Flags: ignoreversion

[Icons]
Name: "{group}\Chercio"; Filename: "{app}\Chercio.exe"; IconFilename: "{app}\chercio.ico"
Name: "{autodesktop}\Chercio"; Filename: "{app}\Chercio.exe"; IconFilename: "{app}\chercio.ico"; Tasks: desktopicon

[Run]
Filename: "{app}\Chercio.exe"; Description: "{cm:LaunchProgram,Chercio}"; Flags: nowait postinstall skipifsilent
