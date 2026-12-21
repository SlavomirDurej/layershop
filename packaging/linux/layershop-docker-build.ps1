<#
.SYNOPSIS
  Build LayerShop's Linux packages in Docker from Windows, with a build-info.json for publishing.

.DESCRIPTION
  What ProjectManager's "Build Linux packages" action runs. It runs packaging/linux/layershop.Dockerfile
  (Docker Desktop, Linux containers) and leaves in dist\linux:
    layershop-<version>-linux-x86_64.deb, layershop-<version>-linux-x86_64.tar.gz,
    SHA256SUMS-linux-x86_64.txt and build-info.json (version, commit, dirty, built, files).

  layershop-publish.ps1 uploads these with the Windows files when build-info.json says they were
  built from the commit being released, with no uncommitted changes.

  Uncommitted changes under packaging\windows don't count as dirty: the Linux build doesn't read
  them. A build that fails leaves the last good dist\linux as it was.

.EXAMPLE
  pwsh -NoProfile -File packaging/linux/layershop-docker-build.ps1
  pwsh -NoProfile -File packaging/linux/layershop-docker-build.ps1 -Jobs 6
#>
param(
  [int] $Jobs = 12
)
$ErrorActionPreference = 'Stop'
$Root = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
$Dist = Join-Path $Root 'dist\linux'
$Fresh = Join-Path $Root 'dist\linux-building'

if (-not (Get-Command docker -ErrorAction SilentlyContinue)) { throw 'Docker is not installed: install Docker Desktop.' }
$OsType = docker info --format '{{.OSType}}' 2>$null
if ($LASTEXITCODE -ne 0 -or $OsType -ne 'linux') {
  throw 'Docker Desktop is not running in Linux container mode. Start it (Linux containers) and try again.'
}

$Version = $null
$InPackage = $false
foreach ($Line in Get-Content (Join-Path $Root 'Cargo.toml')) {
  if ($Line -match '^\s*\[') { $InPackage = ($Line.Trim() -eq '[workspace.package]'); continue }
  if ($InPackage -and $Line -match '^\s*version\s*=\s*"([^"]+)"') { $Version = $Matches[1]; break }
}
if (-not $Version) { throw 'could not read [workspace.package] version from Cargo.toml' }

$Commit = (git -C $Root rev-parse HEAD).Trim()
$Dirty = [bool](git -C $Root status --porcelain --untracked-files=no -- . ':(exclude)packaging/windows')
$DockerArgs = @('build', '--platform', 'linux/amd64', '-f', 'packaging/linux/layershop.Dockerfile', '--build-arg', "CARGO_BUILD_JOBS=$Jobs")
if ($Dirty) {
  Write-Warning 'the working tree has uncommitted changes: these packages can be tested, not published'
} else {
  # The commit shows in the app's version display.
  $DockerArgs += @('--build-arg', "PHOTOCRAFT_BUILD_SHA=$Commit")
}

if (Test-Path $Fresh) { Remove-Item -Recurse -Force $Fresh }
Push-Location $Root
try {
  docker @DockerArgs --output "type=local,dest=$Fresh" .
  if ($LASTEXITCODE -ne 0) { throw "docker build failed (exit $LASTEXITCODE); dist\linux is unchanged" }
} finally {
  Pop-Location
}

$Base = "layershop-$Version-linux-x86_64"
$Files = @("$Base.deb", "$Base.tar.gz")
foreach ($Name in $Files + 'SHA256SUMS-linux-x86_64.txt') {
  if (-not (Test-Path (Join-Path $Fresh $Name))) { throw "the build made no $Name; dist\linux is unchanged" }
}
[ordered]@{
  version = $Version
  commit = $Commit
  dirty = $Dirty
  built = (Get-Date).ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ')
  files = $Files
} | ConvertTo-Json | Set-Content -Path (Join-Path $Fresh 'build-info.json') -Encoding utf8

# Only this build's files stay in dist\linux, so only they can be published.
if (Test-Path $Dist) { Remove-Item -Recurse -Force $Dist }
Move-Item $Fresh $Dist

Write-Output ''
Get-ChildItem $Dist -File | Format-Table Name, Length, LastWriteTime -AutoSize
Write-Output "Built from $($Commit.Substring(0, 8))$(if ($Dirty) { ' with uncommitted changes' }): $Dist"
