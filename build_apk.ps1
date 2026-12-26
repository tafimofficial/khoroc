param(
    [string]$Abi = "arm64-v8a",
    [switch]$DebugBuild
)
$ErrorActionPreference = "Stop"

$Root = $PSScriptRoot
$Sdk = "$env:LOCALAPPDATA\Android\Sdk"
$BuildTools = "$Sdk\build-tools\35.0.0"
$PlatformJar = "$Sdk\platforms\android-35\android.jar"
$Ndk = "$Sdk\ndk\30.0.16248370"
if (-not (Test-Path $Ndk)) {
    $Ndk = Get-ChildItem "$Sdk\ndk" | Sort-Object Name -Descending | Select-Object -First 1 -ExpandProperty FullName
}
$Jdk = "C:\Program Files\Eclipse Adoptium\jdk-21.0.12.101-hotspot"
if (-not (Test-Path $Jdk)) {
    $Jdk = $env:JAVA_HOME
}

$env:ANDROID_HOME = $Sdk
$env:ANDROID_SDK_ROOT = $Sdk
$env:ANDROID_NDK_HOME = $Ndk
$env:ANDROID_NDK_ROOT = $Ndk
$env:JAVA_HOME = $Jdk
$env:PATH = "$Jdk\bin;$BuildTools;$env:PATH"

$BuildDir = Join-Path $Root "target\apk_build"
$DistDir = Join-Path $Root "dist"
if (Test-Path $BuildDir) { Remove-Item $BuildDir -Recurse -Force }
New-Item -ItemType Directory -Force -Path $BuildDir, $DistDir | Out-Null

Write-Host "[1/6] Building pure-Rust shared library ($Abi)..." -ForegroundColor Cyan
$cargoArgs = @("ndk", "-t", $Abi, "--platform", "24", "build", "--lib")
if (-not $DebugBuild) { $cargoArgs += "--release" }
& cargo @cargoArgs
if ($LASTEXITCODE -ne 0) { throw "cargo ndk build failed!" }

$profile = if ($DebugBuild) { "debug" } else { "release" }
$triple = switch ($Abi) {
    "arm64-v8a" { "aarch64-linux-android" }
    "armeabi-v7a" { "armv7-linux-androideabi" }
    "x86_64" { "x86_64-linux-android" }
}
$SoSrc = Join-Path $Root "target\$triple\$profile\libkhoroch.so"
if (-not (Test-Path $SoSrc)) { throw "Missing $SoSrc" }
Write-Host ("   libkhoroch.so size: {0:N2} MB" -f ((Get-Item $SoSrc).Length / 1MB)) -ForegroundColor Gray

Write-Host "[2/6] Compiling Android resources with aapt2..." -ForegroundColor Cyan
$ResZip = Join-Path $BuildDir "res.zip"
& "$BuildTools\aapt2.exe" compile --dir (Join-Path $Root "android\res") -o $ResZip
if ($LASTEXITCODE -ne 0) { throw "aapt2 compile failed!" }

$BaseApk = Join-Path $BuildDir "base.apk"
& "$BuildTools\aapt2.exe" link -o $BaseApk -I $PlatformJar --manifest (Join-Path $Root "android\AndroidManifest.xml") $ResZip --java (Join-Path $BuildDir "gen") --auto-add-overlay
if ($LASTEXITCODE -ne 0) { throw "aapt2 link failed!" }

Write-Host "[3/6] Compiling thin Java OS bridge (MainActivity)..." -ForegroundColor Cyan
$ClassesDir = Join-Path $BuildDir "classes"
New-Item -ItemType Directory -Force -Path $ClassesDir | Out-Null
$JavaFiles = @(Get-ChildItem (Join-Path $Root "android\java") -Recurse -Filter "*.java" | Select-Object -ExpandProperty FullName)
$JavaFiles += @(Get-ChildItem (Join-Path $BuildDir "gen") -Recurse -Filter "*.java" | Select-Object -ExpandProperty FullName)
& "$Jdk\bin\javac.exe" --release 11 -classpath $PlatformJar -d $ClassesDir @JavaFiles
if ($LASTEXITCODE -ne 0) { throw "javac failed!" }

Write-Host "[4/6] Converting bytecode to classes.dex with d8..." -ForegroundColor Cyan
$DexDir = Join-Path $BuildDir "dex"
New-Item -ItemType Directory -Force -Path $DexDir | Out-Null
$ClassFiles = @(Get-ChildItem $ClassesDir -Recurse -Filter "*.class" | Select-Object -ExpandProperty FullName)
& "$BuildTools\d8.bat" --lib $PlatformJar --min-api 24 --output $DexDir @ClassFiles
if ($LASTEXITCODE -ne 0) { throw "d8 failed!" }

Write-Host "[5/6] Packaging classes.dex & libkhoroch.so (uncompressed 16KB-ready)..." -ForegroundColor Cyan
$UnalignedApk = Join-Path $BuildDir "unaligned.apk"
Copy-Item $BaseApk $UnalignedApk -Force

$DexFile = Join-Path $DexDir "classes.dex"
python -c "
import zipfile
with zipfile.ZipFile(r'$UnalignedApk', 'a') as z:
    z.write(r'$DexFile', 'classes.dex', compress_type=zipfile.ZIP_DEFLATED)
    z.write(r'$SoSrc', 'lib/$Abi/libkhoroch.so', compress_type=zipfile.ZIP_STORED)
"
if ($LASTEXITCODE -ne 0) { throw "python zip packaging failed!" }

$AlignedApk = Join-Path $BuildDir "aligned.apk"
& "$BuildTools\zipalign.exe" -f -P 16 4 $UnalignedApk $AlignedApk
if ($LASTEXITCODE -ne 0) { throw "zipalign failed!" }

Write-Host "[6/6] Signing APK with apksigner..." -ForegroundColor Cyan
$Keystore = Join-Path $Root "android\khoroch_release.jks"
if (-not (Test-Path $Keystore)) {
    & "$Jdk\bin\keytool.exe" -genkeypair -v -keystore $Keystore -alias khoroch -keyalg RSA -keysize 2048 -validity 10000 -storepass khoroch123 -keypass khoroch123 -dname "CN=Khoroch, OU=Mobile, O=Khoroch, L=Dhaka, C=BD" | Out-Null
}
$FinalApk = Join-Path $DistDir "Khoroch.apk"
& "$BuildTools\apksigner.bat" sign --ks $Keystore --ks-key-alias khoroch --ks-pass pass:khoroch123 --key-pass pass:khoroch123 --out $FinalApk $AlignedApk
if ($LASTEXITCODE -ne 0) { throw "apksigner failed!" }

& "$BuildTools\apksigner.bat" verify --verbose $FinalApk | Select-Object -First 6
Write-Host ("SUCCESS! APK ready at: {0} ({1:N2} MB)" -f $FinalApk, ((Get-Item $FinalApk).Length / 1MB)) -ForegroundColor Green
