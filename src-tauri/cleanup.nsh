!include "FileFunc.nsh"
; The launcher registers only the quoted executable, without arguments.
; Preserve user preferences during an updater-driven replacement.
!macro NSIS_HOOK_POSTUNINSTALL
  Push $0
  Push $1
  ${GetParameters} $0
  ClearErrors
  ${GetOptions} $0 "/UPDATE" $1
  IfErrors +2
    Goto axiom_cleanup_done
  ClearErrors
  ReadRegStr $0 HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "AXIOM"
  StrCmp $0 '"$INSTDIR\axiom.exe"' 0 axiom_cleanup_done
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "AXIOM"
  axiom_cleanup_done:
  ClearErrors
  Pop $1
  Pop $0
!macroend
