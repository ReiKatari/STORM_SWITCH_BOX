# STORM SWITCH BOX - Rust + WebView2 + Android JNI Production Release Pipeline
param(
    [switch]$SkipTests
)

$ErrorActionPreference = "Stop"
$env:PYTHONUTF8 = "1"
$env:STORM_QA_SILENT_BG = "1"
$env:RUSTC_WRAPPER = ""
$env:CARGO_BUILD_RUSTC_WRAPPER = ""
$env:CC_WRAPPER = ""
$env:SCCACHE_DISABLE = "1"
$env:CARGO_BUILD_JOBS = "2"
$__proc = [System.Diagnostics.Process]::GetCurrentProcess()
$__proc.PriorityClass = [System.Diagnostics.ProcessPriorityClass]::BelowNormal
$__cpus = [Environment]::ProcessorCount
if ($__cpus -gt 1) { $__proc.ProcessorAffinity = [IntPtr](([long]1 -shl ($__cpus - 1)) - 1) }

$baseDir = $PSScriptRoot
if (-not $baseDir) { $baseDir = "F:\STORM SWITCH BOX" }
$outputDir = Join-Path $baseDir "installer\Output"
$filesDir = Join-Path $baseDir "Files"
$stageDir = Join-Path $outputDir ("_stage_" + [guid]::NewGuid().ToString("N").Substring(0, 8))
$installerProjDir = Join-Path $baseDir "installer\StormInstaller"

if (-not (Test-Path $outputDir)) { New-Item -ItemType Directory -Path $outputDir | Out-Null }
if (-not (Test-Path $filesDir)) { New-Item -ItemType Directory -Path $filesDir | Out-Null }
New-Item -ItemType Directory -Path $stageDir -Force | Out-Null

# Single-source version from Cargo.toml + strict cross-file version sync check
$cargoTxt = Get-Content (Join-Path $baseDir "Cargo.toml") -Raw
if ($cargoTxt -notmatch '(?m)^version\s*=\s*"([^"]+)"') {
    throw "CRITICAL: Could not parse package version from Cargo.toml"
}
$appVersion = $Matches[1].Trim()
if ($appVersion -notmatch '^\d+\.\d+\.\d+$') {
    throw "CRITICAL: Unexpected Cargo.toml version format '$appVersion'"
}

$gradlePath = Join-Path $baseDir "android\app\build.gradle.kts"
$gradleTxt = Get-Content $gradlePath -Raw
if ($gradleTxt -notmatch 'versionName\s*=\s*"([^"]+)"' -or $Matches[1] -ne $appVersion) {
    $found = if ($Matches) { $Matches[1] } else { "<missing>" }
    throw "VERSION SYNC ERROR: android/app/build.gradle.kts has '$found', expected '$appVersion'"
}

$appJsPath = Join-Path $baseDir "ui\app.js"
$appJsTxt = Get-Content $appJsPath -Raw
if ($appJsTxt -notmatch 'APP_VERSION\s*=\s*"([^"]+)"' -or $Matches[1] -ne $appVersion) {
    $found = if ($Matches) { $Matches[1] } else { "<missing>" }
    throw "VERSION SYNC ERROR: ui/app.js has '$found', expected '$appVersion'"
}

$csprojPath = Join-Path $installerProjDir "StormInstaller.csproj"
$csprojTxt = Get-Content $csprojPath -Raw
if ($csprojTxt -notmatch '<Version>([^<]+)</Version>' -or $Matches[1] -ne $appVersion) {
    $found = if ($Matches) { $Matches[1] } else { "<missing>" }
    throw "VERSION SYNC ERROR: StormInstaller.csproj has '$found', expected '$appVersion'"
}

$instCsPath = Join-Path $installerProjDir "Program.cs"
$instCsTxt = Get-Content $instCsPath -Raw
if ($instCsTxt -notmatch 'private const string AppVersion\s*=\s*"([^"]+)"' -or $Matches[1] -ne $appVersion) {
    $found = if ($Matches) { $Matches[1] } else { "<missing>" }
    throw "VERSION SYNC ERROR: installer/StormInstaller/Program.cs has '$found', expected '$appVersion'"
}

$manifestPath = Join-Path $installerProjDir "app.manifest"
$manifestTxt = Get-Content $manifestPath -Raw
if ($manifestTxt -notmatch 'assemblyIdentity\s+version="([^"]+)"' -or $Matches[1] -ne "$appVersion.0") {
    $found = if ($Matches) { $Matches[1] } else { "<missing>" }
    throw "VERSION SYNC ERROR: installer/StormInstaller/app.manifest has '$found', expected '$appVersion.0'"
}

$noticesPath = Join-Path $baseDir "THIRD_PARTY_NOTICES.md"
if (-not (Test-Path $noticesPath)) {
    throw "CRITICAL: THIRD_PARTY_NOTICES.md missing at $noticesPath"
}
$privacyPath = Join-Path $baseDir "PRIVACY.md"
if (-not (Test-Path $privacyPath)) {
    throw "CRITICAL: PRIVACY.md missing at $privacyPath"
}

$portableZipPath = Join-Path $outputDir "STORM_SWITCH_BOX_${appVersion}_Portable.zip"
$outputSetupExePath = Join-Path $outputDir "STORM_SWITCH_BOX_${appVersion}_Setup.exe"
$outputApkPath = Join-Path $outputDir "STORM_SWITCH_BOX_${appVersion}.apk"
$outputLegacyApkPath = Join-Path $outputDir "STORM_SWITCH_BOX_${appVersion}_LEGACY.apk"

Write-Host "============================================================" -ForegroundColor Cyan
Write-Host "   STORM SWITCH BOX $appVersion - RUST NATIVE PIPELINE" -ForegroundColor Cyan
Write-Host "============================================================" -ForegroundColor Cyan

# Step 0: Locate signing certificate (CN=STORM TEAM) and signtool
$signtool = (Get-ChildItem "C:\Program Files (x86)\Windows Kits\10\bin\*\x64\signtool.exe" -ErrorAction SilentlyContinue | Sort-Object FullName -Descending | Select-Object -First 1 -ExpandProperty FullName)
if (-not $signtool -or -not (Test-Path $signtool)) {
    throw "CRITICAL: signtool.exe (Windows Kits 10 x64) not found!"
}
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
$cerPayload = Join-Path $payloadDir "STORM_CERTIFICATE.cer"
[System.IO.File]::WriteAllBytes($cerPayload, $cert.Export([System.Security.Cryptography.X509Certificates.X509ContentType]::Cert))
$cerInstaller = Join-Path $baseDir "installer\STORM_CERTIFICATE.cer"
[System.IO.File]::WriteAllBytes($cerInstaller, $cert.Export([System.Security.Cryptography.X509Certificates.X509ContentType]::Cert))

function Invoke-StormSign([string]$FilePath) {
    if (-not (Test-Path $FilePath)) { throw "Sign target missing: $FilePath" }
    if (-not $signtool -or -not (Test-Path $signtool)) { throw "CRITICAL: signtool.exe unavailable for $FilePath" }
    $tsUrls = @("http://timestamp.digicert.com", "http://timestamp.sectigo.com", "http://tsa.starfieldtech.com")
    $signed = $false
    foreach ($ts in $tsUrls) {
        & $signtool sign /fd SHA256 /tr $ts /td SHA256 /d "STORM SWITCH BOX" /du "https://github.com/ReiKatari/STORM_SWITCH_BOX" /sha1 $certThumb $FilePath
        if ($LASTEXITCODE -eq 0) { $signed = $true; break }
    }
    if (-not $signed) {
        & $signtool sign /fd SHA256 /d "STORM SWITCH BOX" /du "https://github.com/ReiKatari/STORM_SWITCH_BOX" /sha1 $certThumb $FilePath
        if ($LASTEXITCODE -ne 0) { throw "signtool sign failed for $FilePath (exit $LASTEXITCODE)" }
    }
    & $signtool verify /pa $FilePath
    if ($LASTEXITCODE -ne 0) { throw "signtool verify /pa failed for $FilePath (exit $LASTEXITCODE)" }
}

function Resolve-AndroidNdk {
    $candidates = New-Object System.Collections.Generic.List[string]
    if ($env:ANDROID_NDK_HOME -and (Test-Path $env:ANDROID_NDK_HOME)) { $candidates.Add($env:ANDROID_NDK_HOME) }
    if ($env:ANDROID_NDK_ROOT -and (Test-Path $env:ANDROID_NDK_ROOT)) { $candidates.Add($env:ANDROID_NDK_ROOT) }
    foreach ($sdkRoot in @($env:ANDROID_HOME, $env:ANDROID_SDK_ROOT, (Join-Path $env:LOCALAPPDATA "Android\Sdk"))) {
        if ($sdkRoot -and (Test-Path (Join-Path $sdkRoot "ndk"))) {
            Get-ChildItem (Join-Path $sdkRoot "ndk") -Directory -ErrorAction SilentlyContinue |
                Sort-Object Name -Descending |
                ForEach-Object { $candidates.Add($_.FullName) }
        }
    }
    foreach ($cand in $candidates) {
        if ($cand -and (Test-Path (Join-Path $cand "toolchains\llvm\prebuilt\windows-x86_64\bin"))) {
            return $cand
        }
    }
    throw "CRITICAL: Valid Android NDK not found! Set ANDROID_NDK_HOME or ANDROID_HOME."
}

function Resolve-Jdk21 {
    if ($env:JAVA_HOME -and (Test-Path (Join-Path $env:JAVA_HOME "bin\java.exe"))) {
        return $env:JAVA_HOME
    }
    $candidates = New-Object System.Collections.Generic.List[string]
    foreach ($root in @(
        "C:\Program Files\Android\openjdk",
        "C:\Program Files\Java",
        "C:\Program Files\Eclipse Adoptium",
        "C:\Program Files\Microsoft"
    )) {
        if (Test-Path $root) {
            Get-ChildItem $root -Directory -Filter "jdk-21*" -ErrorAction SilentlyContinue |
                Sort-Object Name -Descending |
                ForEach-Object { $candidates.Add($_.FullName) }
        }
    }
    $candidates.Add("C:\Program Files\Android\openjdk\jdk-21.0.8")
    $candidates.Add("C:\Program Files\Java\jdk-21")
    foreach ($cand in $candidates) {
        if ($cand -and (Test-Path (Join-Path $cand "bin\java.exe"))) {
            return $cand
        }
    }
    throw "CRITICAL: JDK 21 not found! Set JAVA_HOME to a valid JDK 21 directory."
}

function Resolve-ApkSigner {
    foreach ($sdkRoot in @($env:ANDROID_HOME, $env:ANDROID_SDK_ROOT, (Join-Path $env:LOCALAPPDATA "Android\Sdk"))) {
        if ($sdkRoot -and (Test-Path (Join-Path $sdkRoot "build-tools"))) {
            $found = Get-ChildItem (Join-Path $sdkRoot "build-tools\*\apksigner.bat") -ErrorAction SilentlyContinue |
                Sort-Object FullName -Descending |
                Select-Object -First 1 -ExpandProperty FullName
            if ($found -and (Test-Path $found)) { return $found }
        }
    }
    throw "CRITICAL: apksigner.bat not found in Android SDK build-tools!"
}

try {
    # Pre-build mandatory Rust test gate
    if (-not $SkipTests) {
        Write-Host "[0/5] Running mandatory Rust test gate (lib + bin)..." -ForegroundColor Yellow
        Push-Location $baseDir
        try {
            cargo --config 'build.rustc-wrapper=\"\"' test --lib --jobs 2
            if ($LASTEXITCODE -ne 0) { throw "cargo test --lib failed (exit $LASTEXITCODE)" }
            cargo --config 'build.rustc-wrapper=\"\"' test --bin StormSwitchBox --jobs 2
            if ($LASTEXITCODE -ne 0) { throw "cargo test --bin StormSwitchBox failed (exit $LASTEXITCODE)" }
            $stormTeamCli = "F:\STORM TEAM\tools\storm_team_cli.py"
            if (Test-Path $stormTeamCli) {
                Write-Host "[0/5] Running STORM TEAM plugin validate + audit-design --strict..." -ForegroundColor Yellow
                python $stormTeamCli validate --target (Join-Path $baseDir ".agents\plugins\storm-team-switch-box")
                if ($LASTEXITCODE -ne 0) { throw "storm_team_cli validate failed (exit $LASTEXITCODE)" }
                python $stormTeamCli audit-design --projects $baseDir --strict
                if ($LASTEXITCODE -ne 0) { throw "storm_team_cli audit-design --strict failed (exit $LASTEXITCODE)" }
            }
        } finally {
            Pop-Location
        }
    } else {
        Write-Host "[0/5] Skipping Rust test gate (-SkipTests specified)." -ForegroundColor DarkYellow
    }

    # Step 1: Build Windows Rust release binary (respects Cargo.toml [profile.release] opt-level=3 / lto="thin")
    Write-Host "[1/5] Building Windows STORM SWITCH BOX.exe (Rust Release)..." -ForegroundColor Yellow
    Push-Location $baseDir
    try {
        cargo --config 'build.rustc-wrapper=\"\"' build --release --bin StormSwitchBox --jobs 2
        if ($LASTEXITCODE -ne 0) { throw "cargo build --release failed" }
    } finally {
        Pop-Location
    }

    $winExe = Join-Path $baseDir "target\release\StormSwitchBox.exe"
    if (-not (Test-Path $winExe)) { throw "StormSwitchBox.exe not found!" }

    # Step 1b: Run headless --self-test on built Windows binary
    Write-Host "[1/5] Verifying Windows binary via --self-test..." -ForegroundColor Yellow
    $selfTestOut = (& $winExe --self-test 2>&1 | Out-String).Trim()
    if ($LASTEXITCODE -ne 0 -or $selfTestOut -notmatch "STORM_SWITCH_BOX_SELF_TEST_OK") {
        throw "Windows binary --self-test failed (exit $LASTEXITCODE): $selfTestOut"
    }
    Write-Host "  Self-test OK: $selfTestOut" -ForegroundColor DarkGreen

    # Step 2: Stage clean binaries, pack CLEAN Payload.zip (NO .portable!), THEN add .portable for Portable.zip
    Write-Host "[2/5] Staging clean Standard Payload.zip and Portable package..." -ForegroundColor Yellow
    New-Item -ItemType Directory -Path $stageDir -Force | Out-Null
    $stagedExe = Join-Path $stageDir "STORM SWITCH BOX.exe"
    Copy-Item $winExe $stagedExe -Force
    Copy-Item (Join-Path $baseDir "Assets") (Join-Path $stageDir "Assets") -Recurse -Force
    Copy-Item $noticesPath (Join-Path $stageDir "THIRD_PARTY_NOTICES.md") -Force
    Copy-Item $privacyPath (Join-Path $stageDir "PRIVACY.md") -Force

    $stageTools = Join-Path $stageDir "tools"
    New-Item -ItemType Directory -Path $stageTools -Force | Out-Null
    foreach ($sub in @("db", "forwarder")) {
        $src = Join-Path $baseDir "tools\$sub"
        if (Test-Path $src) { Copy-Item $src (Join-Path $stageTools $sub) -Recurse -Force }
    }

    Invoke-StormSign $stagedExe
    Get-ChildItem $stageTools -Recurse -Filter *.exe -ErrorAction SilentlyContinue | ForEach-Object { Invoke-StormSign $_.FullName }

    function New-StormZip([string]$SourceDir, [string]$DestZip, [string[]]$ExcludeNames) {
        Add-Type -AssemblyName System.IO.Compression
        Add-Type -AssemblyName System.IO.Compression.FileSystem
        if (Test-Path $DestZip) { Remove-Item $DestZip -Force }
        $zip = [System.IO.Compression.ZipFile]::Open($DestZip, [System.IO.Compression.ZipArchiveMode]::Create)
        try {
            $baseFull = (Resolve-Path $SourceDir).Path.TrimEnd('\', '/')
            Get-ChildItem -Path $baseFull -Recurse -File | ForEach-Object {
                $name = $_.Name
                if ($name -like "*.pdb") { return }
                if ($ExcludeNames -and ($ExcludeNames -contains $name)) { return }
                $rel = $_.FullName.Substring($baseFull.Length + 1).Replace('\', '/')
                [System.IO.Compression.ZipFileExtensions]::CreateEntryFromFile(
                    $zip, $_.FullName, $rel, [System.IO.Compression.CompressionLevel]::Optimal
                ) | Out-Null
            }
        } finally {
            $zip.Dispose()
        }
    }

    # Pack CLEAN installer Payload.zip WITHOUT .portable marker (critical: prevents Program Files write error!)
    $payloadZipPath = Join-Path $payloadDir "Payload.zip"
    New-StormZip $stageDir $payloadZipPath @(".portable", "portable.marker")
    if (-not (Test-Path $payloadZipPath)) { throw "Payload.zip packaging failed" }

    # Now add .portable marker ONLY for Portable.zip
    New-Item -ItemType File -Path (Join-Path $stageDir ".portable") -Force | Out-Null
    New-StormZip $stageDir $portableZipPath @()
    if (-not (Test-Path $portableZipPath)) { throw "Portable.zip packaging failed" }

    # Step 3: Build & sign StormInstaller (net10.0-windows, 1-to-1 STORM CONNECT)
    Write-Host "[3/5] Building and signing StormInstaller (net10.0-windows)..." -ForegroundColor Yellow
    if (Test-Path $outputSetupExePath) { Remove-Item $outputSetupExePath -Force }
    dotnet publish "$installerProjDir\StormInstaller.csproj" -c Release -m:1 /nr:false
    if ($LASTEXITCODE -ne 0) { throw "StormInstaller publish failed" }
    $instExe = "$installerProjDir\bin\Release\net10.0-windows\win-x64\publish\STORM_SWITCH_BOX_${appVersion}_Setup.exe"
    Copy-Item $instExe $outputSetupExePath -Force
    Invoke-StormSign $outputSetupExePath

    # Step 4: Cross-compile Android Rust core (.so) via NDK (modern API 26 + legacy API 21)
    Write-Host "[4/5] Cross-compiling libstorm_switch_core.so for Android (arm64-v8a, x86_64, armeabi-v7a, x86)..." -ForegroundColor Yellow
    $ndkRoot = Resolve-AndroidNdk
    Write-Host "  Using Android NDK: $ndkRoot" -ForegroundColor DarkCyan
    $ndkBin = Join-Path $ndkRoot "toolchains\llvm\prebuilt\windows-x86_64\bin"
    $env:CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER = "$ndkBin\aarch64-linux-android26-clang.cmd"
    $env:CC_aarch64_linux_android = "$ndkBin\aarch64-linux-android26-clang.cmd"
    $env:CXX_aarch64_linux_android = "$ndkBin\aarch64-linux-android26-clang++.cmd"
    $env:AR_aarch64_linux_android = "$ndkBin\llvm-ar.exe"
    $env:CARGO_TARGET_X86_64_LINUX_ANDROID_LINKER = "$ndkBin\x86_64-linux-android26-clang.cmd"
    $env:CC_x86_64_linux_android = "$ndkBin\x86_64-linux-android26-clang.cmd"
    $env:CXX_x86_64_linux_android = "$ndkBin\x86_64-linux-android26-clang++.cmd"
    $env:AR_x86_64_linux_android = "$ndkBin\llvm-ar.exe"
    $env:CARGO_TARGET_ARMV7_LINUX_ANDROIDEABI_LINKER = "$ndkBin\armv7a-linux-androideabi21-clang.cmd"
    $env:CC_armv7_linux_androideabi = "$ndkBin\armv7a-linux-androideabi21-clang.cmd"
    $env:CXX_armv7_linux_androideabi = "$ndkBin\armv7a-linux-androideabi21-clang++.cmd"
    $env:AR_armv7_linux_androideabi = "$ndkBin\llvm-ar.exe"
    $env:CARGO_TARGET_I686_LINUX_ANDROID_LINKER = "$ndkBin\i686-linux-android21-clang.cmd"
    $env:CC_i686_linux_android = "$ndkBin\i686-linux-android21-clang.cmd"
    $env:CXX_i686_linux_android = "$ndkBin\i686-linux-android21-clang++.cmd"
    $env:AR_i686_linux_android = "$ndkBin\llvm-ar.exe"

    Push-Location $baseDir
    try {
        cargo --config 'build.rustc-wrapper=\"\"' build --release --lib --target aarch64-linux-android --jobs 2
        if ($LASTEXITCODE -ne 0) { throw "Android arm64 Rust build failed" }
        cargo --config 'build.rustc-wrapper=\"\"' build --release --lib --target x86_64-linux-android --jobs 2
        if ($LASTEXITCODE -ne 0) { throw "Android x86_64 Rust build failed" }
        cargo --config 'build.rustc-wrapper=\"\"' build --release --lib --target armv7-linux-androideabi --jobs 2
        if ($LASTEXITCODE -ne 0) { throw "Android armeabi-v7a Rust build failed" }
        cargo --config 'build.rustc-wrapper=\"\"' build --release --lib --target i686-linux-android --jobs 2
        if ($LASTEXITCODE -ne 0) { throw "Android x86 Rust build failed" }
    } finally {
        Pop-Location
    }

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

    # Step 5: Build & verify signed Android APKs (modern + legacy)
    Write-Host "[5/5] Building and verifying signed Android APKs (modernRelease + legacyRelease)..." -ForegroundColor Yellow
    $jdkPath = Resolve-Jdk21
    Write-Host "  Using JDK 21: $jdkPath" -ForegroundColor DarkCyan
    $env:JAVA_HOME = $jdkPath
    $env:Path = "$env:JAVA_HOME\bin;$env:Path"

    Push-Location (Join-Path $baseDir "android")
    try {
        .\gradlew.bat assembleModernRelease assembleLegacyRelease --no-daemon --no-build-cache --max-workers=3 "-Dorg.gradle.priority=low"
        if ($LASTEXITCODE -ne 0) { throw "Android Gradle build failed" }
    } finally {
        Pop-Location
    }

    $apkSrc = Join-Path $baseDir "android\app\build\outputs\apk\modern\release\app-modern-release.apk"
    $legacyApkSrc = Join-Path $baseDir "android\app\build\outputs\apk\legacy\release\app-legacy-release.apk"
    Copy-Item $apkSrc $outputApkPath -Force
    Copy-Item $legacyApkSrc $outputLegacyApkPath -Force

    $apksigner = Resolve-ApkSigner
    & $apksigner verify --print-certs $outputApkPath
    if ($LASTEXITCODE -ne 0) { throw "apksigner verify failed for $outputApkPath (exit $LASTEXITCODE)" }
    & $apksigner verify --print-certs $outputLegacyApkPath
    if ($LASTEXITCODE -ne 0) { throw "apksigner verify failed for $outputLegacyApkPath (exit $LASTEXITCODE)" }

    # Copy canonical 4 artifacts to Files\ and purge older release versions there
    Get-ChildItem $filesDir -File -ErrorAction SilentlyContinue | Where-Object {
        $_.Name -like "STORM_SWITCH_BOX_*" -and $_.Name -notlike "*_${appVersion}_*" -and $_.Name -ne "STORM_SWITCH_BOX_${appVersion}.apk"
    } | Remove-Item -Force -ErrorAction SilentlyContinue

    $finalArtifacts = @(
        (Join-Path $filesDir (Split-Path $outputSetupExePath -Leaf)),
        (Join-Path $filesDir (Split-Path $portableZipPath -Leaf)),
        (Join-Path $filesDir (Split-Path $outputApkPath -Leaf)),
        (Join-Path $filesDir (Split-Path $outputLegacyApkPath -Leaf))
    )
    Copy-Item $outputSetupExePath $finalArtifacts[0] -Force
    Copy-Item $portableZipPath $finalArtifacts[1] -Force
    Copy-Item $outputApkPath $finalArtifacts[2] -Force
    Copy-Item $outputLegacyApkPath $finalArtifacts[3] -Force

    # Generate Files\SHA256SUMS.txt
    $shaLines = foreach ($art in $finalArtifacts) {
        $hash = (Get-FileHash -LiteralPath $art -Algorithm SHA256).Hash.ToLowerInvariant()
        "$hash  $(Split-Path $art -Leaf)"
    }
    $shaPath = Join-Path $filesDir "SHA256SUMS.txt"
    [System.IO.File]::WriteAllLines($shaPath, $shaLines, (New-Object System.Text.UTF8Encoding($false)))

    Write-Host "============================================================" -ForegroundColor Green
    Write-Host "RELEASE $appVersion COMPLETE!" -ForegroundColor Green
    Write-Host "  Setup:      $outputSetupExePath" -ForegroundColor Green
    Write-Host "  Portable:   $portableZipPath" -ForegroundColor Green
    Write-Host "  APK:        $outputApkPath" -ForegroundColor Green
    Write-Host "  Legacy APK: $outputLegacyApkPath" -ForegroundColor Green
    Write-Host "  SHA256SUMS: $shaPath" -ForegroundColor Green
    Write-Host "============================================================" -ForegroundColor Green
} finally {
    if (Test-Path $stageDir) { Remove-Item $stageDir -Recurse -Force -ErrorAction SilentlyContinue }
}
