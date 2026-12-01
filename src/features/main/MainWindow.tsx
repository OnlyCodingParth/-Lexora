import { useEffect, useState } from "react";
import {
  AlertTriangle,
  BookMarked,
  CheckCircle2,
  History,
  Keyboard,
  Monitor,
  Power,
  Search,
  Settings,
  SunMoon,
} from "lucide-react";
import {
  getAutostartEnabled,
  getMainState,
  getShortcutStatuses,
  onMainTab,
  quitApp,
  setAutostartEnabled,
  setPanelMode,
} from "../../lib/tauri";
import { useTheme } from "../../lib/useTheme";
import type {
  MainTab,
  ShortcutRegistrationStatus,
  ThemePreference,
} from "../../types/ipc";
import { GeminiSettingsSection } from "../settings/GeminiSettingsSection";
import { SecuritySettingsSection } from "../security/SecuritySettingsSection";

const NAV_ITEMS: ReadonlyArray<{
  id: MainTab;
  label: string;
  icon: typeof BookMarked;
}> = [
  { id: "vocabulary", label: "Vocabulary", icon: BookMarked },
  { id: "history", label: "History", icon: History },
  { id: "settings", label: "Settings", icon: Settings },
];

const THEME_OPTIONS: ReadonlyArray<{ value: ThemePreference; label: string }> = [
  { value: "system", label: "System" },
  { value: "light", label: "Light" },
  { value: "dark", label: "Dark" },
];

export function MainWindow() {
  const [activeTab, setActiveTab] = useState<MainTab>("settings");
  const [autostart, setAutostart] = useState<boolean | null>(null);
  const [autostartBusy, setAutostartBusy] = useState(false);
  const [autostartError, setAutostartError] = useState<string | null>(null);
  const [shortcuts, setShortcuts] = useState<ShortcutRegistrationStatus[]>([]);
  const { preference, setPreference } = useTheme();

  useEffect(() => {
    let mounted = true;

    void getMainState()
      .then((snap) => {
        if (mounted) setActiveTab(snap.tab);
      })
      .catch(() => {});

    void getShortcutStatuses()
      .then((items) => {
        if (mounted) setShortcuts(items);
      })
      .catch(() => {});

    void getAutostartEnabled()
      .then((enabled) => {
        if (mounted) setAutostart(enabled);
      })
      .catch((err) => {
        if (mounted) setAutostartError(String(err));
      });

    let unlisten: (() => void) | undefined;
    void onMainTab((tab) => {
      if (mounted) setActiveTab(tab);
    }).then((fn) => {
      unlisten = fn;
    });

    return () => {
      mounted = false;
      unlisten?.();
    };
  }, []);

  const handleToggleAutostart = async () => {
    if (autostart === null || autostartBusy) return;
    setAutostartBusy(true);
    setAutostartError(null);
    try {
      const updated = await setAutostartEnabled(!autostart);
      setAutostart(updated);
    } catch (err) {
      setAutostartError(String(err));
    } finally {
      setAutostartBusy(false);
    }
  };

  return (
    <div className="flex h-full w-full bg-zinc-100/90 text-zinc-900 dark:bg-zinc-950/90 dark:text-zinc-100">
      {/* Fluent Navigation Sidebar */}
      <aside className="flex w-60 flex-col justify-between border-r border-zinc-200/80 bg-zinc-50/75 p-4 dark:border-zinc-800/80 dark:bg-zinc-900/75">
        <div>
          <div className="mb-6 flex items-center gap-2.5 px-2">
            <span className="flex h-8 w-8 items-center justify-center rounded-lg bg-blue-600 text-sm font-semibold text-white shadow-xs">
              L
            </span>
            <div>
              <h1 className="text-sm font-semibold leading-tight">Lexora</h1>
              <p className="font-devanagari text-[11px] text-zinc-500 dark:text-zinc-400">
                English · मराठी Assistant
              </p>
            </div>
          </div>

          <nav aria-label="Main sections" className="space-y-1">
            {NAV_ITEMS.map((item) => {
              const Icon = item.icon;
              const active = activeTab === item.id;
              return (
                <button
                  key={item.id}
                  type="button"
                  onClick={() => setActiveTab(item.id)}
                  className={`flex w-full items-center gap-2.5 rounded-lg px-3 py-2 text-left text-sm font-medium transition focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-blue-500/60 ${
                    active
                      ? "bg-white text-blue-600 shadow-2xs ring-1 ring-zinc-200/80 dark:bg-zinc-800 dark:text-blue-400 dark:ring-zinc-700"
                      : "text-zinc-600 hover:bg-zinc-200/50 hover:text-zinc-900 dark:text-zinc-400 dark:hover:bg-zinc-800/60 dark:hover:text-zinc-100"
                  }`}
                >
                  <Icon className="h-4 w-4" />
                  <span>{item.label}</span>
                </button>
              );
            })}
          </nav>
        </div>

        <div className="space-y-2 border-t border-zinc-200/80 pt-3 dark:border-zinc-800">
          <button
            type="button"
            onClick={() => void setPanelMode("lookup")}
            className="flex w-full items-center justify-center gap-2 rounded-lg bg-blue-600 px-3 py-2 text-xs font-medium text-white shadow-2xs transition hover:bg-blue-700 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-blue-500/60"
          >
            <Search className="h-3.5 w-3.5" />
            <span>Open Quick Lookup</span>
          </button>

          <button
            type="button"
            onClick={() => void quitApp()}
            className="flex w-full items-center justify-center gap-2 rounded-lg border border-zinc-200 bg-white px-3 py-1.5 text-xs font-medium text-zinc-700 transition hover:bg-zinc-100 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-blue-500/60 dark:border-zinc-700 dark:bg-zinc-800 dark:text-zinc-300 dark:hover:bg-zinc-700"
          >
            <Power className="h-3.5 w-3.5" />
            <span>Quit Lexora</span>
          </button>

          <p className="px-1 text-center text-[11px] text-zinc-500 dark:text-zinc-400">
            Closing this window hides it to the system tray.
          </p>
        </div>
      </aside>

      {/* Content Area */}
      <main className="flex-1 overflow-y-auto p-6">
        {activeTab === "vocabulary" && (
          <section className="mx-auto max-w-2xl space-y-4">
            <header>
              <h2 className="text-lg font-semibold">Personal Vocabulary Dictionary</h2>
              <p className="mt-1 text-sm text-zinc-500 dark:text-zinc-400">
                Scheduled for Milestone 3. Every looked-up English word will automatically
                append to your personal Markdown file without overwriting manual edits.
              </p>
            </header>

            <div className="rounded-xl border border-zinc-200/80 bg-white p-5 shadow-2xs dark:border-zinc-800 dark:bg-zinc-900">
              <p className="text-xs font-medium uppercase tracking-wider text-zinc-400">
                Target Dictionary Location
              </p>
              <p className="mt-1.5 font-mono text-xs text-zinc-800 dark:text-zinc-200">
                Documents\Marathi Assistant\My-Vocabulary.md
              </p>
              <p className="mt-3 text-xs text-zinc-500 dark:text-zinc-400">
                Includes duplicate prevention, automatic directory/file creation, and full
                preservation of manual Markdown edits.
              </p>
            </div>
          </section>
        )}

        {activeTab === "history" && (
          <section className="mx-auto max-w-2xl space-y-4">
            <header>
              <h2 className="text-lg font-semibold">Lookup & Translation History</h2>
              <p className="mt-1 text-sm text-zinc-500 dark:text-zinc-400">
                Scheduled for Milestones 3–5. Local SQLite storage in Windows AppData will
                power fast lookup caching and searchable translation history.
              </p>
            </header>

            <div className="rounded-xl border border-zinc-200/80 bg-white p-5 shadow-2xs dark:border-zinc-800 dark:bg-zinc-900">
              <p className="text-xs text-zinc-600 dark:text-zinc-300">
                Raw voice audio is never stored on disk or logged. Only text results and
                lookup metadata will appear here once enabled.
              </p>
            </div>
          </section>
        )}

        {activeTab === "settings" && (
          <section className="mx-auto max-w-2xl space-y-5">
            <header>
              <h2 className="text-lg font-semibold">Settings</h2>
              <p className="mt-1 text-sm text-zinc-500 dark:text-zinc-400">
                Manage desktop shell behavior, theme, Windows startup, and global shortcuts.
              </p>
            </header>

            {/* Theme Card */}
            <div className="rounded-xl border border-zinc-200/80 bg-white p-4 shadow-2xs dark:border-zinc-800 dark:bg-zinc-900">
              <div className="flex items-center justify-between gap-4">
                <div className="flex items-start gap-3">
                  <SunMoon className="mt-0.5 h-4 w-4 text-blue-600 dark:text-blue-400" />
                  <div>
                    <h3 className="text-sm font-medium">Appearance</h3>
                    <p className="text-xs text-zinc-500 dark:text-zinc-400">
                      Choose Light, Dark, or follow Windows system theme.
                    </p>
                  </div>
                </div>

                <div className="flex rounded-lg border border-zinc-200 bg-zinc-50 p-0.5 dark:border-zinc-700 dark:bg-zinc-800">
                  {THEME_OPTIONS.map((opt) => (
                    <button
                      key={opt.value}
                      type="button"
                      onClick={() => setPreference(opt.value)}
                      className={`rounded-md px-2.5 py-1 text-xs font-medium transition ${
                        preference === opt.value
                          ? "bg-white text-zinc-900 shadow-2xs dark:bg-zinc-700 dark:text-zinc-100"
                          : "text-zinc-500 hover:text-zinc-800 dark:text-zinc-400 dark:hover:text-zinc-200"
                      }`}
                    >
                      {opt.label}
                    </button>
                  ))}
                </div>
              </div>
            </div>

            {/* Windows Startup Card */}
            <div className="rounded-xl border border-zinc-200/80 bg-white p-4 shadow-2xs dark:border-zinc-800 dark:bg-zinc-900">
              <div className="flex items-center justify-between gap-4">
                <div className="flex items-start gap-3">
                  <Monitor className="mt-0.5 h-4 w-4 text-blue-600 dark:text-blue-400" />
                  <div>
                    <h3 className="text-sm font-medium">Start with Windows</h3>
                    <p className="text-xs text-zinc-500 dark:text-zinc-400">
                      Automatically launch Lexora in the background when you sign in.
                    </p>
                  </div>
                </div>

                <button
                  type="button"
                  role="switch"
                  aria-checked={Boolean(autostart)}
                  disabled={autostart === null || autostartBusy}
                  onClick={() => void handleToggleAutostart()}
                  className={`relative inline-flex h-6 w-11 shrink-0 cursor-pointer items-center rounded-full transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-blue-500/60 disabled:cursor-not-allowed disabled:opacity-50 ${
                    autostart ? "bg-blue-600" : "bg-zinc-300 dark:bg-zinc-700"
                  }`}
                >
                  <span
                    className={`inline-block h-4 w-4 transform rounded-full bg-white shadow-xs transition-transform ${
                      autostart ? "translate-x-6" : "translate-x-1"
                    }`}
                  />
                </button>
              </div>

              {autostartError && (
                <p className="mt-2 text-xs text-red-600 dark:text-red-400">
                  Unable to update startup setting: {autostartError}
                </p>
              )}
            </div>

            {/* Global Shortcuts Card */}
            <div className="rounded-xl border border-zinc-200/80 bg-white p-4 shadow-2xs dark:border-zinc-800 dark:bg-zinc-900">
              <div className="mb-3 flex items-center gap-2.5">
                <Keyboard className="h-4 w-4 text-blue-600 dark:text-blue-400" />
                <div>
                  <h3 className="text-sm font-medium">Global Shortcuts</h3>
                  <p className="text-xs text-zinc-500 dark:text-zinc-400">
                    System-wide triggers registered on startup, plus panel-scoped{" "}
                    <kbd className="rounded border border-zinc-300 px-1 text-[10px] dark:border-zinc-600">
                      Esc
                    </kbd>{" "}
                    to dismiss.
                  </p>
                </div>
              </div>

              <div className="divide-y divide-zinc-100 dark:divide-zinc-800">
                {shortcuts.map((item) => (
                  <div
                    key={item.id}
                    className="flex items-center justify-between py-2.5 text-xs"
                  >
                    <div>
                      <p className="font-medium text-zinc-800 dark:text-zinc-200">
                        {item.action}
                      </p>
                      {item.error && (
                        <p
                          className={`mt-0.5 text-[11px] ${
                            item.fallbackActive
                              ? "text-sky-600 dark:text-sky-400"
                              : "text-amber-600 dark:text-amber-400"
                          }`}
                        >
                          {item.error}
                        </p>
                      )}
                    </div>

                    <div className="flex items-center gap-2">
                      <kbd className="rounded border border-zinc-200 bg-zinc-50 px-2 py-0.5 font-mono text-[11px] text-zinc-700 dark:border-zinc-700 dark:bg-zinc-800 dark:text-zinc-300">
                        {item.accelerator}
                      </kbd>
                      {item.registered ? (
                        <CheckCircle2
                          aria-label={
                            item.fallbackActive ? "Active via fallback hook" : "Registered"
                          }
                          className={`h-4 w-4 ${
                            item.fallbackActive
                              ? "text-sky-600 dark:text-sky-400"
                              : "text-emerald-600 dark:text-emerald-400"
                          }`}
                        />
                      ) : (
                        <AlertTriangle
                          aria-label="Registration conflict"
                          className="h-4 w-4 text-amber-500"
                        />
                      )}
                    </div>
                  </div>
                ))}
              </div>
            </div>

            {/* Gemini API Key & Free-Tier Model Configuration */}
            <GeminiSettingsSection />
            <SecuritySettingsSection />
          </section>
        )}
      </main>
    </div>
  );
}
