; Figtree Windows installer (NSIS).
;
; Installs the GUI build plus the spec folder it reads at run time, and gives
; the Start-menu shortcut a "start in" directory so the relative spec path
; resolves. Build with tools/package/windows.sh.
Unicode true
!include "MUI2.nsh"

!ifndef VERSION
  !define VERSION "0.1.0"
!endif
!ifndef ROOT
  !define ROOT "."
!endif

Name "Figtree ${VERSION}"
OutFile "${ROOT}/out/package/FigtreeSetup-${VERSION}.exe"
InstallDir "$PROGRAMFILES64\Figtree"
RequestExecutionLevel admin
SetCompressor /SOLID lzma

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Section "Figtree" SecMain
  SetOutPath "$INSTDIR"
  File "${ROOT}/target/x86_64-pc-windows-gnu/release/figtree-app.exe"
  ; The app reads its dialog, menu and report specs from a "spec" folder
  ; beside the working directory.
  SetOutPath "$INSTDIR\spec"
  File /r "${ROOT}/spec/*.*"

  CreateDirectory "$SMPROGRAMS\Figtree"
  CreateShortcut "$SMPROGRAMS\Figtree\Figtree.lnk" "$INSTDIR\figtree-app.exe" "" "$INSTDIR\figtree-app.exe" 0 SW_SHOWNORMAL "" "$INSTDIR"
  CreateShortcut "$DESKTOP\Figtree.lnk" "$INSTDIR\figtree-app.exe" "" "$INSTDIR\figtree-app.exe" 0 SW_SHOWNORMAL "" "$INSTDIR"

  WriteUninstaller "$INSTDIR\uninstall.exe"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Figtree" "DisplayName" "Figtree"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Figtree" "DisplayVersion" "${VERSION}"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Figtree" "UninstallString" "$INSTDIR\uninstall.exe"
SectionEnd

Section "Uninstall"
  Delete "$INSTDIR\figtree-app.exe"
  Delete "$INSTDIR\uninstall.exe"
  RMDir /r "$INSTDIR\spec"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\Figtree\Figtree.lnk"
  RMDir "$SMPROGRAMS\Figtree"
  Delete "$DESKTOP\Figtree.lnk"
  DeleteRegKey HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Figtree"
SectionEnd
