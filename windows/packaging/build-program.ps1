<#
.SYNOPSIS
  Build dardo.exe for Windows x64, as one file that needs nothing else.

.DESCRIPTION
  A clean Windows has no Visual C++ runtime, so the C runtime is linked in. And
  a program tells where its source was, in a folder with the name of a user, so
  those places get neutral names. Both are checked.

.EXAMPLE
  pwsh windows/packaging/build-program.ps1 -To C:\somewhere\dardo.exe
#>
param(
  [Parameter(Mandatory = $true)] [string] $To
)

$ErrorActionPreference = "Stop"
Set-StrictMode -Version Latest

$Root = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot "..\..")).Path
$Target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $Root "target" }
$CargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $HOME ".cargo" }

$Previous = @($env:CARGO_ENCODED_RUSTFLAGS, $env:CC_SHELL_ESCAPED_FLAGS, $env:CFLAGS_x86_64_pc_windows_msvc)
try {
  # This way a path may have spaces.
  $env:CARGO_ENCODED_RUSTFLAGS = @(
    "-Ctarget-feature=+crt-static"
    "--remap-path-prefix=$Root=dardo"
    "--remap-path-prefix=$CargoHome=cargo"
  ) -join [char]0x1f
  # The same for the parts that are written in C.
  $env:CC_SHELL_ESCAPED_FLAGS = "1"
  $env:CFLAGS_x86_64_pc_windows_msvc = "'/d1trimfile:$CargoHome\'"
  cargo build --locked --release --manifest-path (Join-Path $Root "Cargo.toml") -p dardo-windows --bin dardo-windows
  if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }
} finally {
  $env:CARGO_ENCODED_RUSTFLAGS, $env:CC_SHELL_ESCAPED_FLAGS, $env:CFLAGS_x86_64_pc_windows_msvc = $Previous
}
Copy-Item -LiteralPath (Join-Path $Target "release\dardo-windows.exe") -Destination $To

# A program names the DLLs it imports. A machine that builds has the runtime,
# so to start the program here would not tell.
$Runtime = @("vcruntime140.dll", "vcruntime140_1.dll", "msvcp140.dll")
if (Select-String -LiteralPath $To -SimpleMatch -Pattern $Runtime -List) {
  throw "the program needs a Visual C++ runtime DLL, which a clean Windows does not have"
}
$Paths = @($Root, $CargoHome) | ForEach-Object { $_; $_.Replace('\', '/') }
if (Select-String -LiteralPath $To -SimpleMatch -Pattern $Paths -List) {
  throw "the program holds paths of this machine"
}
