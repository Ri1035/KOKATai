; KOKATai NSIS hooks.
; Program files live in %LOCALAPPDATA%\Programs\KOKATai (set by installer.nsi),
; while user data stays in %LOCALAPPDATA%\KOKATai and is never overwritten here.

Var KokataiSeededConfig

!macro NSIS_HOOK_PREINSTALL
  ; Let a running KOKATai flush its database and close cleanly before files are replaced.
  ${If} ${FileExists} "$INSTDIR\kokatai.exe"
    nsExec::ExecToLog '"$INSTDIR\kokatai.exe" --quit'
    Pop $0
    Sleep 900
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTINSTALL
  ; First install only: match the ZIP installer's default of starting with Windows.
  ; Existing AppConfig.json files are left untouched, including users who disabled startup.
  StrCpy $KokataiSeededConfig 0
  ${IfNot} ${FileExists} "$LOCALAPPDATA\KOKATai\Data\AppConfig.json"
    CreateDirectory "$LOCALAPPDATA\KOKATai\Data"
    FileOpen $0 "$LOCALAPPDATA\KOKATai\Data\AppConfig.json" w
    FileWrite $0 '{"General":{"IsStartatboot":true}}'
    FileClose $0
    StrCpy $KokataiSeededConfig 1
  ${EndIf}
  ${If} $KokataiSeededConfig = 1
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "${PRODUCTNAME}" '"$INSTDIR\kokatai.exe" --selfStart'
  ${EndIf}
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  ${If} ${FileExists} "$INSTDIR\kokatai.exe"
    nsExec::ExecToLog '"$INSTDIR\kokatai.exe" --quit'
    Pop $0
    Sleep 900
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ; Older ZIP/install.ps1 versions copied documentation and screenshots into the
  ; installation directory. NSIS does not know about those files, so remove them
  ; to keep uninstall complete. User data in %LOCALAPPDATA%\KOKATai is separate.
  Delete "$INSTDIR\README.md"
  Delete "$INSTDIR\CHANGELOG.md"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\VERSION"
  Delete "$INSTDIR\install.ps1"
  RmDir /r "$INSTDIR\docs"

  ; Tauri removes %LOCALAPPDATA%\${BUNDLEID}; KOKATai's real data directory is
  ; %LOCALAPPDATA%\KOKATai, so honor the uninstaller's explicit delete-data option here.
  ${If} $DeleteAppDataCheckboxState = 1
  ${AndIf} $UpdateMode <> 1
    RmDir /r "$LOCALAPPDATA\KOKATai"
  ${EndIf}
!macroend
