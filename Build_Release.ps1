# STORM SWITCH BOX 10.5.1 - Rust + WebView2 + Android JNI Production Release Pipeline
$ErrorActionPreference = "Stop"
[System.Diagnostics.Process]::GetCurrentProcess().PriorityClass = [System.Diagnostics.ProcessPriorityClass]::BelowNormal

$baseDir = $PSScriptRoot
if (-not $baseDir) { $baseDir = "F:\STORM SWITCH BOX" }
$outputDir = Join-Path $baseDir "installer\Output"
$filesDir = Join-Path $baseDir "Files"
$stageDir = Join-Path $env:TEMP ("STORM_SB_STAGE_" + [guid]::NewGuid().ToString("N").Substring(0, 8))
$installerProjDir = Join-Path $baseDir "installer\StormInstaller"

if (-not (Test-Path $outputDir)) { New-Item -ItemType Directory -Path $outputDir | Out-Null }
if (-not (Test-Path $filesDir)) { New-Item -ItemType Directory -Path $filesDir | Out-Null }
New-Item -ItemType Directory -Path $stageDir -Force | Out-Null

# Read version from Cargo.toml
$cargoTxt = Get-Content (Join-Path $baseDir "Cargo.toml") -Raw
$appVersion = "10.5.1"
if ($cargoTxt -match '(?m)^version\s*=\s*"([^"]+)"') { $appVersion = $Matches[1] }

$portableZipPath = Join-Path $outputDir "STORM_SWITCH_BOX_${appVersion}_Portable.zip"
$outputSetupExePath = Join-Path $outputDir "STORM_SWITCH_BOX_${appVersion}_Setup.exe"
$outputApkPath = Join-Path $outputDir "STORM_SWITCH_BOX_${appVersion}.apk"
$outputLegacyApkPath = Join-Path $outputDir "STORM_SWITCH_BOX_${appVersion}_LEGACY.apk"

Write-Host "============================================================" -ForegroundColor Cyan
Write-Host "   STORM SWITCH BOX $appVersion - RUST NATIVE PIPELINE" -ForegroundColor Cyan
Write-Host "============================================================" -ForegroundColor Cyan

# Step 0: Locate signing certificate (CN=STORM TEAM)
$signtool = (Get-ChildItem "C:\Program Files (x86)\Windows Kits\10\bin\*\x64\signtool.exe" -ErrorAction SilentlyContinue | Sort-Object FullName -Descending | Select-Object -First 1 -ExpandProperty FullName)
$cert = $null
foreach ($loc in @('CurrentUser', 'LocalMachine')) {
    try {
        $store = [System.Security.Cryptography.X509Certificates.X509Store]::new('My', $loc)
        $store.Open('ReadOnly')
        $cert = $store.Certificates | Where-Object { $_.HasPrivateKey -and $_.Subject -like "*CN=STORM TEAM*" } | Select-Object -First 1
        $store.Close()
        if ($cert) { break }
    } catch { }
}
if (-not $cert) { throw "CRITICAL: CN=STORM TEAM certificate not found in store!" }
$certThumb = $cert.Thumbprint
$payloadDir = Join-Path $installerProjDir "Payload"
New-Item -ItemType Directory -Path $payloadDir -Force | Out-Null
$cerPayload = Join-Path $payloadDir "STORM_SERTIFICATE.cer"
[System.IO.File]::WriteAllBytes($cerPayload, $cert.Export([System.Security.Cryptography.X509Certificates.X509ContentType]::Cert))
$cerInstaller = Join-Path $baseDir "installer\STORM_Certificate.cer"
[System.IO.File]::WriteAllBytes($cerInstaller, $cert.Export([System.Security.Cryptography.X509Certificates.X509ContentType]::Cert))

function Invoke-StormSign([string]$FilePath) {
    $tsUrls = @("http://timestamp.digicert.com", "http://timestamp.sectigo.com", "http://tsa.starfieldtech.com")
    $signed = $false
    foreach ($ts in $tsUrls) {
        if ($signtool -and (Test-Path $signtool)) {
            & $signtool sign /fd SHA256 /tr $ts /td SHA256 /d "STORM SWITCH BOX" /du "https://github.com/ReiKatari/STORM_SWITCH_BOX" /sha1 $certThumb $FilePath
            if ($LASTEXITCODE -eq 0) { $signed = $true; break }
        }
    }
    if (-not $signed) {
        if ($signtool -and (Test-Path $signtool)) {
            & $signtool sign /fd SHA256 /d "STORM SWITCH BOX" /du "https://github.com/ReiKatari/STORM_SWITCH_BOX" /sha1 $certThumb $FilePath
        } else {
            Set-AuthenticodeSignature -FilePath $FilePath -Certificate $cert -HashAlgorithm SHA256 | Out-Null
        }
    }
}

try {
    # Step 1: Build Windows Rust release binary
    Write-Host "[1/5] Building Windows STORM SWITCH BOX.exe (Rust Release)..." -ForegroundColor Yellow
    Push-Location $baseDir
    cargo rustc --release --bin StormSwitchBox --jobs 3 -- -C opt-level=2 -C codegen-units=16
    if ($LASTEXITCODE -ne 0) { throw "cargo build --release failed" }
    Pop-Location

    $winExe = Join-Path $baseDir "target\release\StormSwitchBox.exe"
    if (-not (Test-Path $winExe)) { throw "StormSwitchBox.exe not found!" }

    # Step 2: Stage clean binaries, pack CLEAN Payload.zip (NO .portable!), THEN add .portable for Portable.zip
    Write-Host "[2/5] Staging clean Standard Payload.zip and Portable package..." -ForegroundColor Yellow
    $stagedExe = Join-Path $stageDir "STORM SWITCH BOX.exe"
    Copy-Item $winExe $stagedExe -Force
    Copy-Item (Join-Path $baseDir "Assets") (Join-Path $stageDir "Assets") -Recurse -Force

    $stageTools = Join-Path $stageDir "tools"
    New-Item -ItemType Directory -Path $stageTools -Force | Out-Null
    foreach ($sub in @("3ds", "db", "forwarder")) {
        $src = Join-Path $baseDir "tools\$sub"
        if (Test-Path $src) { Copy-Item $src (Join-Path $stageTools $sub) -Recurse -Force }
    }
    foreach ($f in @("7z.exe", "7z.dll", "oxipng.exe")) {
        $src = Join-Path $baseDir "tools\$f"
        if (Test-Path $src) { Copy-Item $src (Join-Path $stageTools $f) -Force }
    }

    Invoke-StormSign $stagedExe
    Get-ChildItem $stageTools -Recurse -Filter *.exe | ForEach-Object { Invoke-StormSign $_.FullName }

    # Pack CLEAN installer Payload.zip WITHOUT .portable marker (critical: prevents Program Files write error!)
    $payloadZipPath = Join-Path $payloadDir "Payload.zip"
    if (Test-Path $payloadZipPath) { Remove-Item $payloadZipPath -Force }
    & (Join-Path $baseDir "tools\7z.exe") a -tzip -mx=7 -mmt=2 "-xr!*.pdb" "-xr!.portable" "-xr!portable.marker" $payloadZipPath "$stageDir\*"
    if ($LASTEXITCODE -ne 0) { throw "7z Payload.zip packaging failed" }

    # Now add .portable marker ONLY for Portable.zip
    New-Item -ItemType File -Path (Join-Path $stageDir ".portable") -Force | Out-Null
    if (Test-Path $portableZipPath) { Remove-Item $portableZipPath -Force }
    & (Join-Path $baseDir "tools\7z.exe") a -tzip -mx=7 -mmt=2 "-xr!*.pdb" $portableZipPath "$stageDir\*"
    if ($LASTEXITCODE -ne 0) { throw "7z Portable.zip packaging failed" }

    # Step 3: Build & sign StormInstaller (net10.0-windows, 1-to-1 STORM CONNECT)
    Write-Host "[3/5] Building and signing StormInstaller (net10.0-windows)..." -ForegroundColor Yellow
    if (Test-Path $outputSetupExePath) { Remove-Item $outputSetupExePath -Force }
    dotnet publish "$installerProjDir\StormInstaller.csproj" -c Release -m:1 /nr:false
    if ($LASTEXITCODE -ne 0) { throw "StormInstaller publish failed" }
    $instExe = "$installerProjDir\bin\Release\net10.0-windows\win-x64\publish\STORM_SWITCH_BOX_${appVersion}_Setup.exe"
    Copy-Item $instExe $outputSetupExePath -Force
    Invoke-StormSign $outputSetupExePath

    # Step 4: Cross-compile Android Rust core (.so) via NDK 28 (modern API 26 + legacy API 21)
    Write-Host "[4/5] Cross-compiling libstorm_switch_core.so for Android (arm64-v8a, x86_64, armeabi-v7a, x86)..." -ForegroundColor Yellow
    $ndkRoot = "C:\Users\ReiKa\AppData\Local\Android\Sdk\ndk\28.0.13004108"
    $ndkBin = "$ndkRoot\toolchains\llvm\prebuilt\windows-x86_64\bin"
    $env:CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER = "$ndkBin\aarch64-linux-android26-clang.cmd"
    $env:CC_aarch64_linux_android = "$ndkBin\aarch64-linux-android26-clang.cmd"
    $env:AR_aarch64_linux_android = "$ndkBin\llvm-ar.exe"
    $env:CARGO_TARGET_X86_64_LINUX_ANDROID_LINKER = "$ndkBin\x86_64-linux-android26-clang.cmd"
    $env:CC_x86_64_linux_android = "$ndkBin\x86_64-linux-android26-clang.cmd"
    $env:AR_x86_64_linux_android = "$ndkBin\llvm-ar.exe"
    $env:CARGO_TARGET_ARMV7_LINUX_ANDROIDEABI_LINKER = "$ndkBin\armv7a-linux-androideabi21-clang.cmd"
    $env:CC_armv7_linux_androideabi = "$ndkBin\armv7a-linux-androideabi21-clang.cmd"
    $env:AR_armv7_linux_androideabi = "$ndkBin\llvm-ar.exe"
    $env:CARGO_TARGET_I686_LINUX_ANDROID_LINKER = "$ndkBin\i686-linux-android21-clang.cmd"
    $env:CC_i686_linux_android = "$ndkBin\i686-linux-android21-clang.cmd"
    $env:AR_i686_linux_android = "$ndkBin\llvm-ar.exe"

    Push-Location $baseDir
    cargo rustc --release --lib --target aarch64-linux-android --jobs 3 -- -C opt-level=2 -C codegen-units=16
    if ($LASTEXITCODE -ne 0) { throw "Android arm64 Rust build failed" }
    cargo rustc --release --lib --target x86_64-linux-android --jobs 3 -- -C opt-level=2 -C codegen-units=16
    if ($LASTEXITCODE -ne 0) { throw "Android x86_64 Rust build failed" }
    cargo rustc --release --lib --target armv7-linux-androideabi --jobs 3 -- -C opt-level=2 -C codegen-units=16
    if ($LASTEXITCODE -ne 0) { throw "Android armeabi-v7a Rust build failed" }
    cargo rustc --release --lib --target i686-linux-android --jobs 3 -- -C opt-level=2 -C codegen-units=16
    if ($LASTEXITCODE -ne 0) { throw "Android x86 Rust build failed" }
    Pop-Location

    foreach ($pair in @(
        @("aarch64-linux-android", "arm64-v8a"),
        @("x86_64-linux-android", "x86_64"),
        @("armv7-linux-androideabi", "armeabi-v7a"),
        @("i686-linux-android", "x86")
    )) {
        $dst = Join-Path $baseDir ("android\app\src\main\jniLibs\" + $pair[1])
        New-Item -ItemType Directory -Path $dst -Force | Out-Null
        Copy-Item (Join-Path $baseDir ("target\" + $pair[0] + "\release\libstorm_switch_core.so")) $dst -Force
    }

    # Step 5: Build signed Android APKs (modern + legacy)
    Write-Host "[5/5] Building signed Android APKs (modernRelease + legacyRelease)..." -ForegroundColor Yellow
    foreach ($jdkCandidate in @("C:\Program Files\Android\openjdk\jdk-21.0.8", "C:\Program Files\Java\jdk-21")) {
        if (Test-Path $jdkCandidate) {
            $env:JAVA_HOME = $jdkCandidate
            $env:Path = "$env:JAVA_HOME\bin;$env:Path"
            break
        }
    }
    Push-Location (Join-Path $baseDir "android")
    .\gradlew.bat assembleModernRelease assembleLegacyRelease --no-build-cache --max-workers=3 "-Dorg.gradle.priority=low"
    if ($LASTEXITCODE -ne 0) { throw "Android Gradle build failed" }
    Pop-Location

    $apkSrc = Join-Path $baseDir "android\app\build\outputs\apk\modern\release\app-modern-release.apk"
    $legacyApkSrc = Join-Path $baseDir "android\app\build\outputs\apk\legacy\release\app-legacy-release.apk"
    Copy-Item $apkSrc $outputApkPath -Force
    Copy-Item $legacyApkSrc $outputLegacyApkPath -Force

    # Copy canonical 4 artifacts to Files\ and purge older release versions there
    Get-ChildItem $filesDir -File -ErrorAction SilentlyContinue | Where-Object {
        $_.Name -like "STORM_SWITCH_BOX_*" -and $_.Name -notlike "*_${appVersion}_*" -and $_.Name -ne "STORM_SWITCH_BOX_${appVersion}.apk"
    } | Remove-Item -Force -ErrorAction SilentlyContinue
    Copy-Item $outputSetupExePath (Join-Path $filesDir (Split-Path $outputSetupExePath -Leaf)) -Force
    Copy-Item $portableZipPath (Join-Path $filesDir (Split-Path $portableZipPath -Leaf)) -Force
    Copy-Item $outputApkPath (Join-Path $filesDir (Split-Path $outputApkPath -Leaf)) -Force
    Copy-Item $outputLegacyApkPath (Join-Path $filesDir (Split-Path $outputLegacyApkPath -Leaf)) -Force

    Write-Host "============================================================" -ForegroundColor Green
    Write-Host "RELEASE $appVersion COMPLETE!" -ForegroundColor Green
    Write-Host "  Setup:    $outputSetupExePath" -ForegroundColor Green
    Write-Host "  Portable: $portableZipPath" -ForegroundColor Green
    Write-Host "  APK:      $outputApkPath" -ForegroundColor Green
    Write-Host "  Files/:   $filesDir" -ForegroundColor Green
    Write-Host "============================================================" -ForegroundColor Green
} finally {
    if (Test-Path $stageDir) { Remove-Item $stageDir -Recurse -Force -ErrorAction SilentlyContinue }
}
