; Seraphine Rust — Chinese installer.
; Requires Inno Setup 6.3+ (ArchitecturesAllowed=x64compatible); CI compiles it
; with the latest stable Inno Setup 7.x.
;
; The version comes from the command line as /DAppVersion=<version>, which is
; the documented way to parameterise a script. A local run may still export
; SERAPHINE_INSTALLER_VERSION instead (kept for backwards compatibility).
#ifndef AppVersion
  #define AppVersion GetEnv("SERAPHINE_INSTALLER_VERSION")
#endif
#if AppVersion == ""
  #error AppVersion is required: pass /DAppVersion=<version> or set SERAPHINE_INSTALLER_VERSION
#endif
#define AppName "Seraphine Rust"
#define AppExe "seraphine-app.exe"
#define SourceExe "..\rust\app\src-tauri\target\release\seraphine-app.exe"
; `tauri build` copies bundle.resources here; the file list below ships it when
; the folder exists (a clean CI checkout only carries the tracked `.gitkeep`).
#define SourceResources "..\rust\app\src-tauri\target\release\theme-assets"

[Setup]
AppId={{8f3c2a1e-6b7d-4c5e-9a0f-2d1b3c4e5f67}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher=Mcloud
AppPublisherURL=https://gitee.com/wxbns/seraphine-rust
AppSupportURL=https://gitee.com/wxbns/seraphine-rust/issues
AppUpdatesURL=https://gitee.com/wxbns/seraphine-rust/releases
AppComments=英雄联盟战绩查询与辅助工具（Rust/Tauri 版）
AppContact=Mcloud
VersionInfoVersion={#AppVersion}.0
VersionInfoProductName={#AppName}
VersionInfoProductVersion={#AppVersion}
VersionInfoCopyright=Copyright © 2026 Mcloud
DefaultDirName={localappdata}\{#AppName}
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
ShowLanguageDialog=no
LicenseFile=eula.zh-CN.txt
OutputDir=Output
OutputBaseFilename=SeraphineRust-{#AppVersion}-setup-zh
SetupIconFile=..\rust\app\src-tauri\icons\icon.ico
UninstallDisplayIcon={app}\{#AppExe}
UninstallDisplayName={#AppName}
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
PrivilegesRequired=lowest
CloseApplications=yes
RestartApplications=no
SetupLogging=yes

[Languages]
Name: "chinesesimplified"; MessagesFile: "ChineseSimplified.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: checkedonce

[InstallDelete]
; Inno never removes files a newer build no longer ships. The artwork moved to
; WebP, so drop the previous theme-assets payload before copying the new one.
Type: filesandordirs; Name: "{app}\theme-assets"
; The legacy NSIS uninstaller removes its registry row but may leave its own
; executable behind; it is never needed once the Inno uninstaller exists.
Type: files; Name: "{app}\uninstall.exe"

[Files]
Source: "{#SourceExe}"; DestDir: "{app}"; DestName: "{#AppExe}"; Flags: ignoreversion
Source: "ChineseSimplified-LICENSE.txt"; DestDir: "{app}\ThirdPartyLicenses"; Flags: ignoreversion
; Optional: matches the NSIS payload when the build produced the curated
; artwork (local release builds); skipped on a clean checkout.
Source: "{#SourceResources}\*"; DestDir: "{app}\theme-assets"; Excludes: ".gitkeep"; Flags: ignoreversion recursesubdirs createallsubdirs skipifsourcedoesntexist

[Icons]
Name: "{group}\{#AppName}"; Filename: "{app}\{#AppExe}"
Name: "{group}\卸载 {#AppName}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExe}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#AppExe}"; Description: "{cm:LaunchProgram,{#AppName}}"; Flags: nowait postinstall skipifsilent

[UninstallRun]
; The optional elevated logon task points at this exe; remove it on uninstall.
Filename: "{sys}\schtasks.exe"; Parameters: "/Delete /TN ""Seraphine Rust Autostart"" /F"; Flags: runhidden; RunOnceId: "RemoveSeraphineAutostart"

[Code]
function WebView2Installed: Boolean;
begin
  Result :=
    RegKeyExists(HKLM, 'SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}') or
    RegKeyExists(HKLM, 'SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}') or
    RegKeyExists(HKCU, 'Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}');
end;

function LegacyInstallPresent: Boolean;
var
  LegacyDir: String;
begin
  LegacyDir := ExpandConstant('{localappdata}\Programs\{#AppName}');
  Result :=
    FileExists(LegacyDir + '\unins000.exe') or
    FileExists(LegacyDir + '\{#AppExe}');
end;

/// The Inno package replaces the NSIS build in the same directory, but NSIS
/// keeps its own "Apps & features" row. Run its uninstaller silently first so
/// exactly one Seraphine Rust entry remains. Best effort: a failure is logged
/// and the install continues.
function RemovePreviousNsisInstall: Boolean;
var
  Uninstaller: String;
  ResultCode: Integer;
begin
  Result := True;
  Uninstaller := ExpandConstant('{app}\uninstall.exe');
  if not FileExists(Uninstaller) then
    Exit;
  if not Exec(Uninstaller, '/S _?=' + ExpandConstant('{tmp}'), '', SW_HIDE,
    ewWaitUntilTerminated, ResultCode) then
    Result := False
  else if ResultCode <> 0 then
    Result := False;
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssInstall then
    if not RemovePreviousNsisInstall() then
      Log('legacy NSIS uninstaller did not complete; continuing');
end;

function InitializeSetup: Boolean;
begin
  Result := True;
  if not WebView2Installed then
  begin
    MsgBox('未检测到 Microsoft Edge WebView2 运行时。' + #13#10 +
      'Seraphine Rust 依赖 WebView2 显示界面，请先从微软官网安装 ' +
      '“Microsoft Edge WebView2 Runtime” 后再运行安装程序。',
      mbError, MB_OK);
    Result := False;
    Exit;
  end;
  if LegacyInstallPresent then
  begin
    if MsgBox('检测到旧版 Seraphine Rust 安装在：' + #13#10 +
      ExpandConstant('{localappdata}\Programs\{#AppName}') + #13#10#13#10 +
      '本版本改用与自动更新一致的安装目录。建议先卸载旧版再安装，' +
      '否则“应用和功能”中可能出现两个条目。' + #13#10#13#10 +
      '是否仍要继续安装？',
      mbConfirmation, MB_YESNO) = IDNO then
      Result := False;
  end;
end;