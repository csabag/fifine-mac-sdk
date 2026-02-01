use hidapi::HidApi;

fn main() {
    let api = HidApi::new().unwrap();
    
    println!("Fifine devices found:");
    for device_info in api.device_list() {
        if device_info.vendor_id() == 0x3142 && device_info.product_id() == 0x0007 {
            println!("  Interface {}: path={:?}", 
                device_info.interface_number(),
                device_info.path());
        }
    }
}
