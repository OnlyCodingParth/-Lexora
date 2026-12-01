# Lexora — Architecture Specification

## 1. Architectural Overview

Lexora is a local-first Windows 11 desktop utility built on **Tauri 2**, pairing a **React + TypeScript + Tailwind CSS** UI layer with a **Rust** native backend.

The architecture enforces a strict **security and responsibility boundary**:

- **Rust Backend (`src-tauri/`)** owns all privileged operations: Windows Credential Manager access, Google Gemini HTTPS requests, endpoint validation, SQLite persistence, Markdown vocabulary updates, global shortcuts, system tray lifecycle, window placement, and in-memory microphone capture.
- **TypeScript / React Frontend (`src/`)** owns presentation, keyboard accessibility, Fluent/Windows 11 styling, light/dark themes, and interactive user state, communicating with Rust exclusively through typed Tauri IPC commands and events.

```text
+-------------------------------------------------------------------+
|                      Windows 11 Desktop Shell                     |
|  System Tray (Lookup / Vocabulary / History / Settings / Quit)    |
|  Global Shortcuts (Ctrl+Alt+D, Ctrl+Alt+M, Ctrl+Alt+E, Esc)       |
|  Single Instance Lock  |  Autostart Registry                      |
+---------------------------------+---------------------------------+
                                  |
         +------------------------+------------------------+
         |                                                 |
         v                                                 v
+-------------------------+                     +-------------------------+
|   Floating Panel Window |                     |   Main Utility Window   |
|   label: "panel"        |                     |   label: "main"         |
|   Frameless, AlwaysOnTop|                     |   Vocabulary, History,  |
|   Top-centre of cursor  |                     |   Settings (Hide->Tray) |
|   monitor, no taskbar   |                     |                         |
+------------+------------+                     +------------+------------+
             |                                               |
             +----------------------+------------------------+
                                    | Typed Tauri IPC (invoke / events)
                                    v
+-------------------------------------------------------------------+
|                        Rust Core (`src-tauri`)                    |
|                                                                   |
|  commands/   -> lookup, translate, history, settings              |
|  gemini/     -> reqwest HTTPS client, endpoint check, prompts     |
|  security/   -> keyring (Windows Credential Manager, key hidden)  |
|  storage/    -> rusqlite (AppData DB) + My-Vocabulary.md append   |
|  audio/      -> cpal/WASAPI in-memory capture + WAV (<= 60s)      |
+--------+---------------------+---------------------+--------------+
         |                     |                     |
         v                     v                     v
+----------------+   +--------------------+   +---------------------+
| Windows        |   | Local User Files   |   | Google Gemini API   |
| Credential Mgr |   | - AppData SQLite   |   | HTTPS only          |
| (API Key)      |   | - Documents\Marathi|   | generativelanguage. |
|                |   |   Assistant\       |   | googleapis.com      |
|                |   |   My-Vocabulary.md |   |                     |
+----------------+   +--------------------+   +---------------------+
```

---

## 2. Key Design Decisions

### 2.1 Dual-Window Strategy (`panel` + `main`)
Both windows load from the same built Vite + React bundle and branch on the Tauri window label (`getCurrentWebviewWindow().label`):
- **`panel` window:** Frameless (`decorations: false`), transparent (`transparent: true`), `alwaysOnTop: true`, `skipTaskbar: true`, hidden at startup. Before showing, Rust queries the mouse cursor coordinates and `available_monitors()`, identifies the target monitor, applies DPI-aware positioning near its **top-centre**, shows the window, and focuses the input.
- **`main` window:** Standard utility window for **Vocabulary**, **History**, and **Settings**. Starts hidden when launched to tray; intercepts `CloseRequested` to `hide()` rather than terminating the process.

**Why dual-window instead of morphing a single window:** Switching `decorations`, `skipTaskbar`, and `alwaysOnTop` dynamically on Windows WebView2 causes taskbar flashes, window chrome flicker, and focus glitches. Separate window definitions keep the floating overlay instant and clean.

### 2.2 In-Memory Rust Audio Capture (`cpal` + `hound`)
Voice translation captures microphone audio directly in Rust via WASAPI (`cpal`) into an in-memory buffer encoded as mono 16 kHz 16-bit PCM WAV (`hound`), rather than `navigator.mediaDevices.getUserMedia` inside WebView2:
- **Deterministic Hardware Release:** Dropping the `cpal::Stream` guarantees Windows immediately deactivates the microphone when recording stops, hits the 60-second ceiling, or cancels via `Esc`.
- **No Disk or IPC Audio Exposure:** Raw audio bytes stay in Rust memory, are transmitted over HTTPS to Gemini, and are dropped immediately after the request completes.
- **No WebView2 Permission Friction:** Avoids hidden-window `getUserMedia` restrictions and browser codec variance (WebM/Opus vs. WAV).
- **Compact Payloads:** 60 seconds of 16 kHz mono PCM16 WAV is ~1.92 MB, minimizing upload latency and Gemini audio token consumption.

### 2.3 Edit-Preserving Vocabulary Storage
`Documents\Marathi Assistant\My-Vocabulary.md` is user-owned:
- On startup or first lookup, Rust ensures the parent folder and file exist (creating a clean Markdown header if missing).
- Before saving a word, Rust scans existing entry headings/normalized terms case-insensitively to prevent duplicates.
- New words are **appended only** to the end of the file (ensuring newline boundaries) using safe file I/O. Existing entries, ordering, and manual user notes are never rewritten or overwritten.

### 2.4 SQLite Storage Outside the Repository
SQLite database files (`lexora.db`) live in the OS-assigned local application data directory (`app.path().app_local_data_dir()` -> `%LOCALAPPDATA%\com.lexora.app\` or equivalent) with `rusqlite` (`bundled` feature, WAL mode enabled):
- `lookup_cache`: Caches normalized English word lookups so repeat queries work offline/instantly and preserve free-tier quota.
- `translation_history`: Stores recent word lookups and speech translations (transcript/summary metadata, direction, timestamp) — never raw audio.
- `settings`: Non-secret user preferences (selected Gemini model ID, theme, autostart preference, recording mode hints).

### 2.5 API Key Security & Gemini Integration
- API keys are stored solely in **Windows Credential Manager** via `keyring` (`3.6.3`, `windows-native` feature; `service: "Lexora"`, `account: "gemini_api_key"`).
- Rust commands expose `get_api_key_status` (boolean + masked metadata such as `AIza••••3456` only), `save_api_key`, `delete_api_key`, and `test_gemini_connection`. `read_api_key` stays crate-private in Rust; no IPC command ever returns the raw secret to JavaScript.
- `gemini/client.rs` validates every outbound URL (`https://generativelanguage.googleapis.com/v1beta/models/...` with no query params, custom ports, or URL credentials) and authenticates strictly via the `x-goog-api-key` header.
- Lookup calls `POST /v1beta/models/{model}:generateContent` with `generationConfig.responseMimeType = "application/json"` and `responseJsonSchema`, validating all six required fields (English headword, part of speech, Marathi meaning, simple Marathi explanation, simple English explanation, English example sentence) plus optional pronunciation before returning to the UI.
- **Free-Tier Policy (Verified `2026-12-01` against `ai.google.dev/gemini-api/docs/models` & `pricing`):**
  - Default model: `gemini-4-hydrogen` (Gemini 4 Hydrogen — Stable, Free of charge on Free Tier, 1M context, structured output supported).
  - Selectable Free-Tier alternatives: `gemini-3.8-flash` and `gemini-3.5-flash-lite` (replacement for deprecated `gemini-2.5-flash` as of Dec 1, 2026).
  - Paid-only models (`gemini-4-carbon`, `gemini-4-argon`, `gemini-4-neon`) are excluded. Free-tier usage is subject to per-project RPM/TPM/RPD rate limits and Google's free-tier data policy; Lexora never silently switches to paid models.

---

## 3. Proposed Folder Structure

```text
Lexora/
├── AGENTS.md                       # Permanent engineering rules & AI workflow contract
├── README.md                       # Overview, prerequisites, setup & usage
├── .gitignore                      # Excludes build outputs, secrets, DBs, personal data
├── package.json                    # Frontend dependencies & scripts (dev, build, typecheck, tauri)
├── pnpm-workspace.yaml             # pnpm v12 build-script allowlist (esbuild)
├── tsconfig.json                   # Strict TypeScript compiler configuration
├── vite.config.ts                  # Vite bundler configuration for Tauri 2
├── index.html                      # HTML shell for Tauri webviews
├── docs/
│   ├── ARCHITECTURE.md             # This specification
│   ├── DEVELOPMENT.md              # Running, building, debugging & troubleshooting guide
│   ├── ROADMAP.md                  # Milestones 0–7 execution and verification plan
│   └── SETUP.md                    # Prerequisites & Windows environment setup guide
├── src/                            # React + TypeScript frontend
│   ├── main.tsx                    # React mount point
│   ├── App.tsx                     # Window-label router ("panel" vs "main")
│   ├── styles/
│   │   └── globals.css             # Tailwind CSS v4, Fluent tokens, light/dark themes, bundled Devanagari font
│   ├── components/
│   │   └── ui/
│   │       └── CopyButton.tsx      # Clipboard copy button backed by Rust clipboard plugin
│   ├── features/
│   │   ├── panel/                  # Floating quick-panel shell (Lookup & Voice mode views)
│   │   ├── main/                   # Main utility window shell (Vocabulary, History, Settings)
│   │   ├── lookup/                 # English word lookup view, validation & result cards
│   │   ├── voice/                  # (Milestones 4–5) Live recording meter & voice translation view
│   │   ├── vocabulary/             # (Milestone 3) Personal dictionary browser
│   │   ├── history/                # (Milestone 3) Searchable lookup & translation history view
│   │   └── settings/               # API key management & free-tier Gemini model settings
│   ├── lib/
│   │   ├── tauri.ts                # Typed wrappers around invoke(), events & autostart
│   │   └── useTheme.ts             # System/Light/Dark theme synchronization
│   └── types/
│       └── ipc.ts                  # Shared TypeScript interfaces matching Rust DTOs
└── src-tauri/                      # Rust + Tauri 2 native backend
    ├── Cargo.toml                  # Rust crate dependencies
    ├── Cargo.lock                  # Reproducible dependency lockfile
    ├── tauri.conf.json             # Tauri 2 app config, windows, bundle & strict CSP
    ├── build.rs                    # Tauri build script
    ├── capabilities/
    │   ├── panel.json              # Least-privilege permissions for floating panel
    │   └── main.json               # Least-privilege permissions for main utility window
    ├── icons/                      # Windows .ico and tray icon assets
    └── src/
        ├── main.rs                 # Binary entry point (delegates to lib::run)
        ├── lib.rs                  # Tauri Builder, plugin wiring & managed state
        ├── state.rs                # Shared AppState & IPC snapshot DTOs
        ├── error.rs                # Unified AppError enum & safe IPC error responses
        ├── app/
        │   ├── mod.rs
        │   ├── tray.rs             # System tray icon & menu actions
        │   ├── windows.rs          # Window lifecycle & active-monitor top-centre placement
        │   └── shortcuts.rs        # Global shortcut handlers & hold-to-talk state machine
        ├── commands/
        │   └── mod.rs              # Tauri command handlers (shell, keyring, Gemini, clipboard)
        ├── gemini/                 # reqwest HTTPS client, free-tier model catalog & structured prompts
        ├── security/               # Windows Credential Manager keyring wrapper (Rust-only secret read)
        ├── storage/                # (Milestone 3) Windows AppData SQLite & My-Vocabulary.md
        └── audio/                  # (Milestone 4+) WASAPI/cpal in-memory capture & WAV encoding
```

---

## 4. Planned Dependencies & Rationale

### Rust Crates (`src-tauri/Cargo.toml`)
| Crate | Purpose | Milestone |
|---|---|---|
| `tauri` (v2, `tray-icon` feature) | Desktop runtime, IPC, system tray, multi-window management | 1 |
| `tauri-plugin-single-instance` | Enforces single running instance; focuses existing app on relaunch | 1 |
| `tauri-plugin-global-shortcut` | Registers `Ctrl+Alt+D/M/E` via Windows `RegisterHotKey` | 1 |
| `windows-sys` (`0.61`, Windows-only) | Low-level `WH_KEYBOARD_LL` fallback listener when another app already claims a shortcut (`ERROR_HOTKEY_ALREADY_REGISTERED`) | 1 |
| `tauri-plugin-autostart` | Manages Windows startup launch | 1 |
| `tauri-plugin-clipboard-manager` | Reliable clipboard write for Copy actions | 1–2 |
| `window-vibrancy` | Native Windows 11 Mica/Acrylic surface styling (with solid fallback) | 1 / 6 |
| `serde` & `serde_json` | Strongly typed IPC DTOs and Gemini JSON payloads | 1–2 |
| `thiserror` | Clean, typed error definitions mapped safely to frontend codes | 1–2 |
| `reqwest` (`0.13`, `native-tls`, `json`, `system-proxy`) | HTTPS client for Gemini API using Windows SChannel TLS without OpenSSL/NASM | 2 |
| `tokio` | Async runtime / timers (60s recording cap, async HTTP) | 2 / 4 |
| `url` | Strict URL parsing and host/HTTPS validation before outbound requests | 2 |
| `keyring` (`windows-native` feature) | Reads/writes Gemini API key securely in Windows Credential Manager | 2 |
| `base64` | Encodes in-memory WAV audio bytes for Gemini `inlineData` requests | 4 |
| `rusqlite` (`bundled` feature) | Embedded SQLite engine with zero external DLL dependencies | 3 |
| `chrono` | ISO-8601 timestamps for history and vocabulary date formatting | 3 |
| `cpal` | Cross-platform audio input via Windows WASAPI | 4 |
| `hound` | In-memory PCM WAV encoding | 4 |

### Frontend Packages (`package.json`)
| Package | Purpose | Milestone |
|---|---|---|
| `react`, `react-dom` | UI component framework | 1 |
| `typescript`, `vite`, `@vitejs/plugin-react` | Strict static typing & fast bundling | 1 |
| `@tauri-apps/api`, `@tauri-apps/plugin-*` | Typed IPC and plugin bindings | 1 |
| `tailwindcss` | Utility-first styling tailored to Windows 11 Fluent tokens | 1 |
| `lucide-react` | Clean, restrained vector icons (optional, lightweight tree-shaken) | 1 |
| `@fontsource/noto-sans-devanagari` | Local bundled Devanagari font so Marathi text renders offline | 1 |

---

## 5. Technical Risks & Mitigations

| Risk Area | Specific Risk | Mitigation Strategy |
|---|---|---|
| **Local Toolchain** | Observed during Milestone 0 inspection: `rustc`/`cargo` are not installed on this machine (Node 24, pnpm, Git, WebView2, and VS BuildTools MSVC are present). | Install Rust via `rustup` (`x86_64-pc-windows-msvc`) before starting Milestone 1 builds. |
| **Global Shortcuts & Hold-to-Talk** | Windows `RegisterHotKey` is exclusive per key combination (e.g., `Ctrl+Alt+M` may already be claimed by a GPU overlay or system utility, returning error `1409`) and emits repeated `Pressed` / polling-based `Released` events. | Track hold-to-talk state per voice mode (`compute_voice_transition`), ignore same-mode repeats, and automatically activate a Win32 `WH_KEYBOARD_LL` fallback hook (dispatched off-thread to Tauri's main thread) whenever `RegisterHotKey` fails with `AlreadyRegistered`, while surfacing fallback status in Settings. |
| **Multi-Monitor DPI Positioning** | Positioning the floating panel near the top-centre of the cursor's monitor can misalign on mixed-DPI displays (e.g., 150% laptop + 100% external screen). | Match cursor physical coordinates against `available_monitors()` physical bounds, compute centred X and top-offset Y within the monitor's work area, and clamp inside screen bounds. |
| **Windows 11 Vibrancy / Acrylic** | `window-vibrancy` effects can fail on older builds, RDP sessions, or specific GPU drivers, or lag during window resize. | Treat vibrancy as progressive enhancement: catch unsupported errors gracefully and fall back to tinted semi-opaque Fluent CSS surfaces; keep the panel fixed-width. |
| **Microphone Hardware & Privacy** | WASAPI devices frequently force 48 kHz stereo rather than 16 kHz mono; a stuck recording state could leave the mic active. | Resample/downmix in Rust to 16 kHz mono WAV in memory; wrap the `cpal::Stream` in a guarded state dropped automatically on stop, `Esc`, window hide, error, or a 60s watchdog timer. |
| **Gemini Free-Tier Volatility** | Model IDs deprecate (`gemini-2.5-flash` routed to `gemini-3.5-flash-lite` as of Dec 2026) and free-tier RPM/TPM/RPD limits vary by project and model. | Verify current free-tier models against `ai.google.dev` in Milestone 2; store model ID in Settings; handle `429` (quota), `401/403` (auth), `404` (model), and `503` (capacity) explicitly without silently switching to paid services. |
| **Vocabulary File Edits** | Users manually edit `My-Vocabulary.md`; regenerating the file would destroy notes or formatting. | Never rewrite the file when adding words: scan existing normalized word entries to avoid duplicates, then append only the new entry block. |
| **Tray & Window Focus** | Opening a floating panel from a global shortcut can fail to focus the search box on Windows due to foreground-lock rules, or `Esc` could swallow keys globally if registered system-wide. | Use `Esc` as a window-local key handler (and register/unregister dynamically only while the panel is visible if needed) so `Esc` never breaks other Windows apps; test `set_focus()` behavior on Windows 11. |
