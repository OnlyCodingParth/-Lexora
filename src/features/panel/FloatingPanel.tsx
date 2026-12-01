import { useEffect, useRef, useState } from "react";
import { Mic, Settings, Square, X } from "lucide-react";
import {
  getPanelState,
  hidePanelWindow,
  onPanelState,
  openMainWindow,
  setPanelMode,
} from "../../lib/tauri";
import type { PanelMode, PanelStateSnapshot } from "../../types/ipc";
import { LookupView } from "../lookup/LookupView";

const MODE_TABS: ReadonlyArray<{
  mode: PanelMode;
  label: string;
  shortcut: string;
}> = [
  { mode: "lookup", label: "Lookup", shortcut: "Ctrl+Alt+D" },
  { mode: "marathi_to_english", label: "मराठी → EN", shortcut: "Ctrl+Alt+M" },
  { mode: "english_to_marathi", label: "EN → मराठी", shortcut: "Ctrl+Alt+E" },
];

export function FloatingPanel() {
  const [panelState, setPanelState] = useState<PanelStateSnapshot>({
    mode: "lookup",
    holdActive: false,
    activeVoiceMode: null,
  });
  const [uiToggleListening, setUiToggleListening] = useState(false);
  const [errorMessage, setErrorMessage] = useState<string | null>(null);
  const inputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    let mounted = true;

    void getPanelState()
      .then((snapshot) => {
        if (mounted) {
          setPanelState(snapshot);
        }
      })
      .catch((err) => {
        if (mounted) {
          setErrorMessage(String(err));
        }
      });

    let unlisten: (() => void) | undefined;
    void onPanelState((snapshot) => {
      if (mounted) {
        setPanelState(snapshot);
        if (!snapshot.holdActive && snapshot.mode === "lookup") {
          requestAnimationFrame(() => inputRef.current?.focus());
        }
      }
    }).then((fn) => {
      unlisten = fn;
    });

    return () => {
      mounted = false;
      unlisten?.();
    };
  }, []);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        event.preventDefault();
        setUiToggleListening(false);
        void hidePanelWindow();
      }
    };

    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);

  useEffect(() => {
    if (panelState.mode === "lookup") {
      requestAnimationFrame(() => inputRef.current?.focus());
    } else {
      setUiToggleListening(false);
    }
  }, [panelState.mode]);

  const handleModeSwitch = async (mode: PanelMode) => {
    setErrorMessage(null);
    setUiToggleListening(false);
    try {
      const next = await setPanelMode(mode);
      setPanelState(next);
    } catch (err) {
      setErrorMessage(String(err));
    }
  };

  const isVoiceMode = panelState.mode !== "lookup";
  const isHoldActiveForCurrentMode =
    panelState.holdActive && panelState.activeVoiceMode === panelState.mode;
  const isListeningPreview = isHoldActiveForCurrentMode || uiToggleListening;

  return (
    <div className="h-full w-full p-2">
      <section
        aria-label="Lexora Quick Panel"
        className="flex h-full w-full flex-col overflow-hidden rounded-xl border border-zinc-200/90 bg-white/95 text-zinc-900 shadow-[0_18px_48px_rgba(0,0,0,0.20)] backdrop-blur-xl transition-colors duration-150 dark:border-zinc-700/80 dark:bg-zinc-900/95 dark:text-zinc-100 dark:shadow-[0_18px_48px_rgba(0,0,0,0.55)]"
      >
        {/* Top Header */}
        <header className="flex shrink-0 items-center justify-between border-b border-zinc-200/80 px-3.5 py-2.5 dark:border-zinc-800">
          <div className="flex items-center gap-2">
            <span className="flex h-6 w-6 items-center justify-center rounded-md bg-blue-600 text-xs font-semibold text-white shadow-xs">
              L
            </span>
            <span className="text-xs font-semibold tracking-tight text-zinc-800 dark:text-zinc-100">
              Lexora
            </span>
            <span className="rounded bg-zinc-100 px-1.5 py-0.5 text-[10px] font-medium text-zinc-500 dark:bg-zinc-800 dark:text-zinc-400">
              Esc to close
            </span>
          </div>

          <div className="flex items-center gap-1">
            <button
              type="button"
              onClick={() => void openMainWindow("settings")}
              title="Open Settings"
              aria-label="Open Settings"
              className="rounded-md p-1.5 text-zinc-500 transition hover:bg-zinc-100 hover:text-zinc-800 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-blue-500/60 dark:text-zinc-400 dark:hover:bg-zinc-800 dark:hover:text-zinc-100"
            >
              <Settings className="h-3.5 w-3.5" />
            </button>
            <button
              type="button"
              onClick={() => {
                setUiToggleListening(false);
                void hidePanelWindow();
              }}
              title="Close panel (Esc)"
              aria-label="Close panel"
              className="rounded-md p-1.5 text-zinc-500 transition hover:bg-zinc-100 hover:text-zinc-800 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-blue-500/60 dark:text-zinc-400 dark:hover:bg-zinc-800 dark:hover:text-zinc-100"
            >
              <X className="h-3.5 w-3.5" />
            </button>
          </div>
        </header>

        {/* Mode Switcher */}
        <nav
          aria-label="Assistant mode"
          className="grid shrink-0 grid-cols-3 gap-1 border-b border-zinc-200/70 bg-zinc-50/80 p-1.5 dark:border-zinc-800 dark:bg-zinc-950/50"
        >
          {MODE_TABS.map((tab) => {
            const active = panelState.mode === tab.mode;
            return (
              <button
                key={tab.mode}
                type="button"
                onClick={() => void handleModeSwitch(tab.mode)}
                className={`font-devanagari flex flex-col items-center rounded-lg px-2 py-1.5 text-center transition focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-blue-500/60 ${
                  active
                    ? "bg-white text-blue-600 shadow-xs ring-1 ring-zinc-200/90 dark:bg-zinc-800 dark:text-blue-400 dark:ring-zinc-700"
                    : "text-zinc-600 hover:bg-zinc-200/50 hover:text-zinc-900 dark:text-zinc-400 dark:hover:bg-zinc-800/60 dark:hover:text-zinc-200"
                }`}
              >
                <span className="text-xs font-medium leading-tight">{tab.label}</span>
                <span className="text-[10px] text-zinc-400 dark:text-zinc-500">
                  {tab.shortcut}
                </span>
              </button>
            );
          })}
        </nav>

        {/* Active Panel Body */}
        <main className="flex min-h-0 flex-1 flex-col justify-between p-4">
          {errorMessage && (
            <div
              role="alert"
              className="mb-3 rounded-lg border border-red-200 bg-red-50 px-3 py-2 text-xs text-red-700 dark:border-red-900/50 dark:bg-red-950/40 dark:text-red-300"
            >
              {errorMessage}
            </div>
          )}

          {!isVoiceMode ? (
            <LookupView inputRef={inputRef} isActive={!isVoiceMode} />
          ) : (
            <div className="flex flex-1 flex-col justify-between gap-3">
              <div className="flex items-center justify-between rounded-lg border border-zinc-200/80 bg-zinc-50/80 px-3.5 py-3 dark:border-zinc-800 dark:bg-zinc-800/50">
                <div>
                  <p className="font-devanagari text-sm font-semibold text-zinc-900 dark:text-zinc-100">
                    {panelState.mode === "marathi_to_english"
                      ? "मराठी Speech → English Text"
                      : "English Speech → मराठी Text"}
                  </p>
                  <p className="mt-0.5 text-xs text-zinc-500 dark:text-zinc-400">
                    {isHoldActiveForCurrentMode
                      ? "Global hold-to-talk shortcut is currently held"
                      : uiToggleListening
                        ? "UI toggle state active (shell preview)"
                        : "Hold shortcut or click Start to test shell state"}
                  </p>
                </div>

                <button
                  type="button"
                  onClick={() => setUiToggleListening((prev) => !prev)}
                  className={`inline-flex items-center gap-1.5 rounded-lg px-3 py-2 text-xs font-medium transition focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-blue-500/60 ${
                    isListeningPreview
                      ? "bg-rose-600 text-white shadow-xs hover:bg-rose-700"
                      : "bg-blue-600 text-white shadow-xs hover:bg-blue-700"
                  }`}
                >
                  {isListeningPreview ? (
                    <>
                      <Square className="h-3.5 w-3.5 fill-current" />
                      <span>Stop</span>
                    </>
                  ) : (
                    <>
                      <Mic className="h-3.5 w-3.5" />
                      <span>Start</span>
                    </>
                  )}
                </button>
              </div>

              <div className="flex items-center justify-between rounded-lg border border-zinc-200/80 bg-white px-3.5 py-2.5 text-xs dark:border-zinc-800 dark:bg-zinc-900/70">
                <span className="flex items-center gap-2 font-medium text-zinc-700 dark:text-zinc-200">
                  <span
                    className={`h-2.5 w-2.5 rounded-full transition-colors ${
                      isListeningPreview
                        ? "animate-pulse bg-rose-500"
                        : "bg-zinc-300 dark:bg-zinc-600"
                    }`}
                  />
                  {isListeningPreview
                    ? "Hold / Trigger State: Active"
                    : "Hold / Trigger State: Idle"}
                </span>
                <span className="text-[11px] text-zinc-500 dark:text-zinc-400">
                  Audio capture: Milestone{" "}
                  {panelState.mode === "marathi_to_english" ? "4" : "5"}
                </span>
              </div>
            </div>
          )}

          {/* Footer Quick Links */}
          <footer className="mt-3 flex shrink-0 items-center justify-between border-t border-zinc-200/70 pt-2.5 text-[11px] text-zinc-500 dark:border-zinc-800 dark:text-zinc-400">
            <div className="flex items-center gap-3">
              <button
                type="button"
                onClick={() => void openMainWindow("vocabulary")}
                className="transition hover:text-zinc-900 focus-visible:outline-none focus-visible:underline dark:hover:text-zinc-100"
              >
                Vocabulary
              </button>
              <button
                type="button"
                onClick={() => void openMainWindow("history")}
                className="transition hover:text-zinc-900 focus-visible:outline-none focus-visible:underline dark:hover:text-zinc-100"
              >
                History
              </button>
            </div>
            <span>60s voice cap · Mic off</span>
          </footer>
        </main>
      </section>
    </div>
  );
}
