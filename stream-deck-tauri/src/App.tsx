import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import "./App.css";
import UsbDetector from "./UsbDetector";
import FifineTester from "./FifineTester";

interface ButtonConfig {
  id: string;
  label: string;
  action_type: string;
  action: string;
  icon?: string;
  color?: string;
}

interface DeckConfig {
  buttons: ButtonConfig[];
}

function App() {
  const [mode, setMode] = useState<"virtual" | "usb" | "fifine">("virtual");
  const [config, setConfig] = useState<DeckConfig>({ buttons: [] });
  const [editingButton, setEditingButton] = useState<ButtonConfig | null>(null);
  const [showModal, setShowModal] = useState(false);
  const [gridSize] = useState({ rows: 3, cols: 5 });
  const totalButtons = gridSize.rows * gridSize.cols;

  useEffect(() => {
    loadConfig();
  }, []);

  const loadConfig = async () => {
    try {
      const loaded: DeckConfig = await invoke("load_config");
      setConfig(loaded);
    } catch (error) {
      console.error("Failed to load config:", error);
    }
  };

  const saveConfig = async (newConfig: DeckConfig) => {
    try {
      await invoke("save_config", { config: newConfig });
      setConfig(newConfig);
    } catch (error) {
      console.error("Failed to save config:", error);
    }
  };

  const handleButtonClick = async (button: ButtonConfig | null) => {
    if (!button) return;

    try {
      if (button.action_type === "url") {
        await invoke("open_url", { url: button.action });
      } else if (button.action_type === "command") {
        const result = await invoke("execute_command", { command: button.action });
        console.log("Command result:", result);
      }
    } catch (error) {
      console.error("Action failed:", error);
      alert(`Failed: ${error}`);
    }
  };

  const handleEditButton = (index: number) => {
    const button = config.buttons.find((b) => b.id === `btn-${index}`) || {
      id: `btn-${index}`,
      label: "",
      action_type: "command",
      action: "",
      color: "#6366f1",
    };
    setEditingButton(button);
    setShowModal(true);
  };

  const handleSaveButton = () => {
    if (!editingButton) return;

    const newButtons = config.buttons.filter((b) => b.id !== editingButton.id);
    
    if (editingButton.label || editingButton.action) {
      newButtons.push(editingButton);
    }

    saveConfig({ buttons: newButtons });
    setShowModal(false);
    setEditingButton(null);
  };

  const handleDeleteButton = () => {
    if (!editingButton) return;
    
    const newButtons = config.buttons.filter((b) => b.id !== editingButton.id);
    saveConfig({ buttons: newButtons });
    setShowModal(false);
    setEditingButton(null);
  };

  const getButtonForSlot = (index: number): ButtonConfig | null => {
    return config.buttons.find((b) => b.id === `btn-${index}`) || null;
  };

  return (
    <div className="app">
      <header className="header">
        <h1>🎮 Stream Deck</h1>
        <p className="subtitle">
          {mode === "virtual" 
            ? "Click buttons to execute actions • Right-click to edit"
            : mode === "usb"
            ? "Detect your Fifine Amploigame D6 stream deck"
            : "Test communication with your Fifine device"}
        </p>
      </header>

      <div className="mode-tabs">
        <button
          className={`mode-tab ${mode === "virtual" ? "active" : ""}`}
          onClick={() => setMode("virtual")}
        >
          💻 Virtual Deck
        </button>
        <button
          className={`mode-tab ${mode === "usb" ? "active" : ""}`}
          onClick={() => setMode("usb")}
        >
          🔌 USB Detection
        </button>
        <button
          className={`mode-tab ${mode === "fifine" ? "active" : ""}`}
          onClick={() => setMode("fifine")}
        >
          🎛️ Fifine Testing
        </button>
      </div>

      {mode === "virtual" && (
        <div className="deck-grid" style={{
          gridTemplateColumns: `repeat(${gridSize.cols}, 1fr)`,
          gridTemplateRows: `repeat(${gridSize.rows}, 1fr)`,
        }}>
        {Array.from({ length: totalButtons }, (_, i) => {
          const button = getButtonForSlot(i);
          return (
            <div
              key={i}
              className={`deck-button ${button ? 'active' : 'empty'}`}
              style={{
                backgroundColor: button?.color || '#1f2937',
              }}
              onClick={() => handleButtonClick(button)}
              onContextMenu={(e) => {
                e.preventDefault();
                handleEditButton(i);
              }}
            >
              {button?.icon && <div className="button-icon">{button.icon}</div>}
              <div className="button-label">{button?.label || '+'}</div>
            </div>
          );
        })}
        </div>
      )}

      {mode === "usb" && <UsbDetector />}
      
      {mode === "fifine" && <FifineTester />}

      {showModal && editingButton && (
        <div className="modal-overlay" onClick={() => setShowModal(false)}>
          <div className="modal" onClick={(e) => e.stopPropagation()}>
            <h2>Configure Button</h2>
            
            <div className="form-group">
              <label>Label</label>
              <input
                type="text"
                value={editingButton.label}
                onChange={(e) => setEditingButton({ ...editingButton, label: e.target.value })}
                placeholder="Button Label"
              />
            </div>

            <div className="form-group">
              <label>Icon (emoji)</label>
              <input
                type="text"
                value={editingButton.icon || ''}
                onChange={(e) => setEditingButton({ ...editingButton, icon: e.target.value })}
                placeholder="🎵"
              />
            </div>

            <div className="form-group">
              <label>Color</label>
              <input
                type="color"
                value={editingButton.color || '#6366f1'}
                onChange={(e) => setEditingButton({ ...editingButton, color: e.target.value })}
              />
            </div>

            <div className="form-group">
              <label>Action Type</label>
              <select
                value={editingButton.action_type}
                onChange={(e) => setEditingButton({ ...editingButton, action_type: e.target.value })}
              >
                <option value="command">Command</option>
                <option value="url">URL</option>
              </select>
            </div>

            <div className="form-group">
              <label>
                {editingButton.action_type === 'url' ? 'URL' : 'Command'}
              </label>
              <textarea
                value={editingButton.action}
                onChange={(e) => setEditingButton({ ...editingButton, action: e.target.value })}
                placeholder={
                  editingButton.action_type === 'url'
                    ? 'https://example.com'
                    : 'echo "Hello World"'
                }
                rows={3}
              />
            </div>

            <div className="modal-actions">
              <button onClick={handleDeleteButton} className="btn-delete">
                Delete
              </button>
              <div style={{ flex: 1 }} />
              <button onClick={() => setShowModal(false)} className="btn-secondary">
                Cancel
              </button>
              <button onClick={handleSaveButton} className="btn-primary">
                Save
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}

export default App;
