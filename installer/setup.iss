#define MyAppName "PDF a imagen"
#define MyAppExeName "pdf-a-imagen.exe"
#ifndef AppVersion
  #define AppVersion "0.1.0"
#endif

[Setup]
AppId={{4B2D3C91-6F48-4D05-A0C3-7E90A8B1C2D4}
AppName={#MyAppName}
AppVersion={#AppVersion}
AppPublisher=3520110323-del
DefaultDirName={localappdata}\Programs\PDF a imagen
UninstallDisplayIcon={app}\{#MyAppExeName}
LicenseFile=..\LICENSE
OutputDir=..\dist
OutputBaseFilename=pdf-a-imagen-setup-x64
ArchitecturesAllowed=x64
ArchitecturesInstallIn64BitMode=x64
PrivilegesRequired=lowest
DisableProgramGroupPage=yes
WizardStyle=modern
Compression=lzma2
SolidCompression=yes

[Tasks]
Name: "desktopicon"; Description: "Crear un acceso directo en el escritorio"; GroupDescription: "Accesos directos:"

[Files]
Source: "..\dist\pdf-a-imagen.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\dist\pdfium.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\dist\LICENSE-PDFIUM.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\dist\licenses\*"; DestDir: "{app}\licenses"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{userprograms}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"
Name: "{userdesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon
