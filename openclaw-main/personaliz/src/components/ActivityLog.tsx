import { useEffect, useState } from "react";
import { LogEntry, getActionLogs } from "../lib/api";

interface ActivityLogProps {
    onClose: () => void;
}

export function ActivityLog({ onClose }: ActivityLogProps) {
    const [logs, setLogs] = useState<LogEntry[]>([]);
    const [loading, setLoading] = useState(false);

    const fetchLogs = async () => {
        setLoading(true);
        try {
            const data = await getActionLogs(50); // Get last 50 logs
            setLogs(data);
        } catch (error) {
            console.error("Failed to fetch logs:", error);
        } finally {
            setLoading(false);
        }
    };

    useEffect(() => {
        fetchLogs();
        // Auto-refresh every 5 seconds
        const interval = setInterval(fetchLogs, 5000);
        return () => clearInterval(interval);
    }, []);

    return (
        <div style={{
            position: "fixed",
            top: 0,
            right: 0,
            width: "400px",
            height: "100%",
            backgroundColor: "#1e1e1e",
            boxShadow: "-2px 0 10px rgba(0,0,0,0.5)",
            zIndex: 1000,
            padding: "1rem",
            display: "flex",
            flexDirection: "column",
            borderLeft: "1px solid #333"
        }}>
            <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", marginBottom: "1rem" }}>
                <h2 style={{ margin: 0, fontSize: "1.2rem", fontWeight: "bold" }}>Activity Log</h2>
                <button
                    onClick={onClose}
                    style={{
                        background: "none",
                        border: "none",
                        color: "#aaa",
                        cursor: "pointer",
                        fontSize: "1.2rem"
                    }}
                >
                    ✕
                </button>
            </div>

            <div style={{ flex: 1, overflowY: "auto" }}>
                {loading && logs.length === 0 ? (
                    <div style={{ padding: "1rem", color: "#666", textAlign: "center" }}>Loading...</div>
                ) : (
                    <table style={{ width: "100%", borderCollapse: "collapse", fontSize: "0.85rem" }}>
                        <thead>
                            <tr style={{ borderBottom: "1px solid #333", color: "#888", textAlign: "left" }}>
                                <th style={{ padding: "0.5rem" }}>Time</th>
                                <th style={{ padding: "0.5rem" }}>Action</th>
                            </tr>
                        </thead>
                        <tbody>
                            {logs.map((log) => (
                                <tr key={log.id} style={{ borderBottom: "1px solid #2a2a2a" }}>
                                    <td style={{ padding: "0.5rem", color: "#aaa", fontSize: "0.75rem", whiteSpace: "nowrap" }}>
                                        {new Date(log.created_at * 1000).toLocaleTimeString()}
                                    </td>
                                    <td style={{ padding: "0.5rem" }}>
                                        <div style={{ color: "#eee", fontWeight: "bold" }}>{log.action}</div>
                                        {log.details && (
                                            <div style={{ color: "#888", fontSize: "0.75rem", marginTop: "0.2rem" }}>
                                                {log.details}
                                            </div>
                                        )}
                                        {log.agent_id && (
                                            <div style={{ color: "#2a9", fontSize: "0.7rem", marginTop: "0.1rem" }}>
                                                Agent: {log.agent_id}
                                            </div>
                                        )}
                                    </td>
                                </tr>
                            ))}
                            {logs.length === 0 && !loading && (
                                <tr>
                                    <td colSpan={2} style={{ padding: "2rem", textAlign: "center", color: "#666" }}>
                                        No activity recorded yet.
                                    </td>
                                </tr>
                            )}
                        </tbody>
                    </table>
                )}
            </div>
        </div>
    );
}
