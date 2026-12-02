; Per-user install with a separate directory and uninstall registration.
; A fixed directory keeps upgrades and removals scoped to this desktop.
!ifdef HOSTED_X86_STUB
  ; The vendor portable compiler supplies x86 stubs. On the x64 runner,
  ; the setup runs under WoW64 while installing the same x64 desktop.
  Unicode true
  !define SOURCE_SEP '\'
!else
  Target amd64-unicode
  !define SOURCE_SEP '/'
!endif
SetCompressor /SOLID lzma
RequestExecutionLevel user
ManifestDPIAware true

!define NAME "Vessel GPUI"
!define EXE "vessel-gpui.exe"
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\VesselGPUI"
!define PROTOCOL_KEY "Software\Classes\vessel-gpui"
!define PROTOCOL_COMMAND '"$INSTDIR\${EXE}" "%1"'

Name "${NAME} ${LABEL}"
OutFile "${OUTFILE}"
InstallDir "$LOCALAPPDATA\Programs\Vessel GPUI"
!define MUI_ICON "${ICONS}${SOURCE_SEP}vessel.ico"
!define MUI_UNICON "${ICONS}${SOURCE_SEP}vessel.ico"

!include "MUI2.nsh"
!include "LogicLib.nsh"
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "Korean"
!insertmacro MUI_LANGUAGE "English"

Function .onInit
!ifdef HOSTED_X86_STUB
  SetRegView 64
!endif
  StrCpy $INSTDIR "$LOCALAPPDATA\Programs\Vessel GPUI"
FunctionEnd

Section "Vessel GPUI"
  SetShellVarContext current
  SetOutPath "$INSTDIR"
  ClearErrors
  File "${STAGE}${SOURCE_SEP}${EXE}"
  File "${STAGE}${SOURCE_SEP}LICENSE.md"
  File "${STAGE}${SOURCE_SEP}README.txt"
  File "${STAGE}${SOURCE_SEP}build.txt"
  SetOutPath "$INSTDIR\licenses"
  File "${STAGE}${SOURCE_SEP}licenses${SOURCE_SEP}*.txt"
  SetOutPath "$INSTDIR"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  ${If} ${Errors}
    SetErrorLevel 1
    Abort
  ${EndIf}
  CreateShortcut "$SMPROGRAMS\Vessel GPUI.lnk" "$INSTDIR\${EXE}" "" "$INSTDIR\${EXE}" 0

  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "${NAME}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${LABEL}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "Publisher" "Ingwannu"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\${EXE}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKCU "${UNINSTALL_KEY}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1

  ; Register only GPUI's scheme. The native app receives one URL directly.
  WriteRegStr HKCU "${PROTOCOL_KEY}" "" "URL:Vessel GPUI"
  WriteRegStr HKCU "${PROTOCOL_KEY}" "URL Protocol" ""
  WriteRegStr HKCU "${PROTOCOL_KEY}\DefaultIcon" "" '"$INSTDIR\${EXE}",0'
  WriteRegStr HKCU "${PROTOCOL_KEY}\shell\open\command" "" '${PROTOCOL_COMMAND}'
SectionEnd

Section "Uninstall"
!ifdef HOSTED_X86_STUB
  SetRegView 64
!endif
  SetShellVarContext current
  ; Retain the uninstall entry if Windows has the running desktop locked.
  ${If} ${FileExists} "$INSTDIR\${EXE}"
    ClearErrors
    Delete "$INSTDIR\${EXE}"
    ${If} ${Errors}
      MessageBox MB_OK|MB_ICONEXCLAMATION "Close Vessel GPUI before uninstalling." /SD IDOK
      SetErrorLevel 1
      Abort
    ${EndIf}
  ${EndIf}
  ; Preserve a handler the user reassigned after this installation.
  ReadRegStr $0 HKCU "${PROTOCOL_KEY}\shell\open\command" ""
  StrCmp $0 '${PROTOCOL_COMMAND}' 0 +2
    DeleteRegKey HKCU "${PROTOCOL_KEY}"
  Delete "$SMPROGRAMS\Vessel GPUI.lnk"
  Delete "$INSTDIR\LICENSE.md"
  Delete "$INSTDIR\README.txt"
  Delete "$INSTDIR\build.txt"
  !include "${LICENSE_LIST}"
  RMDir "$INSTDIR\licenses"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "${UNINSTALL_KEY}"
SectionEnd
