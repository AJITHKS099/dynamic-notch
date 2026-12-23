# Tests, builds, and writes dist\Dynamic-Notch-Setup.exe. Raise the version in Cargo.toml first.
param([switch]$SkipTests)
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
$v = ([regex]'(?m)^version = "([\d.]+)"').Match((Get-Content Cargo.toml -Raw)).Groups[1].Value
$sdk = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\10.*\x64\rc.exe" | Sort-Object FullName | Select-Object -Last 1
if (-not $sdk) { throw 'The Windows SDK (rc.exe) is needed.' }
$inc = $sdk.FullName -replace '\\bin\\', '\Include\' -replace '\\x64\\rc.exe', ''
Set-Content assets\ver.h "#define VER_NUM $($v -replace '\.', ','),0`n#define VER_TEXT `"$v`"" -Encoding ascii
& $sdk.FullName /nologo /I "$inc\um" /I "$inc\shared" /fo assets\app.res assets\app.rc
if ($LASTEXITCODE) { throw 'rc failed' }
if (-not $SkipTests) { cargo test; if ($LASTEXITCODE) { throw 'Tests failed' } }
# Keeps this PC's user folder name out of the program.
$flag = "target.x86_64-pc-windows-msvc.rustflags=['--remap-path-prefix=$env:USERPROFILE=user']"
cargo build --release --config $flag
if ($LASTEXITCODE) { throw 'Build failed' }
$t = (cargo metadata --format-version 1 --no-deps | ConvertFrom-Json).target_directory
New-Item -ItemType Directory -Force dist | Out-Null
Copy-Item "$t\release\dynamic-notch.exe" dist\Dynamic-Notch-Setup.exe -Force
"dist\Dynamic-Notch-Setup.exe, version $v, {0:n1} MB" -f ((Get-Item dist\Dynamic-Notch-Setup.exe).Length / 1MB)
