; The elevated logon task points at this executable, so it has to go before
; the uninstaller removes the files. schtasks is the Task Scheduler's own CLI.
!macro NSIS_HOOK_PREUNINSTALL
  nsExec::Exec '"$SYSDIR\schtasks.exe" /Delete /TN "Seraphine Rust Autostart" /F'
!macroend
