
import { useState, useEffect } from "react";
import { getLlmConfig, setLlmApiKey, getSandboxMode, setSandboxMode } from "../lib/api";

interface SettingsModalProps {
    isOpen: boolean;
    onClose: () => void;
}

export function SettingsModal({ isOpen, onClose }: SettingsModalProps) {
    const [apiKey, setApiKey] = useState("");
    const [provider, setProvider] = useState<"local" | "external">("local");
    const [sandboxEnabled, setSandboxEnabled] = useState(false);
    const [loading, setLoading] = useState(false);

    useEffect(() => {
        if (isOpen) {
            loadSettings();
        }
    }, [isOpen]);

    const loadSettings = async () => {
        try {
            const config = await getLlmConfig();
            setProvider(config.provider);
            setApiKey(config.api_key || "");

            const sandbox = await getSandboxMode();
            setSandboxEnabled(sandbox);
        } catch (e) {
            console.error(e);
        }
    };

    const handleSave = async () => {
        setLoading(true);
        try {
            // If empty, it will revert to local
            await setLlmApiKey(apiKey || null);
            await setSandboxMode(sandboxEnabled);
            await loadSettings();
            onClose();
        } catch (e) {
            console.error(e);
        } finally {
            setLoading(false);
        }
    };

    if (!isOpen) return null;

    return (
        <div style={overlayStyle}>
            <div style={modalStyle}>
                <h2>⚙️ Settings</h2>

                <div style={{ marginBottom: "1rem" }}>
                    <label style={{ display: "block", marginBottom: "0.5rem" }}>LLM Provider</label>
                    <div style={{ padding: "0.5rem", background: "#333", borderRadius: "4px" }}>
                        {provider === "local" ? (
                            <span>🏠 <strong>Local (Phi-3)</strong> <small>— Running offline</small></span>
                        ) : (
                            <span>☁️ <strong>External</strong> <small>— Using API Key</small></span>
                        )}
                    </div>
                </div>

                <div style={{ marginBottom: "1rem" }}>
                    <label style={{ display: "block", marginBottom: "0.5rem" }}>OpenAI / Claude API Key</label>
                    <input
                        type="password"
                        value={apiKey}
                        onChange={(e) => setApiKey(e.target.value)}
                        placeholder="sk-..."
                        style={inputStyle}
                    />
                    <p style={{ fontSize: "0.8rem", color: "#aaa", marginTop: "0.5rem" }}>
                        Leave empty to use Local LLM (Phi-3).
                    </p>
                </div>

                <div style={{ marginBottom: "1rem", display: "flex", alignItems: "center", justifyContent: "space-between" }}>
                    <div>
                        <label style={{ display: "block", marginBottom: "0.25rem" }}>Sandbox Mode</label>
                        <small style={{ color: "#aaa" }}>Run agents in isolated environment</small>
                    </div>
                    <label style={switchStyle}>
                        <input
                            type="checkbox"
                            checked={sandboxEnabled}
                            onChange={(e) => setSandboxEnabled(e.target.checked)}
                            style={{ opacity: 0, width: 0, height: 0 }}
                        />
                        <span style={{
                            ...sliderStyle,
                            background: sandboxEnabled ? "#2a9" : "#444"
                        }}>
                            <span style={{
                                ...sliderBeforeStyle,
                                transform: sandboxEnabled ? "translateX(20px)" : "translateX(0)"
                            }} />
                        </span>
                    </label>
                </div>

                <div style={{ display: "flex", justifyContent: "flex-end", gap: "1rem" }}>
                    <button onClick={onClose} style={cancelBtnStyle}>Cancel</button>
                    <button onClick={handleSave} disabled={loading} style={saveBtnStyle}>
                        {loading ? "Saving..." : "Save"}
                    </button>
                </div>
            </div>
        </div>
    );
}

const overlayStyle: React.CSSProperties = {
    position: "fixed",
    top: 0,
    left: 0,
    right: 0,
    bottom: 0,
    background: "rgba(0,0,0,0.7)",
    display: "flex",
    alignItems: "center",
    justifyContent: "center",
    zIndex: 1000
};

const modalStyle: React.CSSProperties = {
    background: "#222",
    padding: "2rem",
    borderRadius: "8px",
    width: "400px",
    color: "#fff",
    boxShadow: "0 10px 25px rgba(0,0,0,0.5)"
};

const inputStyle: React.CSSProperties = {
    width: "100%",
    padding: "0.5rem",
    borderRadius: "4px",
    border: "1px solid #444",
    background: "#111",
    color: "#fff"
};

const saveBtnStyle: React.CSSProperties = {
    background: "#2a9",
    color: "#fff",
    border: "none",
    padding: "0.5rem 1rem",
    borderRadius: "4px",
    cursor: "pointer"
};

const cancelBtnStyle: React.CSSProperties = {
    background: "transparent",
    color: "#aaa",
    border: "1px solid #aaa",
    padding: "0.5rem 1rem",
    borderRadius: "4px",
    cursor: "pointer"
};

const switchStyle: React.CSSProperties = {
    position: "relative",
    display: "inline-block",
    width: "44px",
    height: "24px",
};

const sliderStyle: React.CSSProperties = {
    position: "absolute",
    cursor: "pointer",
    top: 0,
    left: 0,
    right: 0,
    bottom: 0,
    backgroundColor: "#ccc",
    transition: ".4s",
    borderRadius: "24px",
};

const sliderBeforeStyle: React.CSSProperties = {
    position: "absolute",
    content: "",
    height: "18px",
    width: "18px",
    left: "3px",
    bottom: "3px",
    backgroundColor: "white",
    transition: ".4s",
    borderRadius: "50%",
};
