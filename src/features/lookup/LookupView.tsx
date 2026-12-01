import { type FormEvent, type RefObject, useEffect, useState } from "react";
import {
  AlertCircle,
  KeyRound,
  Loader2,
  RefreshCw,
  Search,
  Settings,
  Sparkles,
  X,
} from "lucide-react";
import { CopyButton } from "../../components/ui/CopyButton";
import {
  getApiKeyStatus,
  lookupWord,
  openMainWindow,
  parseIpcError,
} from "../../lib/tauri";
import type { ApiKeyStatus, IpcError, WordLookupResult } from "../../types/ipc";

interface LookupViewProps {
  inputRef: RefObject<HTMLInputElement | null>;
  isActive: boolean;
}

function formatFullCopyText(result: WordLookupResult): string {
  const header = result.pronunciation
    ? `${result.word} (${result.pronunciation}) [${result.partOfSpeech}]`
    : `${result.word} [${result.partOfSpeech}]`;

  return [
    header,
    `Marathi Meaning: ${result.marathiMeaning}`,
    `Marathi Explanation: ${result.marathiExplanation}`,
    `English Explanation: ${result.englishExplanation}`,
    `Example: ${result.exampleSentence}`,
  ].join("\n");
}

export function LookupView({ inputRef, isActive }: LookupViewProps) {
  const [query, setQuery] = useState("");
  const [keyStatus, setKeyStatus] = useState<ApiKeyStatus | null>(null);
  const [loading, setLoading] = useState(false);
  const [result, setResult] = useState<WordLookupResult | null>(null);
  const [error, setError] = useState<IpcError | null>(null);

  const refreshKeyStatus = async () => {
    try {
      const status = await getApiKeyStatus();
      setKeyStatus(status);
      if (status.configured) {
        setError((prev) => (prev?.code === "API_KEY_MISSING" ? null : prev));
      }
    } catch (err) {
      setError(parseIpcError(err));
    }
  };

  useEffect(() => {
    if (!isActive) return;
    void refreshKeyStatus();
    const onFocus = () => {
      void refreshKeyStatus();
    };
    window.addEventListener("focus", onFocus);
    return () => window.removeEventListener("focus", onFocus);
  }, [isActive]);

  const handleSubmit = async (event: FormEvent) => {
    event.preventDefault();
    if (loading) return;

    const trimmed = query.trim();
    if (!trimmed) {
      setError({
        code: "VALIDATION_ERROR",
        message: "Please enter an English word to look up.",
      });
      inputRef.current?.focus();
      return;
    }

    setLoading(true);
    setError(null);

    try {
      const data = await lookupWord(trimmed);
      setResult(data);
    } catch (err) {
      const parsed = parseIpcError(err);
      setError(parsed);
      if (parsed.code === "API_KEY_MISSING") {
        setKeyStatus({ configured: false, maskedPreview: null });
      }
    } finally {
      setLoading(false);
    }
  };

  const needsSetup = keyStatus !== null && !keyStatus.configured;
  const isSettingsRelatedError =
    error?.code === "API_KEY_MISSING" ||
    error?.code === "GEMINI_AUTH_ERROR" ||
    error?.code === "GEMINI_MODEL_UNAVAILABLE";

  return (
    <div className="flex min-h-0 flex-1 flex-col gap-3">
      {/* Search Bar */}
      <form onSubmit={(e) => void handleSubmit(e)} className="flex gap-2">
        <div className="relative flex flex-1 items-center">
          <Search className="pointer-events-none absolute left-3 h-4 w-4 text-zinc-400" />
          <input
            ref={inputRef}
            id="lexora-word-input"
            type="text"
            value={query}
            onChange={(e) => {
              setQuery(e.target.value);
              if (error?.code === "VALIDATION_ERROR") {
                setError(null);
              }
            }}
            placeholder="Type an English word and press Enter..."
            autoFocus
            disabled={loading}
            aria-label="English word to look up"
            className="w-full rounded-lg border border-zinc-300/90 bg-white py-2 pr-8 pl-9 text-sm text-zinc-900 shadow-2xs transition placeholder:text-zinc-400 focus:border-blue-500 focus:outline-none focus:ring-2 focus:ring-blue-500/20 disabled:opacity-60 dark:border-zinc-700 dark:bg-zinc-800/90 dark:text-zinc-100 dark:placeholder:text-zinc-500 dark:focus:border-blue-400"
          />
          {query && !loading && (
            <button
              type="button"
              onClick={() => {
                setQuery("");
                setError(null);
                inputRef.current?.focus();
              }}
              aria-label="Clear search input"
              className="absolute right-2 rounded p-0.5 text-zinc-400 hover:bg-zinc-100 hover:text-zinc-700 dark:hover:bg-zinc-700 dark:hover:text-zinc-200"
            >
              <X className="h-3.5 w-3.5" />
            </button>
          )}
        </div>

        <button
          type="submit"
          disabled={loading}
          className="inline-flex shrink-0 items-center justify-center gap-1.5 rounded-lg bg-blue-600 px-3.5 py-2 text-xs font-medium text-white shadow-2xs transition hover:bg-blue-700 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-blue-500/60 disabled:cursor-not-allowed disabled:opacity-60"
        >
          {loading ? (
            <>
              <Loader2 className="h-3.5 w-3.5 animate-spin" />
              <span>Looking up</span>
            </>
          ) : (
            <span>Lookup</span>
          )}
        </button>
      </form>

      {/* Scrollable Results / State Area */}
      <div className="min-h-0 flex-1 space-y-2.5 overflow-y-auto pr-0.5">
        {needsSetup && !error && (
          <div className="rounded-xl border border-amber-200/90 bg-amber-50/80 p-3.5 text-xs text-amber-950 dark:border-amber-900/60 dark:bg-amber-950/35 dark:text-amber-100">
            <div className="flex items-start gap-2.5">
              <KeyRound className="mt-0.5 h-4 w-4 shrink-0 text-amber-600 dark:text-amber-400" />
              <div className="space-y-2">
                <div>
                  <p className="font-semibold">Gemini API Key Required</p>
                  <p className="mt-0.5 leading-relaxed text-amber-900/90 dark:text-amber-200/90">
                    Create a free API key in Google AI Studio (no billing required), then
                    save it securely in Lexora Settings (stored in Windows Credential
                    Manager).
                  </p>
                </div>
                <div className="flex flex-wrap items-center gap-2">
                  <button
                    type="button"
                    onClick={() => void openMainWindow("settings")}
                    className="inline-flex items-center gap-1.5 rounded-md bg-amber-600 px-2.5 py-1.5 text-[11px] font-medium text-white transition hover:bg-amber-700"
                  >
                    <Settings className="h-3 w-3" />
                    <span>Open Settings</span>
                  </button>
                  <button
                    type="button"
                    onClick={() => void refreshKeyStatus()}
                    className="inline-flex items-center gap-1 rounded-md border border-amber-300 bg-white/80 px-2.5 py-1.5 text-[11px] font-medium text-amber-900 transition hover:bg-white dark:border-amber-800 dark:bg-amber-900/40 dark:text-amber-100"
                  >
                    <RefreshCw className="h-3 w-3" />
                    <span>Refresh</span>
                  </button>
                </div>
              </div>
            </div>
          </div>
        )}

        {error && (
          <div
            role="alert"
            className="rounded-xl border border-red-200 bg-red-50/90 p-3 text-xs text-red-800 dark:border-red-900/60 dark:bg-red-950/45 dark:text-red-200"
          >
            <div className="flex items-start gap-2">
              <AlertCircle className="mt-0.5 h-4 w-4 shrink-0 text-red-600 dark:text-red-400" />
              <div className="flex-1 space-y-2">
                <p className="leading-relaxed">{error.message}</p>
                {isSettingsRelatedError && (
                  <button
                    type="button"
                    onClick={() => void openMainWindow("settings")}
                    className="inline-flex items-center gap-1 rounded-md bg-red-600 px-2.5 py-1 text-[11px] font-medium text-white transition hover:bg-red-700"
                  >
                    <Settings className="h-3 w-3" />
                    <span>Open Settings</span>
                  </button>
                )}
              </div>
            </div>
          </div>
        )}

        {loading && (
          <div className="flex flex-col items-center justify-center rounded-xl border border-zinc-200/80 bg-zinc-50/80 py-8 text-center dark:border-zinc-800 dark:bg-zinc-800/40">
            <Loader2 className="h-5 w-5 animate-spin text-blue-600 dark:text-blue-400" />
            <p className="mt-2 text-xs font-medium text-zinc-700 dark:text-zinc-200">
              Looking up word with Gemini...
            </p>
            <p className="mt-0.5 text-[11px] text-zinc-500 dark:text-zinc-400">
              Preparing Marathi meaning and simple explanations
            </p>
          </div>
        )}

        {!loading && result && (
          <article className="space-y-2.5 rounded-xl border border-zinc-200/90 bg-zinc-50/75 p-3.5 dark:border-zinc-800 dark:bg-zinc-800/45">
            {/* Word Header */}
            <div className="flex items-start justify-between gap-2 border-b border-zinc-200/80 pb-2.5 dark:border-zinc-700/70">
              <div>
                <div className="flex flex-wrap items-baseline gap-2">
                  <h2 className="text-base font-semibold tracking-tight text-zinc-950 dark:text-zinc-50">
                    {result.word}
                  </h2>
                  {result.pronunciation && (
                    <span className="text-xs text-zinc-500 dark:text-zinc-400">
                      {result.pronunciation}
                    </span>
                  )}
                  <span className="rounded-full bg-blue-50 px-2 py-0.5 text-[11px] font-medium text-blue-700 ring-1 ring-blue-200/80 dark:bg-blue-950/60 dark:text-blue-300 dark:ring-blue-800/60">
                    {result.partOfSpeech}
                  </span>
                </div>
              </div>

              <CopyButton
                text={formatFullCopyText(result)}
                label="Copy All"
                title="Copy full word entry"
                compact
              />
            </div>

            {/* Marathi Meaning */}
            <div className="flex items-start justify-between gap-2 rounded-lg border border-zinc-200/70 bg-white px-3 py-2 dark:border-zinc-700/60 dark:bg-zinc-900/70">
              <div className="min-w-0">
                <p className="text-[10px] font-semibold uppercase tracking-wider text-zinc-400">
                  Marathi Meaning
                </p>
                <p className="font-devanagari mt-0.5 text-sm font-semibold leading-snug text-zinc-900 dark:text-zinc-100">
                  {result.marathiMeaning}
                </p>
              </div>
              <CopyButton
                text={result.marathiMeaning}
                title="Copy Marathi meaning"
                compact
              />
            </div>

            {/* Simple Marathi Explanation */}
            <div className="flex items-start justify-between gap-2 rounded-lg border border-zinc-200/70 bg-white px-3 py-2 dark:border-zinc-700/60 dark:bg-zinc-900/70">
              <div className="min-w-0">
                <p className="text-[10px] font-semibold uppercase tracking-wider text-zinc-400">
                  Simple Marathi Explanation
                </p>
                <p className="font-devanagari mt-0.5 text-xs leading-relaxed text-zinc-700 dark:text-zinc-200">
                  {result.marathiExplanation}
                </p>
              </div>
              <CopyButton
                text={result.marathiExplanation}
                title="Copy Marathi explanation"
                compact
              />
            </div>

            {/* Simple English Explanation */}
            <div className="flex items-start justify-between gap-2 rounded-lg border border-zinc-200/70 bg-white px-3 py-2 dark:border-zinc-700/60 dark:bg-zinc-900/70">
              <div className="min-w-0">
                <p className="text-[10px] font-semibold uppercase tracking-wider text-zinc-400">
                  Simple English Explanation
                </p>
                <p className="mt-0.5 text-xs leading-relaxed text-zinc-700 dark:text-zinc-200">
                  {result.englishExplanation}
                </p>
              </div>
              <CopyButton
                text={result.englishExplanation}
                title="Copy English explanation"
                compact
              />
            </div>

            {/* Example Sentence */}
            <div className="flex items-start justify-between gap-2 rounded-lg border border-zinc-200/70 bg-white px-3 py-2 dark:border-zinc-700/60 dark:bg-zinc-900/70">
              <div className="min-w-0">
                <p className="text-[10px] font-semibold uppercase tracking-wider text-zinc-400">
                  Example Sentence
                </p>
                <p className="mt-0.5 text-xs italic leading-relaxed text-zinc-700 dark:text-zinc-200">
                  “{result.exampleSentence}”
                </p>
              </div>
              <CopyButton
                text={result.exampleSentence}
                title="Copy example sentence"
                compact
              />
            </div>

            <div className="flex items-center justify-between pt-0.5 text-[10px] text-zinc-400 dark:text-zinc-500">
              <span>Model: {result.modelUsed}</span>
              <span>Free Tier</span>
            </div>
          </article>
        )}

        {!loading && !result && !needsSetup && !error && (
          <div className="rounded-xl border border-zinc-200/80 bg-zinc-50/80 p-3.5 text-xs leading-relaxed text-zinc-600 dark:border-zinc-800 dark:bg-zinc-800/40 dark:text-zinc-300">
            <div className="mb-1 flex items-center gap-1.5 font-medium text-zinc-800 dark:text-zinc-100">
              <Sparkles className="h-3.5 w-3.5 text-blue-600 dark:text-blue-400" />
              <span>Ready to Look Up Any English Word</span>
            </div>
            <p>
              Type a word above and press <kbd className="rounded border border-zinc-300 px-1 py-0.5 text-[10px] dark:border-zinc-600">Enter</kbd> to get its{" "}
              <span className="font-devanagari">मराठी</span> meaning, simple Marathi &
              English explanations, part of speech, and an example sentence.
            </p>
          </div>
        )}
      </div>
    </div>
  );
}
