; Inno Setup script for TiyaMusic (Windows 10 and Windows 11 x64).
; Build: cargo build --release, then
;   iscc installer\tiyamusic.iss
; Output: installer\Output\TiyaMusic-setup-<version>.exe

#define AppName "TiyaMusic"
; A nightly build passes its own: iscc /DAppVersion=0.4.1-nightly.20261110
#ifndef AppVersion
  #define AppVersion "1.3.5-beta.1"
#endif
#define AppExe "TiyaMusic.exe"
#ifdef Arm64
  #define Arch "arm64"
  #define Suffix "-arm64"
  #define BinDir "..\target\aarch64-pc-windows-msvc\release"
#else
  #define Arch "x64compatible"
  #define Suffix ""
  #define BinDir "..\target\release"
#endif

[Setup]
AppId={{3762F458-F074-4C52-B94D-44373DCFABA9}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher=Rituraj
AppPublisherURL=https://github.com/jcksprwx/TiyaMusic
AppSupportURL=https://github.com/jcksprwx/TiyaMusic/issues
DefaultDirName={autopf}\TiyaApps\{#AppName}
DefaultGroupName=TiyaApps\{#AppName}
DisableProgramGroupPage=yes
; Per-user install by default (no UAC prompt); the user can pick all-users instead.
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed={#Arch}
ArchitecturesInstallIn64BitMode={#Arch}
MinVersion=10.0
OutputBaseFilename=TiyaMusic-setup-{#AppVersion}{#Suffix}
Compression=lzma2/ultra
SolidCompression=yes
WizardStyle=modern
SetupIconFile=..\assets\icon\icon.ico
UninstallDisplayIcon={app}\{#AppExe}
CloseApplications=yes

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#BinDir}\{#AppExe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#BinDir}\WebView2Loader.dll"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
; Settings › App icon's icons, where every user can read them, for the shortcuts below.
Source: "..\assets\icon\variants\*.ico"; DestDir: "{app}\icons"; Flags: ignoreversion

[Icons]
; With the app icon picked in Settings, so an update doesn't put the classic one back.
Name: "{group}\{#AppName}"; Filename: "{app}\{#AppExe}"; IconFilename: "{code:ShortcutIcon}"
Name: "{group}\Uninstall {#AppName}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExe}"; IconFilename: "{code:ShortcutIcon}"; Tasks: desktopicon

[Registry]
; tiyamusic:// links (jam invites and toast activation). HKA is HKCU for per-user installs, HKLM for all-users.
; The installed app also re-registers itself under HKCU on launch.
Root: HKA; Subkey: "Software\Classes\tiyamusic"; ValueType: string; ValueName: ""; ValueData: "URL:TiyaMusic Protocol"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\tiyamusic"; ValueType: string; ValueName: "URL Protocol"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\tiyamusic\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExe}"",0"
Root: HKA; Subkey: "Software\Classes\tiyamusic\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExe}"" ""%1"""

[UninstallDelete]
; Installers downloaded by the in-app updater.
Type: filesandordirs; Name: "{userappdata}\TiyaMusic\data\updates"
; The app's own Start menu shortcut on an all-users install, for a custom app icon.
Type: files; Name: "{userprograms}\TiyaApps\{#AppName}\{#AppName}.lnk"
Type: dirifempty; Name: "{userprograms}\TiyaApps\{#AppName}"
Type: dirifempty; Name: "{userprograms}\TiyaApps"

[Run]
Filename: "{app}\{#AppExe}"; Description: "{cm:LaunchProgram,{#AppName}}"; Flags: nowait postinstall skipifsilent

[Code]
const
  // Settings › App icon's icons but Classic, as named in appicon.rs (a test checks).
  IconVariants = ',classic,tiya,official,smilering,gear,wave,vinyl,lyrics,duet,kawarp,fluent,';

// The icon for the app's shortcuts: the one picked in Settings › App icon (the app saves its
// name in its data folder) when it's one of IconVariants and in {app}\icons, else the exe's
// own, the classic one. The app points its shortcuts at the same file (appicon.rs).
function ShortcutIcon(Param: String): String;
var
  Saved: AnsiString;
  Id, Ico: String;
begin
  Result := ExpandConstant('{app}\{#AppExe}');
  if not LoadStringFromFile(ExpandConstant('{userappdata}\TiyaMusic\data\app_icon'), Saved) then
    Exit;
  Id := Trim(String(Saved));
  // Only a name from the list: never a path, nor an icon an older version left behind.
  if (Id = '') or (Pos(',', Id) > 0) or (Pos(',' + Id + ',', IconVariants) = 0) then
    Exit;
  Ico := ExpandConstant('{app}\icons\') + Id + '.ico';
  if FileExists(Ico) then
    Result := Ico;
end;
