use hidapi::HidApi;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsbDevice {
    pub vendor_id: u16,
    pub product_id: u16,
    pub manufacturer: String,
    pub product: String,
    pub serial_number: Option<String>,
    pub path: String,
}

/// List all connected HID devices
pub fn list_all_devices() -> Result<Vec<UsbDevice>, String> {
    let api = HidApi::new().map_err(|e| format!("Failed to init HID API: {}", e))?;
    
    let mut devices = Vec::new();
    
    for device_info in api.device_list() {
        devices.push(UsbDevice {
            vendor_id: device_info.vendor_id(),
            product_id: device_info.product_id(),
            manufacturer: device_info.manufacturer_string()
                .unwrap_or("Unknown")
                .to_string(),
            product: device_info.product_string()
                .unwrap_or("Unknown")
                .to_string(),
            serial_number: device_info.serial_number()
                .map(|s| s.to_string()),
            path: device_info.path().to_string_lossy().to_string(),
        });
    }
    
    Ok(devices)
}

/// Find devices matching a search term (case-insensitive)
pub fn find_devices(search: &str) -> Result<Vec<UsbDevice>, String> {
    let all_devices = list_all_devices()?;
    let search_lower = search.to_lowercase();
    
    Ok(all_devices
        .into_iter()
        .filter(|d| {
            d.manufacturer.to_lowercase().contains(&search_lower)
                || d.product.to_lowercase().contains(&search_lower)
        })
        .collect())
}
