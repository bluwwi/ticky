Unicode true
!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "FileFunc.nsh"
!include "x64.nsh"
!include "nsDialogs.nsh"
!include "..\target\package\files.nsh"

Name "Ticky"
OutFile "..\dist\${SETUP_NAME}"
InstallDir "$LOCALAPPDATA\Programs\Ticky"
RequestExecutionLevel user
SetCompressor /SOLID lzma
BrandingText "Ticky ${APP_VERSION}"
VIProductVersion "${APP_VERSION}.0"
VIAddVersionKey "ProductName" "Ticky"
VIAddVersionKey "CompanyName" "bluwwi"
VIAddVersionKey "FileDescription" "Ticky Setup for Windows x64"
VIAddVersionKey "FileVersion" "${APP_VERSION}"
VIAddVersionKey "ProductVersion" "${APP_VERSION}"
VIAddVersionKey "LegalCopyright" "Ticky contributors"

!define APP_REG "Software\Microsoft\Windows\CurrentVersion\Uninstall\Ticky"
!define RUN_KEY "Software\Microsoft\Windows\CurrentVersion\Run"
!define MUI_ICON "ticky.ico"
!define MUI_UNICON "ticky.ico"
!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\ticky.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Open Ticky"
!define MUI_WELCOMEPAGE_TEXT "Install Ticky for your Windows account, with ${SOUND_COUNT} keyboard and mouse sounds.$\r$\n$\r$\nIf Ticky is running, choose Quit Ticky from its menu before continuing."
!insertmacro MUI_PAGE_WELCOME
Page custom OptionsCreate OptionsLeave
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Var Startup
Var StartupBox
Var ExtractOnly

Function .onInit
  ${IfNot} ${RunningX64}
    MessageBox MB_OK|MB_ICONSTOP "Ticky requires 64-bit Windows." /SD IDOK
    Abort
  ${EndIf}
  StrCpy $Startup 0
  ReadRegStr $0 HKCU "${RUN_KEY}" "Ticky"
  StrCmp $0 "" +2
    StrCpy $Startup 1
  ; Allow the packaging check to extract and verify the exact shipping payload.
  StrCpy $ExtractOnly 0
  IfSilent 0 done
  ${GetParameters} $0
  ClearErrors
  ${GetOptions} $0 "/EXTRACTONLY" $1
  IfErrors done
  StrCpy $ExtractOnly 1
  done:
FunctionEnd

Function OptionsCreate
  !insertmacro MUI_HEADER_TEXT "Startup" "Choose when to start Ticky."
  nsDialogs::Create 1018
  Pop $0
  StrCmp $0 error 0 +2
    Abort
  ${NSD_CreateCheckbox} 0 0 100% 16u "Start Ticky with Windows"
  Pop $StartupBox
  ${NSD_SetState} $StartupBox $Startup
  ${NSD_CreateLabel} 0 26u 100% 30u "You can change this later in Settings. Closing the window keeps Ticky running in the notification area."
  Pop $0
  nsDialogs::Show
FunctionEnd

Function OptionsLeave
  ${NSD_GetState} $StartupBox $Startup
FunctionEnd

Section "Install"
  SetShellVarContext current
  ; Remove only the retired files from a previous Ticky install.
  StrCmp $ExtractOnly 1 copy
  IfFileExists "$INSTDIR\ticky.exe" 0 copy
  Delete "$INSTDIR\assets\packs\effects\click_001.wav"
  Delete "$INSTDIR\assets\packs\orange\pack.toml"
  Delete "$INSTDIR\assets\packs\orange\CREDITS.md"
  Delete "$INSTDIR\assets\packs\orange\mouse\left-1.wav"
  Delete "$INSTDIR\assets\packs\orange\mouse\left-2.wav"
  Delete "$INSTDIR\assets\packs\orange\mouse\right-1.wav"
  Delete "$INSTDIR\assets\packs\orange\mouse\right-2.wav"
  StrCpy $0 1
  remove_sample:
    IntFmt $1 "%02d" $0
    Delete "$INSTDIR\assets\packs\orange\samples\down-$1.wav"
    IntCmp $0 13 samples_done
    Delete "$INSTDIR\assets\packs\orange\samples\up-$1.wav"
    IntOp $0 $0 + 1
    Goto remove_sample
  samples_done:
  RMDir "$INSTDIR\assets\packs\orange\mouse"
  RMDir "$INSTDIR\assets\packs\orange\samples"
  RMDir "$INSTDIR\assets\packs\orange"
  copy:
  !insertmacro InstallFiles
  StrCmp $ExtractOnly 1 done
  WriteUninstaller "$INSTDIR\uninstall.exe"
  WriteRegStr HKCU "${APP_REG}" "DisplayName" "Ticky"
  WriteRegStr HKCU "${APP_REG}" "DisplayVersion" "${APP_VERSION}"
  WriteRegStr HKCU "${APP_REG}" "Publisher" "bluwwi"
  WriteRegStr HKCU "${APP_REG}" "URLInfoAbout" "https://github.com/bluwwi/ticky"
  WriteRegStr HKCU "${APP_REG}" "DisplayIcon" "$INSTDIR\ticky.exe,0"
  WriteRegStr HKCU "${APP_REG}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${APP_REG}" "UninstallString" '$\"$INSTDIR\uninstall.exe$\"'
  WriteRegStr HKCU "${APP_REG}" "QuietUninstallString" '$\"$INSTDIR\uninstall.exe$\" /S'
  WriteRegDWORD HKCU "${APP_REG}" "NoModify" 1
  WriteRegDWORD HKCU "${APP_REG}" "NoRepair" 1
  CreateDirectory "$APPDATA\Ticky"
  FileOpen $0 "$APPDATA\Ticky\autostart.choice" w
  ${If} $Startup == ${BST_CHECKED}
    FileWrite $0 "true$\r$\n"
    WriteRegStr HKCU "${RUN_KEY}" "Ticky" '$\"$INSTDIR\ticky.exe$\"'
  ${Else}
    FileWrite $0 "false$\r$\n"
    DeleteRegValue HKCU "${RUN_KEY}" "Ticky"
  ${EndIf}
  FileClose $0
  SetOutPath "$INSTDIR"
  CreateShortcut "$SMPROGRAMS\Ticky.lnk" "$INSTDIR\ticky.exe"
  done:
SectionEnd

Section "Uninstall"
  SetShellVarContext current
  Delete "$SMPROGRAMS\Ticky.lnk"
  ReadRegStr $0 HKCU "${RUN_KEY}" "Ticky"
  StrCmp $0 '$\"$INSTDIR\ticky.exe$\"' 0 +2
    DeleteRegValue HKCU "${RUN_KEY}" "Ticky"
  DeleteRegKey HKCU "${APP_REG}"
  Delete "$APPDATA\Ticky\autostart.choice"
  !insertmacro RemoveFiles
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR\assets\packs\effects"
  RMDir "$INSTDIR\assets\packs"
  RMDir "$INSTDIR\assets"
  RMDir "$INSTDIR\licenses"
  RMDir "$INSTDIR"
SectionEnd
