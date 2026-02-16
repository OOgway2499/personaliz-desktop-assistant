import { useState } from "react";
import { Chat } from "./Chat";
import type { Message } from "./Chat";

interface FloatingAssistantProps {
  onMessage?: (message: string) => void;
  messages?: Message[];
  isProcessing?: boolean;
  logLines?: string[];
  isLogStreaming?: boolean;
}

export function FloatingAssistant({
  onMessage,
  messages = [],
  isProcessing = false,
  logLines = [],
  isLogStreaming = false,
}: FloatingAssistantProps) {
  const [isOpen, setIsOpen] = useState(false);

  return (
    <div className="floating-assistant">
      <div
        className={`chat-panel ${isOpen ? "chat-panel-open" : ""}`}
        aria-hidden={!isOpen}
      >
        <div className="chat-panel-header">
          <h2>Personaliz</h2>
          <button
            type="button"
            className="chat-panel-close"
            onClick={() => setIsOpen(false)}
            aria-label="Close chat"
          >
            ×
          </button>
        </div>
        <Chat
          messages={messages}
          onSend={onMessage}
          disabled={isProcessing}
          placeholder="What would you like to automate?"
          logLines={logLines}
          isLogStreaming={isLogStreaming}
        />
      </div>

      <button
        type="button"
        className="floating-icon"
        onClick={() => setIsOpen(!isOpen)}
        aria-label={isOpen ? "Close assistant" : "Open assistant"}
        aria-expanded={isOpen}
      >
        <span className="floating-icon-emoji">✨</span>
      </button>
    </div>
  );
}
