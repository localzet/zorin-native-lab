# Security policy

Zorin Native Lab intentionally explores Android security boundaries, but the project itself should not create a new privilege boundary weakness.

## Design rules

- ADB Shell Core binds only to `127.0.0.1` and requires a random session token for privileged commands.
- The bridge exposes a fixed, read-only command set. There is no arbitrary command execution, arbitrary path reader, generic Binder transaction proxy, file writer, process injection, or persistence mechanism.
- The bridge refuses UID 0 unless `--allow-root` is explicitly supplied for local testing.
- System Device Core authorization uses Binder caller identity rather than caller-supplied principal strings.
- Signing private keys are never committed. Local development keys live under `.local/`.

If you find a way to cross one of these intended boundaries, do not publish a weaponized proof-of-concept in an issue. Open a minimal report describing the affected component, expected boundary, observed behavior, Android version, and reproduction conditions.
