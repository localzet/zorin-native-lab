use dev_zorin_core::aidl::dev::zorin::core::IDeviceCore::{BnDeviceCore, IDeviceCore};
use zorin_devicecore_service::DeviceCore;

fn main() {
    // Main thread serves Binder synchronously. Additional Binder threads may be
    // added later when callbacks/event streams are introduced.
    binder::ProcessState::set_thread_pool_max_thread_count(0);

    let service = BnDeviceCore::new_binder(DeviceCore::new(), binder::BinderFeatures::default());
    let service_name = format!("{}/default", DeviceCore::get_descriptor());

    binder::add_service(&service_name, service.as_binder())
        .expect("failed to register dev.zorin.core.IDeviceCore/default");

    binder::ProcessState::join_thread_pool();
}
