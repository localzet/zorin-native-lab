# Contributing

Keep changes small enough to audit even when the feature is low-level.

1. Do not add arbitrary command execution or arbitrary filesystem/Binder proxy primitives to ADB Shell Core.
2. Prefer fixed, read-only probes with bounded output.
3. Potentially fatal syscalls must run in a disposable child process.
4. Keep the APK `NO DEX` unless a change explicitly documents why that invariant is being broken.
5. Never commit signing private keys or device-specific secrets.
6. Update `CHANGELOG.md` and the protocol docs when adding bridge or Device Core commands.

Build everything with `./scripts/build-all.sh` before submitting a change.
