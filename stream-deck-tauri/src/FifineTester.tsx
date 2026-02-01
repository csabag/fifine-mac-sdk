import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";

function FifineTester() {
  const [connected, setConnected] = useState(false);
  const [status, setStatus] = useState("");
  const [testData, setTestData] = useState("");

  const connect = async () => {
    try {
      const result: string = await invoke("fifine_connect");
      setStatus(`✅ ${result}`);
      setConnected(true);
    } catch (error) {
      setStatus(`❌ Connection failed: ${error}`);
      setConnected(false);
    }
  };

  const disconnect = async () => {
    try {
      await invoke("fifine_disconnect");
      setStatus("Disconnected");
      setConnected(false);
    } catch (error) {
      setStatus(`Error disconnecting: ${error}`);
    }
  };

  const checkConnection = async () => {
    try {
      const isConnected: boolean = await invoke("fifine_is_connected");
      setStatus(isConnected ? "✅ Connected" : "❌ Not connected");
      setConnected(isConnected);
    } catch (error) {
      setStatus(`Error: ${error}`);
    }
  };

  const testRead = async () => {
    try {
      setStatus("Reading data (1 second timeout)...");
      const data: number[] = await invoke("fifine_test_read", { timeoutMs: 1000 });
      
      if (data.length === 0) {
        setStatus("⏱️ Timeout - no data received (this is normal if no buttons pressed)");
      } else {
        const hexString = data.map(b => b.toString(16).padStart(2, '0')).join(' ');
        setStatus(`📥 Read ${data.length} bytes: ${hexString}`);
        setTestData(hexString);
      }
    } catch (error) {
      setStatus(`Read error: ${error}`);
    }
  };

  const testWrite = async () => {
    try {
      // Try a simple test command (might not do anything visible yet)
      const testCommand = [0x01, 0x02, 0x03];
      await invoke("fifine_test_write", { data: testCommand });
      setStatus("✅ Write successful (sent test bytes: 01 02 03)");
    } catch (error) {
      setStatus(`Write error: ${error}`);
    }
  };

  const sendAck = async () => {
    try {
      await invoke("fifine_send_ack");
      setStatus("✅ Sent ACK response (41 43 4b 00 00 4f 4b 00 00)");
    } catch (error) {
      setStatus(`ACK error: ${error}`);
    }
  };

  const monitorContinuous = async () => {
    try {
      setStatus("📡 Monitoring... Press buttons on your device!");
      const results: number[][] = await invoke("fifine_monitor", {
        timeoutMs: 100,
        maxReads: 50
      });
      
      if (results.length === 0) {
        setStatus("⏱️ No data received during monitoring (try pressing buttons!)");
      } else {
        const summary = results.map((data, idx) => {
          const hex = data.slice(0, 16).map(b => b.toString(16).padStart(2, '0')).join(' ');
          const ascii = data.slice(0, 16).map(b => 
            (b >= 0x20 && b <= 0x7E) ? String.fromCharCode(b) : '.'
          ).join('');
          return `[${idx}] ${hex}... | ${ascii}`;
        }).join('\n');
        
        setStatus(`📥 Received ${results.length} messages:\n${summary}`);
        
        // Show full first message in data box
        const firstHex = results[0].map(b => b.toString(16).padStart(2, '0')).join(' ');
        setTestData(firstHex);
      }
    } catch (error) {
      setStatus(`Monitor error: ${error}`);
    }
  };

  return (
    <div className="fifine-tester">
      <div className="tester-header">
        <h2>🎛️ Fifine Device Tester</h2>
        <p className="subtitle">Test communication with your Fifine Amploigame D6</p>
        <div className={`connection-status ${connected ? "connected" : "disconnected"}`}>
          {connected ? "🟢 Connected" : "🔴 Not Connected"}
        </div>
      </div>

      <div className="device-info">
        <h3>Device Information</h3>
        <div className="info-grid">
          <div className="info-item">
            <label>Vendor ID:</label>
            <code>0x3142</code>
          </div>
          <div className="info-item">
            <label>Product ID:</label>
            <code>0x0007</code>
          </div>
          <div className="info-item">
            <label>Serial:</label>
            <code>988F0C213555</code>
          </div>
        </div>
      </div>

      <div className="test-controls">
        <h3>Connection Controls</h3>
        <div className="button-group">
          <button onClick={connect} disabled={connected} className="btn-primary">
            🔌 Connect
          </button>
          <button onClick={disconnect} disabled={!connected} className="btn-secondary">
            🔌 Disconnect
          </button>
          <button onClick={checkConnection} className="btn-secondary">
            🔍 Check Status
          </button>
        </div>
      </div>

      <div className="test-controls">
        <h3>Protocol Tests</h3>
        <div className="button-group">
          <button onClick={sendAck} disabled={!connected} className="btn-test">
            ✅ Send ACK Handshake
          </button>
          <button onClick={testRead} disabled={!connected} className="btn-test">
            📥 Single Read
          </button>
          <button onClick={monitorContinuous} disabled={!connected} className="btn-test">
            📡 Monitor (50 reads)
          </button>
          <button onClick={testWrite} disabled={!connected} className="btn-test">
            📤 Test Write
          </button>
        </div>
      </div>

      {status && (
        <div className="status-box">
          <h4>Status:</h4>
          <pre>{status}</pre>
        </div>
      )}

      {testData && (
        <div className="data-box">
          <h4>Last Received Data (hex):</h4>
          <pre>{testData}</pre>
        </div>
      )}

      <div className="instructions">
        <h4>📝 Testing Instructions:</h4>
        <ol>
          <li><strong>Start Fifine App:</strong> Run the official Fifine software first</li>
          <li><strong>Connect:</strong> Click "🔌 Connect" (you'll receive an ACK handshake)</li>
          <li><strong>Send ACK:</strong> Click "✅ Send ACK Handshake" to acknowledge</li>
          <li><strong>Monitor:</strong> Click "📡 Monitor" then <strong>press buttons on your device</strong></li>
          <li><strong>Analyze data:</strong> Look for patterns when pressing different buttons</li>
        </ol>
        
        <div style={{ background: '#1e3a5f', padding: '1rem', borderRadius: '0.5rem', marginTop: '1rem' }}>
          <h4 style={{ marginTop: 0 }}>🔍 Data Received So Far:</h4>
          <p style={{ margin: '0.5rem 0', color: '#93c5fd' }}>
            <code>41 43 4b 00 00 4f 4b 00 00 05 01</code><br />
            ASCII: <code>ACK..OK...</code>
          </p>
          <p style={{ margin: 0, fontSize: '0.875rem', color: '#9ca3af' }}>
            This is the device's handshake! It's saying "ACK OK" to our connection.
            Now we need to respond and then monitor for button presses.
          </p>
        </div>
        
        <h4>🔬 What We're Looking For:</h4>
        <ul>
          <li>Button press format (which bytes change when you press buttons)</li>
          <li>Button layout (how buttons are numbered)</li>
          <li>Any pattern in the data structure</li>
        </ul>

        <h4>💡 Next Steps:</h4>
        <p>Once we see what data the device sends, we can:</p>
        <ul>
          <li>Figure out the button press protocol</li>
          <li>Reverse-engineer the image update protocol</li>
          <li>Map virtual buttons to physical buttons</li>
          <li>Make your virtual stream deck control the hardware!</li>
        </ul>
      </div>
    </div>
  );
}

export default FifineTester;
