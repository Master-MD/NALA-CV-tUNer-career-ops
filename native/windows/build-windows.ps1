# Builds 100% Pure Safe Rust + Native Windows Launcher ZIP (Zero Python, Zero Electron)
$ErrorActionPreference = "Stop"
$Root = Resolve-Path (Join-Path $PSScriptRoot "..\..")
$Version = (Get-Content (Join-Path $Root "VERSION") -Raw).Trim()
$Dist = Join-Path $Root "dist\win-x64"
New-Item -ItemType Directory -Force -Path $Dist | Out-Null

Push-Location $Root
$env:RUSTFLAGS = "--remap-path-prefix=$env:USERPROFILE=/nala-build --remap-path-prefix=$Root=/src -D warnings"
cargo test
cargo build --release
$Bin = Join-Path $Root "target\release\nala-cv-tuner-rs.exe"
& $Bin selftest
Copy-Item $Bin (Join-Path $Dist "nala-cv-tuner-rs.exe") -Force

# Compile lightweight native Windows GUI launcher with embedded NALA-CV-tUnEr.ico via built-in .NET csc.exe
$Csc = "C:\Windows\Microsoft.NET\Framework64\v4.0.30319\csc.exe"
$Ico = Join-Path $Root "native\windows\NALA-CV-tUnEr.ico"
if (Test-Path $Csc) {
    $IcoArg = if (Test-Path $Ico) { "/win32icon:$Ico" } else { "" }
    & $Csc /nologo /target:winexe /optimize+ $IcoArg /reference:System.Net.Http.dll `
        /out:(Join-Path $Dist "NALA-CV-tUnEr.exe") `
        (Join-Path $Root "native\windows\NalaCvTunerLauncher.cs")
}
Copy-Item (Join-Path $Root "LICENSE") $Dist -Force
Copy-Item (Join-Path $Root "THIRD_PARTY_LICENSES.md") $Dist -Force
Copy-Item (Join-Path $Root "README.md") $Dist -Force

$Zip = Join-Path $Root ("dist\NALA-CV-tUnEr-v" + $Version + "-windows-x86_64.zip")
if (Test-Path $Zip) { Remove-Item $Zip -Force }
Compress-Archive -Path (Join-Path $Dist "*") -DestinationPath $Zip
Get-FileHash $Zip -Algorithm SHA256
Pop-Location
