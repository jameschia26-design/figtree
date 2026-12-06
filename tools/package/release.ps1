# Windows MSI for Figtree.
#
#   tools\package\release.ps1 [-Version 1.2.3] [-Output out\package]
#
# With `cargo-wix` installed this builds the release binary and the MSI. Without
# it, it writes the exact `wix.json` inputs plus the commands to run and stops.
# Nothing is installed from the network here: if `cargo-wix` is missing the
# script says so and exits 3.
param(
    [string]$Version = "",
    [string]$Output = "out\package"
)

$ErrorActionPreference = "Stop"
$root = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path
Set-Location $root

# Workspace version, the only version a release may use.
$workspaceVersion = (Select-String -Path "Cargo.toml" -Pattern '^version = "([^"]+)"' |
    Select-Object -First 1).Matches[0].Groups[1].Value
if (-not $Version) { $Version = $workspaceVersion }
if ($Version -notmatch '^\d+\.\d+\.\d+$' -or $Version -eq "0.0.0") {
    Write-Error "MSI needs a real numeric version; Cargo.toml has '$workspaceVersion'. Pass -Version 1.0.0 (and bump the workspace version) before packaging."
}

New-Item -ItemType Directory -Force -Path $Output | Out-Null

# The identity of the product across upgrades. Change only for a new product.
$UpgradeGuid = "621F1D2A-7C7B-4B57-9A2E-0F6D3B5C8E14"

$wixJson = [ordered]@{
    product      = "Figtree"
    manufacturer = "Figtree"
    version      = $Version
    license      = "MIT"
    binary       = "target\release\figtree-app.exe"
    upgrade_guid = $UpgradeGuid
    output       = (Join-Path $Output "figtree-$Version.msi")
    crate        = "figtree-app"
    tool         = "cargo-wix"
    source       = "wix\main.wxs"
}
$wixPath = Join-Path $Output "wix.json"
$wixJson | ConvertTo-Json | Set-Content -Encoding utf8 $wixPath
Write-Host "wrote $wixPath"

$haveWix = $null -ne (Get-Command cargo-wix -ErrorAction SilentlyContinue)
if (-not $haveWix) {
    Write-Host "cargo-wix not found; not installing from the network."
    Write-Host "Install it, then run:"
    Write-Host "  cargo install cargo-wix"
    Write-Host "  cargo build --release -p $($wixJson.crate)"
    Write-Host "  cargo wix init -p $($wixJson.crate)     # first release only, writes wix\main.wxs"
    Write-Host "  cargo wix --no-build --nocapture -p $($wixJson.crate) --output $Output"
    Write-Host "Expected output: $($wixJson.output)"
    exit 3
}

cargo build --release -p $wixJson.crate
if (-not (Test-Path $wixJson.source)) {
    cargo wix init -p $wixJson.crate
}
cargo wix --no-build --nocapture -p $wixJson.crate --output $Output
Write-Host "built $($wixJson.output)"
