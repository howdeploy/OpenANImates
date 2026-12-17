$ErrorActionPreference = 'Stop'
Push-Location (Join-Path $PSScriptRoot '..')
try {
    $pc = cargo tree --locked -p openanimates --features room-dev --edges normal --prefix none
    if ($LASTEXITCODE) { throw 'Cannot inspect PC dependencies' }
    if ($pc -match '^(openxr(-sys)?|rapier3d|room-physics) ') { throw 'VR dependency in the desktop graph' }

    $core = cargo tree --locked -p room-physics --depth 1 --edges normal --prefix none
    if ($LASTEXITCODE) { throw 'Cannot inspect physics dependencies' }
    if ($core -notmatch '^(room-physics|glam|rapier3d) ') { throw 'Unexpected room-physics dependency' }

    # Catch a missing feature gate or a test job that compiled without VR.
    $vr = cargo tree --locked -p openanimates --features room-dev,vr --target x86_64-pc-windows-msvc --depth 1 --edges normal --prefix none
    if ($LASTEXITCODE) { throw 'Cannot inspect VR dependencies' }
    foreach ($required in 'openxr','room-physics') {
        if (!($vr -match "^$required ")) { throw "Missing direct VR dependency $required" }
    }
    if ($vr -match '^rapier3d ') { throw 'Application must use room-physics instead of Rapier directly' }

    $rust = Get-ChildItem src -Recurse -Filter *.rs
    $leaks = @($rust | Select-String '\brapier3d\b')
    $leaks += @($rust | Where-Object { $_.FullName -notmatch '[\\/]src[\\/]vr[\\/]props[\\/]' } | Select-String '\broom_physics\b')
    if ($leaks) { throw "Physics adapter bypassed at $leaks" }
    $xr = Get-ChildItem src/vr -Recurse -Filter *.rs
    $wgl = $xr | Where-Object { $_.FullName -notmatch '[\\/]vr[\\/]runtime[\\/]graphics\.rs$' } |
        Select-String -CaseSensitive '\bwgl[A-Z]\w*'
    if ($wgl) { throw "WGL outside runtime/graphics.rs at $wgl" }
    $grip = $xr | Where-Object { $_.FullName -notmatch '[\\/]vr[\\/]input\.rs$' } |
        Select-String '\.grab\s*[<>]=?\s*\d'
    if ($grip) { throw "Use Pad grip methods from vr/input.rs at $grip" }
    Write-Output 'OK - desktop, physics, prop adapter, WGL and grip boundaries'
} finally {
    Pop-Location
}
