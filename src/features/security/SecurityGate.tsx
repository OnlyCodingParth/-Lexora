import { type FormEvent, type ReactNode, useEffect, useState } from "react";
import { LockKeyhole, ShieldAlert, ShieldCheck } from "lucide-react";
import {
  getSecurityStatus,
  onSecurityLocked,
  parseIpcError,
  setupMasterPassword,
  unlockLexora,
} from "../../lib/tauri";
import type { SecurityStatus } from "../../types/ipc";

interface SecurityGateProps {
  onUnlocked: (status: SecurityStatus) => void;
}

export function SecurityGate({ onUnlocked }: SecurityGateProps) {
  const [status, setStatus] = useState<SecurityStatus | null>(null);
  const [password, setPassword] = useState("");
  const [confirmation, setConfirmation] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const refresh = async () => {
    try {
      setStatus(await getSecurityStatus());
    } catch (err) {
      setError(parseIpcError(err).message);
    }
  };

  useEffect(() => {
    void refresh();
    let unlisten: (() => void) | undefined;
    void onSecurityLocked(() => {
      setStatus((current) => (current ? { ...current, unlocked: false, secretAuthorized: false } : current));
      setPassword("");
      setConfirmation("");
    }).then((fn) => {
      unlisten = fn;
    });
    return () => unlisten?.();
  }, []);

  const submit = async (event: FormEvent) => {
    event.preventDefault();
    if (busy || !status) return;
    setBusy(true);
    setError(null);
    try {
      if (!status.configured) {
        await setupMasterPassword(password, confirmation);
      } else {
        await unlockLexora(password);
      }
      const unlocked = await getSecurityStatus();
      setPassword("");
      setConfirmation("");
      onUnlocked(unlocked);
    } catch (err) {
      setError(parseIpcError(err).message);
    } finally {
      setBusy(false);
    }
  };

  if (!status) {
    return (
      <SecurityShell>
        <p className="text-sm text-zinc-600 dark:text-zinc-300">Checking secure storage...</p>
        <button type="button" onClick={() => void refresh()} className="mt-4 rounded-lg bg-blue-600 px-4 py-2 text-sm text-white">
          Retry
        </button>
      </SecurityShell>
    );
  }

  if (!status.storageAvailable) {
    return (
      <SecurityShell>
        <ShieldAlert className="mx-auto h-8 w-8 text-amber-500" />
        <h1 className="mt-3 text-lg font-semibold">Secure storage unavailable</h1>
        <p className="mt-2 text-center text-sm text-zinc-600 dark:text-zinc-300">
          Lexora requires {status.storageRoot}. It will not use C: or D: as a fallback.
        </p>
        <p className="mt-2 text-center text-xs text-amber-700 dark:text-amber-300">{status.message}</p>
        <button type="button" onClick={() => void refresh()} className="mt-5 rounded-lg bg-blue-600 px-4 py-2 text-sm text-white">
          Check again
        </button>
      </SecurityShell>
    );
  }

  return (
    <SecurityShell>
      {status.configured ? (
        <LockKeyhole className="mx-auto h-8 w-8 text-blue-600 dark:text-blue-400" />
      ) : (
        <ShieldCheck className="mx-auto h-8 w-8 text-blue-600 dark:text-blue-400" />
      )}
      <h1 className="mt-3 text-lg font-semibold">
        {status.configured ? "Unlock Lexora" : "Create your master password"}
      </h1>
      <p className="mt-2 text-center text-sm text-zinc-600 dark:text-zinc-300">
        {status.configured
          ? "Lexora remains locked until you authenticate."
          : "This password protects the encrypted Lexora vault. It cannot be recovered or reset."}
      </p>

      <form onSubmit={(event) => void submit(event)} className="mt-5 w-full space-y-3">
        <input
          type="password"
          value={password}
          onChange={(event) => setPassword(event.target.value)}
          placeholder={status.configured ? "Master password" : "Master password (12+ characters)"}
          autoComplete="new-password"
          autoFocus
          className="w-full rounded-lg border border-zinc-300 bg-white px-3 py-2 text-sm outline-none focus:border-blue-500 focus:ring-2 focus:ring-blue-500/20 dark:border-zinc-700 dark:bg-zinc-800"
        />
        {!status.configured && (
          <input
            type="password"
            value={confirmation}
            onChange={(event) => setConfirmation(event.target.value)}
            placeholder="Confirm master password"
            autoComplete="new-password"
            className="w-full rounded-lg border border-zinc-300 bg-white px-3 py-2 text-sm outline-none focus:border-blue-500 focus:ring-2 focus:ring-blue-500/20 dark:border-zinc-700 dark:bg-zinc-800"
          />
        )}
        {error && <p role="alert" className="text-xs text-red-600 dark:text-red-400">{error}</p>}
        <button
          type="submit"
          disabled={busy || password.length === 0}
          className="w-full rounded-lg bg-blue-600 px-4 py-2 text-sm font-medium text-white hover:bg-blue-700 disabled:cursor-not-allowed disabled:opacity-50"
        >
          {busy ? "Verifying..." : status.configured ? "Unlock Lexora" : "Create encrypted vault"}
        </button>
      </form>
    </SecurityShell>
  );
}

function SecurityShell({ children }: { children: ReactNode }) {
  return (
    <main className="flex h-full min-h-screen items-center justify-center bg-zinc-100 p-6 text-zinc-900 dark:bg-zinc-950 dark:text-zinc-100">
      <section className="w-full max-w-sm rounded-2xl border border-zinc-200 bg-white/95 p-7 shadow-xl dark:border-zinc-800 dark:bg-zinc-900/95">
        {children}
      </section>
    </main>
  );
}
