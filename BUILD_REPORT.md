# Zorin Native Lab v2.0 — build report

## APK

- package: `dev.zorin.nativelab`
- versionCode: `20`
- versionName: `2.0.0`
- minSdk: 29
- targetSdk: 35
- APK Signature Scheme v2: verified by the project verifier
- release signer certificate SHA-256: `096d0a5ab46f67807089febc85942838b4f5445829fcd62e3dcb6f7aec6dee21`
- signer matches v1.5: yes
- `classes.dex`: absent
- ABIs: arm64-v8a, armeabi-v7a, x86_64, x86
- native dependencies: `libandroid.so`, `libbinder_ndk.so`, `libc.so`
- `ANativeActivity_onCreate`: exported

## ADB Shell Core v3

Four PIE Android executables are built. The bridge remains loopback-only and token-authenticated. Protocol v3 adds validated child-process syscall probes and bounded `/proc` visibility checks while keeping a fixed read-only command surface.

## Git source distribution

The source archive contains no private signing key. `app-native/build.sh` generates a local key under gitignored `.local/signing/` when explicit signing paths are not supplied.

## AOSP Device Core v2

The Rust/AIDL/SELinux source module is included but not Soong-built in this environment because a complete AOSP platform checkout is not present. APK and ADB bridge binaries are actually compiled here.
