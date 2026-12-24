; Installer of AdHoc RemoteDesk for Windows (Inno Setup 6.3 or later).
;
; Build, from the repository root, with the files of one build in a folder (the program and the encryption library):
;   iscc /DArch=x64 /DAppVersion=1.0.0 /DSourceDir=C:\build\out /DOutputDir=C:\build\installer packaging\windows\adhoc-remotedesk.iss
; Arch: x64, x86 or arm64. AppVersion: the version in host\Cargo.toml.
;
; Silent install (as administrator):
;   adhoc-remotedesk-windows-x64-setup.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /TASKS="firewall,service"
;   /TASKS lists the tasks to run, and only those; the names: firewall, service, desktopicon, elevate.
;   Without /TASKS the tasks that are on by default run: firewall, elevate.
; Silent uninstall: "C:\Program Files\AdHoc RemoteDesk\unins000.exe" /VERYSILENT /SUPPRESSMSGBOXES /NORESTART
;   Add /PURGE to delete the key and the settings too: without it they stay.
;
; Signing (optional, off here): with a code signing certificate, define Sign and name the tool; the certificate and its password
; come from the secrets of the build, never from this file:
;   iscc /DSign "/Ssigntool=signtool.exe sign /fd sha256 /tr http://timestamp.digicert.com /td sha256 /f $qcert.pfx$q /p $qPASSWORD$q $f" ...

#ifndef Arch
  #define Arch "x64"
#endif
#ifndef AppVersion
  #define AppVersion "1.0.0"
#endif
#ifndef SourceDir
  #define SourceDir "..\..\out"
#endif
#ifndef OutputDir
  #define OutputDir "..\..\installer"
#endif

#define AppName "AdHoc RemoteDesk"
#define AppExe "adhoc-remotedesk.exe"
; the name of the service and of the firewall rule, as the program and firewall.ps1 name them
#define ServiceName "AdHocRemoteDesk"
#define RuleName "AdHoc RemoteDesk"
#define Port "8765"

[Setup]
AppId={{6F0D3C1A-52B7-4E19-9A64-AD40C0DE5E01}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher=AdHoc Protocol
AppPublisherURL=https://github.com/AdHoc-Protocol/AdHocRemoteDesk
AppSupportURL=https://github.com/AdHoc-Protocol/AdHocRemoteDesk/issues
VersionInfoVersion={#AppVersion}
; the folder is the one the program uses for its service ( Program Files\AdHoc RemoteDesk ): it is not asked
DefaultDirName={autopf}\{#AppName}
DisableDirPage=yes
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
UninstallDisplayIcon={app}\{#AppExe}
OutputDir={#OutputDir}
OutputBaseFilename=adhoc-remotedesk-windows-{#Arch}-setup
PrivilegesRequired=admin
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes
RestartApplications=no
#if Arch == "x64"
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
#elif Arch == "arm64"
ArchitecturesAllowed=arm64
ArchitecturesInstallIn64BitMode=arm64
#endif
#ifdef Sign
SignTool=signtool
SignedUninstaller=yes
#endif

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "firewall"; Description: "Allow connections in Windows Firewall (TCP and UDP {#Port}, private and domain networks)"; GroupDescription: "Network:"
Name: "service"; Description: "Start with Windows: a service lets you in after a restart and at the login screen"; GroupDescription: "Start:"; Flags: unchecked
Name: "elevate"; Description: "Ask for administrator rights when the program starts from the Start menu (the program keeps its key beside itself)"; GroupDescription: "Start:"
Name: "desktopicon"; Description: "A shortcut on the desktop"; GroupDescription: "Shortcuts:"; Flags: unchecked

[Files]
Source: "{#SourceDir}\{#AppExe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\libadhoc-crypto-*.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "firewall.ps1"; DestDir: "{app}"; Flags: ignoreversion
; the license of the program (PolyForm Shield 1.0.0: only the file is installed, no page asks for it), and the third-party software
; in the program with its licenses: the repository's THIRD_PARTY_NOTICES.md and the folder third-party
Source: "..\..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion
Source: "..\..\THIRD_PARTY_NOTICES.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\third-party\*"; DestDir: "{app}\third-party"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "..\..\keymap\LICENSE"; DestDir: "{app}\third-party"; DestName: "chromium-keymap-LICENSE"; Flags: ignoreversion

[Icons]
Name: "{group}\{#AppName}"; Filename: "{app}\{#AppExe}"; WorkingDir: "{app}"
Name: "{group}\Uninstall {#AppName}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExe}"; WorkingDir: "{app}"; Tasks: desktopicon

[Run]
; the rules of the firewall, TCP and UDP of the one name: made new each time, so an upgrade does not leave two
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall delete rule name=""{#RuleName}"""; Flags: runhidden; Tasks: firewall
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall add rule name=""{#RuleName}"" dir=in action=allow program=""{app}\{#AppExe}"" protocol=TCP localport={#Port} profile=private,domain enable=yes"; Flags: runhidden; Tasks: firewall
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall add rule name=""{#RuleName}"" dir=in action=allow program=""{app}\{#AppExe}"" protocol=UDP localport={#Port} profile=private,domain enable=yes"; Flags: runhidden; Tasks: firewall
; the service, by the program itself: it is already in its folder, so it copies nothing, makes the service and starts it
Filename: "{app}\{#AppExe}"; Parameters: "--install"; Flags: runhidden waituntilterminated; Tasks: service

[UninstallRun]
; the service goes before the files do; the key and the settings stay unless the user says so ( below )
Filename: "{app}\{#AppExe}"; Parameters: "--uninstall"; Flags: runhidden waituntilterminated; RunOnceId: "RemoveService"; Check: ServiceExists
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall delete rule name=""{#RuleName}"""; Flags: runhidden; RunOnceId: "RemoveRule"

[UninstallDelete]
; what the program and its service make beside themselves; not the key and not the settings
Type: files; Name: "{app}\adhoc-remotedesk-service.log"
Type: files; Name: "{app}\adhoc-remotedesk.line"
Type: files; Name: "{app}\*.old"

[Code]
var
  ServiceWas: Boolean;

function ServiceExists: Boolean;
var
  Code: Integer;
begin
  Result := Exec(ExpandConstant('{sys}\sc.exe'), 'query {#ServiceName}', '', SW_HIDE, ewWaitUntilTerminated, Code) and (Code = 0);
end;

{ the service holds the program: stopped before the files are written, started again after (the task "service" makes it new) }
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Code: Integer;
begin
  ServiceWas := ServiceExists;
  if ServiceWas then
    Exec(ExpandConstant('{sys}\net.exe'), 'stop {#ServiceName}', '', SW_HIDE, ewWaitUntilTerminated, Code);
  Result := '';
end;

{ a shortcut that asks for administrator rights: the flag 0x20 in the byte 21 of the file of the shortcut }
procedure ShortcutAsAdministrator(const Link: String);
var
  Data: AnsiString;
begin
  if FileExists(Link) and LoadStringFromFile(Link, Data) and (Length(Data) > 21) then
  begin
    Data[22] := Chr(Ord(Data[22]) or $20);
    SaveStringToFile(Link, Data, False);
  end;
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  Code: Integer;
begin
  if CurStep <> ssPostInstall then
    Exit;
  if WizardIsTaskSelected('elevate') then
  begin
    ShortcutAsAdministrator(ExpandConstant('{group}\{#AppName}.lnk'));
    if WizardIsTaskSelected('desktopicon') then
      ShortcutAsAdministrator(ExpandConstant('{autodesktop}\{#AppName}.lnk'));
  end;
  { the task "service" makes it new in [Run]; without it, the service that was there runs again }
  if ServiceWas and not WizardIsTaskSelected('service') then
    Exec(ExpandConstant('{sys}\net.exe'), 'start {#ServiceName}', '', SW_HIDE, ewWaitUntilTerminated, Code);
end;

function Purge: Boolean;
var
  I: Integer;
begin
  Result := False;
  for I := 1 to ParamCount do
    if CompareText(ParamStr(I), '/PURGE') = 0 then
      Result := True;
end;

{ the key and the settings are the user's: deleted only when asked - /PURGE, or Yes in the question }
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  Folder: String;
  Delete: Boolean;
begin
  if CurUninstallStep <> usPostUninstall then
    Exit;
  Folder := ExpandConstant('{app}');
  Delete := Purge;
  if (not Delete) and (not UninstallSilent) then
    Delete := MsgBox('Delete the key of this computer and the settings of the program too?' + #13#10 + #13#10 +
      'After that, the lines that you gave out let nobody in. Choose No to keep them for a new install.',
      mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES;
  if Delete then
  begin
    DeleteFile(Folder + '\host.key');
    DeleteFile(Folder + '\adhoc-remotedesk.settings');
    RemoveDir(Folder);
  end;
end;
