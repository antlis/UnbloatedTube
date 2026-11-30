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
AppName=UnbloatedTube
AppVersion={#AppVersion}
DefaultDirName={autopf}\UnbloatedTube
DefaultGroupName=UnbloatedTube
ArchitecturesAllowed=x64
ArchitecturesInstallIn64BitMode=x64
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
OutputDir={#OutputDir}
OutputBaseFilename=unbloatedtube-{#AppVersion}-setup-x86_64
UninstallDisplayIcon={app}\unbloatedtube.exe

[Tasks]
Name: desktopicon; Description: "Create a desktop icon"; GroupDescription: "Additional icons:"

[Files]
Source: "{#StageDir}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{group}\UnbloatedTube"; Filename: "{app}\unbloatedtube.exe"
Name: "{autodesktop}\UnbloatedTube"; Filename: "{app}\unbloatedtube.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\unbloatedtube.exe"; Description: "Launch UnbloatedTube"; Flags: nowait postinstall skipifsilent
