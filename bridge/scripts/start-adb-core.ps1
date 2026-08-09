$ErrorActionPreference = "Stop"

$Here = Split-Path -Parent $MyInvocation.MyCommand.Path
$CoreRoot = Split-Path -Parent $Here

# Keep this script compatible with Windows PowerShell 5.1 / .NET Framework.
# RandomNumberGenerator.Fill() is only available on newer runtimes.
function New-ZorinSessionToken {
    $bytes = New-Object byte[] 16
    $rng = [System.Security.Cryptography.RandomNumberGenerator]::Create()
    try {
        $rng.GetBytes($bytes)
    }
    finally {
        if ($null -ne $rng) { $rng.Dispose() }
    }
    return -join ($bytes | ForEach-Object { $_.ToString("x2") })
}

if (-not (Get-Command adb -ErrorAction SilentlyContinue)) {
    throw "adb was not found in PATH. Install Android Platform Tools or add adb.exe to PATH."
}

$deviceState = (adb get-state 2>&1 | Out-String).Trim()
if ($LASTEXITCODE -ne 0 -or $deviceState -ne "device") {
    throw "ADB device is not ready. Run 'adb devices' and authorize the phone first. State: $deviceState"
}

$abi = (adb shell getprop ro.product.cpu.abi).Trim()
if ($abi -notin @("arm64-v8a","armeabi-v7a","x86_64","x86")) {
    throw "Unsupported ABI: $abi"
}

$bin = Join-Path $CoreRoot ("bin\zorin-adb-core-" + $abi)
if (-not (Test-Path $bin)) {
    $bin = Join-Path $CoreRoot ("build\zorin-adb-core-" + $abi)
}
if (-not (Test-Path $bin)) {
    throw "Bridge binary not found for $abi"
}

$token = New-ZorinSessionToken

adb push $bin /data/local/tmp/zorin-adb-core | Out-Host
if ($LASTEXITCODE -ne 0) { throw "adb push failed" }

adb shell chmod 700 /data/local/tmp/zorin-adb-core
if ($LASTEXITCODE -ne 0) { throw "chmod failed" }

adb shell "pkill -f /data/local/tmp/zorin-adb-core 2>/dev/null || true" | Out-Null
adb shell "nohup /data/local/tmp/zorin-adb-core --token $token >/data/local/tmp/zorin-adb-core.log 2>&1 </dev/null &"
if ($LASTEXITCODE -ne 0) { throw "Failed to start Zorin ADB Shell Core" }

Start-Sleep -Milliseconds 600

adb shell am force-stop dev.zorin.nativelab | Out-Null
adb shell am start -n dev.zorin.nativelab/android.app.NativeActivity --es dev.zorin.bridge.token $token | Out-Host
if ($LASTEXITCODE -ne 0) { throw "Failed to start Zorin Native Lab" }

Write-Host "Zorin ADB Shell Core v3 started. Token injected into the NativeActivity Intent."
Write-Host "Bridge log: adb shell cat /data/local/tmp/zorin-adb-core.log"
