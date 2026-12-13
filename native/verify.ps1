# Run from an x64 MSVC Developer Command Prompt. Keep the UPM copy intact.
param([switch]$RequireIdentical)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$published = Join-Path $root 'unity-package/Runtime/LitePlayFeed.dll'
$expected = Get-Content "$PSScriptRoot/feed.sha256"
foreach ($file in "$PSScriptRoot/Feed.cpp",$published) {
    $record = (Get-FileHash $file).Hash + '  ' + (Split-Path $file -Leaf)
    if ($record -notin $expected) { throw 'Plugin source or DLL changed. Rebuild and refresh native/feed.sha256.' }
}
$work = Join-Path $PSScriptRoot 'obj/verify'
New-Item -ItemType Directory -Force "$work/native","$work/unity-package/Runtime" | Out-Null
Copy-Item "$PSScriptRoot/build.cmd","$PSScriptRoot/Feed.cpp" "$work/native" -Force
& "$work/native/build.cmd"
if ($LASTEXITCODE) { throw 'Cannot rebuild LitePlayFeed' }
$rebuilt = "$work/unity-package/Runtime/LitePlayFeed.dll"
foreach ($dll in $published,$rebuilt) {
    $exports = dumpbin /nologo /exports $dll
    if ($LASTEXITCODE) { throw 'Invalid PE file' }
    $names = foreach ($line in $exports) {
        if ($line -match '^\s*\d+\s+[0-9A-F]+\s+[0-9A-F]+\s+(\S+)') { $Matches[1] }
    }
    if (($names -join ',') -cne 'BindFrame,Callback,Surface') { throw 'Unexpected plugin ABI' }
    $headers = dumpbin /nologo /headers $dll
    if ($LASTEXITCODE -or !($headers -match '8664 machine')) { throw 'Expected x64 plugin' }
}
if ((Get-FileHash $published).Hash -eq (Get-FileHash $rebuilt).Hash) {
    Write-Host 'Rebuild matches the shipped DLL byte for byte.'
} else {
    Write-Warning 'Different DLL bytes. Check MSVC and Windows SDK versions before publishing.'
    if ($RequireIdentical) { throw 'Expected a byte-identical rebuild.' }
}
