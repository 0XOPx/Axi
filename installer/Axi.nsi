!include "MUI2.nsh"

!ifndef AXI_ARCH
  !define AXI_ARCH "x64"
!endif

!ifndef AXI_BINARY
  !define AXI_BINARY "..\target\release\axi.exe"
!endif

Name "Axi"
!if "${AXI_ARCH}" == "x86"
  OutFile "..\Axi-Setup-x86.exe"
  InstallDir "$PROGRAMFILES32\Axi"
!else if "${AXI_ARCH}" == "ARM64"
  OutFile "..\Axi-Setup-ARM64.exe"
  InstallDir "$PROGRAMFILES64\Axi"
!else
  OutFile "..\Axi-Setup.exe"
  InstallDir "$PROGRAMFILES64\Axi"
!endif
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
  Delete "$INSTDIR\Axi-Windows-x64.exe"
  Delete "$INSTDIR\Axi-Windows-x86.exe"
  Delete "$INSTDIR\Axi-Windows-ARM64.exe"
  File "${AXI_BINARY}"
  Rename "$INSTDIR\axi.exe" "$INSTDIR\Axi-Windows-${AXI_ARCH}.exe"
  File "..\axi.bat"
  File "path.ps1"
  SetOutPath "$INSTDIR\stdlib"
  File /r "..\stdlib\*"
  SetOutPath "$INSTDIR"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateDirectory "$SMPROGRAMS\Axi"
  CreateShortcut "$SMPROGRAMS\Axi\Axi Command Prompt.lnk" "$SYSDIR\cmd.exe" '/k "$INSTDIR\axi.bat"'
  CreateShortcut "$SMPROGRAMS\Axi\Uninstall Axi.lnk" "$INSTDIR\Uninstall.exe"
  nsExec::ExecToLog 'powershell.exe -NoProfile -ExecutionPolicy Bypass -File "$INSTDIR\path.ps1" -Action Install -InstallPath "$INSTDIR"'
SectionEnd

Section "Uninstall"
  nsExec::ExecToLog 'powershell.exe -NoProfile -ExecutionPolicy Bypass -File "$INSTDIR\path.ps1" -Action Remove -InstallPath "$INSTDIR"'
  Delete "$SMPROGRAMS\Axi\Axi Command Prompt.lnk"
  Delete "$SMPROGRAMS\Axi\Uninstall Axi.lnk"
  RMDir "$SMPROGRAMS\Axi"
  RMDir /r "$INSTDIR\stdlib"
  Delete "$INSTDIR\Axi-Windows-x64.exe"
  Delete "$INSTDIR\Axi-Windows-x86.exe"
  Delete "$INSTDIR\Axi-Windows-ARM64.exe"
  Delete "$INSTDIR\axi.bat"
  Delete "$INSTDIR\path.ps1"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
SectionEnd
