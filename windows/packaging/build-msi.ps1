<#
.SYNOPSIS
  Build the installer of Dardo for Windows x64.

.DESCRIPTION
  1. build-program.ps1 builds the program.
  2. WiX Toolset 5 (pinned) builds out\Dardo-<version>-x64.msi.

  It builds a file. It does not sign, upload or publish anything.

.EXAMPLE
  pwsh windows/packaging/build-msi.ps1
#>
param(
  [string] $WixVersion = "5.0.2"
)

$ErrorActionPreference = "Stop"
Set-StrictMode -Version Latest

$Here = $PSScriptRoot
$Root = (Resolve-Path -LiteralPath (Join-Path $Here "..\..")).Path
$Out = Join-Path $Here "out"
$Stage = Join-Path $Out "stage"
$Exe = Join-Path $Stage "bin\dardo.exe"
# What the program says too, when it is asked for its version.
$Manifest = [IO.File]::ReadAllText((Join-Path $Root "Cargo.toml"))
if ($Manifest -notmatch '(?m)^version = "(\d+\.\d+\.\d+)"') { throw "no version in Cargo.toml" }
$Version = $Matches[1]

if (Test-Path -LiteralPath $Stage) { Remove-Item -LiteralPath $Stage -Recurse -Force }
New-Item -ItemType Directory -Force -Path (Split-Path -Parent $Exe) | Out-Null

Write-Host "1/2 the program"
& (Join-Path $Here "build-program.ps1") -To $Exe

Write-Host "2/2 the installer (WiX $WixVersion)"
Copy-Item -LiteralPath (Join-Path $Root "LICENSE") -Destination (Join-Path $Stage "LICENSE.txt")
# Its license page needs RTF: the text, escaped, one paragraph per line.
$License = [IO.File]::ReadAllText((Join-Path $Root "LICENSE"))
$LicenseRtf = Join-Path $Out "license.rtf"
$Body = $License.Replace('\', '\\').Replace('{', '\{').Replace('}', '\}') -replace "`r?`n", "\par`r`n"
[IO.File]::WriteAllText($LicenseRtf, "{\rtf1\ansi\deff0{\fonttbl{\f0 Tahoma;}}\f0\fs16 " + $Body + "}", [Text.Encoding]::ASCII)

# Each version in a folder of its own: another -WixVersion never runs this one.
$Tools = Join-Path $Out ("tools\wix-" + [Uri]::EscapeDataString($WixVersion))
if (-not (Test-Path -LiteralPath (Join-Path $Tools "wix.exe"))) {
  dotnet tool install --tool-path $Tools wix --version $WixVersion
  if ($LASTEXITCODE -ne 0) { throw "cannot install WiX $WixVersion" }
}
$Wix = Join-Path $Tools "wix.exe"
$Msi = Join-Path $Out "Dardo-$Version-x64.msi"
# WiX reads .wix\extensions in the current folder: from out\ it uses no
# extension of this machine.
$Pages = "WixToolset.UI.wixext/$WixVersion"
Push-Location -LiteralPath $Out
try {
  & $Wix extension add $Pages
  if ($LASTEXITCODE -ne 0) { throw "cannot add $Pages" }
  & $Wix build (Join-Path $Here "Dardo.wxs") -arch x64 -ext $Pages `
    -d "Version=$Version" -d "StageDir=$Stage" -d "LicenseRtf=$LicenseRtf" -o $Msi
  if ($LASTEXITCODE -ne 0) { throw "wix build failed" }
} finally {
  Pop-Location
}

Write-Host "built $Msi"
Write-Host "sha256 $((Get-FileHash -Algorithm SHA256 -LiteralPath $Msi).Hash)"
Write-Host "Not signed and not published. To try it: msiexec /i `"$Msi`""
