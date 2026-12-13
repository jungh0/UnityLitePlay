param([string]$Editor = $env:UNITY_EDITOR_PATH)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$project = Join-Path $root 'sample'
$windows = $env:OS -eq 'Windows_NT'

function Test-SampleOpen {
    $lock = Join-Path $project 'Temp/UnityLockfile'
    if (!(Test-Path -LiteralPath $lock)) { return $false }
    if (!$windows) { return $true }
    # A crashed editor may leave an unlocked file behind.
    try {
        $stream = [IO.File]::Open($lock, 'Open', 'Read', 'None')
        $stream.Dispose()
        return $false
    } catch [IO.IOException] {
        return $true
    }
}

if (Test-SampleOpen) {
    Write-Host "Unity already has the sample open."
    exit 0
}
$version = ((Get-Content "$project/ProjectSettings/ProjectVersion.txt" -First 1) -split ' ')[1]
if (!$Editor) {
    $Editor = if ($windows) { "$env:ProgramFiles\Unity\Hub\Editor\$version\Editor\Unity.exe" }
              else { "/Applications/Unity/Hub/Editor/$version/Unity.app/Contents/MacOS/Unity" }
}
if (!(Test-Path -LiteralPath $Editor -PathType Leaf)) { throw "Set UNITY_EDITOR_PATH to Unity $version or pass -Editor <path>." }
$arguments = '-projectPath "' + $project + '"'
if ($windows) { $arguments += ' -force-d3d11' }
Start-Process -FilePath $Editor -ArgumentList $arguments
