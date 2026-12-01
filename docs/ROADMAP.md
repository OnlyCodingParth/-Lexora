# Lexora — Development Roadmap (Milestones 0–7)

Each milestone must satisfy the Final Quality Gate in [AGENTS.md](../AGENTS.md) before the next milestone begins.

---

## Milestone 0: Project Initialization & Architecture *(Completed)*
- **Scope:** Inspect workspace and local toolchain; define system architecture, folder structure, dependencies, security boundaries, risk mitigations, and milestone plan; author `README.md`, `AGENTS.md`, `docs/ARCHITECTURE.md`, `docs/ROADMAP.md`, `docs/SETUP.md`, `docs/DEVELOPMENT.md`, and `.gitignore`.
- **Verification:** Directory inspection confirmed empty workspace; toolchain check verified Git, Node.js, pnpm, WebView2, and MSVC BuildTools (with Rust/cargo identified as a prerequisite to install before Milestone 1).

---

## Milestone 1: Desktop Shell, Tray, Background Operation & Shortcuts *(Completed & Verified)*
- **Prerequisites Completed:** Installed Rust via `winget install --id Rustlang.Rustup` (`rustup 1.29.3`, `rustc 1.100.1`, `cargo 1.100.1`, `stable-x86_64-pc-windows-msvc`).
- **Implemented:**
  - Scaffolded Tauri 2 (`2.13.0`) + React (`19.3.1`) + TypeScript (`5.9.3`, `strict: true`) + Tailwind CSS (`4.3.5`) + Vite (`7.3.8`) with bundled `@fontsource/noto-sans-devanagari` (`5.3.0`) and Light/Dark/System theme support.
  - Configured `tauri-plugin-single-instance` (`2.5.5`, registered first), `tauri-plugin-autostart` (`2.7.0`), `tauri-plugin-global-shortcut` (`2.4.1`), and `window-vibrancy` (`0.8.1`).
  - Built system tray icon and menu (**Lookup Word**, **Marathi → English**, **English → Marathi**, **Vocabulary**, **History**, **Settings**, **Quit Lexora**) plus tray left-click Lookup launch.
  - Implemented dual windows (`panel` + `main`) with close-to-tray interception and DPI-aware active-monitor top-centre placement (`src-tauri/src/app/windows.rs`).
  - Registered global shortcuts (`Ctrl+Alt+D`, `Ctrl+Alt+M`, `Ctrl+Alt+E`) with per-mode hold-to-talk transition handling, a Windows `WH_KEYBOARD_LL` fallback hook when another app already holds `RegisterHotKey` (`ERROR_HOTKEY_ALREADY_REGISTERED` 1409, observed for `Ctrl+Alt+M`), panel-scoped `Esc` dismissal, live shortcut registration/fallback status, and Windows autostart toggle in Settings.
- **Verification:** Manually verified by user (`Ctrl+Alt+D`, `Ctrl+Alt+M`, `Ctrl+Alt+E`, `Esc`, tray/background operation) and automated checks passed.

---

## Milestone 2: English Word Lookup with Gemini *(Completed — Automated Checks Passed; Live API Key Test Pending User Key)*
- **Verified Official Gemini API Details (`2026-12-01` via `ai.google.dev`):**
  - Endpoint: `POST https://generativelanguage.googleapis.com/v1beta/models/{model}:generateContent` and `GET /v1beta/models/{model}` with `x-goog-api-key` header and `generationConfig.responseMimeType = "application/json"` + `responseJsonSchema`.
  - Verified free-tier models selected: `gemini-4-hydrogen` (default), `gemini-3.8-flash`, `gemini-3.5-flash-lite` (all Stable and Free of charge on Free Tier; paid-only models like `gemini-4-carbon`/`argon`/`neon` excluded).
- **Implemented:**
  - `src-tauri/src/security/keyring.rs`: Windows Credential Manager integration via `keyring` (`3.6.3`, `windows-native`), exposing only `get_api_key_status` (masked preview), `save_api_key`, and `delete_api_key` to IPC while keeping `read_api_key` crate-private in Rust.
  - `src-tauri/src/gemini/{client,models,prompts}.rs`: `reqwest` (`0.13.5`, `native-tls`) HTTPS client with strict `https://generativelanguage.googleapis.com/v1beta/models/` validation, structured JSON schema, response validation across all 6 required fields + optional pronunciation, and explicit mapping for `400`, `401/403`, `404`, `429`, `503`, timeouts, and network/invalid-response errors.
  - `src-tauri/src/commands/mod.rs`: `lookup_word`, `test_gemini_connection`, `get_gemini_config`, `set_gemini_model`, `copy_to_clipboard` (`tauri-plugin-clipboard-manager` `2.5.0`).
  - `src/features/lookup/LookupView.tsx`, `src/components/ui/CopyButton.tsx`, `src/features/settings/GeminiSettingsSection.tsx`: Windows 11 Lookup UI (Enter to search, empty-input validation, missing-key onboarding, loading & error banners, structured Marathi + English cards, individual and Copy All buttons) and Settings API key/model management.
- **Verification:** `pnpm typecheck`, `pnpm build`, `cargo clippy --offline -- -D warnings`, `cargo test --offline` (18 unit tests passed), and `pnpm exec tauri build --debug --no-bundle` passed. *Live end-to-end lookup and Credential Manager round-trip require user's API key in the running desktop app.*

---

## Milestone 3: Automatic Vocabulary Dictionary, SQLite Cache & History
- **Implementation:**
  - Implement `storage/paths.rs` to resolve Windows AppData (SQLite) and `Documents\Marathi Assistant\My-Vocabulary.md`.
  - Implement `storage/db.rs` (`rusqlite` bundled, WAL mode, schema migrations) for `lookup_cache`, `translation_history`, and `settings`.
  - Update `lookup_word` flow: check `lookup_cache` first (case-insensitive normalized word) -> call Gemini on cache miss -> store in `lookup_cache` + `translation_history` -> append to `My-Vocabulary.md` if not already present.
  - Implement `storage/vocabulary.rs` with duplicate detection and edit-preserving append-only Markdown writes; auto-create directory and file if absent.
  - Build **Vocabulary** and **History** views in the `main` utility window with search and quick copy.
- **Verification Gate:** Rust unit tests for duplicate prevention, manual-edit preservation, auto-creation of `My-Vocabulary.md`, and SQLite migrations/cache hits; build checks and live verification on real files in a test/user profile.

---

## Milestone 4: Marathi Speech → English Translation
- **Implementation:**
  - Implement `audio/capture.rs` and `audio/mod.rs` using `cpal` (WASAPI) + `hound` for in-memory audio capture, downmixing/resampling to 16 kHz mono PCM16 WAV, and emitting live audio levels.
  - Enforce 60-second hard ceiling via Rust timer and immediate `cpal::Stream` drop on stop, `Esc`, window close, or error.
  - Support both `Ctrl+Alt+M` hold-to-talk (with key-repeat debouncing) and UI Start/Stop recording button.
  - Implement Gemini multimodal audio translation prompt (`Marathi speech -> natural English text`), ensuring no audio is ever logged or written to disk.
  - Display English translation in the floating panel with Copy button and save text summary to SQLite `translation_history`.
- **Verification Gate:** Unit tests for WAV header/size bounds, 60s timeout enforcement, and state machine transitions; live microphone test verifying mic indicator turns off immediately after recording and Marathi speech translates cleanly.

---

## Milestone 5: English Speech → Marathi Translation
- **Implementation:**
  - Reuse and extend the Milestone 4 audio capture and state machine for `Ctrl+Alt+E` (hold-to-talk and UI Start/Stop toggle).
  - Implement Gemini multimodal prompt for `English speech -> natural Marathi text` (Devanagari script).
  - Verify `Noto Sans Devanagari` rendering, Copy button behavior, and SQLite `translation_history` persistence.
- **Verification Gate:** Unit tests for bidirectional mode routing; `cargo test`, `pnpm build`, and live spoken English → Marathi end-to-end verification.

---

## Milestone 6: UI Polish, Settings, Error Handling & Integration
- **Implementation:**
  - Refine Windows 11 Fluent visuals (`window-vibrancy` Mica/Acrylic with clean fallback, rounded corners, restrained transitions, polished Light/Dark parity).
  - Complete Settings view: API key status/update/test, configurable free-tier Gemini model ID, theme selector (System/Light/Dark), Windows autostart toggle, shortcut reference, and cache/history management.
  - Audit keyboard navigation (`Tab`, `Enter`, `Esc`), focus restoration, screen clamping on multi-monitor setups, and consistent friendly error states (offline, invalid key, `429` quota, `503` capacity, missing mic).
- **Verification Gate:** Full regression test across all features (tray, shortcuts, lookup, cache, `My-Vocabulary.md`, both voice directions, settings persistence) plus clean `cargo test`, `cargo clippy`, `pnpm typecheck`, and `pnpm build`.

---

## Milestone 7: Final Packaging & Daily-Use Readiness
- **Implementation:**
  - Finalize application icons (`src-tauri/icons/`), app metadata, and Windows installer configuration (NSIS/MSI via `tauri build`).
  - Verify clean installation, Windows startup auto-launch, single-instance behavior, Credential Manager persistence across restarts, and non-repo user data locations.
  - Update `README.md` with clear end-user installation, API key setup, and daily-use guide.
- **Verification Gate:** Successful release `tauri build`, clean-install end-to-end smoke test on Windows 11, and final readiness report disclosing any remaining limitations.
