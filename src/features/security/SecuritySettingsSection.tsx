import { type FormEvent, useEffect, useState } from "react";
import { LockKeyhole, Save, ShieldCheck } from "lucide-react";
import {
  changeMasterPassword,
  getSecurityStatus,
  lockLexora,
  parseIpcError,
  setInactivityTimeout,
} from "../../lib/tauri";

export function SecuritySettingsSection() {
  const [timeout, setTimeoutValue] = useState(90);
  const [currentPassword, setCurrentPassword] = useState("");
  const [newPassword, setNewPassword] = useState("");
  const [confirmation, setConfirmation] = useState("");
  const [message, setMessage] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    void getSecurityStatus().then((status) => setTimeoutValue(status.timeoutSeconds));
  }, []);

  const saveTimeout = async () => {
    setMessage(null);
    setError(null);
    try {
      const saved = await setInactivityTimeout(timeout);
      setTimeoutValue(saved);
      setMessage(`Automatic locking is set to ${saved} seconds.`);
    } catch (err) {
      setError(parseIpcError(err).message);
    }
  };

  const changePassword = async (event: FormEvent) => {
    event.preventDefault();
    if (busy) return;
    setBusy(true);
    setMessage(null);
    setError(null);
    try {
      await changeMasterPassword(currentPassword, newPassword, confirmation);
      setCurrentPassword("");
      setNewPassword("");
      setConfirmation("");
      setMessage("Master password changed. Existing encrypted keys were preserved.");
    } catch (err) {
      setError(parseIpcError(err).message);
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="space-y-4">
      <div className="rounded-xl border border-zinc-200/80 bg-white p-4 shadow-2xs dark:border-zinc-800 dark:bg-zinc-900">
        <div className="flex items-start gap-3">
          <ShieldCheck className="mt-0.5 h-4 w-4 text-blue-600 dark:text-blue-400" />
          <div>
            <h3 className="text-sm font-medium">Vault security</h3>
            <p className="text-xs text-zinc-500 dark:text-zinc-400">
              All vault keys remain in Rust and are evicted when Lexora locks.
            </p>
          </div>
        </div>
        <div className="mt-4 flex items-end gap-2">
          <label className="flex-1 text-xs text-zinc-600 dark:text-zinc-300">
            Auto-lock timeout (seconds)
            <input
              type="number"
              min={30}
              max={3600}
              value={timeout}
              onChange={(event) => setTimeoutValue(Number(event.target.value))}
              className="mt-1 w-full rounded-lg border border-zinc-300 bg-white px-2.5 py-2 text-sm dark:border-zinc-700 dark:bg-zinc-800"
            />
          </label>
          <button type="button" onClick={() => void saveTimeout()} className="inline-flex items-center gap-1.5 rounded-lg bg-blue-600 px-3 py-2 text-xs font-medium text-white">
            <Save className="h-3.5 w-3.5" /> Save
          </button>
        </div>
        <button type="button" onClick={() => void lockLexora()} className="mt-3 inline-flex items-center gap-1.5 rounded-lg border border-zinc-200 px-3 py-2 text-xs font-medium dark:border-zinc-700">
          <LockKeyhole className="h-3.5 w-3.5" /> Lock Lexora now
        </button>
      </div>

      <form onSubmit={(event) => void changePassword(event)} className="rounded-xl border border-zinc-200/80 bg-white p-4 shadow-2xs dark:border-zinc-800 dark:bg-zinc-900">
        <h3 className="text-sm font-medium">Change master password</h3>
        <p className="mt-1 text-xs text-zinc-500 dark:text-zinc-400">
          The current password is required. There is no password-reset or recovery-key mechanism.
        </p>
        <div className="mt-3 space-y-2">
          <input type="password" value={currentPassword} onChange={(event) => setCurrentPassword(event.target.value)} placeholder="Current password" autoComplete="current-password" className="w-full rounded-lg border border-zinc-300 bg-white px-3 py-2 text-xs dark:border-zinc-700 dark:bg-zinc-800" />
          <input type="password" value={newPassword} onChange={(event) => setNewPassword(event.target.value)} placeholder="New password (12+ characters)" autoComplete="new-password" className="w-full rounded-lg border border-zinc-300 bg-white px-3 py-2 text-xs dark:border-zinc-700 dark:bg-zinc-800" />
          <input type="password" value={confirmation} onChange={(event) => setConfirmation(event.target.value)} placeholder="Confirm new password" autoComplete="new-password" className="w-full rounded-lg border border-zinc-300 bg-white px-3 py-2 text-xs dark:border-zinc-700 dark:bg-zinc-800" />
        </div>
        <button type="submit" disabled={busy || !currentPassword || !newPassword} className="mt-3 rounded-lg bg-blue-600 px-3 py-2 text-xs font-medium text-white disabled:opacity-50">
          {busy ? "Changing..." : "Change password"}
        </button>
        {(message || error) && <p className={`mt-2 text-xs ${error ? "text-red-600" : "text-emerald-600"}`}>{error ?? message}</p>}
      </form>
    </div>
  );
}
