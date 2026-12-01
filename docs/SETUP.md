# Lexora — Environment Setup Guide

This guide documents the software prerequisites, Windows setup steps, configuration locations, and verification checks for developing **Lexora** on Windows 11.

> **Current Environment Status:** All core Windows 11 development prerequisites — Git, Node.js, pnpm, WebView2 Runtime, Visual Studio C++ Build Tools, and the Rust toolchain (`rustup`, `rustc`, `cargo`) — are installed and verified on this machine.

---

## 1. Required Software & Tools

| Tool / Component | Purpose | Verified Machine Status |
|---|---|---|
| **Windows 11 (x64)** | Target desktop operating system | Active |
| **Git** | Version control | Installed (`git version 2.55.0.windows.3`) |
| **Node.js & pnpm** | Frontend tooling, Vite, React, TypeScript | Installed (`node v24.18.0`, `npm 11.16.0`, `pnpm 12.21.0`) |
| **Microsoft Edge WebView2 Runtime** | Tauri 2 desktop webview engine | Installed (`C:\Program Files (x86)\Microsoft\EdgeWebView\Application`) |
| **Visual Studio C++ Build Tools (MSVC)** | Windows native linker & SDK for Rust/Tauri | Installed (`C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools\VC\Tools\MSVC`) |
| **Rust (`rustup`, `rustc`, `cargo`)** | Rust compiler & package manager for `src-tauri` | Installed (`rustup 1.29.3`, `rustc 1.100.1`, `cargo 1.100.1`, `stable-x86_64-pc-windows-msvc`) |
| **Google AI Studio API Key** | Free-tier Gemini API access | User-provided in Settings (stored in Windows Credential Manager) |

---

## 2. Installation Instructions

### 2.1 Windows C++ Build Tools & WebView2
Both are already present on this machine. On a fresh Windows 11 machine, install:
1. **Visual Studio Build Tools** with the **"Desktop development with C++"** workload (includes MSVC v143+ and Windows 10/11 SDK).
2. **Microsoft Edge WebView2 Runtime** (Evergreen Bootstrapper, preinstalled on Windows 11).

### 2.2 Node.js & pnpm
Already installed (`node v24.18.0`, `pnpm 12.21.0`). On a fresh machine:
- Install Node.js LTS via [nodejs.org](https://nodejs.org/) or `winget install OpenJS.NodeJS.LTS`.
- Enable or install pnpm (`corepack enable` or `npm install -g pnpm`).

### 2.3 Rust & Cargo (Windows)
Installed on this machine via `winget` (`Rustlang.Rustup` v1.29.3, which installs `rustup-init.exe` and configures the default `stable-x86_64-pc-windows-msvc` toolchain):

```powershell
winget install --id Rustlang.Rustup -e --accept-source-agreements --accept-package-agreements
```

`winget` adds `%USERPROFILE%\.cargo\bin` to the Windows User `PATH`. Open a new terminal (or restart your IDE/terminal session) so `PATH` picks up `%USERPROFILE%\.cargo\bin`, or prepend it in an existing PowerShell session:

```powershell
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
```

Verified installed versions:
- `rustup --version` → `rustup 1.29.3 (edbc831ce 2026-11-02)`
- `rustc --version` → `rustc 1.100.1 (20ddd0171 2026-11-25)`
- `cargo --version` → `cargo 1.100.1 (3acc79c0c 2026-11-05)`
- `rustup show` → active default toolchain `stable-x86_64-pc-windows-msvc`

---

## 3. Initial Project Configuration

From `E:\My-Personal\Projects\Lexora`:
1. Install JavaScript dependencies with `pnpm install` (and `pnpm approve-builds -y esbuild`, already allowlisted in `pnpm-workspace.yaml`).
2. Rust dependencies (`src-tauri/Cargo.toml`, pinned in `src-tauri/Cargo.lock`) are fetched and compiled automatically by `cargo` on first build/dev run.

---

## 4. Environment & API Configuration

Lexora intentionally **does not use `.env` files** for secrets:
- **Gemini API Key (Active — Milestone 2):**
  1. Sign in to Google AI Studio (`https://aistudio.google.com/apikey`) and create an API key on a **Free Tier** project (no billing account attached).
  2. Open Lexora **Settings** (right-click system tray icon → **Settings**).
  3. Paste the API key and click **Save Key** (stored in Windows Credential Manager under service `Lexora`, account `gemini_api_key`), then click **Test Connection**.
  4. Only masked previews (e.g., `AIza••••3456`) are displayed in the UI; the raw key never leaves Rust.
- **SQLite Database:** Stored automatically in Windows Local AppData (`%LOCALAPPDATA%`, planned Milestone 3).
- **Personal Vocabulary File:** Stored automatically at `Documents\Marathi Assistant\My-Vocabulary.md` outside the repository (planned Milestone 3).

---

## 5. Verifying the Environment Is Ready

Run the following checks in PowerShell before running Tauri builds:

```powershell
git --version
node --version
pnpm --version
rustc --version
cargo --version
rustup --version
```

All six commands must exit with code `0` before running Milestone 1 `cargo` or `tauri` commands.
