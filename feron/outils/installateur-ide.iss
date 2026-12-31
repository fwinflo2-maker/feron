; Installateur Windows de Feron IDE léger, l'édition en Rust : la fenêtre, Feron et Python, sans rien
; d'autre à installer. Il vit à côté de Feron et ne touche pas à ses réglages.
;   python outils/assembler.py --avec-python
;   iscc /DVersion=0.8.0 outils/installateur-ide.iss

#ifndef Version
  #error Donnez la version : iscc /DVersion=0.8.0 outils/installateur-ide.iss
#endif

[Setup]
AppId={{3B9C5D52-7F0A-4E57-9E0B-6A1C2D8F4E73}
AppName=Feron IDE léger
AppVersion={#Version}
AppPublisher=Feron
AppPublisherURL=https://github.com/fwinflo2-maker/feron
DefaultDirName={localappdata}\Programs\Feron IDE
DisableProgramGroupPage=yes
; Aucun droit d'administrateur n'est demandé.
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
ChangesAssociations=yes
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
OutputDir=..\target\archives
OutputBaseFilename=feron-ide-leger-{#Version}-installateur-windows-x64
UninstallDisplayName=Feron IDE léger {#Version}
UninstallDisplayIcon={app}\feron.ico
SetupIconFile=..\..\logo\feron.ico

[Languages]
Name: "fr"; MessagesFile: "compiler:Languages\French.isl"

[Tasks]
Name: "bureau"; Description: "Mettre Feron IDE léger sur le bureau"
Name: "fichiers"; Description: "Proposer Feron IDE léger pour ouvrir les fichiers .fe"

[InstallDelete]
Type: filesandordirs; Name: "{app}\python"
; Jusqu'à la 0.13.0, cette édition s'appelait « Feron IDE ».
Type: files; Name: "{autoprograms}\Feron IDE\Feron IDE.lnk"

[Files]
Source: "..\target\feron\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "..\..\logo\feron.ico"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
; Dans un dossier à lui : l'installateur de Feron pose aussi ce raccourci,
; et désinstaller l'un ne doit pas retirer le raccourci de l'autre.
Name: "{autoprograms}\Feron IDE\Feron IDE léger"; Filename: "{app}\feron-ide.exe"; WorkingDir: "{userdocs}"; IconFilename: "{app}\feron.ico"
Name: "{autodesktop}\Feron IDE léger"; Filename: "{app}\feron-ide.exe"; WorkingDir: "{userdocs}"; IconFilename: "{app}\feron.ico"; Tasks: bureau

[Registry]
Root: HKCU; Subkey: "Software\Classes\FeronIDE.Programme"; ValueType: string; ValueData: "Programme Feron"; Flags: uninsdeletekey; Tasks: fichiers
Root: HKCU; Subkey: "Software\Classes\FeronIDE.Programme\shell\open"; ValueType: string; ValueName: "FriendlyAppName"; ValueData: "Feron IDE léger"; Tasks: fichiers
Root: HKCU; Subkey: "Software\Classes\FeronIDE.Programme\shell\open\command"; ValueType: string; ValueData: """{app}\feron-ide.exe"" ""%1"""; Tasks: fichiers
Root: HKCU; Subkey: "Software\Classes\FeronIDE.Programme\DefaultIcon"; ValueType: string; ValueData: "{app}\feron.ico"; Tasks: fichiers
Root: HKCU; Subkey: "Software\Classes\.fe\OpenWithProgids"; ValueType: string; ValueName: "FeronIDE.Programme"; ValueData: ""; Flags: uninsdeletevalue; Tasks: fichiers
; Le double-clic ne change que si rien n'ouvrait encore ces fichiers.
Root: HKCU; Subkey: "Software\Classes\.fe"; ValueType: string; ValueData: "FeronIDE.Programme"; Flags: uninsdeletevalue; Tasks: fichiers; Check: FichiersLibres

[Run]
Filename: "{app}\feron-ide.exe"; Description: "Ouvrir Feron IDE léger"; Flags: postinstall nowait skipifsilent

[UninstallDelete]
Type: filesandordirs; Name: "{app}\python"

[Code]
function FichiersLibres(): Boolean;
var
  Actuel: String;
begin
  Result := (not RegQueryStringValue(HKCU, 'Software\Classes\.fe', '', Actuel))
    or (Actuel = '') or (Actuel = 'FeronIDE.Programme');
end;
