!macro ZUI_REMOVE_RUNTIME_DATA
  DetailPrint "Removing ZUI runtime data..."
  RMDir /r "$INSTDIR\data"
  RMDir /r "$APPDATA\ZUI"
  RMDir /r "$LOCALAPPDATA\ZUI"
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  IfSilent finish_user_data
  MessageBox MB_YESNO|MB_ICONQUESTION "Remove ZUI settings, logs and test results?" IDYES remove_user_data IDNO keep_user_data
  remove_user_data:
    !insertmacro ZUI_REMOVE_RUNTIME_DATA
    Goto finish_user_data
  keep_user_data:
    DetailPrint "Keeping ZUI user data."
  finish_user_data:
    RMDir "$INSTDIR"
!macroend
!define ZUI_SETUP_SOURCE "${__FILEDIR__}"

!macro ZUI_RUN_SETUP_WIZARD
  InitPluginsDir
  SetOutPath "$PLUGINSDIR"
  File "/oname=setup-wizard.ps1" "${ZUI_SETUP_SOURCE}\setup-wizard.ps1"
  File "/oname=zui.png" "${ZUI_SETUP_SOURCE}\icons\zui.png"
  System::Call 'Kernel32::SetEnvironmentVariableW(w "ZUI_SETUP_EXE", w "$EXEPATH") i.r0'
  System::Call 'Kernel32::SetEnvironmentVariableW(w "ZUI_SETUP_DIR", w "$INSTDIR") i.r0'
  System::Call 'Kernel32::SetEnvironmentVariableW(w "ZUI_SETUP_VERSION", w "${VERSION}") i.r0'
  System::Call 'Kernel32::SetEnvironmentVariableW(w "ZUI_SETUP_BINARY", w "${MAINBINARYNAME}.exe") i.r0'
  nsExec::ExecToLog '"$SYSDIR\WindowsPowerShell\v1.0\powershell.exe" -NoLogo -NoProfile -NonInteractive -STA -ExecutionPolicy Bypass -File "$PLUGINSDIR\setup-wizard.ps1"'
  Pop $0
  ${If} $0 != 0
  ${AndIf} $0 != 1
    MessageBox MB_OK|MB_ICONEXCLAMATION "$(ZuiSetupFailed)"
    StrCpy $0 2
  ${EndIf}
  SetErrorLevel $0
  SetOutPath "$TEMP"
  Quit
!macroend
