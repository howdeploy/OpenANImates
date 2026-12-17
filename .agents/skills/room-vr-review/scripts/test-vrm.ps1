# Run only explicitly marked local VRM tests. No headset or audio device required.
[CmdletBinding()]
param([string[]]$Avatar = @($env:OPENANIMATES_TEST_AVATAR))

$ErrorActionPreference = 'Stop'
$previous = $env:OPENANIMATES_TEST_AVATAR
Push-Location (Join-Path $PSScriptRoot '../../../..')
try {
    if (!$Avatar -or !$Avatar[0]) { throw 'Supply -Avatar with one or more local VRM files.' }
    $files = foreach ($path in $Avatar) {
        $item = Get-Item -LiteralPath $path
        if ($item.PSIsContainer -or $item.Extension -ne '.vrm') { throw "Expected a VRM file at $path" }
        $item.FullName
    }
    $names = @(foreach ($source in Get-ChildItem src/vr,src/desktop/game/leisure -Recurse -Filter '*.rs') {
        $rust = Get-Content -LiteralPath $source.FullName -Raw
        $pattern = '#\[ignore\s*=\s*"[^"]*OPENANIMATES_TEST_AVATAR[^"]*"\]\s*fn\s+(\w+)\s*\('
        foreach ($match in [regex]::Matches($rust, $pattern)) { $match.Groups[1].Value }
    })
    if (!$names.Count) { throw 'No VRM tests found in src/vr.' }

    $build = cargo test --locked --profile room-dev --features room-dev,vr --lib --no-run --message-format=json-render-diagnostics
    if ($LASTEXITCODE -ne 0) { throw 'VR test build failed.' }
    $executables = @(foreach ($line in $build) {
        $msg = $line | ConvertFrom-Json
        if ($msg.reason -eq 'compiler-artifact' -and $msg.profile.test -and $msg.executable -and $msg.target.kind -contains 'lib') {
            $msg.executable
        }
    })
    if ($executables.Count -ne 1) { throw 'Expected exactly one Cargo library test executable.' }
    $runner = $executables[0]
    $listed = & $runner --ignored --list
    if ($LASTEXITCODE -ne 0) { throw 'Could not list ignored tests.' }
    $tests = foreach ($name in $names) {
        $found = @($listed | Where-Object { $_.EndsWith("::$name" + ': test') })
        if ($found.Count -ne 1) { throw "Missing or ambiguous VRM test $name" }
        $found[0] -replace ': test$', ''
    }
    $failed = @()
    foreach ($file in $files) {
        $env:OPENANIMATES_TEST_AVATAR = $file
        Write-Host "Testing $([IO.Path]::GetFileName($file)) ($($names.Count) tests)"
        & $runner --ignored --exact --nocapture --test-threads=1 @tests
        if ($LASTEXITCODE -ne 0) { $failed += [IO.Path]::GetFileName($file) }
    }
    if ($failed.Count) { throw "VRM failures in $($failed -join ', ')" }
} finally {
    $env:OPENANIMATES_TEST_AVATAR = $previous
    Pop-Location
}
