; Instalador simulado para comprobar los dos puntos de cierre sin modificar el registro.
Unicode true
RequestExecutionLevel user
SilentInstall silent
SilentUnInstall silent
OutFile "..\target\installer\test-hooks.exe"
!define TAURIDIR "${__FILEDIR__}\.."
!include "${TAURIDIR}\installer\hooks.nsh"
!macro CheckIfAppIsRunning path product
  !error "Original macro was not replaced"
!macroend
Section
  IfFileExists "$EXEDIR\fixture-only\software-escritorio.exe" +2 0
  Abort
  StrCpy $INSTDIR "$EXEDIR\fixture-only"
  !insertmacro NSIS_HOOK_PREINSTALL
  !insertmacro CheckIfAppIsRunning "$INSTDIR\software-escritorio.exe" "Test"
  WriteUninstaller "$EXEDIR\test-hooks-un.exe"
  SetErrorLevel 0
SectionEnd
Section Uninstall
  StrCpy $INSTDIR "$EXEDIR\fixture-only"
  !insertmacro NSIS_HOOK_PREUNINSTALL
  !insertmacro CheckIfAppIsRunning "$INSTDIR\software-escritorio.exe" "Test"
  SetErrorLevel 0
SectionEnd
