#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
#ifndef StageDir
  #define StageDir ".."
#endif
#ifndef OutputDir
  #define OutputDir "."
#endif

[Setup]
AppId={{8E4B4A2C-6D6E-4B44-9B25-3E1E6F2A7F41}
AppName=GPUTube
AppVersion={#AppVersion}
DefaultDirName={autopf}\GPUTube
DefaultGroupName=GPUTube
ArchitecturesAllowed=x64
ArchitecturesInstallIn64BitMode=x64
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
OutputDir={#OutputDir}
OutputBaseFilename=gputube-{#AppVersion}-setup-x86_64
UninstallDisplayIcon={app}\gputube.exe

[Tasks]
Name: desktopicon; Description: "Create a desktop icon"; GroupDescription: "Additional icons:"

[Files]
Source: "{#StageDir}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{group}\GPUTube"; Filename: "{app}\gputube.exe"
Name: "{autodesktop}\GPUTube"; Filename: "{app}\gputube.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\gputube.exe"; Description: "Launch GPUTube"; Flags: nowait postinstall skipifsilent
