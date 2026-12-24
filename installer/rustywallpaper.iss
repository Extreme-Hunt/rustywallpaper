; Inno Setup script for RustyWallpaper.
;
; Built by tools/make_installer.py, which passes the version and the folder holding
; the release exes:
;   ISCC.exe /DMyAppVersion=0.5.1 /DMyAppVersion4=0.5.1.0 /DSourceDir=<...> installer\rustywallpaper.iss
; It installs for the current user (no administrator prompt) into
; %LOCALAPPDATA%\Programs\RustyWallpaper. The library and settings stay in
; %LOCALAPPDATA%\RustyWallpaper and survive an uninstall.

#ifndef MyAppVersion
  #define MyAppVersion "0.5.1"
#endif
#ifndef MyAppVersion4
  #define MyAppVersion4 "0.5.1.0"
#endif
#ifndef SourceDir
  #define SourceDir "..\..\rw-target-f\release"
#endif

#define MyAppName "RustyWallpaper"
#define MyAppExeName "rustywallpaper.exe"
#define MyAppPublisher "pham-noah"
#define MyAppURL "https://github.com/pham-noah/rustywallpaper"

[Setup]
; Keep the AppId fixed across versions so upgrades replace an older install.
AppId={{1BD14B8E-F2C7-4219-93F3-BDB2324BFB74}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppVerName={#MyAppName} {#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}
AppUpdatesURL={#MyAppURL}/releases
VersionInfoVersion={#MyAppVersion4}
VersionInfoProductVersion={#MyAppVersion4}
VersionInfoDescription={#MyAppName} Setup
VersionInfoProductName={#MyAppName}
VersionInfoCompany={#MyAppPublisher}
DefaultDirName={localappdata}\Programs\{#MyAppName}
DefaultGroupName={#MyAppName}
DisableProgramGroupPage=yes
DisableDirPage=no
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.19041
LicenseFile=..\LICENSE
OutputDir=..\dist
OutputBaseFilename=rustywallpaper-{#MyAppVersion}-setup-x64
SetupIconFile=..\assets-logo\rustywallpaper.ico
UninstallDisplayIcon={app}\{#MyAppExeName}
UninstallDisplayName={#MyAppName}
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes
RestartApplications=no

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#SourceDir}\rustywallpaper.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\rustywallpaper-engine.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\THIRD_PARTY_NOTICES.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"
Name: "{group}\Uninstall {#MyAppName}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent

[UninstallRun]
; The engine and the tray stub are separate processes and do not answer a window close.
Filename: "{sys}\taskkill.exe"; Parameters: "/IM rustywallpaper-engine.exe /F"; Flags: runhidden; RunOnceId: "stopengine"
Filename: "{sys}\taskkill.exe"; Parameters: "/IM rustywallpaper.exe /F"; Flags: runhidden; RunOnceId: "stopstudio"
