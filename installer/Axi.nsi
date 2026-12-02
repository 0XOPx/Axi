!include "MUI2.nsh"

Name "Axi"
OutFile "Axi-Setup.exe"
InstallDir "$PROGRAMFILES64\Axi"
RequestExecutionLevel admin
Unicode True

!define MUI_ABORTWARNING
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Section "Axi"
  SetOutPath "$INSTDIR"
  File "target\release\axi.exe"
  Rename "$INSTDIR\axi.exe" "$INSTDIR\Axi-Windows-x64.exe"
  File "axi.bat"
  File "installer\path.ps1"
  SetOutPath "$INSTDIR\stdlib"
  File /r "stdlib\*"
  SetOutPath "$INSTDIR"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateDirectory "$SMPROGRAMS\Axi"
  CreateShortcut "$SMPROGRAMS\Axi\Axi Command Prompt.lnk" "$COMSPEC" '/k "$INSTDIR\axi.bat"'
  CreateShortcut "$SMPROGRAMS\Axi\Uninstall Axi.lnk" "$INSTDIR\Uninstall.exe"
  nsExec::ExecToLog 'powershell.exe -NoProfile -ExecutionPolicy Bypass -File "$INSTDIR\path.ps1" -Action Install -InstallPath "$INSTDIR"'
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Axi" "DisplayName" "Axi"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Axi" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Axi" "InstallLocation" "$INSTDIR"
SectionEnd

Section "Uninstall"
  nsExec::ExecToLog 'powershell.exe -NoProfile -ExecutionPolicy Bypass -File "$INSTDIR\path.ps1" -Action Remove -InstallPath "$INSTDIR"'
  Delete "$SMPROGRAMS\Axi\Axi Command Prompt.lnk"
  Delete "$SMPROGRAMS\Axi\Uninstall Axi.lnk"
  RMDir "$SMPROGRAMS\Axi"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Axi"
  RMDir /r "$INSTDIR\stdlib"
  Delete "$INSTDIR\Axi-Windows-x64.exe"
  Delete "$INSTDIR\axi.bat"
  Delete "$INSTDIR\path.ps1"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
SectionEnd
