Unicode true
Target amd64-unicode
RequestExecutionLevel user
SetCompressor zlib
SetDatablockOptimize on
!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "WinVer.nsh"
!include "x64.nsh"
!ifndef BINDIR
 !error "Set BINDIR to the application folder with axiom.exe and WebView2Loader.dll"
!endif
!ifndef WEBVIEW
 !error "Set WEBVIEW to the Microsoft Evergreen standalone x64 installer"
!endif
!define REG "Software\Microsoft\Windows\CurrentVersion\Uninstall\AXIOMQA"
!define EDGE "Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"
Name "AXIOM 1.0.0 QA"
OutFile "${OUTDIR}/AXIOM_1.0.0_x64_QA-setup.exe"
InstallDir "$LOCALAPPDATA\Programs\AXIOM-QA"
Icon "../src-tauri/icons/icon.ico"
VIProductVersion "1.0.0.0"
VIAddVersionKey "ProductName" "AXIOM"
VIAddVersionKey "FileDescription" "AXIOM 1.0.0 QA installer"
VIAddVersionKey "FileVersion" "1.0.0"
VIAddVersionKey "LegalCopyright" "AXIOM"
!define MUI_WELCOMEPAGE_TITLE "AXIOM 1.0.0 · QA"
!define MUI_WELCOMEPAGE_TEXT "Unsigned engineering build for isolated testing on Windows 10 or 11 x64. Do not use personal data. Close any running AXIOM instance before continuing. The offline Microsoft WebView2 Runtime will be installed if missing."
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
Function .onInit
 ${IfNot} ${AtLeastWin10}
  MessageBox MB_OK "Windows 10 or newer is required."
  Abort
 ${EndIf}
FunctionEnd
Function ReadRuntime
 ReadRegStr $0 HKLM "SOFTWARE\WOW6432Node\${EDGE}" "pv"
 ${If} $0 == ""
 ${OrIf} $0 == "0.0.0.0"
  ReadRegStr $0 HKCU "Software\${EDGE}" "pv"
 ${EndIf}
FunctionEnd
Section "AXIOM"
 SetShellVarContext current
 SetRegView 64
 Call ReadRuntime
 ${If} $0 == ""
 ${OrIf} $0 == "0.0.0.0"
  InitPluginsDir
  SetOutPath "$PLUGINSDIR"
  SetCompress off
  File "/oname=WebView2.exe" "${WEBVIEW}"
  SetCompress auto
  ExecWait '"$PLUGINSDIR\WebView2.exe" /silent /install' $1
  Call ReadRuntime
  ${If} $0 == ""
  ${OrIf} $0 == "0.0.0.0"
   MessageBox MB_OK|MB_ICONSTOP "WebView2 installation failed. Exit code $1."
   SetErrorLevel 2
   Abort
  ${EndIf}
 ${EndIf}
 SetOutPath "$INSTDIR"
 SetOverwrite on
 File "${BINDIR}/axiom.exe"
 File "${BINDIR}/WebView2Loader.dll"
 !ifdef EXTRADLL
  File "${EXTRADLL}"
 !endif
 File "../docs/USER_GUIDE_FA.md"
 File "../docs/RELEASE_NOTES.md"
 File "../THIRD_PARTY_NOTICES.md"
 File "../LICENSES.txt"
 WriteUninstaller "$INSTDIR\Uninstall.exe"
 CreateShortcut "$SMPROGRAMS\AXIOM QA.lnk" "$INSTDIR\axiom.exe"
 WriteRegStr HKCU "${REG}" "DisplayName" "AXIOM QA"
 WriteRegStr HKCU "${REG}" "DisplayVersion" "1.0.0"
 WriteRegStr HKCU "${REG}" "DisplayIcon" "$INSTDIR\axiom.exe"
 WriteRegStr HKCU "${REG}" "InstallLocation" "$INSTDIR"
 WriteRegStr HKCU "${REG}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
 WriteRegDWORD HKCU "${REG}" "NoModify" 1
 WriteRegDWORD HKCU "${REG}" "NoRepair" 1
SectionEnd
Section "Uninstall"
 SetShellVarContext current
 SetRegView 64
 Delete "$SMPROGRAMS\AXIOM QA.lnk"
 DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "AXIOM"
 DeleteRegKey HKCU "${REG}"
 Delete "$INSTDIR\axiom.exe"
 Delete "$INSTDIR\WebView2Loader.dll"
 Delete "$INSTDIR\libunwind.dll"
 Delete "$INSTDIR\USER_GUIDE_FA.md"
 Delete "$INSTDIR\RELEASE_NOTES.md"
 Delete "$INSTDIR\THIRD_PARTY_NOTICES.md"
 Delete "$INSTDIR\LICENSES.txt"
 Delete "$INSTDIR\Uninstall.exe"
 RMDir "$INSTDIR"
SectionEnd
