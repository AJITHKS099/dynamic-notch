# Compiles src/scenes/scenes.hlsl. Needs the Windows SDK; the results are kept in the repository, so building the app does not.
$d = "$PSScriptRoot\..\src\scenes"
$fxc = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\fxc.exe" | Select-Object -Last 1
foreach ($e in @(@('cover', 'vs_4_0'), @('lake', 'ps_4_0'), @('mild', 'ps_4_0'), @('hot', 'ps_4_0'), @('wet', 'ps_4_0'), @('chill', 'ps_4_0'))) {
    & $fxc.FullName /nologo /O3 /Qstrip_reflect /Qstrip_debug /T $e[1] /E $e[0] /Fo "$d\$($e[0]).cso" "$d\scenes.hlsl"
    if ($LASTEXITCODE) { exit 1 }
}

# The ring of windows and desktops.
$r = "$PSScriptRoot\..\src\rings"
foreach ($e in @('vs', 'ps')) {
    & $fxc.FullName /nologo /O3 /Qstrip_reflect /Qstrip_debug /T "$($e)_5_0" /E $e /Fo "$r\$e.cso" "$r\ring.hlsl"
    if ($LASTEXITCODE) { exit 1 }
}

# The films: one shader each. The compiler takes up to five minutes over one, so several run at once, and only what has
# changed, or includes something that has, is made again. They are kept packed.
# With names after it, the script makes only these: tools\scenes.ps1 koi dragon
$f = "$PSScriptRoot\..\src\films"
function Get-Newest($file) {
    $at = (Get-Item $file).LastWriteTime
    foreach ($m in [regex]::Matches([IO.File]::ReadAllText($file), '#include "([^"]+)"')) {
        $t = Get-Newest "$f\$($m.Groups[1].Value)"
        if ($t -gt $at) { $at = $t }
    }
    $at
}
$names = $args
$tmp = New-Item -ItemType Directory -Force "$env:TEMP\notch-films"
$left = @{}
$todo = New-Object Collections.Queue
foreach ($h in Get-ChildItem "$f\*.hlsl" | Sort-Object Length -Descending) {
    $n = $h.BaseName
    $z = Get-Item "$f\$n.cso.z" -ErrorAction SilentlyContinue
    if (($names -and $names -notcontains $n) -or ($z -and $z.LastWriteTime -ge (Get-Newest $h.FullName))) { continue }
    # A film that plays at several places has a shader for each.
    $parts = if ([IO.File]::ReadAllText($h.FullName) -match '(?m)^#define PARTS (\d+)') { [int]$Matches[1] } else { 0 }
    $left[$n] = @{ parts = $parts; open = [Math]::Max(1, $parts) }
    foreach ($i in 0..([Math]::Max(1, $parts) - 1)) { $todo.Enqueue(@{ name = $n; part = $i; define = if ($parts) { "/D PART=$i " } else { '' } }) }
}
$busy = @{}
while ($todo.Count -or $busy.Count) {
    while ($todo.Count -and $busy.Count -lt [Math]::Max(2, [Environment]::ProcessorCount / 2)) {
        $w = $todo.Dequeue()
        $i = New-Object Diagnostics.ProcessStartInfo $fxc.FullName, "/nologo /O1 /Qstrip_reflect /Qstrip_debug /T ps_4_0 /E main $($w.define)/Fo `"$tmp\$($w.name).$($w.part)`" `"$f\$($w.name).hlsl`""
        ($i.UseShellExecute, $i.CreateNoWindow) = ($false, $true)
        $w.run = [Diagnostics.Process]::Start($i)
        # Whoever works at this computer comes first.
        try { $w.run.PriorityClass = 'BelowNormal' } catch {}
        $busy["$($w.name) $($w.part)"] = $w
    }
    Start-Sleep -Milliseconds 100
    foreach ($k in @($busy.Keys | Where-Object { $busy[$_].run.HasExited })) {
        $w = $busy[$k]
        if ($w.run.ExitCode) { Write-Error "$($w.name) does not compile"; exit 1 }
        $busy.Remove($k)
        $n = $w.name
        if (--$left[$n].open) { continue }
        $out = [IO.File]::Create("$f\$n.cso.z")
        $z = New-Object IO.Compression.DeflateStream $out, ([IO.Compression.CompressionLevel]::Optimal)
        $sum = 0
        foreach ($i in 0..([Math]::Max(1, $left[$n].parts) - 1)) {
            $b = [IO.File]::ReadAllBytes("$tmp\$n.$i")
            $z.Write($b, 0, $b.Length)
            $sum += $b.Length
        }
        $z.Dispose()
        Write-Output "$n $([math]::Round($sum / 1KB)) KB, packed $([math]::Round((Get-Item "$f\$n.cso.z").Length / 1KB))"
    }
}
Remove-Item -Recurse $tmp
