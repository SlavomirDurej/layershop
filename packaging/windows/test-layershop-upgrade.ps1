# Run only inside a clean Windows Sandbox. See README.md for the installer inputs.
param([string] $InputDir = $PSScriptRoot, [string] $Results = $env:TEMP)
$ErrorActionPreference = 'Stop'
if ($env:USERNAME -ne 'WDAGUtilityAccount' -or -not [Environment]::Is64BitProcess) {
  throw 'Use a fresh Windows Sandbox with 64-bit PowerShell.'
}
$arp = 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall'
$apps = 'HKLM:\Software\Microsoft\Windows\CurrentVersion\App Paths'
$classes = 'HKLM:\Software\Classes'
$settings = "$env:APPDATA\LayerShop\config.toml"
$model = "$env:LOCALAPPDATA\LayerShop\models\test.dat"
$custom = 'C:\Custom LayerShop'
$desktopLink = Join-Path ([Environment]::GetFolderPath('CommonDesktopDirectory')) 'LayerShop.lnk'
$script:step = 0

function Get-Installations([string] $Name) {
  Get-ItemProperty "$arp\*" | Where-Object DisplayName -eq $Name | Select-Object -ExpandProperty PSChildName
}

function Invoke-Installer([string] $Name, [string] $Options = '', [switch] $Remove, [switch] $Blocked) {
  $action = if ($Remove) { '/x' } else { '/i' }
  $script:step++
  $log = Join-Path $Results "$script:step-$Name.log"
  $argsList = "$action ""$InputDir\$Name.msi"" /qn /norestart /l*v ""$log"" $Options"
  $exit = (Start-Process msiexec.exe -ArgumentList $argsList -Wait -PassThru).ExitCode
  if (($Blocked -and $exit -ne 1603) -or (!$Blocked -and $exit -ne 0)) { throw "$argsList returned $exit" }
  if ((Get-Content -Raw $settings) -ne 'settings' -or (Get-Content -Raw $model) -ne 'model') {
    throw "$Name changed user data"
  }
}

function Assert-Installed([string] $Name, [string] $Folder, [string] $Product) {
  $installed = @(Get-Installations $Name)
  if ($installed.Count -ne 1 -or $installed[0] -ne $Product) { throw "Unexpected $Name registrations $installed" }
  $exe = "$Folder\$Name.exe"
  if (!(Test-Path $exe) -or !(Test-Path "$Folder\$Name-cli.exe") -or (Get-Item "$apps\$Name.exe").GetValue('') -ne $exe) {
    throw "Missing $Name files or wrong App Paths registration"
  }
  if ((Get-Item "$classes\$Name.Document\shell\open\command").GetValue('') -notlike "*$exe*") {
    throw "Wrong $Name document handler"
  }
  if ((Get-Item "$classes\.png\OpenWithProgids").GetValueNames() -notcontains "$Name.Image") {
    throw "Missing $Name image handler"
  }
}

function Assert-PhotoCraft {
  Assert-Installed PhotoCraft $photoDir $photoCode
  if ((Get-Item "$classes\.pcraft").GetValue('') -ne $originalDefault) { throw 'Changed .pcraft default' }
}

function Assert-DesktopShortcut([string] $Folder) {
  if (!$Folder) {
    if (Test-Path -LiteralPath $desktopLink) { throw 'Unexpected LayerShop desktop shortcut' }
    return
  }
  if (!(Test-Path -LiteralPath $desktopLink)) { throw 'Missing LayerShop public desktop shortcut' }
  $link = (New-Object -ComObject WScript.Shell).CreateShortcut($desktopLink)
  if ($link.TargetPath -ne "$Folder\layershop.exe" -or $link.WorkingDirectory.TrimEnd('\') -ne $Folder) {
    throw "Incorrect desktop shortcut target or working directory for $Folder"
  }
}

if ((Get-Installations LayerShop) -or (Get-Installations PhotoCraft) -or (Test-Path $settings) -or (Test-Path $model)) {
  throw 'Use a clean sandbox.'
}
New-Item -ItemType File -Force -Path $settings, $model | Out-Null
Set-Content -NoNewline -Path $settings -Value 'settings'
Set-Content -NoNewline -Path $model -Value 'model'

Invoke-Installer previous "INSTALLFOLDER=""$custom"""
$old = Get-Installations LayerShop
if (!$old -or !(Test-Path "$custom\photocraft.exe")) { throw 'Expected a legacy preview MSI' }
Invoke-Installer new
$current = Get-Installations LayerShop
if ($old -eq $current -or (Test-Path "$custom\photocraft.exe")) { throw 'Preview was not replaced' }
Assert-Installed LayerShop $custom $current
Assert-DesktopShortcut $custom

Invoke-Installer PhotoCraft 'ALLUSERS=1'
$photoCode = Get-Installations PhotoCraft
$photoDir = (Get-ItemProperty 'HKLM:\Software\PhotoCraft').InstallDir.TrimEnd('\')
$originalDefault = (Get-Item "$classes\.pcraft").GetValue('')
Assert-Installed LayerShop $custom $current
Assert-PhotoCraft
Invoke-Installer next
$next = Get-Installations LayerShop
if ($next -eq $current) { throw 'Second LayerShop MSI did not replace the first' }
Assert-Installed LayerShop $custom $next
Assert-DesktopShortcut $custom
Assert-PhotoCraft
Invoke-Installer next -Remove
Assert-DesktopShortcut
Assert-PhotoCraft
if (Get-Installations LayerShop) { throw 'LayerShop still installed' }

# Even a stale LayerShop path must never turn PhotoCraft into an upgrade candidate.
New-Item -Path 'HKLM:\Software\LayerShop' -Force | Out-Null
Set-ItemProperty 'HKLM:\Software\LayerShop' InstallDir "$custom\"
Invoke-Installer new -Blocked
Assert-PhotoCraft
Remove-ItemProperty 'HKLM:\Software\LayerShop' InstallDir
Invoke-Installer new "INSTALLFOLDER=""$photoDir""" -Blocked
Assert-PhotoCraft
Invoke-Installer new 'INSTALLDESKTOPSHORTCUT=""'
$default = "$env:ProgramFiles\LayerShop"
Assert-DesktopShortcut
Assert-PhotoCraft
Assert-Installed LayerShop $default $current
Invoke-Installer PhotoCraft -Remove
Assert-Installed LayerShop $default $current
Invoke-Installer new -Remove

# PhotoCraft also offers a per-user installation. Its settings and shell keys
# must survive a machine-wide LayerShop migration.
Invoke-Installer PhotoCraft
$userPhoto = (Get-ItemProperty 'HKCU:\Software\PhotoCraft').InstallDir
$userExe = Join-Path $userPhoto 'photocraft.exe'
Invoke-Installer previous
Invoke-Installer new
Assert-Installed LayerShop $default $current
Assert-DesktopShortcut $default
Invoke-Installer new -Remove
Assert-DesktopShortcut
if (!(Test-Path $userExe) -or (Get-Item 'HKCU:\Software\Microsoft\Windows\CurrentVersion\App Paths\photocraft.exe').GetValue('') -ne $userExe) {
  throw 'Per-user PhotoCraft installation was changed'
}
Invoke-Installer PhotoCraft -Remove
Write-Output 'LayerShop migration, coexistence, upgrades and removal passed.'

if (Test-Path "$InputDir\previous-setup.exe") {
  foreach ($setup in 'previous-setup.exe', 'layershop-setup.exe') {
    $exit = (Start-Process "$InputDir\$setup" -ArgumentList '/S' -Wait -PassThru).ExitCode
    if ($exit -ne 0) { throw "$setup failed with $exit" }
  }
  Assert-Installed LayerShop $default LayerShop
  if ((Test-Path "$default\photocraft.exe") -or (Test-Path "$apps\photocraft.exe")) {
    throw 'Old NSIS registration would redirect PhotoCraft'
  }
  Invoke-Installer new -Blocked
  Invoke-Installer PhotoCraft 'ALLUSERS=1'
  Assert-PhotoCraft
  Assert-Installed LayerShop $default LayerShop
  Start-Process "$default\uninstall.exe" -ArgumentList '/S' -Wait
  if (Get-Installations LayerShop) { throw 'NSIS uninstall failed' }
  Assert-PhotoCraft
  Invoke-Installer PhotoCraft -Remove
  Write-Output 'LayerShop setup.exe migration and removal passed.'
}
