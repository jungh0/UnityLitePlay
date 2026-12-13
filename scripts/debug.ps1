$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$windows = $env:OS -eq 'Windows_NT'
$exe = if ($windows) { 'LitePlay.exe' } else { 'LitePlay' }
$env:CARGO_TARGET_DIR = Join-Path $root 'desktop/target'
$binary = Join-Path $env:CARGO_TARGET_DIR "debug/$exe"

if (Get-Process -Name LitePlay -ErrorAction SilentlyContinue) {
    $action = 'activate'
    $reply = & "$root/LitePlay.ps1" $action
    if (!$reply -or ($reply | ConvertFrom-Json).sent -ne $action) {
        throw "Could not reuse LitePlay. Close the existing app and retry. $reply"
    }
} else {
    $env:LITEPLAY_TRACE = '1'
    $cargo = Get-Command cargo -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
    if (!$cargo -and $windows) {
        $cargo = Get-Command "$HOME\.cargo\bin\cargo.exe" -ErrorAction SilentlyContinue
    }
    if ($cargo) {
        & $cargo.Source build --locked --manifest-path "$root/desktop/Cargo.toml"
        if ($LASTEXITCODE) { throw 'LitePlay build failed. See the Cargo error above.' }
    } elseif (Test-Path -LiteralPath $binary -PathType Leaf) {
        Write-Warning 'Cargo not found. Using the last debug build.'
    } else {
        throw 'Cargo not found. Install Rust or use the Windows release ZIP.'
    }
    $options = @{ FilePath = $binary; WorkingDirectory = $root; PassThru = $true }
    $litePlay = Start-Process @options
    if ($litePlay.WaitForExit(1500)) { throw "LitePlay exited ($($litePlay.ExitCode)). Check $HOME/.LitePlay/LitePlay.log." }
}
