
import { useState, useEffect } from "react";
import { checkDependencies, DependencyStatus, installOpenClawDeps, pullModel } from "../lib/api";

type Step = "checking" | "install_openclaw" | "install_ollama" | "pull_model" | "ready";

export function SetupWizard({ onReady }: { onReady: () => void }) {
    const [status, setStatus] = useState<DependencyStatus | null>(null);
    const [step, setStep] = useState<Step>("checking");
    const [logs, setLogs] = useState<string[]>([]);
    const [loading, setLoading] = useState(false);

    const refreshStatus = async () => {
        setLoading(true);
        try {
            const s = await checkDependencies();
            setStatus(s);

            if (!s.node_installed) {
                setLogs(prev => [...prev, "❌ Node.js is missing. Please install Node.js manually."]);
                return; // Halt if Node is missing
            }

            if (!s.bash_installed) {
                setLogs(prev => [...prev, `❌ Bash missing. Path found: ${s.bash_path || "None"}`]);
                if (s.bash_error) setLogs(prev => [...prev, `Error: ${s.bash_error}`]);
            }

            if (!s.openclaw_installed) {
                setStep("install_openclaw");
            } else if (!s.ollama_installed) {
                setStep("install_ollama");
                setLogs(prev => [...prev, "❌ Ollama is missing. Please install Ollama manually from ollama.com"]);
            } else if (!s.ollama_running) {
                setLogs(prev => [...prev, "❌ Ollama is not running. Please start Ollama."]);
                // Keep checking?
            } else if (!s.phi3_installed) {
                setStep("pull_model");
            } else {
                setStep("ready");
                onReady();
            }
        } catch (e) {
            setLogs(prev => [...prev, `Error checking dependencies: ${e}`]);
        } finally {
            setLoading(false);
        }
    };

    useEffect(() => {
        refreshStatus();
    }, []);

    const handleInstallOpenClaw = async () => {
        setLoading(true);
        setLogs(prev => [...prev, "Running npm install..."]);
        try {
            const out = await installOpenClawDeps();
            setLogs(prev => [...prev, out]);
            await refreshStatus();
        } catch (e) {
            setLogs(prev => [...prev, `Install failed: ${e}`]);
        } finally {
            setLoading(false);
        }
    };

    const handlePullModel = async () => {
        setLoading(true);
        setLogs(prev => [...prev, "Pulling phi3 model... this may take a while."]);
        try {
            const out = await pullModel();
            setLogs(prev => [...prev, out]);
            await refreshStatus();
        } catch (e) {
            setLogs(prev => [...prev, `Pull failed: ${e}`]);
        } finally {
            setLoading(false);
        }
    };

    if (step === "ready") return null;

    return (
        <div className="setup-wizard" style={{ padding: "2rem", maxWidth: "600px", margin: "0 auto", color: "#eee" }}>
            <h1>🚀 Setup Personaliz</h1>

            {/* Visual Status */}
            <div style={{ margin: "2rem 0", background: "#333", padding: "1rem", borderRadius: "8px" }}>
                <StatusItem label="Node.js" checked={status?.node_installed} />
                <StatusItem label="Bash" checked={status?.bash_installed} />
                <StatusItem label="OpenClaw" checked={status?.openclaw_installed} />
                <StatusItem label="Ollama" checked={status?.ollama_installed} />
                <StatusItem label="Phi-3 Model" checked={status?.phi3_installed} />
            </div>

            {step === "install_openclaw" && (
                <div>
                    <p>OpenClaw dependencies need to be installed.</p>
                    <button onClick={handleInstallOpenClaw} disabled={loading} style={btnStyle}>
                        {loading ? "Installing..." : "Install OpenClaw Dependencies"}
                    </button>
                </div>
            )}

            {step === "install_ollama" && (
                <div style={{ background: "#442222", padding: "1rem" }}>
                    <p>⚠️ Ollama is required for local privacy.</p>
                    <p>Please download and install it from <a href="https://ollama.com" target="_blank" style={{ color: "#fff" }}>ollama.com</a>, then restart this app.</p>
                    <button onClick={refreshStatus} style={btnStyle}>Check Again</button>
                </div>
            )}

            {step === "pull_model" && (
                <div>
                    <p>We need to download the Phi-3 model (lightweight, runs locally).</p>
                    <button onClick={handlePullModel} disabled={loading} style={btnStyle}>
                        {loading ? "Downloading..." : "Download Model (Phi-3)"}
                    </button>
                </div>
            )}

            <div style={{ marginTop: "2rem", padding: "1rem", background: "#000", fontFamily: "monospace", height: "200px", overflowY: "auto" }}>
                {logs.map((l, i) => <div key={i}>{l}</div>)}
            </div>

        </div>
    );
}

function StatusItem({ label, checked }: { label: string, checked?: boolean }) {
    return (
        <div style={{ display: "flex", justifyContent: "space-between", marginBottom: "0.5rem" }}>
            <span>{label}</span>
            <span>{checked ? "✅" : "❌"}</span>
        </div>
    );
}

const btnStyle = {
    background: "#55a",
    color: "#fff",
    border: "none",
    padding: "0.8rem 1.5rem",
    borderRadius: "4px",
    cursor: "pointer",
    fontSize: "1rem",
    marginTop: "1rem"
};
