import { useState, useRef, useEffect } from "react";
import { MessageBubble } from "./MessageBubble";
import { CommandLogPanel } from "./chat/CommandLogPanel";

export interface Message {
  id: string;
  role: "user" | "assistant";
  content: string;
  timestamp: Date;
}

interface ChatProps {
  onSend?: (message: string) => void;
  messages?: Message[];
  disabled?: boolean;
  placeholder?: string;
  /** Streaming command output lines (e.g. OpenClaw CLI) */
  logLines?: string[];
  isLogStreaming?: boolean;
  onDemo?: (type: string) => void;
}

export function Chat({
  onSend,
  messages = [],
  disabled = false,
  placeholder = "Describe what you want to automate...",
  logLines = [],
  isLogStreaming = false,
  onDemo,
}: ChatProps) {
  const [input, setInput] = useState("");
  const [logCollapsed, setLogCollapsed] = useState(false);
  const bottomRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    bottomRef.current?.scrollIntoView({ behavior: "smooth" });
  }, [messages]);

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    const text = input.trim();
    if (!text || disabled) return;
    onSend?.(text);
    setInput("");
  };

  return (
    <div className="chat">
      <div className="chat-messages">
        {messages.length === 0 && (
          <div className="chat-empty">
            <p>Hi! I'm Personaliz. Tell me what you'd like to automate.</p>
            <p className="chat-empty-hint">
              e.g. "Create an automation agent" or "Send me a daily summary of my Slack messages"
            </p>
            <div style={{ display: "flex", gap: "1rem", marginTop: "1.5rem", justifyContent: "center" }}>
              <button
                onClick={() => onDemo?.("trending")}
                style={{ padding: "0.5rem 1rem", background: "#333", border: "1px solid #444", borderRadius: "20px", cursor: "pointer", color: "#eee" }}
              >
                🚀 Demo 1: Trending LinkedIn
              </button>
              <button
                onClick={() => onDemo?.("hashtag")}
                style={{ padding: "0.5rem 1rem", background: "#333", border: "1px solid #444", borderRadius: "20px", cursor: "pointer", color: "#eee" }}
              >
                📢 Demo 2: Hashtag Promoter
              </button>
            </div>
          </div>
        )}
        {messages.map((m) => (
          <MessageBubble key={m.id} role={m.role}>
            {m.content}
          </MessageBubble>
        ))}
        <div ref={bottomRef} />
      </div>

      <CommandLogPanel
        lines={logLines}
        isStreaming={isLogStreaming}
        collapsed={logCollapsed}
        onToggleCollapsed={() => setLogCollapsed((c) => !c)}
      />

      <form className="chat-input-form" onSubmit={handleSubmit}>
        <input
          type="text"
          className="chat-input"
          value={input}
          onChange={(e) => setInput(e.target.value)}
          placeholder={placeholder}
          disabled={disabled}
          autoComplete="off"
        />
        <button type="submit" className="chat-send" disabled={disabled || !input.trim()}>
          Send
        </button>
      </form>
    </div>
  );
}
