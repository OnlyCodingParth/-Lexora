import { useEffect } from "react";
import { FloatingPanel } from "./features/panel/FloatingPanel";
import { MainWindow } from "./features/main/MainWindow";
import { getWindowLabel } from "./lib/tauri";
import { useTheme } from "./lib/useTheme";

export function App() {
  const windowLabel = getWindowLabel();
  useTheme();

  useEffect(() => {
    document.documentElement.dataset.window = windowLabel;
  }, [windowLabel]);

  if (windowLabel === "panel") {
    return <FloatingPanel />;
  }

  return <MainWindow />;
}

export default App;
