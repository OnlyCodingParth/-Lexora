import { type FormEvent, useEffect, useState } from "react";
import {
  AlertCircle,
  CheckCircle2,
  Cpu,
  Eye,
  EyeOff,
  KeyRound,
  Loader2,
  ShieldCheck,
  Trash2,
} from "lucide-react";
import {
  deleteApiKey,
  getApiKeyStatus,
  getGeminiConfig,
  parseIpcError,
  saveApiKey,
  setGeminiModel,
  testGeminiConnection,
} from "../../lib/tauri";
import type { ApiKeyStatus, GeminiConfigStatus } from "../../types/ipc";

interface FeedbackBanner {
  kind: "success" | "error";
  message: string;
}

export function GeminiSettingsSection() {
  const [keyStatus, setKeyStatus] = useState<ApiKeyStatus | null>(null);
  const [config, setConfig] = useState<GeminiConfigStatus | null>(null);
  const [apiKeyInput, setApiKeyInput] = useState("");
  const [revealInput, setRevealInput] = useState(false);
  const [busyAction, setBusyAction] = useState<
    "save" | "test" | "remove" | "model" | null
  >(null);
  const [feedback, setFeedback] = useState<FeedbackBanner | null>(null);

  useEffect(() => {
    let mounted = true;
    void Promise.all([getApiKeyStatus(), getGeminiConfig()])
      .then(([status, geminiCfg]) => {
        if (mounted) {
          setKeyStatus(status);
          setConfig(geminiCfg);
        }
      })
      .catch((err) => {
        if (mounted) {
          setFeedback({ kind: "error", message: parseIpcError(err).message });
        }
      });

    return () => {
      mounted = false;
    };
  }, []);

  const handleSaveKey = async (event: FormEvent) => {
    event.preventDefault();
    if (busyAction) return;
    setBusyAction("save");
    setFeedback(null);

    try {
      const updated = await saveApiKey(apiKeyInput);
      setKeyStatus(updated);
      setApiKeyInput("");
      setRevealInput(false);
      setFeedback({
        kind: "success",
        message: "API key saved securely in Windows Credential Manager.",
      });
    } catch (err) {
      setFeedback({ kind: "error", message: parseIpcError(err).message });
    } finally {
      setBusyAction(null);
    }
  };

  const handleTestConnection = async () => {
    if (busyAction) return;
    setBusyAction("test");
    setFeedback(null);

    try {
      const testedModel = await testGeminiConnection(
        apiKeyInput.trim() ? apiKeyInput : undefined,
      );
      setFeedback({
        kind: "success",
        message: `Verified Gemini connection successfully using ${testedModel}.`,
      });
    } catch (err) {
      setFeedback({ kind: "error", message: parseIpcError(err).message });
    } finally {
      setBusyAction(null);
    }
  };

  const handleRemoveKey = async () => {
    if (busyAction) return;
    setBusyAction("remove");
    setFeedback(null);

    try {
      const updated = await deleteApiKey();
      setKeyStatus(updated);
      setApiKeyInput("");
      setFeedback({
        kind: "success",
        message: "API key removed from Windows Credential Manager.",
      });
    } catch (err) {
      setFeedback({ kind: "error", message: parseIpcError(err).message });
    } finally {
      setBusyAction(null);
    }
  };

  const handleModelChange = async (modelId: string) => {
    if (busyAction) return;
    setBusyAction("model");
    setFeedback(null);

    try {
      const updated = await setGeminiModel(modelId);
      setConfig(updated);
      setFeedback({
        kind: "success",
        message: `Selected free-tier model: ${modelId}.`,
      });
    } catch (err) {
      setFeedback({ kind: "error", message: parseIpcError(err).message });
    } finally {
      setBusyAction(null);
    }
  };

  return (
    <div className="space-y-4">
      {/* Gemini API Key Card */}
      <div className="rounded-xl border border-zinc-200/80 bg-white p-4 shadow-2xs dark:border-zinc-800 dark:bg-zinc-900">
        <div className="flex flex-wrap items-start justify-between gap-2">
          <div className="flex items-start gap-3">
            <KeyRound className="mt-0.5 h-4 w-4 text-blue-600 dark:text-blue-400" />
            <div>
              <h3 className="text-sm font-medium">Gemini API Key</h3>
              <p className="text-xs text-zinc-500 dark:text-zinc-400">
                Stored exclusively in Windows Credential Manager by Rust and never
                exposed to the UI or files.
              </p>
            </div>
          </div>

          {keyStatus && (
            <span
              className={`inline-flex items-center gap-1 rounded-full px-2.5 py-0.5 text-[11px] font-medium ${
                keyStatus.configured
                  ? "bg-emerald-50 text-emerald-700 ring-1 ring-emerald-200 dark:bg-emerald-950/60 dark:text-emerald-300 dark:ring-emerald-800"
                  : "bg-amber-50 text-amber-800 ring-1 ring-amber-200 dark:bg-amber-950/60 dark:text-amber-300 dark:ring-amber-800"
              }`}
            >
              <ShieldCheck className="h-3 w-3" />
              {keyStatus.configured
                ? `Saved (${keyStatus.maskedPreview ?? "••••"})`
                : "Not configured"}
            </span>
          )}
        </div>

        {!keyStatus?.configured && (
          <div className="mt-3 rounded-lg border border-zinc-200/80 bg-zinc-50/80 p-3 text-xs leading-relaxed text-zinc-600 dark:border-zinc-800 dark:bg-zinc-800/40 dark:text-zinc-300">
            <p className="font-medium text-zinc-800 dark:text-zinc-100">
              How to get a free Gemini API key:
            </p>
            <ol className="mt-1 list-inside list-decimal space-y-0.5">
              <li>Sign in to Google AI Studio (aistudio.google.com/apikey).</li>
              <li>Create an API key on a free-tier project (no billing needed).</li>
              <li>Paste it below and click Save Key.</li>
            </ol>
          </div>
        )}

        <form onSubmit={(e) => void handleSaveKey(e)} className="mt-3 space-y-2.5">
          <div className="relative flex items-center">
            <input
              type={revealInput ? "text" : "password"}
              value={apiKeyInput}
              onChange={(e) => setApiKeyInput(e.target.value)}
              placeholder={
                keyStatus?.configured
                  ? "Enter a new Gemini API key to replace the saved one..."
                  : "Paste your Google AI Studio Gemini API key..."
              }
              autoComplete="off"
              spellCheck={false}
              disabled={busyAction !== null}
              aria-label="Gemini API key"
              className="w-full rounded-lg border border-zinc-300/90 bg-white py-2 pr-9 pl-3 text-xs text-zinc-900 shadow-2xs transition placeholder:text-zinc-400 focus:border-blue-500 focus:outline-none focus:ring-2 focus:ring-blue-500/20 disabled:opacity-60 dark:border-zinc-700 dark:bg-zinc-800 dark:text-zinc-100 dark:placeholder:text-zinc-500"
            />
            <button
              type="button"
              onClick={() => setRevealInput((prev) => !prev)}
              aria-label={revealInput ? "Hide key input" : "Show key input"}
              className="absolute right-2 rounded p-1 text-zinc-400 hover:text-zinc-700 dark:hover:text-zinc-200"
            >
              {revealInput ? (
                <EyeOff className="h-3.5 w-3.5" />
              ) : (
                <Eye className="h-3.5 w-3.5" />
              )}
            </button>
          </div>

          <div className="flex flex-wrap items-center gap-2">
            <button
              type="submit"
              disabled={busyAction !== null || !apiKeyInput.trim()}
              className="inline-flex items-center gap-1.5 rounded-lg bg-blue-600 px-3 py-1.5 text-xs font-medium text-white shadow-2xs transition hover:bg-blue-700 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-blue-500/60 disabled:cursor-not-allowed disabled:opacity-50"
            >
              {busyAction === "save" && <Loader2 className="h-3.5 w-3.5 animate-spin" />}
              <span>{keyStatus?.configured ? "Update Key" : "Save Key"}</span>
            </button>

            <button
              type="button"
              disabled={
                busyAction !== null || (!keyStatus?.configured && !apiKeyInput.trim())
              }
              onClick={() => void handleTestConnection()}
              className="inline-flex items-center gap-1.5 rounded-lg border border-zinc-200 bg-white px-3 py-1.5 text-xs font-medium text-zinc-700 transition hover:bg-zinc-100 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-blue-500/60 disabled:cursor-not-allowed disabled:opacity-50 dark:border-zinc-700 dark:bg-zinc-800 dark:text-zinc-200 dark:hover:bg-zinc-700"
            >
              {busyAction === "test" && <Loader2 className="h-3.5 w-3.5 animate-spin" />}
              <span>Test Connection</span>
            </button>

            {keyStatus?.configured && (
              <button
                type="button"
                disabled={busyAction !== null}
                onClick={() => void handleRemoveKey()}
                className="inline-flex items-center gap-1.5 rounded-lg border border-red-200 bg-white px-3 py-1.5 text-xs font-medium text-red-600 transition hover:bg-red-50 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-red-500/50 disabled:cursor-not-allowed disabled:opacity-50 dark:border-red-900/60 dark:bg-zinc-900 dark:text-red-400 dark:hover:bg-red-950/40"
              >
                {busyAction === "remove" ? (
                  <Loader2 className="h-3.5 w-3.5 animate-spin" />
                ) : (
                  <Trash2 className="h-3.5 w-3.5" />
                )}
                <span>Remove Key</span>
              </button>
            )}
          </div>
        </form>

        {feedback && (
          <div
            role={feedback.kind === "error" ? "alert" : "status"}
            className={`mt-3 flex items-start gap-2 rounded-lg border px-3 py-2 text-xs ${
              feedback.kind === "success"
                ? "border-emerald-200 bg-emerald-50 text-emerald-800 dark:border-emerald-900/60 dark:bg-emerald-950/40 dark:text-emerald-200"
                : "border-red-200 bg-red-50 text-red-800 dark:border-red-900/60 dark:bg-red-950/40 dark:text-red-200"
            }`}
          >
            {feedback.kind === "success" ? (
              <CheckCircle2 className="mt-0.5 h-3.5 w-3.5 shrink-0 text-emerald-600 dark:text-emerald-400" />
            ) : (
              <AlertCircle className="mt-0.5 h-3.5 w-3.5 shrink-0 text-red-600 dark:text-red-400" />
            )}
            <span>{feedback.message}</span>
          </div>
        )}
      </div>

      {/* Free-Tier Model Selector Card */}
      <div className="rounded-xl border border-zinc-200/80 bg-white p-4 shadow-2xs dark:border-zinc-800 dark:bg-zinc-900">
        <div className="mb-3 flex items-start gap-3">
          <Cpu className="mt-0.5 h-4 w-4 text-blue-600 dark:text-blue-400" />
          <div>
            <h3 className="text-sm font-medium">Free-Tier Gemini Model</h3>
            <p className="text-xs text-zinc-500 dark:text-zinc-400">
              Only verified free-tier models are offered. Lexora never switches
              silently to paid models.
            </p>
          </div>
        </div>

        <div className="space-y-2">
          {config?.availableModels.map((model) => {
            const selected = config.selectedModel === model.id;
            return (
              <label
                key={model.id}
                className={`flex cursor-pointer items-start gap-2.5 rounded-lg border p-2.5 text-xs transition ${
                  selected
                    ? "border-blue-500/70 bg-blue-50/60 dark:border-blue-500/60 dark:bg-blue-950/30"
                    : "border-zinc-200/80 bg-zinc-50/50 hover:bg-zinc-100/70 dark:border-zinc-800 dark:bg-zinc-800/30 dark:hover:bg-zinc-800/60"
                }`}
              >
                <input
                  type="radio"
                  name="gemini-model"
                  checked={selected}
                  disabled={busyAction !== null}
                  onChange={() => void handleModelChange(model.id)}
                  className="mt-0.5 accent-blue-600"
                />
                <div className="min-w-0 flex-1">
                  <div className="flex items-center gap-2">
                    <span className="font-medium text-zinc-900 dark:text-zinc-100">
                      {model.displayName}
                    </span>
                    <code className="rounded bg-zinc-200/70 px-1.5 py-0.5 text-[10px] text-zinc-600 dark:bg-zinc-800 dark:text-zinc-400">
                      {model.id}
                    </code>
                  </div>
                  <p className="mt-0.5 text-[11px] text-zinc-500 dark:text-zinc-400">
                    {model.description}
                  </p>
                </div>
              </label>
            );
          })}
        </div>
      </div>
    </div>
  );
}
