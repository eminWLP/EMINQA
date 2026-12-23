Unicode true
RequestExecutionLevel user
SetCompressor /SOLID lzma

!ifndef EMINQA_VERSION
  !define EMINQA_VERSION "0.1.0"
!endif
!ifndef SOURCE_DIR
  !define SOURCE_DIR "..\..\target\release"
!endif
!ifndef OUTPUT_DIR
  !define OUTPUT_DIR "..\..\dist"
!endif
!ifndef REPO_DIR
  !define REPO_DIR "..\.."
!endif

Name "EminQA ${EMINQA_VERSION}"
Caption "EminQA — Kurulum"
OutFile "${OUTPUT_DIR}\EminQA-Setup-${EMINQA_VERSION}-x64.exe"
InstallDir "$LOCALAPPDATA\Programs\EminQA"
InstallDirRegKey HKCU "Software\EminQA" "InstallDir"
ShowInstDetails show
ShowUninstDetails show
VIProductVersion "${EMINQA_VERSION}.0"
VIAddVersionKey "ProductName" "EminQA"
VIAddVersionKey "FileDescription" "EminQA yerel kalite kontrol aracı"
VIAddVersionKey "FileVersion" "${EMINQA_VERSION}"

!include "MUI2.nsh"
!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\eminqa.exe"
!define MUI_FINISHPAGE_RUN_PARAMETERS "gui"
!define MUI_FINISHPAGE_RUN_TEXT "Kurulumdan sonra EminQA arayüzünü aç"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "${REPO_DIR}\LICENSE"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "Turkish"

Section "EminQA" SEC_MAIN
  SectionIn RO
  SetOutPath "$INSTDIR"
  File /oname=eminqa.exe "${SOURCE_DIR}\eminqa.exe"
  File /oname=README.md "${REPO_DIR}\README.md"
  File /oname=LICENSE "${REPO_DIR}\LICENSE"
  SetOutPath "$INSTDIR\adapters\desktop"
  File "${REPO_DIR}\adapters\desktop\eminqa-uia.ps1"
  File "${REPO_DIR}\adapters\desktop\discover.ps1"
  SetOutPath "$INSTDIR"
  WriteRegStr HKCU "Software\EminQA" "InstallDir" "$INSTDIR"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateDirectory "$SMPROGRAMS\EminQA"
  CreateShortcut "$SMPROGRAMS\EminQA\EminQA.lnk" "$INSTDIR\eminqa.exe" "gui"
  CreateShortcut "$SMPROGRAMS\EminQA\Tanılama.lnk" "$INSTDIR\eminqa.exe" "doctor"
  CreateShortcut "$SMPROGRAMS\EminQA\README.lnk" "$INSTDIR\README.md"
  CreateShortcut "$SMPROGRAMS\EminQA\Kaldır.lnk" "$INSTDIR\Uninstall.exe"
SectionEnd

Section "Uninstall"
  Delete "$SMPROGRAMS\EminQA\EminQA.lnk"
  Delete "$SMPROGRAMS\EminQA\Tanılama.lnk"
  Delete "$SMPROGRAMS\EminQA\README.lnk"
  Delete "$SMPROGRAMS\EminQA\Kaldır.lnk"
  RMDir "$SMPROGRAMS\EminQA"
  Delete "$INSTDIR\eminqa.exe"
  Delete "$INSTDIR\README.md"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\adapters\desktop\eminqa-uia.ps1"
  Delete "$INSTDIR\adapters\desktop\discover.ps1"
  RMDir "$INSTDIR\adapters\desktop"
  RMDir "$INSTDIR\adapters"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "Software\EminQA"
SectionEnd
