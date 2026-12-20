# Builds hydrodrag.exe in release mode and wraps it in a Windows installer.
#
#   powershell -ExecutionPolicy Bypass -File packaging\windows\build-installer.ps1
#
# Output: dist\hydrodrag-setup-windows-x64.exe and dist\hydrodrag-windows-x64.zip
# Needs Rust and Inno Setup 6 (winget install JRSoftware.InnoSetup).
$ErrorActionPreference = "Stop"
$root = Resolve-Path "$PSScriptRoot\..\.."
Set-Location $root

$version = (Select-String -Path Cargo.toml -Pattern '^version\s*=\s*"(.+)"').Matches[0].Groups[1].Value
Write-Host "Hydrodrag $version"

if (-not $env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR = "target" }
cargo build --release -p hydro_app
if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }
$exe = Join-Path (Resolve-Path $env:CARGO_TARGET_DIR) "release\hydrodrag.exe"

$iscc = (Get-Command iscc.exe -ErrorAction SilentlyContinue).Source
if (-not $iscc) {
    $iscc = @(
        "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe",
        "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe",
        "$env:ProgramFiles\Inno Setup 6\ISCC.exe"
    ) | Where-Object { Test-Path $_ } | Select-Object -First 1
}
if (-not $iscc) { throw "Inno Setup not found. Install it with: winget install JRSoftware.InnoSetup" }

New-Item -ItemType Directory -Force dist | Out-Null
& $iscc "/DAppVersion=$version" "/DExePath=$exe" "/DOutputDir=$root\dist" packaging\windows\hydrodrag.iss
if ($LASTEXITCODE -ne 0) { throw "Inno Setup failed" }

# Portable zip for people who prefer not to install.
$stage = Join-Path $env:TEMP "hydrodrag-zip"
Remove-Item -Recurse -Force $stage -ErrorAction SilentlyContinue
New-Item -ItemType Directory $stage | Out-Null
Copy-Item $exe, README.md, LICENSE $stage
Compress-Archive -Force -Path "$stage\*" -DestinationPath dist\hydrodrag-windows-x64.zip

Get-ChildItem dist | Format-Table Name, @{n = "MB"; e = { [math]::Round($_.Length / 1MB, 1) } }
