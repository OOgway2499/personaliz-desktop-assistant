import { useEffect, useRef } from "react";
import "./CommandLogPanel.css";

interface CommandLogPanelProps {
  lines: string[];
  isStreaming?: boolean;
  collapsed?: boolean;
  onToggleCollapsed?: () => void;
}

/** Displays streaming command output (e.g. OpenClaw CLI logs). */
export function CommandLogPanel({
  lines,
  isStreaming = false,
  collapsed = false,
  onToggleCollapsed,
}: CommandLogPanelProps) {
  const bottomRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!collapsed && lines.length > 0) {
      bottomRef.current?.scrollIntoView({ behavior: "smooth" });
    }
  }, [lines, collapsed]);

  if (lines.length === 0 && !isStreaming) return null;

  return (
    <div className="command-log-panel" data-collapsed={collapsed}>
      <button
        type="button"
        className="command-log-header"
        onClick={onToggleCollapsed}
        aria-expanded={!collapsed}
      >
        <span className="command-log-title">
          {isStreaming ? "Running..." : "Output"}
        </span>
        <span className="command-log-toggle">{collapsed ? "▼" : "▲"}</span>
      </button>
      {!collapsed && (
        <div className="command-log-content">
          <pre className="command-log-pre">
            {lines.map((line, i) => (
              <div key={i} className="command-log-line">
                {line || " "}
              </div>
            ))}
            {isStreaming && (
              <div className="command-log-cursor" aria-hidden>
                ▋
              </div>
            )}
          </pre>
          <div ref={bottomRef} />
        </div>
      )}
    </div>
  );
}
