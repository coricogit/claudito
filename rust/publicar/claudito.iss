; El instalador de Claudito (Inno Setup 6). Lo arma publicar/hacer_inno.py claudito, que pasa Version, Programa, Ganchos (claudito-cc.exe), Exe,
; Bibliotecas, Licencia, Out, AppName, Setup, Icono, AppId, Suelto y Repo.
; Es el mismo AppId, los mismos nombres y las mismas opciones que el de la versión en Python: esas copias lo bajan y lo ejecutan ellas solas
; (windows/updater.py), y aquí se cambia una por otra: también los ganchos de Claude Code, que pone claudito-cc.exe.
; Con Prueba solo funciona con CLAUDITO_PROFILE puesto, para no tocar el de verdad.

[Setup]
AppId={#AppId}
AppName={#AppName}
AppVersion={#Version}
AppVerName={#AppName} {#Version}
AppPublisher=coricogit
AppPublisherURL=https://github.com/{#Repo}
VersionInfoVersion={#Version}
; Solo para ti: sin administrador y nada fuera de tu perfil.
PrivilegesRequired=lowest
DefaultDirName={localappdata}\Programs\{#AppName}
; Las actualizaciones limpian sus propias carpetas, así que no se elige.
DisableDirPage=yes
DisableProgramGroupPage=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
#ifdef Licencia
LicenseFile={#Licencia}
#endif
SetupIconFile={#Icono}
UninstallDisplayIcon={app}\{#Exe}
UninstallDisplayName={#AppName}
WizardStyle=modern
ShowLanguageDialog=auto
Compression=lzma2/max
SolidCompression=yes
; El código de abajo cierra la app.
CloseApplications=no
OutputDir={#Out}
OutputBaseFilename={#Setup}-{#Version}

[Languages]
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "en"; MessagesFile: "compiler:Default.isl"

[CustomMessages]
es.Autostart=Abrir {#AppName} al iniciar Windows
en.Autostart=Start {#AppName} with Windows
en.Connecting=Connecting Claudito to Claude Code...
es.Connecting=Conectando Claudito con Claude Code...
en.InUse=Claudito's files are in use. Close your Claude Code sessions and run this installer again.
es.InUse=Los archivos de Claudito están en uso. Cierra tus sesiones de Claude Code y vuelve a ejecutar este instalador.
en.ConnectFailed=Claudito is installed, but it could not be connected to Claude Code. Is the file settings.json in your .claude folder valid? After fixing it, run this installer again.%n%nDetails:%n%1
es.ConnectFailed=Claudito está instalado, pero no se pudo conectar con Claude Code. ¿Es válido el archivo settings.json de tu carpeta .claude? Cuando lo arregles, vuelve a ejecutar este instalador.%n%nDetalles:%n%1

[Messages]
en.FinishedLabel=Claudito is installed.%n%nNew Claude Code sessions will drive it on their own. In a terminal session that is already open, run /hooks once; in the desktop app, start a new local session.
en.FinishedLabelNoIcons=Claudito is installed.%n%nNew Claude Code sessions will drive it on their own. In a terminal session that is already open, run /hooks once; in the desktop app, start a new local session.
es.FinishedLabel=Claudito está instalado.%n%nLas sesiones nuevas de Claude Code lo moverán solas. En una sesión de terminal ya abierta, ejecuta /hooks una vez; en la aplicación de escritorio, abre una sesión local nueva.
es.FinishedLabelNoIcons=Claudito está instalado.%n%nLas sesiones nuevas de Claude Code lo moverán solas. En una sesión de terminal ya abierta, ejecuta /hooks una vez; en la aplicación de escritorio, abre una sesión local nueva.

[Tasks]
Name: "autostart"; Description: "{cm:Autostart}"

[InstallDelete]
; Lo que quedaría de la versión en Python, además de lo que se aparta abajo.
Type: files; Name: "{app}\README*.md"
Type: filesandordirs; Name: "{app}\__pycache__"

[Files]
; Para cerrar la copia abierta, esté donde esté.
Source: "{#Programa}"; DestName: "cerrar.exe"; Flags: dontcopy
Source: "{#Programa}"; DestDir: "{app}"; DestName: "{#Exe}"; Flags: ignoreversion
Source: "{#Ganchos}"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Bibliotecas}"; DestDir: "{app}\Licencias"; Flags: ignoreversion
#ifdef Licencia
Source: "{#Licencia}"; DestDir: "{app}\Licencias"; Flags: ignoreversion
#endif

[Icons]
Name: "{autoprograms}\{#AppName}"; Filename: "{app}\{#Exe}"; WorkingDir: "{app}"

[Run]
Filename: "{app}\{#Exe}"; WorkingDir: "{app}"; Description: "{cm:LaunchProgram,{#AppName}}"; Flags: nowait postinstall skipifsilent

[UninstallRun]
Filename: "{app}\{#Exe}"; Parameters: "--quit"; Flags: runhidden waituntilterminated; RunOnceId: "Cerrar"
Filename: "{app}\claudito-cc.exe"; Parameters: "--uninstall --purge"; Flags: runhidden waituntilterminated; RunOnceId: "Desconectar"

[UninstallDelete]
; Lo que dejó una actualización a medias.
Type: filesandordirs; Name: "{app}\python"
Type: filesandordirs; Name: "{app}\windows"
Type: filesandordirs; Name: "{app}\Licencias"
Type: filesandordirs; Name: "{app}\*.old"
Type: files; Name: "{app}\{#Exe}"
Type: files; Name: "{app}\claudito-cc.exe"
Type: files; Name: "{app}\install.log"
Type: dirifempty; Name: "{app}"

[Code]
// La versión anterior se aparta, no se borra, hasta que la nueva está en su sitio:
// si algo sale mal, se vuelve a poner.
const
  LastPart = 11;

var
  AppDir: String;
  Moved, Installed: Boolean;

// La ejecuta el propio Claudito, sin nadie mirando.
function Updating: Boolean;
begin
  Result := ExpandConstant('{param:UPDATE|0}') = '1';
end;

// Lo de esta versión primero; lo demás, de la de Python.
function Part(I: Integer): String;
begin
  case I of
    0: Result := '{#Exe}';
    1: Result := 'claudito-cc.exe';
    2: Result := 'python';
    3: Result := 'windows';
    4: Result := 'plasma';
    5: Result := 'claudito-hook';
    6: Result := 'claudito-statusline';
    7: Result := 'claudito-usage';
    8: Result := 'version.txt';
    9: Result := 'claudito.ico';
    10: Result := 'licenses';
  else
    Result := 'LICENSE';
  end;
  Result := AppDir + '\' + Result;
end;

#ifdef Prueba
function InitializeSetup: Boolean;
begin
  Result := GetEnv('CLAUDITO_PROFILE') <> '';
end;

function InitializeUninstall: Boolean;
begin
  Result := GetEnv('CLAUDITO_PROFILE') <> '';
end;
#endif

function Exists(Path: String): Boolean;
begin
  Result := FileExists(Path) or DirExists(Path);
end;

procedure Remove(Path: String);
begin
  if DirExists(Path) then
    DelTree(Path, True, True, True)
  else if FileExists(Path) then
    DeleteFile(Path);
end;

procedure PutBack;
var
  I: Integer;
begin
  // Se venía de la de Python: lo que se llegara a copiar de esta sobra.
  if Exists(Part(2) + '.old') and not Exists(Part(0) + '.old') then
  begin
    Remove(Part(0));
    Remove(Part(1));
  end;
  for I := 0 to LastPart do
    if Exists(Part(I) + '.old') then
    begin
      Remove(Part(I));
      if not RenameFile(Part(I) + '.old', Part(I)) then
        Log('No pude devolver ' + Part(I));
    end;
end;

// Falla, con todo como estaba, si un archivo está en uso.
function MoveAway: Boolean;
var
  I: Integer;
begin
  Result := True;
  for I := 0 to LastPart do
    if Exists(Part(I)) then
    begin
      Remove(Part(I) + '.old');
      if not RenameFile(Part(I), Part(I) + '.old') then
      begin
        Log('En uso: ' + Part(I));
        PutBack;
        Result := False;
        exit;
      end;
    end;
end;

// Le pide que se cierre a la que haya en Rust, que guarda lo suyo, y cierra las de Python, también una abierta desde el código: dos no caben.
procedure CloseApp;
var
  Code: Integer;
  Suyas: String;
begin
  ExtractTemporaryFile('cerrar.exe');
  Exec(ExpandConstant('{tmp}\cerrar.exe'), '--quit', '', SW_HIDE, ewWaitUntilTerminated, Code);
  Suyas := AppDir;
  StringChangeEx(Suyas, '''', '''''', True);
  Suyas := '($_.ExecutablePath -eq ''' + Suyas + '\{#Exe}'') -or ($_.ExecutablePath -like ''' + Suyas + '\python\*'' -and $_.CommandLine -like ''*claudito.pyw*'')';
#ifndef Prueba
  Suyas := Suyas + ' -or ($_.Name -like ''python*'' -and $_.CommandLine -like ''*claudito.pyw*'')';
#endif
  Exec('powershell.exe', '-NoProfile -ExecutionPolicy Bypass -Command "Get-CimInstance Win32_Process | Where-Object { ' + Suyas + ' } | ForEach-Object { Stop-Process -Id $_.ProcessId -Force }"',
    '', SW_HIDE, ewWaitUntilTerminated, Code);
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Attempt: Integer;
begin
  Result := '';
  AppDir := ExpandConstant('{app}');
  CloseApp;
  // Los ganchos también usan estos archivos, un momento.
  for Attempt := 1 to 40 do
  begin
    Moved := MoveAway;
    if Moved then
      exit;
    Sleep(500);
  end;
  Result := CustomMessage('InUse');
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  Code: Integer;
  Arranque, LogFile: String;
begin
  if CurStep <> ssPostInstall then
    exit;
  Installed := True;
  WizardForm.StatusLabel.Caption := CustomMessage('Connecting');
  LogFile := AppDir + '\install.log';
  DeleteFile(LogFile);
  if Updating then
    Arranque := 'keep'   // puede que lo hayas cambiado en el menú
  else if WizardIsTaskSelected('autostart') then
    Arranque := 'on'
  else
    Arranque := 'off';
  if not Exec(AppDir + '\claudito-cc.exe', '--install --autostart ' + Arranque + ' --log "' + LogFile + '"', '', SW_HIDE, ewWaitUntilTerminated, Code) then
    Code := -1;
  if Code <> 0 then
    SuppressibleMsgBox(FmtMessage(CustomMessage('ConnectFailed'), [LogFile]), mbError, MB_OK, IDOK);
end;

procedure DeinitializeSetup;
var
  I, Code: Integer;
  Dir: String;
begin
  if Moved then
    if Installed then
      for I := 0 to LastPart do
        Remove(Part(I) + '.old')
    else
      PutBack;
  if Updating then
  begin
    // La versión nueva, o la anterior si esto falló.
    Dir := ExpandConstant('{param:DIR}');
    if FileExists(Dir + '\python\pythonw.exe') then
      Exec(Dir + '\python\pythonw.exe', '"' + Dir + '\windows\claudito.pyw"', Dir + '\windows', SW_SHOWNORMAL, ewNoWait, Code)
    else
      Exec(Dir + '\{#Exe}', '--updated', Dir, SW_SHOWNORMAL, ewNoWait, Code);
  end;
end;
