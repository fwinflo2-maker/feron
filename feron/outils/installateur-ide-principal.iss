; Installateur Windows de Feron IDE, bâti sur la base ouverte de VS Code.
;   node ../../editeurs/ide/construire.mjs win32-x64 --feron ../target/feron --sortie ../target/ide
;   iscc /DVersion=0.14.0 outils/installateur-ide-principal.iss

#ifndef Version
  #error Donnez la version : iscc /DVersion=0.14.0 outils/installateur-ide-principal.iss
#endif

[Setup]
AppId={{8E1D5C0A-6B52-4C1C-9A57-2F64C0B7D911}
AppName=Feron IDE
AppVersion={#Version}
AppPublisher=Feron
AppPublisherURL=https://github.com/fwinflo2-maker/feron
; « Programs\Feron IDE » appartient à l'édition légère depuis la 0.8.0.
DefaultDirName={localappdata}\Programs\FeronIDE
DisableProgramGroupPage=yes
; Aucun droit d'administrateur n'est demandé.
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
ChangesAssociations=yes
AppMutex=feronide
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
OutputDir=..\target\archives
OutputBaseFilename=feron-ide-{#Version}-installateur-windows-x64
UninstallDisplayName=Feron IDE {#Version}
UninstallDisplayIcon={app}\Feron IDE.exe
SetupIconFile=..\..\logo\feron.ico

[Languages]
Name: "fr"; MessagesFile: "compiler:Languages\French.isl"

[Tasks]
Name: "bureau"; Description: "Mettre Feron IDE sur le bureau"
Name: "fichiers"; Description: "Proposer Feron IDE pour ouvrir les fichiers .fe"

[InstallDelete]
; Les fichiers d'une version précédente ne se mêlent pas à ceux-ci.
Type: filesandordirs; Name: "{app}\resources"

[Files]
Source: "..\target\ide\feron-ide-win32-x64\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{autoprograms}\Feron\Feron IDE"; Filename: "{app}\Feron IDE.exe"; WorkingDir: "{userdocs}"; AppUserModelID: "Feron.IDE"
Name: "{autodesktop}\Feron IDE"; Filename: "{app}\Feron IDE.exe"; WorkingDir: "{userdocs}"; AppUserModelID: "Feron.IDE"; Tasks: bureau

[Registry]
Root: HKCU; Subkey: "Software\Classes\FeronIDE.Fichier"; ValueType: string; ValueData: "Programme Feron"; Flags: uninsdeletekey; Tasks: fichiers
Root: HKCU; Subkey: "Software\Classes\FeronIDE.Fichier\shell\open"; ValueType: string; ValueName: "FriendlyAppName"; ValueData: "Feron IDE"; Tasks: fichiers
Root: HKCU; Subkey: "Software\Classes\FeronIDE.Fichier\shell\open\command"; ValueType: string; ValueData: """{app}\Feron IDE.exe"" ""%1"""; Tasks: fichiers
Root: HKCU; Subkey: "Software\Classes\FeronIDE.Fichier\DefaultIcon"; ValueType: string; ValueData: "{app}\Feron IDE.exe"; Tasks: fichiers
Root: HKCU; Subkey: "Software\Classes\.fe\OpenWithProgids"; ValueType: string; ValueName: "FeronIDE.Fichier"; ValueData: ""; Flags: uninsdeletevalue; Tasks: fichiers

[Run]
Filename: "{app}\Feron IDE.exe"; Description: "Ouvrir Feron IDE"; Flags: postinstall nowait skipifsilent
