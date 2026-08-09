package dev.zorin.core;

/**
 * Zorin Device Core protocol v2.
 *
 * Bounded read-only system diagnostics + policy decisions. There is deliberately
 * no arbitrary path read, shell command, process injection, or generic Binder
 * transaction primitive in this interface.
 */
interface IDeviceCore {
    const long CAP_PROC_READ = 1;
    const long CAP_SYS_READ = 2;
    const long CAP_NETWORK_GLOBAL = 4;
    const long CAP_BINDER_SYSTEM = 8;
    const long CAP_POLICY_ENGINE = 16;
    const long CAP_CALLER_IDENTITY = 32;
    const long CAP_SYSCTL_READ = 64;
    const long CAP_FILESYSTEM_SUMMARY = 128;
    const long CAP_FULL_REPORT = 256;

    String ping();
    int getProtocolVersion();
    long getCapabilities();
    String getCallerSummary();
    String getRuntimeStatus();
    String getKernelSummary();
    String getProcessSummary();
    String getNetworkSummary();
    String getSecuritySummary();
    String evaluatePolicy(String principalHint, String action, String resource);

    // v2 append-only methods. Keep existing transaction order stable.
    String getFilesystemSummary();
    String getSysctlSummary();
    String getBinderSummary();
    String getCapabilityMatrix();
    String getFullReport();
}
