import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";

interface UsbDevice {
  vendor_id: number;
  product_id: number;
  manufacturer: string;
  product: string;
  serial_number?: string;
  path: string;
}

function UsbDetector({ onDeviceSelected }: { onDeviceSelected?: (device: UsbDevice) => void }) {
  const [devices, setDevices] = useState<UsbDevice[]>([]);
  const [loading, setLoading] = useState(false);
  const [search, setSearch] = useState("");

  const scanDevices = async () => {
    setLoading(true);
    try {
      const allDevices: UsbDevice[] = await invoke("list_usb_devices");
      setDevices(allDevices);
    } catch (error) {
      console.error("Failed to scan devices:", error);
      alert(`Failed: ${error}`);
    } finally {
      setLoading(false);
    }
  };

  const searchDevices = async () => {
    if (!search.trim()) {
      scanDevices();
      return;
    }
    
    setLoading(true);
    try {
      const foundDevices: UsbDevice[] = await invoke("find_usb_devices", { search });
      setDevices(foundDevices);
    } catch (error) {
      console.error("Failed to search devices:", error);
      alert(`Failed: ${error}`);
    } finally {
      setLoading(false);
    }
  };

  const formatHex = (num: number) => `0x${num.toString(16).padStart(4, "0")}`;

  return (
    <div className="usb-detector">
      <div className="detector-header">
        <h2>🔌 USB Device Scanner</h2>
        <p className="subtitle">Find your Fifine Amploigame D6 stream deck</p>
      </div>

      <div className="search-controls">
        <input
          type="text"
          value={search}
          onChange={(e) => setSearch(e.target.value)}
          onKeyPress={(e) => e.key === "Enter" && searchDevices()}
          placeholder="Search for 'fifine' or 'amploigame'..."
          className="search-input"
        />
        <button onClick={searchDevices} disabled={loading} className="btn-scan">
          {loading ? "Scanning..." : search ? "Search" : "Scan All"}
        </button>
      </div>

      {devices.length > 0 && (
        <div className="devices-list">
          <h3>Found {devices.length} device(s)</h3>
          {devices.map((device, idx) => (
            <div
              key={idx}
              className={`device-card ${
                device.manufacturer.toLowerCase().includes("fifine") ||
                device.product.toLowerCase().includes("fifine") ||
                device.product.toLowerCase().includes("amploigame")
                  ? "highlight"
                  : ""
              }`}
              onClick={() => onDeviceSelected?.(device)}
            >
              <div className="device-header">
                <span className="device-name">{device.product}</span>
                <span className="device-manufacturer">{device.manufacturer}</span>
              </div>
              <div className="device-ids">
                <code>Vendor ID: {formatHex(device.vendor_id)}</code>
                <code>Product ID: {formatHex(device.product_id)}</code>
              </div>
              {device.serial_number && (
                <div className="device-serial">Serial: {device.serial_number}</div>
              )}
              <div className="device-path">
                <small>{device.path}</small>
              </div>
            </div>
          ))}
        </div>
      )}

      {!loading && devices.length === 0 && (
        <div className="empty-state">
          <p>No devices found. Make sure your Fifine stream deck is connected.</p>
          <button onClick={scanDevices} className="btn-scan">
            Scan Now
          </button>
        </div>
      )}

      <div className="instructions">
        <h4>📝 Instructions:</h4>
        <ol>
          <li>Make sure your Fifine Amploigame D6 is plugged in via USB</li>
          <li>Click "Scan All" to list all USB HID devices</li>
          <li>Or search for "fifine" or "amploigame"</li>
          <li>Look for the highlighted device - that's your stream deck!</li>
          <li>Note the Vendor ID and Product ID - we'll need those</li>
        </ol>
      </div>
    </div>
  );
}

export default UsbDetector;
