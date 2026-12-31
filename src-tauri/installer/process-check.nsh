!macro CheckIfAppIsRunning executablePath productName
  InitPluginsDir
  Push $0
  File /oname=$PLUGINSDIR\close.exe "${TAURIDIR}\target\installer\close.exe"
  desktop_retry:
    ClearErrors
    StrCpy $0 1
    ExecWait '"$PLUGINSDIR\close.exe" "${executablePath}"' $0
    IfErrors desktop_locked
    StrCmp $0 0 0 desktop_locked
    IfFileExists "${executablePath}" 0 desktop_ready
    ; OPEN_EXISTING solicita el permiso necesario sin escribir ni eliminar el archivo.
    ; Se permite que otros procesos mantengan lecturas compartidas.
    !ifdef DesktopRemoving
      !define DesktopAccess 0x10000 ; DELETE
    !else
      !define DesktopAccess 0x40000000 ; GENERIC_WRITE
    !endif
    System::Call 'kernel32::CreateFileW(w "${executablePath}", i ${DesktopAccess}, i 7, p 0, i 3, i 0, p 0) p.r0'
    !undef DesktopAccess
    StrCmp $0 -1 desktop_locked
    System::Call 'kernel32::CloseHandle(p r0)'
    Goto desktop_ready
  ; Si el cierre o el acceso falla, el usuario puede reintentar sin perder la instalación.
  desktop_locked:
    MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "Windows mantiene bloqueado ${productName}. Guarde su trabajo, cierre la aplicacion en otras sesiones y reintente. Si persiste, reinicie Windows." /SD IDCANCEL IDRETRY desktop_retry
    Pop $0
    Abort "Windows mantiene bloqueado ${productName}."
  desktop_ready:
    Pop $0
    ClearErrors
!macroend
