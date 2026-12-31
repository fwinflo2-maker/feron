; Installateur Windows de Feron, avec Python inclus.
;   python outils/assembler.py --avec-python
;   iscc /DVersion=0.3.0 outils/installateur.iss

#ifndef Version
  #error Donnez la version : iscc /DVersion=0.3.0 outils/installateur.iss
#endif

[Setup]
AppId={{7D0E6E0B-5E0C-4C1B-9C36-FE20A3F0A9D1}
AppName=Feron
AppVersion={#Version}
AppPublisher=Feron
AppPublisherURL=https://github.com/fwinflo2-maker/feron
DefaultDirName={localappdata}\Programs\Feron
DefaultGroupName=Feron
DisableProgramGroupPage=yes
; Aucun droit d'administrateur n'est demandé.
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
ChangesEnvironment=yes
ChangesAssociations=yes
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
OutputDir=..\target\archives
OutputBaseFilename=feron-{#Version}-installateur-windows-x64
UninstallDisplayName=Feron {#Version}
UninstallDisplayIcon={app}\feron.ico
SetupIconFile=..\..\logo\feron.ico

[Languages]
Name: "fr"; MessagesFile: "compiler:Languages\French.isl"

[Tasks]
Name: "chemin"; Description: "Pouvoir taper « feron » dans un terminal (recommandé)"
Name: "fichiers"; Description: "Associer les fichiers .fe à Feron"
Name: "bureau"; Description: "Mettre Feron IDE léger sur le bureau"; Flags: unchecked

[InstallDelete]
; Une mise à jour repart d'un Python propre. Les bibliothèques des projets
; sont dans leur dossier .venv, elles ne sont pas touchées.
Type: filesandordirs; Name: "{app}\python"
; Jusqu'à la 0.13.0, cette édition s'appelait « Feron IDE ».
Type: files; Name: "{autoprograms}\Feron IDE.lnk"

[Files]
Source: "..\target\feron\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "..\..\logo\feron.ico"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Feron IDE léger"; Filename: "{app}\feron-ide.exe"; WorkingDir: "{userdocs}"; IconFilename: "{app}\feron.ico"
Name: "{autoprograms}\Console Feron"; Filename: "{app}\feron.exe"; WorkingDir: "{userdocs}"; IconFilename: "{app}\feron.ico"
Name: "{autodesktop}\Feron IDE léger"; Filename: "{app}\feron-ide.exe"; WorkingDir: "{userdocs}"; IconFilename: "{app}\feron.ico"; Tasks: bureau

[Registry]
Root: HKCU; Subkey: "Software\Classes\.fe"; ValueType: string; ValueData: "Feron.Programme"; Flags: uninsdeletevalue; Tasks: fichiers
Root: HKCU; Subkey: "Software\Classes\.feron"; ValueType: string; ValueData: "Feron.Programme"; Flags: uninsdeletevalue; Tasks: fichiers
Root: HKCU; Subkey: "Software\Classes\Feron.Programme"; ValueType: string; ValueData: "Programme Feron"; Flags: uninsdeletekey; Tasks: fichiers
Root: HKCU; Subkey: "Software\Classes\Feron.Programme\shell\open\command"; ValueType: string; ValueData: "cmd.exe /k """"{app}\feron.exe"" ""%1"""""; Tasks: fichiers
Root: HKCU; Subkey: "Software\Classes\Feron.Programme\DefaultIcon"; ValueType: string; ValueData: "{app}\feron.ico"; Tasks: fichiers
Root: HKCU; Subkey: "Software\Classes\Feron.Programme\shell\edit"; ValueType: string; ValueData: "Modifier avec Feron IDE léger"; Tasks: fichiers
Root: HKCU; Subkey: "Software\Classes\Feron.Programme\shell\edit\command"; ValueType: string; ValueData: """{app}\feron-ide.exe"" ""%1"""; Tasks: fichiers

[Run]
Filename: "{app}\feron-ide.exe"; Description: "Ouvrir Feron IDE léger"; Flags: postinstall nowait skipifsilent
Filename: "{app}\feron.exe"; Description: "Ouvrir la console Feron"; Flags: postinstall nowait skipifsilent unchecked

[UninstallDelete]
Type: filesandordirs; Name: "{app}\python"

[Code]
const
  Environnement = 'Environment';

function SansFeron(Chemin: String): String;
var
  Reste, Element: String;
  Fin: Integer;
begin
  Result := '';
  Reste := Chemin;
  while Reste <> '' do
  begin
    Fin := Pos(';', Reste);
    if Fin = 0 then
      Fin := Length(Reste) + 1;
    Element := Copy(Reste, 1, Fin - 1);
    Delete(Reste, 1, Fin);
    if (Element <> '') and (CompareText(RemoveBackslashUnlessRoot(Element), ExpandConstant('{app}')) <> 0) then
    begin
      if Result <> '' then
        Result := Result + ';';
      Result := Result + Element;
    end;
  end;
end;

procedure ChangerChemin(Ajouter: Boolean);
var
  Ancien, Nouveau: String;
begin
  if not RegQueryStringValue(HKCU, Environnement, 'Path', Ancien) then
    Ancien := '';
  Nouveau := SansFeron(Ancien);
  if Ajouter then
  begin
    if Nouveau <> '' then
      Nouveau := Nouveau + ';';
    Nouveau := Nouveau + ExpandConstant('{app}');
  end;
  if Nouveau <> Ancien then
    RegWriteExpandStringValue(HKCU, Environnement, 'Path', Nouveau);
end;

procedure CurStepChanged(Etape: TSetupStep);
begin
  if (Etape = ssPostInstall) and WizardIsTaskSelected('chemin') then
    ChangerChemin(True);
end;

procedure CurUninstallStepChanged(Etape: TUninstallStep);
begin
  if Etape = usUninstall then
    ChangerChemin(False);
end;
