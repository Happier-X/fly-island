; 由 nsh/scripts/package.ps1 调用，所有输入均为副本内的显式暂存目录。
; 不调用 SignTool，不打包 NSH 默认 runner，不自动启动应用。
#ifndef AppVersion
  #error 缺少 /DAppVersion
#endif
#ifndef PackageDir
  #error 缺少 /DPackageDir
#endif
#ifndef OutputDir
  #error 缺少 /DOutputDir
#endif
#define AppName "灵动岛"
#define AppExe "focusd-island-host.exe"

[Setup]
; 与 Tauri 的 com.focusd.island 安装标识分离（AppId 保持不变，所以 4.0.0 是原地升级）。
AppId=com.focusd.island.nsh
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
VersionInfoVersion={#AppVersion}
DefaultDirName={localappdata}\Programs\FocuSD Island
DefaultGroupName={#AppName}
; 早期版本的程序组带 (NSH) 后缀，升级时改到新组名并清掉旧组。
UsePreviousGroup=no
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
DisableDirPage=no
DisableProgramGroupPage=no
AllowNoIcons=yes
UsePreviousAppDir=yes
UsePreviousTasks=yes
LicenseFile={#PackageDir}\LICENSE
InfoBeforeFile={#PackageDir}\UNSIGNED.txt
OutputDir={#OutputDir}
OutputBaseFilename=FocuSD-Island-{#AppVersion}-win-x64-setup
SetupIconFile=..\..\src-tauri\icons\icon.ico
UninstallDisplayIcon={app}\{#AppExe}
UninstallDisplayName={#AppName}
Uninstallable=yes
CreateUninstallRegKey=yes
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
; 不自动关闭或重启宿主，安装前由主人从托盘退出。
CloseApplications=no
RestartApplications=no

[Languages]
; 使用 Inno 自带语言，不下载语言包。应用本身的中英文不受影响。
Name: "english"; MessagesFile: "compiler:Default.isl"

[Messages]
InfoBeforeLabel=该应用和安装器未进行数字签名。仅在确认来源可信后继续安装。

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut / 创建桌面快捷方式"; Flags: unchecked
Name: "autostart"; Description: "Start with Windows / 开机自动启动"; Flags: checkedonce

[InstallDelete]
; 旧版程序组名带 (NSH) 后缀；不删掉会同时留着两套快捷方式。
Type: filesandordirs; Name: "{userprograms}\FocuSD Island (NSH)"
Type: files; Name: "{userprograms}\FocuSD Island\FocuSD Island.lnk"
Type: files; Name: "{userprograms}\FocuSD Island\Uninstall FocuSD Island.lnk"
Type: dirifempty; Name: "{userprograms}\FocuSD Island"
Type: files; Name: "{userprograms}\FocuSD Island.lnk"
Type: files; Name: "{userdesktop}\FocuSD Island.lnk"

[Files]
; 暂存输入只包含完整宿主，不混入默认 runner。
Source: "{#PackageDir}\{#AppExe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#PackageDir}\app.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#PackageDir}\nsh\app.json"; DestDir: "{app}\nsh"; Flags: ignoreversion
Source: "{#PackageDir}\nsh\assets\*"; DestDir: "{app}\nsh\assets"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "{#PackageDir}\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#PackageDir}\NOTICE"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#PackageDir}\AIRSNIP-THIRD-PARTY.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#PackageDir}\UNSIGNED.txt"; DestDir: "{app}"; Flags: ignoreversion

; 开机自启使用当前用户 Run 键，与宿主托盘菜单的“开机自启”开关共用同一项。
[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "FocuSD Island"; ValueData: """{app}\{#AppExe}"""; Tasks: autostart; Flags: uninsdeletevalue

[Icons]
Name: "{group}\{#AppName}"; Filename: "{app}\{#AppExe}"; WorkingDir: "{app}"
Name: "{group}\Uninstall {#AppName}"; Filename: "{uninstallexe}"
Name: "{userdesktop}\{#AppName}"; Filename: "{app}\{#AppExe}"; WorkingDir: "{app}"; Tasks: desktopicon

[Run]
; 只有应用内更新会重启；手动安装仍由用户自行启动。
Filename: "{app}\{#AppExe}"; Flags: nowait; Check: IsAppUpdate

[Code]
function OpenProcess(Access: LongWord; Inherit: Boolean; Pid: LongWord): THandle;
  external 'OpenProcess@kernel32.dll stdcall';
function WaitForSingleObject(Handle: THandle; Milliseconds: LongWord): LongWord;
  external 'WaitForSingleObject@kernel32.dll stdcall';
function CloseHandle(Handle: THandle): Boolean;
  external 'CloseHandle@kernel32.dll stdcall';

function IsAppUpdate: Boolean;
begin
  Result := ExpandConstant('{param:UPDATE|0}') <> '0';
end;

function InitializeSetup: Boolean;
var
  Handle: THandle;
begin
  Result := True;
  Handle := OpenProcess($00100000, False, StrToIntDef(ExpandConstant('{param:UPDATEPID|0}'), 0));
  if Handle <> 0 then
  begin
    Result := WaitForSingleObject(Handle, 30000) = 0;
    CloseHandle(Handle);
    if not Result then
      MsgBox('应用未能退出，更新已停止，请退出应用后重新运行安装器。', mbError, MB_OK);
  end;
end;
