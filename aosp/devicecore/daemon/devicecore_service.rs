use binder::{Interface, Result, ThreadState};
use dev_zorin_core::aidl::dev::zorin::core::IDeviceCore::IDeviceCore;
use log::info;
use std::fs;

const CAP_PROC_READ: i64 = 1;
const CAP_SYS_READ: i64 = 2;
const CAP_NETWORK_GLOBAL: i64 = 4;
const CAP_BINDER_SYSTEM: i64 = 8;
const CAP_POLICY_ENGINE: i64 = 16;
const CAP_CALLER_IDENTITY: i64 = 32;
const CAP_SYSCTL_READ: i64 = 64;
const CAP_FILESYSTEM_SUMMARY: i64 = 128;
const CAP_FULL_REPORT: i64 = 256;

pub struct DeviceCore;

impl DeviceCore {
    pub fn new() -> Self { Self }

    fn read_trimmed(path: &str) -> String {
        fs::read_to_string(path).map(|s| s.trim().to_string()).unwrap_or_else(|e| format!("unavailable:{e}"))
    }
    fn status_field(name: &str) -> String {
        let status = fs::read_to_string("/proc/self/status").unwrap_or_default();
        status.lines().find_map(|line| line.strip_prefix(name)).map(|v| v.trim().to_string()).unwrap_or_else(|| "unavailable".to_string())
    }
    fn count_after_header(path: &str) -> String {
        match fs::read_to_string(path) { Ok(s) => s.lines().count().saturating_sub(1).to_string(), Err(e) => format!("unavailable:{e}") }
    }
    fn line_count(path: &str) -> String {
        match fs::read_to_string(path) { Ok(s) => s.lines().count().to_string(), Err(e) => format!("unavailable:{e}") }
    }
    fn sysctl(path: &str) -> String { Self::read_trimmed(path) }
    fn caps() -> i64 {
        let mut caps = CAP_BINDER_SYSTEM | CAP_POLICY_ENGINE | CAP_CALLER_IDENTITY | CAP_FULL_REPORT;
        if fs::read_to_string("/proc/version").is_ok() { caps |= CAP_PROC_READ; }
        if fs::read_to_string("/sys/fs/selinux/enforce").is_ok() { caps |= CAP_SYS_READ; }
        if fs::read_to_string("/proc/net/dev").is_ok() { caps |= CAP_NETWORK_GLOBAL; }
        if fs::read_to_string("/proc/sys/kernel/kptr_restrict").is_ok() { caps |= CAP_SYSCTL_READ; }
        if fs::read_to_string("/proc/self/mountinfo").is_ok() { caps |= CAP_FILESYSTEM_SUMMARY; }
        caps
    }
}

impl Interface for DeviceCore {}

impl IDeviceCore for DeviceCore {
    fn ping(&self) -> Result<String> { Ok("zorin-devicecore/2.0 alive".to_string()) }
    fn getProtocolVersion(&self) -> Result<i32> { Ok(2) }
    fn getCapabilities(&self) -> Result<i64> { Ok(Self::caps()) }
    fn getCallerSummary(&self) -> Result<String> {
        Ok(format!("uid={};pid={};handling_transaction={}", ThreadState::get_calling_uid(), ThreadState::get_calling_pid(), ThreadState::is_handling_transaction()))
    }
    fn getRuntimeStatus(&self) -> Result<String> {
        Ok(format!("version=2.0;pid={};uid={};seccomp={};caps={}", std::process::id(), Self::status_field("Uid:"), Self::status_field("Seccomp:"), Self::status_field("CapEff:")))
    }
    fn getKernelSummary(&self) -> Result<String> { Ok(Self::read_trimmed("/proc/version")) }
    fn getProcessSummary(&self) -> Result<String> {
        Ok(format!("context={};threads={};rss={};vm={};no_new_privs={}", Self::read_trimmed("/proc/self/attr/current"), Self::status_field("Threads:"), Self::status_field("VmRSS:"), Self::status_field("VmSize:"), Self::status_field("NoNewPrivs:")))
    }
    fn getNetworkSummary(&self) -> Result<String> {
        Ok(format!("interfaces={};routes={};tcp={};tcp6={};udp={};udp6={}", Self::count_after_header("/proc/net/dev"), Self::count_after_header("/proc/net/route"), Self::count_after_header("/proc/net/tcp"), Self::count_after_header("/proc/net/tcp6"), Self::count_after_header("/proc/net/udp"), Self::count_after_header("/proc/net/udp6")))
    }
    fn getSecuritySummary(&self) -> Result<String> {
        Ok(format!("selinux_enforce={};context={};seccomp={};caps={};no_new_privs={}", Self::read_trimmed("/sys/fs/selinux/enforce"), Self::read_trimmed("/proc/self/attr/current"), Self::status_field("Seccomp:"), Self::status_field("CapEff:"), Self::status_field("NoNewPrivs:")))
    }
    fn evaluatePolicy(&self, principal_hint: &str, action: &str, resource: &str) -> Result<String> {
        // principal_hint is audit metadata only. Authorization never trusts a caller-supplied identity string.
        let caller_uid = ThreadState::get_calling_uid();
        let allow = action == "ping" && resource == "core" ||
            action == "read" && matches!(resource,
                "device.status" | "device.kernel" | "device.process" | "device.network" |
                "device.security" | "device.filesystem" | "device.sysctl" | "device.binder");
        let decision = if allow { "ALLOW" } else { "DENY" };
        info!("policy decision={} caller_uid={} principal_hint={} action={} resource={}", decision, caller_uid, principal_hint, action, resource);
        Ok(format!("{decision};caller_uid={caller_uid};identity_source=binder"))
    }
    fn getFilesystemSummary(&self) -> Result<String> {
        Ok(format!("mountinfo_lines={};cgroup={};filesystems={}", Self::line_count("/proc/self/mountinfo"), Self::read_trimmed("/proc/self/cgroup"), Self::line_count("/proc/filesystems")))
    }
    fn getSysctlSummary(&self) -> Result<String> {
        Ok(format!("kptr_restrict={};dmesg_restrict={};perf_event_paranoid={};unprivileged_bpf_disabled={};unprivileged_userfaultfd={}",
            Self::sysctl("/proc/sys/kernel/kptr_restrict"), Self::sysctl("/proc/sys/kernel/dmesg_restrict"), Self::sysctl("/proc/sys/kernel/perf_event_paranoid"), Self::sysctl("/proc/sys/kernel/unprivileged_bpf_disabled"), Self::sysctl("/proc/sys/vm/unprivileged_userfaultfd")))
    }
    fn getBinderSummary(&self) -> Result<String> {
        Ok(format!("binder={};hwbinder={};vndbinder={};caller_uid={}", fs::metadata("/dev/binder").is_ok(), fs::metadata("/dev/hwbinder").is_ok(), fs::metadata("/dev/vndbinder").is_ok(), ThreadState::get_calling_uid()))
    }
    fn getCapabilityMatrix(&self) -> Result<String> {
        let c=Self::caps(); Ok(format!("proc={};sys={};network={};binder={};policy={};caller={};sysctl={};filesystem={};full_report={}", c&CAP_PROC_READ!=0,c&CAP_SYS_READ!=0,c&CAP_NETWORK_GLOBAL!=0,c&CAP_BINDER_SYSTEM!=0,c&CAP_POLICY_ENGINE!=0,c&CAP_CALLER_IDENTITY!=0,c&CAP_SYSCTL_READ!=0,c&CAP_FILESYSTEM_SUMMARY!=0,c&CAP_FULL_REPORT!=0))
    }
    fn getFullReport(&self) -> Result<String> {
        Ok(format!("protocol=2\ncaller={}\nruntime={}\nkernel={}\nprocess={}\nnetwork={}\nsecurity={}\nfilesystem={}\nsysctl={}\nbinder={}\ncapabilities={}",
            self.getCallerSummary()?, self.getRuntimeStatus()?, self.getKernelSummary()?, self.getProcessSummary()?, self.getNetworkSummary()?, self.getSecuritySummary()?, self.getFilesystemSummary()?, self.getSysctlSummary()?, self.getBinderSummary()?, self.getCapabilityMatrix()?))
    }
}
