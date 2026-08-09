# Zorin Device Core — AOSP integration source

This directory contains the privileged side of Zorin Native Lab for a custom AOSP/Cuttlefish build.

## Components

- `IDeviceCore.aidl` — bounded Binder API.
- `devicecore_service.rs` — Rust implementation.
- `service_main.rs` — service registration and Binder threadpool.
- `zorinctl.rs` — native Rust CLI client for on-device testing.
- `zorin-devicecore.rc` — init service.
- `sepolicy/` — service type, daemon domain, dedicated Native Lab app domain and package mapping fragments.
- `prebuilt/Zorin-Native-Lab-v2.0.apk` — no-DEX client APK for product integration.
- `product-packages.mk.fragment` — package list fragment.

## Intended integration

Place this module in a platform-owned part of an AOSP tree, include `product-packages.mk.fragment` from the product configuration, and merge the SELinux fragments into the corresponding platform/system_ext policy directories for your tree. The exact policy directory wiring differs by product.

The daemon registers:

```text
dev.zorin.core.IDeviceCore/default
```

The APK automatically prefers this Binder service over the ADB bridge when it is visible.

## SELinux policy

The supplied rules are deliberately narrow. Device Core can register its own service, service Binder requests, read its own process state, read `/proc/version`, selected `/proc/net` files and SELinux status. Add target-specific permissions from concrete AVC denials; do not solve integration by granting broad filesystem or device access.

The app is mapped to `zorin_native_lab` instead of granting the Device Core service to every `untrusted_app`.

## Build status

These files were not compiled by Soong in the packaging environment because a full AOSP checkout is not installed here. Treat the tree as an integration-ready source scaffold that should be validated in your chosen AOSP branch/Cuttlefish target before flashing hardware.
