; Infernal Till Windows kurulumu (Inno Setup 6).
; Derleme: iscc /DAppVersion=0.1.0 packaging\installer.iss
; Girdi: target\dist\infernal-till.exe ve assets\; çıktı dist\InfernalTill-<sürüm>-windows-x64-setup.exe

#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif

[Setup]
AppId={{5B0E6F2A-3C1D-4E8B-9A57-1D2F0C7E6B91}
AppName=Infernal Till
AppVersion={#AppVersion}
AppVerName=Infernal Till {#AppVersion}
AppPublisher=Padrosum
AppPublisherURL=https://github.com/Padrosum/infernal-till
DefaultDirName={autopf}\Infernal Till
DefaultGroupName=Infernal Till
DisableProgramGroupPage=yes
LicenseFile=..\LICENSE
OutputDir=..\dist
OutputBaseFilename=InfernalTill-{#AppVersion}-windows-x64-setup
SetupIconFile=infernal-till.ico
UninstallDisplayIcon={app}\infernal-till.exe
WizardStyle=modern
WizardImageFile=wizard.bmp,wizard-2x.bmp
WizardSmallImageFile=wizard-small.bmp
Compression=lzma2/max
SolidCompression=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequiredOverridesAllowed=dialog

[Languages]
Name: "turkish"; MessagesFile: "compiler:Languages\Turkish.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "..\target\dist\infernal-till.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\assets\*"; DestDir: "{app}\assets"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"

[Icons]
Name: "{group}\Infernal Till"; Filename: "{app}\infernal-till.exe"
Name: "{group}\{cm:UninstallProgram,Infernal Till}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\Infernal Till"; Filename: "{app}\infernal-till.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\infernal-till.exe"; Description: "{cm:LaunchProgram,Infernal Till}"; Flags: nowait postinstall skipifsilent
