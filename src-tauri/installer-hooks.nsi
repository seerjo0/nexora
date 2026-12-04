; Nexora 4.0.0 — installer hooks (NSIS).
; After install/uninstall, force Windows to refresh the icon cache for the
; shortcuts + installed exe so the NEW icon appears in Explorer / taskbar / Start
; menu (the shell aggressively caches icons by path).
!include "WinMessages.nsh"

!macro NSIS_HOOK_POSTINSTALL
  ; Notifica o shell de que associações/ícones mudaram (refresh de cache de ícone)
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0x0000, p 0, p 0)' ; SHCNE_ASSOCCHANGED
  ; também atualiza imagens (SHCNE_UPDATEIMAGE = 0x8000, SHCNF_FLUSH|SHCNF_FLUSHNOWAIT)
  System::Call 'shell32::SHChangeNotify(i 0x00008000, i 0x1000, p 0, p 0)'
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0x0000, p 0, p 0)'
!macroend
