#requires -Version 5.1
[CmdletBinding()]
param(
    [ValidatePattern('^[A-Za-z0-9-]+/[A-Za-z0-9_.-]+$')]
    [string]$Repository,
    [string]$Tag
)
$ErrorActionPreference = 'Stop'
$windows = $env:OS -eq 'Windows_NT'
if ($windows) { Add-Type -AssemblyName System.IO.Compression.FileSystem }
$root = Split-Path $PSScriptRoot
Set-Location $root
$manifest = Get-Content unity-package/package.json -Raw | ConvertFrom-Json
$version = $manifest.version
if ($version -notmatch '^\d+\.\d+\.\d+$' -or $manifest.name -ne 'local.liteplay') { throw 'Invalid UPM package identity' }
if ($Tag -and ($Tag -cne "v$version" -or !$Repository)) { throw 'Release tag must match package.json and have a repository' }
if ($manifest.license -ne 'Apache-2.0' -or (Get-FileHash LICENSE).Hash -ne (Get-FileHash unity-package/LICENSE.md).Hash) { throw 'Package license mismatch' }
$target = (rustc -vV | Where-Object { $_ -like 'host:*' }) -replace '^host: ',''
$platform = switch ($target) {
    'x86_64-pc-windows-msvc' { 'win-x64' }
    'aarch64-apple-darwin' { 'macos-arm64' }
    'x86_64-apple-darwin' { 'macos-x64' }
    default { throw "Unsupported Rust host: $target" }
}
$build = Join-Path $root "artifacts/build-$([guid]::NewGuid())"
$bundle = Join-Path $build 'bundle'
New-Item -ItemType Directory -Path "$bundle/app","$bundle/docs" | Out-Null
$env:CARGO_TARGET_DIR = Join-Path $root 'desktop/target'
# macOS crates can define separate USB and usb features. Preserve both on PowerShell 7.
$jsonOptions = @{}
if ($PSVersionTable.PSVersion.Major -ge 7) { $jsonOptions.AsHashtable = $true }
$metadata = cargo metadata --locked --manifest-path desktop/Cargo.toml --format-version 1 --filter-platform $target | ConvertFrom-Json @jsonOptions
if ($LASTEXITCODE -or ($metadata.packages | Where-Object name -eq 'LitePlay').version -ne $version) { throw 'Cargo and UPM versions must match' }
if (!$Repository) {
    $source = ($metadata.packages | Where-Object name -eq 'LitePlay').repository
    if ($source -notmatch '^https://github.com/([A-Za-z0-9-]+/[A-Za-z0-9_.-]+)$') { throw 'Invalid Cargo repository' }
    $Repository = $Matches[1]
}
$url = "https://github.com/$Repository.git?path=/unity-package#v$version"
$env:LITEPLAY_GIT_URL = $url
Set-Content "$bundle/INSTALL.txt" "Unity Package Manager > + > Install package from git URL`n$url"
Set-Content "$build/release.md" @"
[![Build](https://github.com/$Repository/actions/workflows/release.yml/badge.svg)](https://github.com/$Repository/actions/workflows/release.yml)

### Install LitePlay $version

Download the ZIP for your platform and compare its SHA-256 checksum. Extract the entire folder. Run **Start.cmd** on Windows x64 or **app/LitePlay.app** on Apple Silicon (experimental, not notarized).

In Unity Package Manager, choose **+ > Install package from git URL** and paste this address.

    $url

### Upgrading from 0.1.0

Download the desktop app manually once. Stop play mode, select each project using the official 0.1.0 Git URL and click the package update button. After the Git URL changes in Packages/manifest.json, **save your work and reopen the Unity project** to finish this first upgrade. Check the installed version in Package Manager. You can also install the Git URL above directly. Disk packages require a manual update.

LitePlay checks for new releases on launch and every six hours. Installation requires a click. Use the package menu to disable automatic checks.

[Getting started](https://github.com/$Repository/blob/v$version/README.md) | [Korean guide](https://github.com/$Repository/blob/v$version/README.ko.md)
"@
# Keep compiler diagnostics in shipped binaries independent of developer account names.
$flags = @("--remap-path-prefix=$HOME=/builder","--remap-path-prefix=$root=/src")
if ($env:CARGO_HOME) { $flags += "--remap-path-prefix=$env:CARGO_HOME=/cargo" }
$env:CARGO_ENCODED_RUSTFLAGS = $flags -join [char]31
cargo build --locked --release --manifest-path desktop/Cargo.toml
if ($LASTEXITCODE) { throw 'Desktop build failed' }

$notices = "$bundle/docs/ThirdParty.txt"
foreach ($crate in $metadata.packages | Sort-Object name,version) {
    if (!$crate.source) { continue }
    Add-Content -Encoding utf8 $notices "`n$($crate.name) $($crate.version) | $($crate.license) | https://crates.io/crates/$($crate.name)/$($crate.version)"
    $dir = Split-Path $crate.manifest_path
    Get-ChildItem -LiteralPath $dir -File | Where-Object Name -Match '^(LICENSE|LICENCE|NOTICE|COPYING)([.-].*)?$' | ForEach-Object {
        Add-Content -Encoding utf8 $notices (Get-Content -LiteralPath $_.FullName -Encoding utf8 -Raw)
    }
}
Copy-Item LitePlay.ps1,LICENSE,README.md,README.ko.md,CONTRIBUTING.md,SECURITY.md $bundle
New-Item -ItemType Directory "$bundle/unity-package/Runtime","$bundle/docs/media" | Out-Null
foreach ($file in 'package.json','README.md','LICENSE.md','Runtime') {
    if ($file -ne 'Runtime') { Copy-Item "unity-package/$file" "$bundle/unity-package" }
    Copy-Item "unity-package/$file.meta" "$bundle/unity-package"
}
foreach ($file in 'Bridge.cs','PlayFocus.cs','NativePreview.cs','LitePlay.asmdef','LitePlayFeed.dll') {
    Copy-Item "unity-package/Runtime/$file","unity-package/Runtime/$file.meta" "$bundle/unity-package/Runtime"
}
Copy-Item docs/README.md,docs/02-architecture.md,docs/04-protocol.md,docs/06-development-and-deployment.md,docs/07-security-and-known-issues.md,docs/08-file-index.md,docs/09-documentation-maintenance.md,docs/CHANGELOG.md,docs/Lucide-LICENSE.txt "$bundle/docs"
Copy-Item docs/media/input-lab.png,docs/media/demo.gif "$bundle/docs/media"
$feed = [IO.File]::ReadAllBytes("$bundle/unity-package/Runtime/LitePlayFeed.dll")
if ([BitConverter]::ToUInt16($feed,[BitConverter]::ToInt32($feed,60)+4) -ne 0x8664) { throw 'Expected Windows x64 LitePlayFeed' }
foreach ($name in 'Surface','BindFrame','Callback') {
    if (![Text.Encoding]::ASCII.GetString($feed).Contains("$name`0")) { throw "Missing LitePlayFeed export name $name" }
}
$zip = "$build/LitePlay-$version-$platform.zip"
if ($windows) {
    Set-Content -Encoding ascii "$bundle/Start.cmd" '@start "" "%~dp0app\LitePlay.exe"'
    $binary = "$bundle/app/LitePlay.exe"
    Copy-Item "$env:CARGO_TARGET_DIR/release/LitePlay.exe" $binary
} else {
    $app = "$bundle/app/LitePlay.app"
    New-Item -ItemType Directory "$app/Contents/MacOS" | Out-Null
    $binary = "$app/Contents/MacOS/LitePlay"
    Copy-Item "$env:CARGO_TARGET_DIR/release/LitePlay" $binary
    Set-Content "$app/Contents/Info.plist" @"
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>LitePlay</string>
<key>CFBundleName</key><string>LitePlay</string>
<key>CFBundleIdentifier</key><string>local.liteplay.desktop</string>
<key>CFBundleVersion</key><string>$version</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
"@
    chmod +x $binary
    codesign --force --sign - $app
    if ($LASTEXITCODE) { throw 'Ad hoc signing failed' }
}
if (![Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes($binary)).Contains($url)) { throw 'Missing Git URL in app' }
if ($windows) { [IO.Compression.ZipFile]::CreateFromDirectory($bundle,$zip) }
else {
    ditto -c -k $bundle $zip
    if ($LASTEXITCODE) { throw 'macOS archive failed' }
}
Set-Content "$zip.sha256" "$((Get-FileHash $zip).Hash.ToLowerInvariant())  $(Split-Path $zip -Leaf)" -Encoding ascii
Write-Host $zip
if ($env:GITHUB_OUTPUT) { Add-Content $env:GITHUB_OUTPUT "directory=artifacts/$(Split-Path $build -Leaf)" }
