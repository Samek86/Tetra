; Tetra's installer (Inno Setup 6.7.4 or later; 6.6 brought dark mode).
;
;   iscc /DAppVersion=0.4.0 /DArch=x64 /DSourceExe=..\dist\Tetra.exe /O..\dist installer\tetra.iss
;
; `cargo xtask build` runs this when Inno Setup is installed. It installs for the current user by
; default (%LOCALAPPDATA%\Programs\Tetra, no administrator approval); the first dialog also offers
; "all users" (Program Files). Besides the files it only writes the uninstall entry Windows lists
; under Settings > Apps, and for all users Tetra's COM class (see [Registry]).
;
; Tetra's own updater runs a newer setup with /VERYSILENT /SUPPRESSMSGBOXES /NORESTART
; /NOREDIRECTIONGUARD, and /LAUNCH to start Tetra again when it is done (with /BACKGROUND: in the
; background, no window). Without /LAUNCH (Tetra was quit) nothing starts; the next start is the new
; version.
;
; RedirectionGuard (#406): Inno Setup 6.7.0 and later turn on this Windows mitigation for Setup,
; and a process with it can't follow junctions a standard user made (Scoop's `current`: os error
; 448). 6.7.0 to 6.7.3 pass it on to the Tetra started by [Run], and so does 6.7.4 when Setup didn't
; have to ask for elevation, as in a per-user install; Tetra then starts itself again through the
; desktop shell (crates/app/src/platform/windows/redirection_guard.rs). An update is per-user and
; silent, so the updater turns the mitigation off for it (/NOREDIRECTIONGUARD); an install started
; by hand keeps it.
; Uninstalling runs `tetra.exe --uninstall --quiet` first (except an all-users install outside
; Program Files: see ExistingExeMayRun), which undoes what Tetra changed itself
; (the search service, "Open folders in Tetra", saved passwords, its data folders). Settings are
; kept or removed as asked; /KEEPSETTINGS or /REMOVESETTINGS answer for the in-app "Remove Tetra".

; 6.7.0 to 6.7.3 pass RedirectionGuard on to the programs [Run] starts (see above).
#if Ver < EncodeVer(6,7,4)
  #error Inno Setup 6.7.4 or later is needed (6.7.0 to 6.7.3 pass RedirectionGuard on to Tetra, #406)
#endif

#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
#ifndef Arch
  #define Arch "x64"
#endif
; Previews only: /DWizardMode=light or dark; releases follow Windows (dynamic).
#ifndef WizardMode
  #define WizardMode "dynamic"
#endif
#ifndef SourceExe
  #error Pass /DSourceExe=<path to tetra.exe>
#endif
#if Arch == "arm64"
  #define ArchSuffix "-arm64"
  #define ArchAllowed "arm64"
#else
  #define ArchSuffix ""
  #define ArchAllowed "x64compatible"
#endif

[Setup]
AppId={{6A1D4E83-0C57-4B92-A8F3-19E2C7D45B60}
AppName=Tetra
AppVersion={#AppVersion}
AppVerName=Tetra {#AppVersion}
AppPublisher=Tetra contributors
AppPublisherURL=https://github.com/Samek86/Tetra
AppSupportURL=https://github.com/Samek86/Tetra/issues
AppUpdatesURL=https://github.com/Samek86/Tetra
VersionInfoVersion={#Copy(AppVersion, 1, Pos("-", AppVersion + "-") - 1)}
VersionInfoProductName=Tetra
VersionInfoDescription=Tetra setup
DefaultDirName={autopf}\Tetra
DisableProgramGroupPage=yes
DisableReadyPage=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed={#ArchAllowed}
ArchitecturesInstallIn64BitMode={#ArchAllowed}
MinVersion=10.0.17763
OutputBaseFilename=tetra-{#AppVersion}{#ArchSuffix}-setup
SetupIconFile=..\crates\app\assets\brand\tetra.ico
UninstallDisplayIcon={app}\tetra.exe
UninstallDisplayName=Tetra
WizardStyle=modern {#WizardMode}
WizardSizePercent=100
WizardImageFile=wizard-100.bmp,wizard-125.bmp,wizard-150.bmp,wizard-175.bmp,wizard-200.bmp
WizardSmallImageFile=wizard-small-100.bmp,wizard-small-125.bmp,wizard-small-150.bmp,wizard-small-175.bmp,wizard-small-200.bmp
; Dynamic mode takes separate images for dark; the transparent ones work on both backgrounds.
WizardImageFileDynamicDark=wizard-100.bmp,wizard-125.bmp,wizard-150.bmp,wizard-175.bmp,wizard-200.bmp
WizardSmallImageFileDynamicDark=wizard-small-100.bmp,wizard-small-125.bmp,wizard-small-150.bmp,wizard-small-175.bmp,wizard-small-200.bmp
WizardImageAlphaFormat=defined
WizardImageStretch=no
WizardImageBackColor=$fbfbfb
WizardImageBackColorDynamicDark=$272727
Compression=lzma2/max
SolidCompression=yes
; Tetra is asked to quit first (PrepareToInstall); whatever is left is closed by Windows.
CloseApplications=force
CloseApplicationsFilter=tetra.exe
RestartApplications=no

; Tetra's ten UI languages. Japanese, Korean, German, Spanish, French, Brazilian Portuguese
; and Russian are official Inno Setup translations, bundled with it since 6.5.0 (this script
; needs 6.7.4 or later), so their .isl files are always there. Traditional and Simplified
; Chinese ship as unofficial translations in some versions, so they are used when present.
#define ZhTw FileExists(CompilerPath + "Languages\ChineseTraditional.isl")
#define ZhCn FileExists(CompilerPath + "Languages\ChineseSimplified.isl")

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "ja"; MessagesFile: "compiler:Languages\Japanese.isl"
Name: "ko"; MessagesFile: "compiler:Languages\Korean.isl"
#if ZhTw
Name: "zhtw"; MessagesFile: "compiler:Languages\ChineseTraditional.isl"
#endif
#if ZhCn
Name: "zhcn"; MessagesFile: "compiler:Languages\ChineseSimplified.isl"
#endif
Name: "de"; MessagesFile: "compiler:Languages\German.isl"
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "fr"; MessagesFile: "compiler:Languages\French.isl"
Name: "ptbr"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"
Name: "ru"; MessagesFile: "compiler:Languages\Russian.isl"

[Messages]
; The tasks page starts the install (no Ready page), and its button says so.
en.SelectTasksLabel2=Select the additional tasks you would like Setup to perform while installing [name], then click Install.
ja.SelectTasksLabel2=[name] のインストール中に行う追加のタスクを選択し、[インストール] をクリックしてください。
ko.SelectTasksLabel2=[name] 설치 중에 수행할 추가 작업을 선택한 다음 [설치]를 클릭하세요。
#if ZhTw
zhtw.SelectTasksLabel2=選取您希望安裝程式在安裝 [name] 時執行的其他工作，然後按一下 [安裝]。
#endif
#if ZhCn
zhcn.SelectTasksLabel2=选择您希望安装程序在安装 [name] 时执行的其他任务，然后单击“安装”。
#endif
de.SelectTasksLabel2=Wählen Sie die zusätzlichen Aufgaben aus, die Setup während der Installation von [name] ausführen soll, und klicken Sie dann auf Installieren.
es.SelectTasksLabel2=Seleccione las tareas adicionales que desea que el instalador realice durante la instalación de [name] y haga clic en Instalar.
fr.SelectTasksLabel2=Sélectionnez les tâches supplémentaires que le programme d'installation doit effectuer pendant l'installation de [name], puis cliquez sur Installer.
ptbr.SelectTasksLabel2=Selecione as tarefas adicionais que você deseja que o instalador execute ao instalar o [name] e clique em Instalar.
ru.SelectTasksLabel2=Выберите дополнительные задачи, которые программа установки должна выполнить при установке [name], затем нажмите «Установить».
#if Arch == "arm64"
; What Setup says on a PC `ArchitecturesAllowed` leaves out (a Windows too old has a message of its
; own). Its usual text blames the version of Windows (#1507).
en.WindowsVersionNotSupported=This is the ARM64 version of Tetra, for Windows PCs with an ARM processor. This PC needs the other one: tetra-{#AppVersion}-setup.exe, on the same download page.
#if ZhTw
zhtw.WindowsVersionNotSupported=這是 Tetra 的 ARM64 版，給使用 ARM 處理器的 Windows 電腦。這台電腦要用另一個安裝檔：同一個下載頁的 tetra-{#AppVersion}-setup.exe。
#endif
#if ZhCn
zhcn.WindowsVersionNotSupported=这是 Tetra 的 ARM64 版，给使用 ARM 处理器的 Windows 电脑。这台电脑要用另一个安装包：同一个下载页的 tetra-{#AppVersion}-setup.exe。
#endif
#endif

[CustomMessages]
en.KeepSettings=Keep your Tetra settings, pinned folders and workspaces for next time?
ja.KeepSettings=Tetra の設定、ピン留めしたフォルダー、ワークスペースを次回のために保持しますか？
ko.KeepSettings=다음 설치를 위해 Tetra 설정, 고정 폴더, 작업 영역을 유지하시겠습니까?
#if ZhTw
zhtw.KeepSettings=要保留 Tetra 的設定、釘選的資料夾和工作區，下次安裝時繼續使用嗎？
#endif
#if ZhCn
zhcn.KeepSettings=要保留 Tetra 的设置、固定的文件夹和工作区，下次安装时继续使用吗？
#endif
de.KeepSettings=Möchten Sie Ihre Tetra-Einstellungen, angehefteten Ordner und Arbeitsbereiche für das nächste Mal behalten?
es.KeepSettings=¿Desea conservar su configuración de Tetra, las carpetas fijadas y los espacios de trabajo para la próxima vez?
fr.KeepSettings=Conserver vos paramètres Tetra, vos dossiers épinglés et vos espaces de travail pour la prochaine fois ?
ptbr.KeepSettings=Manter suas configurações do Tetra, pastas fixadas e espaços de trabalho para a próxima vez?
ru.KeepSettings=Сохранить настройки Tetra, закреплённые папки и рабочие области для следующего раза?

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#SourceExe}"; DestDir: "{app}"; DestName: "tetra.exe"; Flags: ignoreversion

[Icons]
; The installed copy's AppUserModelID (`crates/platform/src/windows/app_id.rs`): pinned from
; these, Tetra shares the taskbar button of its windows (#589).
Name: "{autoprograms}\Tetra"; Filename: "{app}\tetra.exe"; AppUserModelID: "Samek86.Tetra"
Name: "{autodesktop}\Tetra"; Filename: "{app}\tetra.exe"; AppUserModelID: "Samek86.Tetra"; Tasks: desktopicon

[Registry]
; All users only (#451): "Open folders in Tetra" points folders at Tetra's COM class from HKCU, but a
; program running as administrator doesn't read per-user COM classes, so it got "Class not
; registered". The class in HKLM lets it reach Tetra; RunAs "Interactive User" makes COM start
; tetra.exe as the signed-in user, never as administrator. LaunchPermission and AccessPermission
; say who may start and call it (administrators and the interactive user, locally only) instead of
; leaving it to the machine defaults; the binary values are the security descriptors
; crates/core/src/folder_handler/machine.rs builds (launch_permission / access_permission), and
; must change with them. On its own (the setting off) nothing uses it. Uninstalling deletes both
; keys. A per-user install writes none of this, and Tetra never registers it machine-wide itself:
; the class would point every account at an exe one user can replace.
Root: HKLM; Subkey: "Software\Classes\CLSID\{{B7E4A1C2-9D30-4F58-8A16-3C5E7D90B214}"; ValueType: string; ValueName: ""; ValueData: "Tetra"; Flags: uninsdeletekey; Check: IsAdminInstallMode
Root: HKLM; Subkey: "Software\Classes\CLSID\{{B7E4A1C2-9D30-4F58-8A16-3C5E7D90B214}"; ValueType: string; ValueName: "AppID"; ValueData: "{{B7E4A1C2-9D30-4F58-8A16-3C5E7D90B214}"; Check: IsAdminInstallMode
Root: HKLM; Subkey: "Software\Classes\CLSID\{{B7E4A1C2-9D30-4F58-8A16-3C5E7D90B214}\LocalServer32"; ValueType: string; ValueName: ""; ValueData: """{app}\tetra.exe"""; Check: IsAdminInstallMode
Root: HKLM; Subkey: "Software\Classes\AppID\{{B7E4A1C2-9D30-4F58-8A16-3C5E7D90B214}"; ValueType: string; ValueName: "RunAs"; ValueData: "Interactive User"; Flags: uninsdeletekey; Check: IsAdminInstallMode
Root: HKLM; Subkey: "Software\Classes\AppID\{{B7E4A1C2-9D30-4F58-8A16-3C5E7D90B214}"; ValueType: binary; ValueName: "LaunchPermission"; ValueData: "01 00 04 90 14 00 00 00 24 00 00 00 00 00 00 00 34 00 00 00 01 02 00 00 00 00 00 05 20 00 00 00 20 02 00 00 01 02 00 00 00 00 00 05 20 00 00 00 20 02 00 00 02 00 34 00 02 00 00 00 00 00 18 00 0b 00 00 00 01 02 00 00 00 00 00 05 20 00 00 00 20 02 00 00 00 00 14 00 0b 00 00 00 01 01 00 00 00 00 00 05 04 00 00 00"; Check: IsAdminInstallMode
Root: HKLM; Subkey: "Software\Classes\AppID\{{B7E4A1C2-9D30-4F58-8A16-3C5E7D90B214}"; ValueType: binary; ValueName: "AccessPermission"; ValueData: "01 00 04 90 14 00 00 00 24 00 00 00 00 00 00 00 34 00 00 00 01 02 00 00 00 00 00 05 20 00 00 00 20 02 00 00 01 02 00 00 00 00 00 05 20 00 00 00 20 02 00 00 02 00 34 00 02 00 00 00 00 00 18 00 03 00 00 00 01 02 00 00 00 00 00 05 20 00 00 00 20 02 00 00 00 00 14 00 03 00 00 00 01 01 00 00 00 00 00 05 04 00 00 00"; Check: IsAdminInstallMode

[Run]
; Each Tetra started here says so (`--from-setup`, and 0 in `--after-update 0`): it starts itself
; again through the desktop shell, or the programs it opens stay tied to Setup (#414).
Filename: "{app}\tetra.exe"; Parameters: "--from-setup"; Description: "{cm:LaunchProgram,Tetra}"; Flags: nowait postinstall skipifsilent runasoriginaluser
; After an update Tetra reopens the tabs that were open (`--after-update`; 0: the old process is
; already gone, there is nothing to wait for).
Filename: "{app}\tetra.exe"; Parameters: "--after-update 0"; Check: LaunchAfterUpdate; Flags: nowait runasoriginaluser
; Updated while Tetra ran in the background with no window open: back in the background.
Filename: "{app}\tetra.exe"; Parameters: "--from-setup --background"; Check: LaunchInBackground; Flags: nowait runasoriginaluser

[Code]
var
  KeepSettings: Boolean;

function HasParam(Name: String): Boolean;
begin
  Result := Pos(Uppercase(Name), Uppercase(GetCmdTail)) > 0;
end;

{ Tetra's updater passes /LAUNCH so the new version starts when the silent update is done. }
function LaunchAfterUpdate: Boolean;
begin
  Result := WizardSilent and HasParam('/LAUNCH') and not HasParam('/BACKGROUND');
end;

{ /LAUNCH /BACKGROUND: Tetra ran in the background with no window, and goes back to that. }
function LaunchInBackground: Boolean;
begin
  Result := WizardSilent and HasParam('/LAUNCH') and HasParam('/BACKGROUND');
end;

{ Without the Ready page, the page before it starts the install: say so on its button. }
procedure CurPageChanged(CurPageID: Integer);
begin
  if CurPageID = wpSelectTasks then
    WizardForm.NextButton.Caption := SetupMessage(msgButtonInstall);
end;

{ Ask a running Tetra to quit before its exe is replaced. Nothing happens when none is running.
  The exe that is already there runs as the user who started Setup, never with Setup's own
  (possibly elevated) credentials: in an all-users install into a folder a standard user can
  write to, that exe could be one they planted, and running it elevated would hand them
  administrator. As the original user it can only do what that user already could, and a
  genuine Tetra runs as that user anyway, so --quit still reaches it. }
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Code: Integer;
begin
  Result := '';
  if FileExists(ExpandConstant('{app}\tetra.exe')) then
  begin
    { Returns once Tetra is gone (up to 10 s); whatever is left is closed by Windows. }
    ExecAsOriginalUser(ExpandConstant('{app}\tetra.exe'), '--quit', '', SW_HIDE,
      ewWaitUntilTerminated, Code);
  end;
end;

{ Whether the exe already in {app} may be run by the uninstaller. ExecAsOriginalUser is not
  supported at uninstall time, so an elevated uninstaller would run that exe elevated. That is
  only safe where a standard user cannot have replaced it: a per-user install (the uninstaller
  is not elevated at all), or an all-users install under Program Files. An all-users install
  anywhere else skips the cleanup run; the files, shortcuts and registry entries are still
  removed, and Tetra's own settings and data are left for the user to delete. }
function ExistingExeMayRun: Boolean;
var
  AppDir: String;
begin
  Result := True;
  if IsAdminInstallMode then
  begin
    AppDir := Lowercase(ExpandConstant('{app}')) + '\';
    Result := (Pos(Lowercase(ExpandConstant('{commonpf}')) + '\', AppDir) = 1) or
      (Pos(Lowercase(ExpandConstant('{commonpf32}')) + '\', AppDir) = 1);
  end;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  Params: String;
  Code, I: Integer;
begin
  if CurUninstallStep = usUninstall then
  begin
    if HasParam('/KEEPSETTINGS') then
      KeepSettings := True
    else if HasParam('/REMOVESETTINGS') then
      KeepSettings := False
    else if UninstallSilent then
      KeepSettings := True
    else
      KeepSettings := MsgBox(CustomMessage('KeepSettings'), mbConfirmation, MB_YESNO) = IDYES;
    Params := '--uninstall --quiet';
    if KeepSettings then
      Params := Params + ' --keep-settings';
    if ExistingExeMayRun then
      Exec(ExpandConstant('{app}\tetra.exe'), Params, '', SW_HIDE, ewWaitUntilTerminated, Code);
    { Tetra has quit, but Windows may hold its exe a moment longer: wait until it can go. }
    for I := 1 to 30 do
    begin
      if not FileExists(ExpandConstant('{app}\tetra.exe')) then
        Break;
      if DeleteFile(ExpandConstant('{app}\tetra.exe')) then
        Break;
      Sleep(500);
    end;
  end;
end;
