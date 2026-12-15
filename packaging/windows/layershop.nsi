; LayerShop setup .exe (NSIS 3), the alternative to the MSI that photocraft.wxs makes. Built by
; layershop-nsis.ps1, which passes:
;
;   makensis /DVERSION=1.2.3-rc.1 /DPAYLOAD=<folder with photocraft.exe, photocraft-cli.exe, licences>
;            /DICON=<.ico> /DWELCOMEBMP=<164x314 BMP> /DOUTFILE=<setup .exe> layershop.nsi
;
; It does what the MSI does: a per-machine install into Program Files\LayerShop (the folder can be
; changed), a Start Menu shortcut and an optional desktop shortcut, LayerShop offered under
; "Open with" for .pcraft, PSD/PSB and images, an entry in Apps & features, and a
; Finish page that offers to start the app. Uninstalling asks whether the local AI and the settings
; go too (`layershop.exe --uninstall-cleanup`). `setup.exe /S` installs silently.
;
; It refuses to install over the MSI version: uninstall that first (Apps & features).

Unicode true
ManifestDPIAware true
SetCompressor /SOLID lzma
RequestExecutionLevel admin

!include "MUI2.nsh"
!include "x64.nsh"
!include "LogicLib.nsh"
!include "FileFunc.nsh"

!define PRODUCT "LayerShop"
!define PUBLISHER "Slavomir Durej"
!define WEBSITE "https://layershop.aardvarkstudios.net"
!define REGKEY "Software\${PRODUCT}"
!define UNINSTKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCT}"

; An image format LayerShop is offered for under "Open with" (and listed as supporting).
!macro OpenWithImage EXT
  WriteRegStr HKLM "Software\Classes\${EXT}\OpenWithProgids" "LayerShop.Image" ""
  WriteRegStr HKLM "Software\Classes\Applications\layershop.exe\SupportedTypes" "${EXT}" ""
!macroend
!macro un.OpenWithImage EXT
  DeleteRegValue HKLM "Software\Classes\${EXT}\OpenWithProgids" "LayerShop.Image"
!macroend

Name "${PRODUCT} ${VERSION}"
OutFile "${OUTFILE}"
InstallDir "$PROGRAMFILES64\${PRODUCT}"
InstallDirRegKey HKLM "${REGKEY}" "InstallDir"
BrandingText "${PRODUCT} ${VERSION}"

VIProductVersion "${VERSION_NUMERIC}.0"
VIAddVersionKey "ProductName" "${PRODUCT}"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "FileVersion" "${VERSION_NUMERIC}.0"
VIAddVersionKey "FileDescription" "${PRODUCT} Setup"
VIAddVersionKey "CompanyName" "${PUBLISHER}"
VIAddVersionKey "LegalCopyright" "MIT OR Apache-2.0"

!define MUI_ICON "${ICON}"
!define MUI_UNICON "${ICON}"
!define MUI_WELCOMEFINISHPAGE_BITMAP "${WELCOMEBMP}"
!define MUI_UNWELCOMEFINISHPAGE_BITMAP "${WELCOMEBMP}"
!define MUI_ABORTWARNING

!define MUI_WELCOMEPAGE_TEXT "This will install ${PRODUCT} ${VERSION} on your computer.$\r$\n$\r$\nClick Next to continue."
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_TEXT "${PRODUCT} ${VERSION} is installed. You can start it any time from the Start menu."
!define MUI_FINISHPAGE_RUN
!define MUI_FINISHPAGE_RUN_TEXT "Launch ${PRODUCT}"
!define MUI_FINISHPAGE_RUN_FUNCTION LaunchApp
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"

Function .onInit
  ${IfNot} ${RunningX64}
    MessageBox MB_ICONSTOP "${PRODUCT} needs 64-bit Windows." /SD IDOK
    Abort
  ${EndIf}
  SetRegView 64
  ; The MSI writes InstallDir too but no NSIS uninstall entry: installing over it would leave two
  ; owners of one folder.
  ReadRegStr $0 HKLM "${REGKEY}" "InstallDir"
  ReadRegStr $1 HKLM "${UNINSTKEY}" "UninstallString"
  ${If} $0 != ""
  ${AndIf} $1 == ""
    MessageBox MB_ICONEXCLAMATION "Update ${PRODUCT} with its .msi installer, or uninstall it first and keep your settings and local AI files." /SD IDOK
    Abort
  ${EndIf}
  ${If} $0 != ""
    StrCpy $INSTDIR $0
  ${EndIf}
FunctionEnd

; Old setup.exe used PhotoCraft's names. Never run its uninstaller, which would
; delete shared registrations unconditionally. Retire only our own old targets.
Function RetirePreview
  ReadRegStr $0 HKLM "${UNINSTKEY}" "DisplayIcon"
  ${If} $0 != '"$INSTDIR\photocraft.exe",0'
    Return
  ${EndIf}
  ReadRegStr $0 HKLM "Software\Microsoft\Windows\CurrentVersion\App Paths\photocraft.exe" ""
  ${If} $0 == "$INSTDIR\photocraft.exe"
    DeleteRegValue HKLM "Software\Microsoft\Windows\CurrentVersion\App Paths\photocraft.exe" ""
    DeleteRegKey /ifempty HKLM "Software\Microsoft\Windows\CurrentVersion\App Paths\photocraft.exe"
  ${EndIf}
  !define PREVIEW_COMMAND '"$INSTDIR\photocraft.exe" "%1"'
  ReadRegStr $0 HKLM "Software\Classes\Photocraft.Document\shell\open\command" ""
  ${If} $0 == '${PREVIEW_COMMAND}'
    ReadRegStr $0 HKLM "Software\Classes\.pcraft" ""
    ${If} $0 == "Photocraft.Document"
      DeleteRegValue HKLM "Software\Classes\.pcraft" ""
    ${EndIf}
  ${EndIf}
  !macro RemovePreviewHandler KEY
    ReadRegStr $0 HKLM "Software\Classes\${KEY}\shell\open\command" ""
    ${If} $0 == '${PREVIEW_COMMAND}'
      DeleteRegKey HKLM "Software\Classes\${KEY}"
    ${EndIf}
  !macroend
  !insertmacro RemovePreviewHandler "Photocraft.Document"
  !insertmacro RemovePreviewHandler "Photocraft.PhotoshopDocument"
  !insertmacro RemovePreviewHandler "Photocraft.Image"
  !insertmacro RemovePreviewHandler "Applications\photocraft.exe"
  Delete "$INSTDIR\photocraft.exe"
  Delete "$INSTDIR\photocraft-cli.exe"
FunctionEnd

; The app starts as the signed-in user, not with this installer's admin rights: Explorer runs it.
Function LaunchApp
  Exec '"$WINDIR\explorer.exe" "$INSTDIR\layershop.exe"'
FunctionEnd

Section "${PRODUCT}" SecMain
  SectionIn RO
  ReadRegStr $0 HKLM "${REGKEY}" "InstallDir"
  ${If} $0 != ""
  ${AndIf} $0 != $INSTDIR
    MessageBox MB_ICONSTOP "Update LayerShop in its existing folder $0." /SD IDOK
    Abort
  ${EndIf}
  ReadRegStr $0 HKLM "Software\PhotoCraft" "InstallDir"
  ReadRegStr $1 HKCU "Software\PhotoCraft" "InstallDir"
  ${If} $0 == "$INSTDIR\"
  ${OrIf} $1 == "$INSTDIR\"
  ${OrIf} $0 == $INSTDIR
  ${OrIf} $1 == $INSTDIR
    MessageBox MB_ICONSTOP "Choose a separate folder for LayerShop. PhotoCraft is already installed here." /SD IDOK
    Abort
  ${EndIf}
  SetShellVarContext all
  SetOutPath "$INSTDIR"
  File /oname=layershop.exe "${PAYLOAD}\photocraft.exe"
  File /oname=layershop-cli.exe "${PAYLOAD}\photocraft-cli.exe"
  File /nonfatal "${PAYLOAD}\LICENSE-MIT"
  File /nonfatal "${PAYLOAD}\LICENSE-APACHE"
  File /nonfatal "${PAYLOAD}\README.md"
  ; Font licences: only in builds made with craft-fonts.
  !pragma warning disable 7010
  File /nonfatal "${PAYLOAD}\OFL-*.txt"
  !pragma warning default 7010
  ; Microsoft's C++ runtime, which the Local AI setup puts beside the engine's Python (its PyTorch
  ; needs msvcp140.dll; package.ps1 says more).
  SetOutPath "$INSTDIR\vc-runtime"
  File /nonfatal "${PAYLOAD}\vc-runtime\*.*"
  SetOutPath "$INSTDIR"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  Call RetirePreview

  CreateShortcut "$SMPROGRAMS\${PRODUCT}.lnk" "$INSTDIR\layershop.exe" "" "$INSTDIR\layershop.exe" 0 SW_SHOWNORMAL "" "${PRODUCT} image editor"

  WriteRegStr HKLM "${REGKEY}" "InstallDir" "$INSTDIR"

  WriteRegStr HKLM "Software\Classes\.pcraft\OpenWithProgids" "LayerShop.Document" ""
  WriteRegStr HKLM "Software\Classes\LayerShop.Document" "" "${PRODUCT} Document"
  WriteRegStr HKLM "Software\Classes\LayerShop.Document\DefaultIcon" "" '"$INSTDIR\layershop.exe",0'
  WriteRegStr HKLM "Software\Classes\LayerShop.Document\shell\open\command" "" '"$INSTDIR\layershop.exe" "%1"'
  ; PSD/PSB and images: offered under "Open with", never forced as the default.
  WriteRegStr HKLM "Software\Classes\LayerShop.Psd" "" "PSD Document"
  WriteRegStr HKLM "Software\Classes\LayerShop.Psd\DefaultIcon" "" '"$INSTDIR\layershop.exe",0'
  WriteRegStr HKLM "Software\Classes\LayerShop.Psd\shell\open\command" "" '"$INSTDIR\layershop.exe" "%1"'
  WriteRegStr HKLM "Software\Classes\LayerShop.Image" "" "Image"
  WriteRegStr HKLM "Software\Classes\LayerShop.Image\DefaultIcon" "" '"$INSTDIR\layershop.exe",0'
  WriteRegStr HKLM "Software\Classes\LayerShop.Image\shell\open\command" "" '"$INSTDIR\layershop.exe" "%1"'
  WriteRegStr HKLM "Software\Classes\.psd\OpenWithProgids" "LayerShop.Psd" ""
  WriteRegStr HKLM "Software\Classes\.psb\OpenWithProgids" "LayerShop.Psd" ""
  WriteRegStr HKLM "Software\Classes\Applications\layershop.exe" "FriendlyAppName" "${PRODUCT}"
  WriteRegStr HKLM "Software\Classes\Applications\layershop.exe\shell\open\command" "" '"$INSTDIR\layershop.exe" "%1"'
  WriteRegStr HKLM "Software\Classes\Applications\layershop.exe\SupportedTypes" ".pcraft" ""
  WriteRegStr HKLM "Software\Classes\Applications\layershop.exe\SupportedTypes" ".psd" ""
  WriteRegStr HKLM "Software\Classes\Applications\layershop.exe\SupportedTypes" ".psb" ""
  !insertmacro OpenWithImage ".pdn"
  !insertmacro OpenWithImage ".ora"
  !insertmacro OpenWithImage ".kra"
  !insertmacro OpenWithImage ".krz"
  !insertmacro OpenWithImage ".png"
  !insertmacro OpenWithImage ".jpg"
  !insertmacro OpenWithImage ".jpeg"
  !insertmacro OpenWithImage ".tif"
  !insertmacro OpenWithImage ".tiff"
  !insertmacro OpenWithImage ".webp"
  !insertmacro OpenWithImage ".gif"
  !insertmacro OpenWithImage ".bmp"
  !insertmacro OpenWithImage ".tga"
  !insertmacro OpenWithImage ".exr"
  !insertmacro OpenWithImage ".hdr"
  !insertmacro OpenWithImage ".avif"
  !insertmacro OpenWithImage ".qoi"
  !insertmacro OpenWithImage ".ico"
  ; The Run dialog (Win+R "layershop").
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\App Paths\layershop.exe" "" "$INSTDIR\layershop.exe"

  ; Apps & features.
  WriteRegStr HKLM "${UNINSTKEY}" "DisplayName" "${PRODUCT}"
  WriteRegStr HKLM "${UNINSTKEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKLM "${UNINSTKEY}" "Publisher" "${PUBLISHER}"
  WriteRegStr HKLM "${UNINSTKEY}" "DisplayIcon" '"$INSTDIR\layershop.exe",0'
  WriteRegStr HKLM "${UNINSTKEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKLM "${UNINSTKEY}" "URLInfoAbout" "${WEBSITE}"
  WriteRegStr HKLM "${UNINSTKEY}" "HelpLink" "https://github.com/SlavomirDurej/layershop/issues"
  WriteRegStr HKLM "${UNINSTKEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKLM "${UNINSTKEY}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKLM "${UNINSTKEY}" "NoModify" 1
  WriteRegDWORD HKLM "${UNINSTKEY}" "NoRepair" 1
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  WriteRegDWORD HKLM "${UNINSTKEY}" "EstimatedSize" $0

  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
SectionEnd

Section "Desktop shortcut" SecDesktop
  SetShellVarContext all
  CreateShortcut "$DESKTOP\${PRODUCT}.lnk" "$INSTDIR\layershop.exe" "" "$INSTDIR\layershop.exe" 0 SW_SHOWNORMAL "" "${PRODUCT} image editor"
  WriteRegDWORD HKLM "${REGKEY}" "DesktopShortcut" 1
SectionEnd

!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
  !insertmacro MUI_DESCRIPTION_TEXT ${SecMain} "The ${PRODUCT} app and its command-line tool."
  !insertmacro MUI_DESCRIPTION_TEXT ${SecDesktop} "A ${PRODUCT} shortcut on the desktop."
!insertmacro MUI_FUNCTION_DESCRIPTION_END

Function un.onInit
  SetRegView 64
FunctionEnd

Section "Uninstall"
  ; The app asks whether its local AI (engine and models, often tens of GB in
  ; %LOCALAPPDATA%\LayerShop) and the user's settings go too, and removes what is ticked
  ; (apps/photocraft/src/uninstall.rs). A silent uninstall keeps everything. The "." keeps the
  ; folders' trailing backslash from escaping the closing quote.
  SetShellVarContext current
  ${IfNot} ${Silent}
    ExecWait '"$INSTDIR\layershop.exe" --uninstall-cleanup --local "$LOCALAPPDATA\." --roaming "$APPDATA\."'
  ${EndIf}

  SetShellVarContext all
  Delete "$SMPROGRAMS\${PRODUCT}.lnk"
  Delete "$DESKTOP\${PRODUCT}.lnk"
  Delete "$INSTDIR\layershop.exe"
  Delete "$INSTDIR\layershop-cli.exe"
  Delete "$INSTDIR\LICENSE-MIT"
  Delete "$INSTDIR\LICENSE-APACHE"
  Delete "$INSTDIR\README.md"
  Delete "$INSTDIR\OFL-*.txt"
  RMDir /r "$INSTDIR\vc-runtime"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"

  DeleteRegKey HKLM "Software\Classes\LayerShop.Document"
  DeleteRegKey HKLM "Software\Classes\LayerShop.Psd"
  DeleteRegKey HKLM "Software\Classes\LayerShop.Image"
  DeleteRegValue HKLM "Software\Classes\.pcraft\OpenWithProgids" "LayerShop.Document"
  DeleteRegValue HKLM "Software\Classes\.psd\OpenWithProgids" "LayerShop.Psd"
  DeleteRegValue HKLM "Software\Classes\.psb\OpenWithProgids" "LayerShop.Psd"
  !insertmacro un.OpenWithImage ".pdn"
  !insertmacro un.OpenWithImage ".ora"
  !insertmacro un.OpenWithImage ".kra"
  !insertmacro un.OpenWithImage ".krz"
  !insertmacro un.OpenWithImage ".png"
  !insertmacro un.OpenWithImage ".jpg"
  !insertmacro un.OpenWithImage ".jpeg"
  !insertmacro un.OpenWithImage ".tif"
  !insertmacro un.OpenWithImage ".tiff"
  !insertmacro un.OpenWithImage ".webp"
  !insertmacro un.OpenWithImage ".gif"
  !insertmacro un.OpenWithImage ".bmp"
  !insertmacro un.OpenWithImage ".tga"
  !insertmacro un.OpenWithImage ".exr"
  !insertmacro un.OpenWithImage ".hdr"
  !insertmacro un.OpenWithImage ".avif"
  !insertmacro un.OpenWithImage ".qoi"
  !insertmacro un.OpenWithImage ".ico"
  DeleteRegKey HKLM "Software\Classes\Applications\layershop.exe"
  DeleteRegKey HKLM "Software\Microsoft\Windows\CurrentVersion\App Paths\layershop.exe"
  DeleteRegKey HKLM "${REGKEY}"
  DeleteRegKey HKLM "${UNINSTKEY}"

  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
SectionEnd
