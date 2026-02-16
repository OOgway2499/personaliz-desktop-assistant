import { useState, useEffect, useCallback } from "react";
import { onCommandLog } from "../lib/api";

/** Subscribe to command-log events and accumulate lines. Returns unlisten on unmount. */
export function useCommandLog() {
  const [lines, setLines] = useState<string[]>([]);
  const [isStreaming, setIsStreaming] = useState(false);

  const clearLogs = useCallback(() => setLines([]), []);

  const startStreaming = useCallback(() => setIsStreaming(true), []);
  const stopStreaming = useCallback(() => setIsStreaming(false), []);

  useEffect(() => {
    const unlistenPromise = onCommandLog((line) => {
      setLines((prev) => [...prev, line]);
    });

    return () => {
      unlistenPromise.then((unlisten) => unlisten());
    };
  }, []);

  return { lines, isStreaming, clearLogs, startStreaming, stopStreaming };
}
