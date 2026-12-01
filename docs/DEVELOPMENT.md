# Lexora — Development Guide

This guide covers how to open, run, build, debug, and maintain **Lexora** (`E:\My-Personal\Projects\Lexora`).

> **Current Project State:** Milestones 0, 1, and 2 are complete. The Tauri 2 desktop shell, system tray, single-instance lock, Windows autostart, global shortcuts (`Ctrl+Alt+D/M/E` + panel `Esc`), Windows Credential Manager API key management, and Gemini-powered English Word Lookup are implemented and build/unit-test verified. SQLite cache/history, `My-Vocabulary.md`, and microphone voice translation are pending Milestones 3–5.

---

## 1. Opening & Navigating the Project

Open `E:\My-Personal\Projects\Lexora` in your IDE/editor or PowerShell terminal:

```powershell
Set-Location E:\My-Personal\Projects\Lexora
```

Key directories (see [ARCHITECTURE.md](ARCHITECTURE.md) for the complete layout):
- `docs/` — Architecture, setup, development, and roadmap documentation.
- `src/` — React 19 + TypeScript (`strict: true`) + Tailwind CSS v4 frontend (`components/ui/`, `features/lookup/`, `features/panel/`, `features/main/`, `features/settings/`, `lib/`, `types/`).
- `src-tauri/` — Rust backend (`src/app/`, `src/commands/`, `src/gemini/`, `src/security/`, `src/state.rs`, `src/error.rs`), Tauri 2 configuration, least-privilege capabilities, and app/tray icons.

---

## 2. Essential Terminal Commands

> **PATH Note:** If `rustc` or `cargo` are not recognized in an already-open IDE terminal after installing Rust, prepend Cargo's bin directory for that session:
> ```powershell
> $env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
> ```

### Verified Active Commands
- **Install frontend dependencies:**
  ```powershell
  pnpm install
  ```
- **Approve `esbuild` postinstall script (already configured in `pnpm-workspace.yaml`):**
  ```powershell
  pnpm approve-builds -y esbuild
  ```
- **Frontend type check:**
  ```powershell
  pnpm typecheck
  ```
- **Frontend production bundle (runs `tsc --noEmit && vite build`):**
  ```powershell
  pnpm build
  ```
- **Rust compilation check & clippy lint check:**
  ```powershell
  cargo check --offline --manifest-path src-tauri/Cargo.toml
  cargo clippy --offline --manifest-path src-tauri/Cargo.toml -- -D warnings
  ```
- **Rust unit tests (18 tests passing):**
  ```powershell
  cargo test --offline --manifest-path src-tauri/Cargo.toml
  ```
- **Build debug Windows desktop binary (without installer bundle):**
  ```powershell
  pnpm exec tauri build --debug --no-bundle
  ```
- **Run Tauri desktop app in dev mode (interactive desktop session):**
  ```powershell
  pnpm tauri dev
  ```
- **Package Windows installer (Milestone 7 release packaging):**
  ```powershell
  pnpm tauri build
  ```

---

## 3. Development Server & Live Desktop Mode

In Tauri 2, development runs two coordinated processes:
1. **Vite dev server** (`http://localhost:1420`) serving the React + TypeScript frontend with hot module replacement (HMR).
2. **Rust / Tauri binary** compiling `src-tauri/` and opening the WebView2 desktop windows (`panel` and `main`).

Because Lexora starts quietly in the Windows system tray (`visible: false` on both windows at startup) and uses global shortcuts, always test tray icons, shortcuts, and window placement via `pnpm tauri dev` (or by launching `src-tauri/target/debug/lexora.exe` directly), never in a standalone browser tab. Look under the Windows 11 taskbar overflow chevron (`^`) if the Lexora tray icon is not yet pinned.

---

## 4. Build & Packaging Commands

- **Verify TypeScript & Vite build:** Run `pnpm typecheck` and `pnpm build` (produces `dist/`, including locally bundled `@fontsource/noto-sans-devanagari` `.woff`/`.woff2` assets).
- **Verify Rust backend:** Run `cargo check --manifest-path src-tauri/Cargo.toml`, `cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings`, and `cargo test --manifest-path src-tauri/Cargo.toml`.
- **Debug Desktop Executable:** `pnpm exec tauri build --debug --no-bundle` outputs `src-tauri/target/debug/lexora.exe`.
- **Package Windows Installer (Milestone 7):** `pnpm tauri build` compiles release binaries and generates NSIS/MSI installers under `src-tauri/target/release/bundle/`.

---

## 5. Debugging Procedures

- **Frontend / WebView2 DevTools:** In `tauri dev` mode, press `F12` or `Ctrl + Shift + I` inside a focused Lexora window (or right-click → Inspect) to inspect DOM, React state, Tailwind styles, and console messages.
- **Rust Backend Logs:** Observe standard output/error in the terminal running `pnpm tauri dev`. Never log API keys, audio buffers, or sensitive request payloads.
- **Tauri Capability / Permission Errors:** If an IPC command or plugin call is rejected with a permission error, inspect `src-tauri/capabilities/panel.json` and `src-tauri/capabilities/main.json` to confirm least-privilege capability grants.
- **Shortcut / Tray Inspection:** On Windows 11, hidden tray icons appear under the taskbar overflow chevron (`^`) unless pinned in Windows Taskbar settings.

---

## 6. Dependency Management

- **Frontend packages (`package.json`):** Use `pnpm add <pkg>` / `pnpm add -D <pkg>` (and `pnpm remove <pkg>`). Keep dependencies minimal; avoid external font CDNs by bundling `@fontsource/noto-sans-devanagari`.
- **Rust crates (`src-tauri/Cargo.toml`):** Add crates explicitly in `src-tauri/Cargo.toml` with minimal feature flags (e.g., `reqwest` with `native-tls` on Windows, `keyring` with `windows-native`, `rusqlite` with `bundled` in Milestone 3). Run `cargo check` after any change.
- **Do not introduce** Python, Docker, background web servers, or unapproved third-party services.

---

## 7. Common Errors & Solutions

| Symptom / Error | Likely Cause | Resolution |
|---|---|---|
| `rustc` / `cargo` not recognized | Rust is not installed or `%USERPROFILE%\.cargo\bin` is not in `PATH`. | Install Rust via `winget install Rustlang.Rustup` and open a fresh terminal (see [SETUP.md](SETUP.md)). |
| MSVC linker error (`link.exe` not found) | Visual Studio C++ Build Tools workload missing or incomplete. | Verify "Desktop development with C++" is installed in Visual Studio Installer. |
| `pnpm tauri dev` fails to bind or open WebView2 | Stale Vite port or locked `target/` binary from an open tray instance. | Quit any running Lexora tray icon first, then rerun `pnpm tauri dev`. |
| Global shortcut fails to register | Another Windows application already registered `Ctrl+Alt+D/M/E`. | Close the conflicting app or verify Lexora's `WH_KEYBOARD_LL` fallback status in Settings → Global Shortcuts. |
| `No Gemini API key is configured` | API key has not been saved in Windows Credential Manager yet. | Open Lexora Settings, paste your free Google AI Studio key, click **Save Key**, then **Test Connection**. |
| `HTTP 401` / `403` / invalid key | API key revoked, mistyped, or restricted in Google AI Studio. | Re-copy the key in Google AI Studio (`aistudio.google.com/apikey`), save it in Settings, and click **Test Connection**. |
| `HTTP 429` rate limit / quota exceeded | Free-tier RPM, TPM, or RPD quota reached for the project. | Wait a minute (or until daily reset) and retry, or switch to another verified free-tier model (`gemini-3.5-flash-lite`) in Settings. |
| `HTTP 503` service unavailable / timeout | Temporary Gemini backend capacity issue or unstable internet connection. | Wait briefly and retry the lookup; Lexora never fabricates fallback dictionary results. |
