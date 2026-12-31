; Al actualizar se preselecciona conservar la instalación. El desinstalador anterior
; podría intentar cerrar servicios ajenos que mantienen abierto el archivo.
!define MUI_CUSTOMFUNCTION_GUIINIT DesktopUpgradeDefaults
!macro NSIS_HOOK_PREFINISHPAGE
  Function DesktopUpgradeDefaults
    Push $0
    ReadRegStr $0 SHCTX "${UNINSTKEY}" "DisplayVersion"
    ${If} $0 != ""
      nsis_tauri_utils::SemverCompare "${VERSION}" $0
      Pop $0
      ${If} $0 == 1
        StrCpy $ReinstallPageCheck 2
      ${EndIf}
    ${EndIf}
    Pop $0
    ClearErrors
  FunctionEnd
!macroend

; Sustituye la comprobación general de Restart Manager por el asistente de ruta
; exacta y una prueba de acceso al archivo que no modifica su contenido.
!macro DesktopProcessCheck
  !macroundef CheckIfAppIsRunning
  !include "${TAURIDIR}\installer\process-check.nsh"
!macroend
!macro NSIS_HOOK_PREINSTALL
  !insertmacro DesktopProcessCheck
!macroend
!macro NSIS_HOOK_PREUNINSTALL
  !define DesktopRemoving
  !insertmacro DesktopProcessCheck
!macroend
