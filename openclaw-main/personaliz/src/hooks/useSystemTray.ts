import { useEffect } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { TrayIcon } from "@tauri-apps/api/tray";
import { Menu } from "@tauri-apps/api/menu";
import { defaultWindowIcon } from "@tauri-apps/api/app";
import { invoke } from "@tauri-apps/api/core";

/**
 * Sets up system tray: minimize to tray on close, Show/Quit menu.
 * Call once when the app is ready (e.g. in App.tsx).
 */
export function useSystemTray() {
  useEffect(() => {
    let unlistenClose: (() => void) | undefined;

    const setup = async () => {
      const window = getCurrentWindow();

      // Intercept close: hide instead of exit
      unlistenClose = await window.onCloseRequested((event) => {
        event.preventDefault();
        window.hide();
      });

      // Tray menu: Show, Quit
      const menu = await Menu.new({
        items: [
          {
            id: "show",
            text: "Show Personaliz",
            action: () => {
              getCurrentWindow().show();
              getCurrentWindow().setFocus();
            },
          },
          {
            id: "quit",
            text: "Quit",
            action: () => {
              invoke("exit_app");
            },
          },
        ],
      });

      const icon = await defaultWindowIcon();
      await TrayIcon.new({
        id: "main",
        tooltip: "Personaliz Desktop Assistant",
        menu,
        icon: icon ?? undefined,
        showMenuOnLeftClick: true,
      });
    };

    setup().catch(console.error);

    return () => {
      unlistenClose?.();
    };
  }, []);
}
