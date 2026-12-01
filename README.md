# Lexora

**Lexora** is a personal Windows 11 desktop language assistant built with **Tauri 2, React, TypeScript, Tailwind CSS, and Rust**. It helps you quickly understand English words in simple Marathi and English, translate spoken Marathi and English both ways, and automatically maintain a human-readable personal vocabulary dictionary.

> **Project Status:** Milestones 0, 1, and 2 (Desktop Shell, Tray, Global Shortcuts, Windows Credential Manager API Key Storage, and English Word Lookup via Gemini) are implemented and build/unit-test verified. SQLite cache/history, `My-Vocabulary.md`, and voice translation begin in Milestones 3–5.

---

## Core Features

- **English Word Lookup (`Ctrl + Alt + D`) — *Implemented (Milestone 2)***
  - Floating Windows 11 panel near the top-centre of the active monitor (where the mouse cursor is located).
  - Powered by Google's Gemini API (`gemini-4-hydrogen` default; `gemini-3.8-flash` and `gemini-3.5-flash-lite` selectable, all verified Free Tier).
  - Returns English headword, optional pronunciation, part of speech, Marathi meaning, simple Marathi explanation, simple English explanation, and an English example sentence, with individual and full Copy buttons.
  - *(Automatic saving to `My-Vocabulary.md` and SQLite caching arrive in Milestone 3.)*
- **Two-Way Voice Translation *(Desktop Shell Ready; Audio & AI in Milestones 4–5)***
  - **Marathi Speech → English Text** (`Ctrl + Alt + M`)
  - **English Speech → Marathi Text** (`Ctrl + Alt + E`)
  - Supports both global hold-to-talk and UI click-to-start/stop recording, with a live indicator and a 60-second maximum recording limit. Microphone access is active only while recording.
- **Personal Vocabulary Dictionary *(Planned Milestone 3)***
  - Automatically appends new looked-up words to `Documents\Marathi Assistant\My-Vocabulary.md`.
  - Prevents duplicates and preserves manual edits without rewriting the file.
- **Local Cache, History & Privacy *(API Key Security Implemented; SQLite in Milestone 3)***
  - Google Gemini API key stored securely in **Windows Credential Manager** and accessed exclusively by the Rust backend.
  - SQLite database stored in your Windows user AppData folder for lookup caching, translation history, and preferences.
- **Background Desktop Experience *(Implemented Milestone 1)***
  - Runs quietly in the Windows system tray, supports launch at Windows startup, hides to tray on close, and enforces a single running instance.

---

## Global Keyboard Shortcuts

| Shortcut | Action |
|---|---|
| `Ctrl + Alt + D` | Open English word lookup panel |
| `Ctrl + Alt + M` | Marathi speech → English translation |
| `Ctrl + Alt + E` | English speech → Marathi translation |
| `Esc` | Close active floating panel / cancel recording |

---

## Quick Start (Development & API Key Setup)

From `E:\My-Personal\Projects\Lexora`:

```powershell
pnpm install
pnpm tauri dev
```

1. Lexora launches quietly into the Windows system tray (check the taskbar overflow chevron `^` if hidden).
2. Right-click the tray icon → **Settings**, create a free Google AI Studio API key at [aistudio.google.com/apikey](https://aistudio.google.com/apikey) (no billing required), paste it into **Gemini API Key**, and click **Save Key** then **Test Connection**.
3. Left-click the tray icon or press `Ctrl + Alt + D` to open the floating Lookup panel, type any English word, and press `Enter`.

See [Development Guide](docs/DEVELOPMENT.md) for typecheck, Rust checks, and build commands.

---

## Architecture & Documentation

- [AGENTS.md](AGENTS.md) — Permanent engineering rules, documentation mandate, security boundaries, and milestone workflow.
- [Environment Setup Guide](docs/SETUP.md) — Prerequisites, Windows installation steps, API/storage config, and verification checks.
- [Development Guide](docs/DEVELOPMENT.md) — Running, building, debugging, dependency management, and troubleshooting.
- [Architecture Specification](docs/ARCHITECTURE.md) — System design, folder layout, dependencies, data flows, and technical risks.
- [Development Roadmap](docs/ROADMAP.md) — Detailed implementation and verification plan for Milestones 0–7.

---

## Local Development Prerequisites (Windows 11)

Verified on this machine (see [Environment Setup Guide](docs/SETUP.md)):

1. **Node.js & pnpm** (`node v24.18.0`, `pnpm 12.21.0`)
2. **Rust toolchain** (`rustup 1.29.3`, `rustc 1.100.1`, `cargo 1.100.1`, `stable-x86_64-pc-windows-msvc`)
3. **Microsoft Visual Studio C++ Build Tools** (MSVC)
4. **Microsoft Edge WebView2 Runtime**
5. **Google AI Studio API Key** (free tier) — configured inside the app via Windows Credential Manager starting in Milestone 2 (never placed in `.env` or Git).

---

## Privacy & Security Principles

- All Gemini API communication happens strictly inside Rust over HTTPS.
- API keys live in Windows Credential Manager and are never exposed to frontend JavaScript, logs, or version control.
- Audio recordings remain strictly in memory during translation and are never written to disk or logged.
- Personal SQLite databases and `My-Vocabulary.md` remain outside this repository.
