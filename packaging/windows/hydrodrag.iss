; Inno Setup script for the Hydrodrag Windows installer.
;
; Build:  iscc /DAppVersion=0.1.0 /DExePath=..\..\target\release\hydrodrag.exe packaging\windows\hydrodrag.iss
; (packaging\windows\build-installer.ps1 does this for you.)
;
; Installs per user (no admin prompt) into %LOCALAPPDATA%\Programs\Hydrodrag, adds a
; Start menu entry (so Windows search finds "Hydrodrag"), an optional desktop shortcut,
; and an uninstaller under Settings > Apps.

#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
#ifndef ExePath
  #define ExePath "..\..\target\release\hydrodrag.exe"
#endif
#ifndef OutputDir
  #define OutputDir "..\..\dist"
#endif

[Setup]
; Keep this AppId forever: it is how upgrades find the existing install.
AppId={{6F1D2B7A-3C4E-4E1B-9A57-2D8C0F7E4B19}
AppName=Hydrodrag
AppVersion={#AppVersion}
AppVerName=Hydrodrag {#AppVersion}
AppPublisher=Hydrodrag
AppComments=See where a swimmer's drag comes from.
DefaultDirName={autopf}\Hydrodrag
DefaultGroupName=Hydrodrag
DisableProgramGroupPage=yes
DisableDirPage=auto
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
OutputDir={#OutputDir}
OutputBaseFilename=hydrodrag-setup-windows-x64
SetupIconFile=hydrodrag.ico
UninstallDisplayIcon={app}\hydrodrag.exe
UninstallDisplayName=Hydrodrag
LicenseFile=..\..\LICENSE
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "{#ExePath}"; DestDir: "{app}"; DestName: "hydrodrag.exe"; Flags: ignoreversion
Source: "..\..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Hydrodrag"; Filename: "{app}\hydrodrag.exe"; Comment: "Swimmer drag visualizer"
Name: "{autodesktop}\Hydrodrag"; Filename: "{app}\hydrodrag.exe"; Comment: "Swimmer drag visualizer"; Tasks: desktopicon

[Run]
Filename: "{app}\hydrodrag.exe"; Description: "{cm:LaunchProgram,Hydrodrag}"; Flags: nowait postinstall skipifsilent
