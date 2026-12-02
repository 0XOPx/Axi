!include "MUI2.nsh"
!include "FileFunc.nsh"
!include "LogicLib.nsh"

Name "Axi"
OutFile "Axi-Setup.exe"
InstallDir "$PROGRAMFILES64\Axi"
RequestExecutionLevel admin
Unicode True

!define MUI_ABORTWARNING
!define MUI_ICON "installer\axi.ico"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Section "Axi" SEC_MAIN
  SetOutPath "$INSTDIR"
  File "target\release\axi.exe"
  Rename "$INSTDIR\axi.exe" "$INSTDIR\Axi-Windows-x64.exe"
  File "axi.bat"
  SetOutPath "$INSTDIR\stdlib"
  File /r "stdlib\*"
  SetOutPath "$INSTDIR"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateDirectory "$SMPROGRAMS\Axi"
  CreateShortcut "$SMPROGRAMS\Axi\Axi Command Prompt.lnk" "$COMSPEC" '/k "$INSTDIR\axi.bat"'
  CreateShortcut "$SMPROGRAMS\Axi\Uninstall Axi.lnk" "$INSTDIR\Uninstall.exe"
  nsExec::ExecToLog 'powershell.exe -NoProfile -ExecutionPolicy Bypass -Command "$p=[Environment]::GetEnvironmentVariable(''Path'',''User''); $parts=@($p -split '';'' | Where-Object { $_ -and $_.TrimEnd(''\'') -ne ''$INSTDIR''.TrimEnd(''\'') }); $parts += ''$INSTDIR''; [Environment]::SetEnvironmentVariable(''Path'',($parts -join '';''),''User'')"'
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Axi" "DisplayName" "Axi"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Axi" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Axi" "InstallLocation" "$INSTDIR"
SectionEnd

Section "Uninstall"
  nsExec::ExecToLog 'powershell.exe -NoProfile -ExecutionPolicy Bypass -Command "$p=[Environment]::GetEnvironmentVariable(''Path'',''User''); $parts=@($p -split '';'' | Where-Object { $_ -and $_.TrimEnd(''\'') -ne ''$INSTDIR''.TrimEnd(''\'') }); [Environment]::SetEnvironmentVariable(''Path'',($parts -join '';''),''User'')"'
  Delete "$SMPROGRAMS\Axi\Axi Command Prompt.lnk"
  Delete "$SMPROGRAMS\Axi\Uninstall Axi.lnk"
  RMDir "$SMPROGRAMS\Axi"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Axi"
  RMDir /r "$INSTDIR\stdlib"
  Delete "$INSTDIR\Axi-Windows-x64.exe"
  Delete "$INSTDIR\axi.bat"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
SectionEnd
