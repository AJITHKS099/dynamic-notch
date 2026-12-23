# Compiles src/scenes/scenes.hlsl. Needs the Windows SDK; the results are kept in the repository, so building the app does not.
$d = "$PSScriptRoot\..\src\scenes"
$fxc = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\fxc.exe" | Select-Object -Last 1
foreach ($e in @(@('cover', 'vs_4_0'), @('lake', 'ps_4_0'), @('mild', 'ps_4_0'), @('hot', 'ps_4_0'), @('wet', 'ps_4_0'), @('chill', 'ps_4_0'))) {
    & $fxc.FullName /nologo /O3 /Qstrip_reflect /Qstrip_debug /T $e[1] /E $e[0] /Fo "$d\$($e[0]).cso" "$d\scenes.hlsl"
    if ($LASTEXITCODE) { exit 1 }
}
