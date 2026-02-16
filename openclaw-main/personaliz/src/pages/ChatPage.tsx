import { useState, useCallback, useEffect } from "react";
import { Chat, type Message } from "../components/Chat";
import { createAgentFromMessage, sendChatMessageStream, logAction, onChatToken, setupDemoAgent } from "../lib/api";
import { useCommandLog } from "../hooks/useCommandLog";
import { SetupWizard } from "../components/SetupWizard";
import { SettingsModal } from "../components/SettingsModal";
import { ActivityLog } from "../components/ActivityLog";

export function ChatPage() {
  const [messages, setMessages] = useState<Message[]>([]);
  const [isLoading, setIsLoading] = useState(false);
  const [isReady, setIsReady] = useState(false);
  const [showSettings, setShowSettings] = useState(false);
  const [showActivityLog, setShowActivityLog] = useState(false);


  // Listen for streaming tokens
  useEffect(() => {
    const unlistenPromise = onChatToken((token) => {
      setMessages((prev) => {
        if (prev.length === 0) return prev;
        const last = prev[prev.length - 1];
        if (last.role === "assistant" && !last.content.startsWith("Creating")) { // checking intent msg
          // Append to last assistant message
          return [
            ...prev.slice(0, -1),
            { ...last, content: last.content + token }
          ];
        }
        return prev;
      });
    });

    return () => {
      unlistenPromise.then(unlisten => unlisten());
    };
  }, []);

  // Custom hook for command logs (shared via event listener)
  const { lines: logLines, isStreaming, clearLogs, startStreaming, stopStreaming } = useCommandLog();

  const handleSend = useCallback(async (content: string) => {
    // 1. Add User Message
    const userMsg: Message = {
      id: crypto.randomUUID(),
      role: "user",
      content,
      timestamp: new Date(),
    };
    setMessages((prev) => [...prev, userMsg]);
    setIsLoading(true);
    clearLogs();

    try {
      await logAction("chat_message", content);

      // 2. Intent Detection (Simplified for now)
      const lower = content.toLowerCase();
      const isCreateIntent = (lower.includes("create") || lower.includes("add") || lower.includes("make")) &&
        (lower.includes("agent") || lower.includes("automation"));

      if (isCreateIntent) {
        // --- CREATE AGENT FLOW ---
        const creatingMsg: Message = {
          id: crypto.randomUUID(),
          role: "assistant",
          content: "Creating your automation agent...",
          timestamp: new Date(),
        };
        setMessages((prev) => [...prev, creatingMsg]);

        startStreaming();
        const result = await createAgentFromMessage(content);
        stopStreaming();

        if (result.ok) {
          setMessages((prev) => [
            ...prev,
            {
              id: crypto.randomUUID(),
              role: "assistant",
              content: `Done! Agent "${result.agentId}" is ready.`,
              timestamp: new Date(),
            }
          ]);
        }
        // Failure handled by catch block usually, as createAgentFromMessage throws on error

      } else {
        // --- NORMAL CHAT FLOW ---
        // Add placeholder for streaming
        setMessages((prev) => [
          ...prev,
          {
            id: crypto.randomUUID(),
            role: "assistant",
            content: "",
            timestamp: new Date(),
          }
        ]);

        await sendChatMessageStream(content);
      }

    } catch (err) {
      stopStreaming();
      // Remove empty message if it exists and is empty?
      // For simplicity, just append error message.
      const errMsg: Message = {
        id: crypto.randomUUID(),
        role: "assistant",
        content: `Something went wrong: ${err instanceof Error ? err.message : String(err)}`,
        timestamp: new Date(),
      };
      setMessages((prev) => [...prev, errMsg]);
    } finally {
      setIsLoading(false);
    }
  }, [clearLogs, startStreaming, stopStreaming]);

  const handleDemo = async (type: string) => {
    const demoName = type === "trending" ? "Trending LinkedIn Agent" : "Hashtag Promoter Agent";

    // Add User Message equivalent
    const userMsg: Message = {
      id: crypto.randomUUID(),
      role: "user",
      content: `Run Demo: ${demoName}`,
      timestamp: new Date(),
    };
    setMessages((prev) => [...prev, userMsg]);
    setIsLoading(true);
    clearLogs();

    try {
      setIsLoading(true);
      setMessages(prev => [...prev, {
        id: crypto.randomUUID(),
        role: "assistant",
        content: `Setting up ${demoName}...`,
        timestamp: new Date()
      }]);

      startStreaming(); // We might need to listen to generic command logs? setupDemoAgent uses openclaw::cron_add which uses run(), which is buffered for add, but openclaw::run uses execute() which logs to db but doesn't emit stream unless used with run_with_stream...
      // Actually setup_demo_agent calls openclaw::run which is NOT streaming to frontend.
      // However, logAction is called by openclaw::run? No, setup_demo_agent backend doesn't call logAction explicitly for the steps, but openclaw::run calls existing logAction? No.
      // `src-tauri/src/core/command_executor/executor.rs`: `execute` result is logged to DB but not emitted. 
      // `src-tauri/src/lib.rs` -> `create_agent` emits because it uses `run_with_stream`.
      // `setup_demo_agent` uses `openclaw::run` (buffered). So no live logs.

      const result = await setupDemoAgent(type as any); // Cast because "string" vs union

      setMessages(prev => [...prev, {
        id: crypto.randomUUID(),
        role: "assistant",
        content: `✅ Success! ${result}`,
        timestamp: new Date()
      }]);

    } catch (err) {
      setMessages(prev => [...prev, {
        id: crypto.randomUUID(),
        role: "assistant",
        content: `❌ Error: ${err}`,
        timestamp: new Date()
      }]);
    } finally {
      setIsLoading(false);
      stopStreaming();
    }
  };

  if (!isReady) {
    return <SetupWizard onReady={() => setIsReady(true)} />;
  }

  return (
    <>
      <div style={{ position: "absolute", top: "1rem", right: "1rem", zIndex: 100 }}>
        <div style={{ display: "flex", gap: "1rem" }}>
          <button
            onClick={() => setShowActivityLog(true)}
            style={{ background: "none", border: "none", color: "#aaa", cursor: "pointer", fontSize: "1.2rem" }}
            title="Activity Log"
          >
            📜
          </button>
          <button
            onClick={() => setShowSettings(true)}
            style={{ background: "none", border: "none", color: "#aaa", cursor: "pointer", fontSize: "1.2rem" }}
            title="Settings"
          >
            ⚙️
          </button>
        </div>
      </div>
      {showSettings && <SettingsModal isOpen={true} onClose={() => setShowSettings(false)} />}
      {showActivityLog && <ActivityLog onClose={() => setShowActivityLog(false)} />}
      <Chat
        messages={messages}
        onSend={handleSend}
        placeholder="Describe what you want to automate..."
        disabled={isLoading}
        logLines={logLines}
        isLogStreaming={isStreaming}
        onDemo={handleDemo}
      />
    </>
  );
}
