use dev_zorin_core::aidl::dev::zorin::core::IDeviceCore::IDeviceCore;

const SERVICE: &str = "dev.zorin.core.IDeviceCore/default";

fn main() {
    let core: binder::Strong<dyn IDeviceCore> = binder::get_interface(SERVICE)
        .expect("Zorin Device Core is not registered or not accessible");

    let cmd = std::env::args().nth(1).unwrap_or_else(|| "status".to_string());
    match cmd.as_str() {
        "ping" => println!("{}", core.ping().expect("ping failed")),
        "caller" => println!("{}", core.getCallerSummary().expect("caller failed")),
        "kernel" => println!("{}", core.getKernelSummary().expect("kernel failed")),
        "process" => println!("{}", core.getProcessSummary().expect("process failed")),
        "network" => println!("{}", core.getNetworkSummary().expect("network failed")),
        "security" => println!("{}", core.getSecuritySummary().expect("security failed")),
        "filesystem" => println!("{}", core.getFilesystemSummary().expect("filesystem failed")),
        "sysctl" => println!("{}", core.getSysctlSummary().expect("sysctl failed")),
        "binder" => println!("{}", core.getBinderSummary().expect("binder failed")),
        "matrix" => println!("{}", core.getCapabilityMatrix().expect("matrix failed")),
        "report" => println!("{}", core.getFullReport().expect("report failed")),
        "status" | _ => {
            println!("protocol={}", core.getProtocolVersion().expect("protocol failed"));
            println!("capabilities=0x{:x}", core.getCapabilities().expect("caps failed"));
            println!("runtime={}", core.getRuntimeStatus().expect("runtime failed"));
            println!("caller={}", core.getCallerSummary().expect("caller failed"));
            println!("matrix={}", core.getCapabilityMatrix().expect("matrix failed"));
        }
    }
}
