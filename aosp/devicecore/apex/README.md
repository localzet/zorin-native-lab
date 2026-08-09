# APEX step (phase 2)

The v0.2 service is intentionally installed in `/system/bin` first. Once Binder API,
SELinux policy, tests and upgrade semantics are stable, move the binary and its config
into an APEX. Do not treat this directory as a drop-in production APEX yet: signing,
key modules, file_contexts and dependency availability must match the exact AOSP branch/product.
