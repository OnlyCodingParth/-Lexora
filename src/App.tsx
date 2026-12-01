import { useEffect, useState } from "react";
import { FloatingPanel } from "./features/panel/FloatingPanel";
import { MainWindow } from "./features/main/MainWindow";
import { getSecurityStatus, recordUserActivity, onSecurityLocked } from "./lib/tauri";
import type { SecurityStatus } from "./types/ipc";
import { SecurityGate } from "./features/security/SecurityGate";
import { useTheme } from "./lib/useTheme";

export function App() {
  const windowLabel = getWindowLabel();
  const [security, setSecurity] = useState<SecurityStatus | null>(null);
  useTheme();

  useEffect(() => {
    document.documentElement.dataset.window = windowLabel;
  }, [windowLabel]);

  useEffect(() => {
    void getSecurityStatus().then(setSecurity).catch(() => setSecurity(null));
    const activity = () => {
      void recordUserActivity();
    };
    window.addEventListener("pointerdown", activity);
    window.addEventListener("keydown", activity);
    let unlisten: (() => void) | undefined;
    void onSecurityLocked(() => {
      setSecurity((current) => (current ? { ...current, unlocked: false, secretAuthorized: false } : current));
    }).then((fn) => {
      unlisten = fn;
    });
    return () => {
      window.removeEventListener("pointerdown", activity);
      window.removeEventListener("keydown", activity);
      unlisten?.();
    };
  }, []);

  if (!security?.unlocked) {
    return <SecurityGate onUnlocked={setSecurity} />;
  }

  if (windowLabel === "panel") {
    return <FloatingPanel />;
  }

  return <MainWindow />;
}

export default App;
