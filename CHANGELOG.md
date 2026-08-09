# Changelog

## 2.0.1 (script hotfix)

- Fixed Windows PowerShell 5.1 compatibility in `start-adb-core.ps1`.
- Replaced `RandomNumberGenerator.Fill()` with the .NET Framework-compatible `RandomNumberGenerator.Create().GetBytes(...)` path.
- Added clearer `adb`/device-state/startup error checks to the Windows launcher.

## 2.0.0

- ADB Shell Core protocol v3.
- Added validated kernel probes with real arguments: io_uring, BPF map create, perf_event_open, userfaultfd, pidfd, memfd, membarrier, Landlock ABI, and setns-to-own-netns.
- Added bounded shell `/proc` visibility and PID 1 namespace probes.
- App and shell now probe the same 36 Binder service names, allowing exact privilege comparison.
- `COPY ALL` includes shell `PROCFS`, validated probes, and a machine-readable Binder differential summary.
- Repository is GitHub-ready: ignore rules, editor settings, Apache-2.0 license, security/contribution docs, build scripts and CI.
- Signing private key removed from source distribution; local keys are generated under `.local/`.

## 1.5.0

- Authenticated ADB Shell Core v2.
- Added detailed shell kernel/process/network/security/filesystem reports.
- System Device Core protocol v2.
