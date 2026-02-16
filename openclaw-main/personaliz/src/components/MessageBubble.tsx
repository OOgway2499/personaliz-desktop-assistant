import type { ReactNode } from "react";

interface MessageBubbleProps {
  role: "user" | "assistant";
  children: ReactNode;
}

export function MessageBubble({ role, children }: MessageBubbleProps) {
  const isUser = role === "user";
  return (
    <div
      className={`message-bubble ${isUser ? "message-user" : "message-assistant"}`}
      data-role={role}
    >
      <div className="message-content">{children}</div>
    </div>
  );
}
