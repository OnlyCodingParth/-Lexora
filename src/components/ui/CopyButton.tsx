import { useEffect, useRef, useState } from "react";
import { Check, Copy } from "lucide-react";
import { copyToClipboard } from "../../lib/tauri";

interface CopyButtonProps {
  text: string;
  label?: string;
  title?: string;
  compact?: boolean;
}

export function CopyButton({
  text,
  label,
  title = "Copy to clipboard",
  compact = false,
}: CopyButtonProps) {
  const [copied, setCopied] = useState(false);
  const timerRef = useRef<number | null>(null);

  useEffect(() => {
    return () => {
      if (timerRef.current !== null) {
        window.clearTimeout(timerRef.current);
      }
    };
  }, []);

  const handleCopy = async () => {
    try {
      await copyToClipboard(text);
      setCopied(true);
      if (timerRef.current !== null) {
        window.clearTimeout(timerRef.current);
      }
      timerRef.current = window.setTimeout(() => {
        setCopied(false);
      }, 1600);
    } catch {
      // Ignore clipboard failures cleanly without crashing UI
    }
  };

  return (
    <button
      type="button"
      onClick={() => void handleCopy()}
      title={copied ? "Copied!" : title}
      aria-label={copied ? "Copied!" : title}
      className={`inline-flex shrink-0 items-center gap-1 rounded-md border transition focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-blue-500/60 ${
        compact ? "px-1.5 py-1 text-[11px]" : "px-2 py-1 text-xs"
      } ${
        copied
          ? "border-emerald-300 bg-emerald-50 text-emerald-700 dark:border-emerald-800 dark:bg-emerald-950/60 dark:text-emerald-300"
          : "border-zinc-200 bg-white text-zinc-600 hover:bg-zinc-100 hover:text-zinc-900 dark:border-zinc-700 dark:bg-zinc-800/80 dark:text-zinc-300 dark:hover:bg-zinc-700 dark:hover:text-zinc-100"
      }`}
    >
      {copied ? (
        <Check className="h-3 w-3 text-emerald-600 dark:text-emerald-400" />
      ) : (
        <Copy className="h-3 w-3" />
      )}
      {label && <span>{copied ? "Copied" : label}</span>}
    </button>
  );
}
