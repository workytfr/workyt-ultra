Unicode true
RequestExecutionLevel user
ManifestDPIAware true
ManifestSupportedOS all
SetCompressor /SOLID lzma
SetCompressorDictSize 32
!include "MUI2.nsh"
!include "x64.nsh"
!include "WinVer.nsh"
!include "FileFunc.nsh"

!ifdef QA
  !define PRODUCT "Workyt Ultra QA ${QA}"
  !define EXT ".wkt-qa-${QA}"
  !define PROGID "WorkytUltra.QA.${QA}"
!else
  !define PRODUCT "Workyt Ultra"
  !define EXT ".wkt"
  !define PROGID "WorkytUltra.Fiche"
!endif
!define ARP "Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCT}"
!define CLASS "Software\Classes\${PROGID}"
!define ASSOC "Software\Classes\${EXT}"
!define BIN "workyt-ultra.exe"
!define MUI_ICON "..\..\assets\brand\workyt-ultra.ico"
!define MUI_UNICON "..\..\assets\brand\workyt-ultra.ico"
Name "${PRODUCT}"
OutFile "${OUTPUT}"
InstallDir "$LOCALAPPDATA\Programs\${PRODUCT}"
BrandingText "Workyt Ultra  ·  ${VERSION}"
VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "${PRODUCT}"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "FileDescription" "Installation de ${PRODUCT}"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "CompanyName" "Workyt"
VIAddVersionKey "LegalCopyright" "Workyt"
!ifdef SIGN_SETTINGS
  !uninstfinalize '"${SIGN_PS}" -NoProfile -NonInteractive -File "${SIGN_SCRIPT}" -Settings "${SIGN_SETTINGS}" -FilePath "%1"' = 0
!endif

!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "French"

Function .onInit
  ${IfNot} ${RunningX64}
  ${OrIfNot} ${AtLeastWin10}
    MessageBox MB_OK|MB_ICONSTOP "Workyt Ultra nécessite Windows 10 ou 11 en 64 bits." /SD IDOK
    Abort
  ${EndIf}
  SetRegView 64
  SetShellVarContext current
  ; Ne jamais déployer dans un dossier arbitraire passé avec /D.
  StrCpy $INSTDIR "$LOCALAPPDATA\Programs\${PRODUCT}"
  ; La fenêtre relance ce même fichier en mode silencieux après validation.
  IfSilent silent
    InitPluginsDir
    SetOutPath "$PLUGINSDIR"
    File /oname=WorkytSetup.exe "${UI_EXE}"
    ClearErrors
    ExecWait '"$PLUGINSDIR\WorkytSetup.exe" "$EXEPATH"' $0
    ${If} ${Errors}
      MessageBox MB_ICONSTOP|MB_OK "Impossible de lancer l’installation de Workyt Ultra." /SD IDOK
      SetErrorLevel 2
    ${Else}
      SetErrorLevel $0
    ${EndIf}
    Quit
  silent:
FunctionEnd

Function un.onInit
  SetRegView 64
  SetShellVarContext current
  ${If} $INSTDIR != "$LOCALAPPDATA\Programs\${PRODUCT}"
    Abort
  ${EndIf}
FunctionEnd

Function CreateDesktop
  CreateShortcut "$DESKTOP\${PRODUCT}.lnk" "$INSTDIR\${BIN}"
FunctionEnd

Section
  ClearErrors
  SetOutPath "$INSTDIR"
  SetOverwrite on
  File "${PAYLOAD}\${BIN}"
  File "${PAYLOAD}\vcruntime140.dll"
  File "${PAYLOAD}\Exemples.zip"
  File "${PAYLOAD}\Notices.zip"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateDirectory "$SMPROGRAMS\${PRODUCT}"
  CreateShortcut "$SMPROGRAMS\${PRODUCT}\${PRODUCT}.lnk" "$INSTDIR\${BIN}"
  CreateShortcut "$SMPROGRAMS\${PRODUCT}\Guide et exemples.lnk" "$INSTDIR\Exemples.zip"
  CreateShortcut "$SMPROGRAMS\${PRODUCT}\Licences et sources.lnk" "$INSTDIR\Notices.zip"
  WriteRegStr HKCU "${ARP}" "DisplayName" "${PRODUCT}"
  WriteRegStr HKCU "${ARP}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${ARP}" "Publisher" "Workyt"
  WriteRegStr HKCU "${ARP}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${ARP}" "DisplayIcon" "$INSTDIR\${BIN},0"
  WriteRegStr HKCU "${ARP}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "${ARP}" "QuietUninstallString" '"$INSTDIR\Uninstall.exe" /S'
  WriteRegDWORD HKCU "${ARP}" "NoModify" 1
  WriteRegDWORD HKCU "${ARP}" "NoRepair" 1
  IfErrors failed
  ${GetParameters} $R0
  ClearErrors
  ${GetOptions} $R0 "/DESKTOP" $R1
  ${IfNot} ${Errors}
    Call CreateDesktop
    IfErrors failed
  ${EndIf}
  ClearErrors
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  WriteRegDWORD HKCU "${ARP}" "EstimatedSize" $0
  ReadRegStr $0 HKCR "${EXT}" ""
  ClearErrors
  ${If} $0 == ""
    WriteRegStr HKCU "${ASSOC}" "" "${PROGID}"
  ${EndIf}
  WriteRegStr HKCU "${ASSOC}\OpenWithProgids" "${PROGID}" ""
  WriteRegStr HKCU "${CLASS}" "" "Fiche Workyt Ultra"
  WriteRegStr HKCU "${CLASS}\DefaultIcon" "" '"$INSTDIR\${BIN}",-2'
  WriteRegStr HKCU "${CLASS}\shell\open" "FriendlyAppName" "Workyt Ultra"
  WriteRegStr HKCU "${CLASS}\shell\open\command" "" '"$INSTDIR\${BIN}" "%1"'
  IfErrors failed
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
  Goto done
  failed:
    SetErrorLevel 2
    Abort
  done:
SectionEnd

Section "Uninstall"
  ClearErrors
  Delete "$INSTDIR\${BIN}"
  ${If} ${Errors}
    MessageBox MB_OK|MB_ICONSTOP "Ferme Workyt Ultra avant de relancer la désinstallation." /SD IDOK
    SetErrorLevel 1
    Abort
  ${EndIf}
  ReadRegStr $0 HKCU "${CLASS}\shell\open\command" ""
  ${If} $0 == '"$INSTDIR\${BIN}" "%1"'
    ReadRegStr $1 HKCU "${ASSOC}" ""
    ${If} $1 == "${PROGID}"
      DeleteRegValue HKCU "${ASSOC}" ""
    ${EndIf}
    DeleteRegValue HKCU "${ASSOC}\OpenWithProgids" "${PROGID}"
    DeleteRegKey /ifempty HKCU "${ASSOC}\OpenWithProgids"
    DeleteRegKey /ifempty HKCU "${ASSOC}"
    DeleteRegKey HKCU "${CLASS}"
    System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
  ${EndIf}
  DeleteRegKey HKCU "${ARP}"
  Delete "$DESKTOP\${PRODUCT}.lnk"
  Delete "$SMPROGRAMS\${PRODUCT}\${PRODUCT}.lnk"
  Delete "$SMPROGRAMS\${PRODUCT}\Guide et exemples.lnk"
  Delete "$SMPROGRAMS\${PRODUCT}\Licences et sources.lnk"
  RMDir "$SMPROGRAMS\${PRODUCT}"
  Delete "$INSTDIR\vcruntime140.dll"
  Delete "$INSTDIR\Exemples.zip"
  Delete "$INSTDIR\Notices.zip"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
SectionEnd
