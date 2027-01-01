; The Windows installer, for the current user and without administrator rights. iscc /DVersion=0.1.0 packaging\flamewake.iss
[Setup]
AppId=org.flamewake
AppName=Flamewake
AppVersion={#Version}
AppPublisher=Annenkov Labs
AppPublisherURL=https://github.com/AnnenkovLabs/flamewake
DefaultDirName={localappdata}\Programs\Flamewake
DisableProgramGroupPage=yes
DisableDirPage=yes
PrivilegesRequired=lowest
MinVersion=10.0.22000
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
SetupIconFile=flamewake.ico
UninstallDisplayIcon={app}\flamewake.exe
WizardStyle=modern
; Flamewake hides its window when it is asked to close.
CloseApplications=force
OutputDir=..\out
OutputBaseFilename=flamewake-windows-x64

[Files]
Source: "..\target\release\flamewake.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"

[Icons]
Name: "{autoprograms}\Flamewake"; Filename: "{app}\flamewake.exe"

[Registry]
; Starting with Windows is switched on inside the program.
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueName: "Flamewake"; ValueType: none; Flags: dontcreatekey uninsdeletevalue

[Run]
Filename: "{app}\flamewake.exe"; Description: "{cm:LaunchProgram,Flamewake}"; Flags: nowait postinstall skipifsilent

[UninstallRun]
Filename: "{sys}\taskkill.exe"; Parameters: "/F /IM flamewake.exe"; Flags: runhidden; RunOnceId: "Stop"
