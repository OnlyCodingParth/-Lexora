# AGENTS.md — Lexora Engineering Contract & Permanent Instructions

This document defines the mandatory engineering standards, architecture rules, and milestone workflow for all AI-assisted and human development on **Lexora**. Every future session must read and follow these instructions without exception.

---

## 1. Project Identity & Scope

- **Project:** Lexora — a personal Windows 11 desktop language assistant for English word understanding and two-way Marathi ↔ English speech translation.
- **Target Platform:** Windows desktop (personal, single-laptop, local execution).
- **Approved Stack:**
  - Desktop framework: **Tauri 2**
  - Frontend: **React** + **TypeScript** (`strict: true`) + **Tailwind CSS**
  - Backend / native runtime: **Rust**
  - Database: **SQLite** (stored in Windows user AppData, never in Git)
  - Personal vocabulary dictionary: **Markdown** at `Documents\Marathi Assistant\My-Vocabulary.md`
  - AI provider: **Google Gemini API** (free-tier-first, invoked strictly from Rust via `reqwest`)
  - Secret storage: **Windows Credential Manager** (via Rust `keyring` crate)
- **Disallowed Infrastructure:** Do **not** introduce Python, Docker, a hosted backend, or unnecessary external services.

---

## 2. Non-Negotiable Quality & Execution Standards

### Quality
- Deliver production-quality implementations, never basic prototypes, placeholder functionality, stubbed responses, or unnecessary `TODO`s.
- Optimize for reliability, security, performance, and maintainability — never for finishing quickly.
- Avoid generic, outdated, artificial-looking, or unnecessarily complicated solutions.
- Investigate root causes rather than applying temporary workarounds.
- Preserve existing working functionality whenever modifying the application.
- Keep folder structure, naming conventions, and code style consistent.

### Autonomous Development
- Inspect the existing repository and understand relevant code and dependencies before making changes.
- Make routine technical and implementation decisions independently when they align with the approved specification.
- Ask the user only when an important decision genuinely requires user approval.
- Work within `E:\My-Personal\Projects\Lexora` autonomously; never access unrelated personal files, expose credentials, delete important user data, or bypass IDE/OS security controls.

### Verification & Honesty
- Never claim a feature works merely because code was generated.
- Run relevant builds, type checks, Rust checks, and tests after changes, and resolve any errors or warnings affecting functionality.
- Never invent or extrapolate command outputs or verification results.
- Clearly disclose any remaining limitations or anything that could not be verified.
- Never document an installation, feature, or command as completed unless it has actually been completed and verified.

### Mandatory Documentation Rule
After **every** milestone, installation, configuration change, or important implementation:
1. Update the relevant Markdown files (`README.md`, `docs/SETUP.md`, `docs/DEVELOPMENT.md`, `docs/ARCHITECTURE.md`, `docs/ROADMAP.md`, and this file if rules evolve).
2. Record actual commands used.
3. Record installed tools and verified versions.
4. Record completed and pending work accurately.
5. Record how to run, build, and install the application.
6. Keep all documentation consistent — never skip documentation to save time.

### Service & Model Errors
If an AI service or tool encounters a temporary `503`, `429`, timeout, or capacity error:
- Do not pretend the operation succeeded.
- Do not generate incomplete implementations based on guesses.
- Retry appropriately when possible.
- Preserve current work and report the issue clearly if it cannot be resolved.

---

## 3. Architectural & Security Boundaries (Strict)

### Rust vs. TypeScript Responsibility Separation
- **Rust must handle:**
  - All Google Gemini HTTPS requests (`reqwest`), endpoint validation, and error mapping.
  - Secure API key storage and retrieval via Windows Credential Manager (`keyring`).
  - Native Windows behavior (system tray, autostart, single instance, global shortcuts, active-monitor panel positioning, window vibrancy/fallback).
  - In-memory microphone audio capture and encoding (for voice translation).
  - SQLite persistence and safe `My-Vocabulary.md` updates.
  - Typed Tauri commands (`#[tauri::command]`) with sanitized errors.
- **TypeScript / React must handle:**
  - UI rendering, Windows 11 styling, light/dark themes, and keyboard accessibility.
  - Frontend interaction state and calling Rust Tauri commands via typed wrappers.

### Security & Privacy Rules
1. **Never** call the Gemini API directly from frontend JavaScript/TypeScript.
2. **Never** return the raw Gemini API key from Rust to the frontend, and never store it in `.env`, `localStorage`, SQLite, source code, or Git.
3. **Never** log API keys, raw audio recordings, or sensitive user request payloads.
4. Validate Gemini API destination URLs in Rust (`https://generativelanguage.googleapis.com` only over HTTPS).
5. Keep personal vocabulary (`Documents\Marathi Assistant\My-Vocabulary.md`) and SQLite databases (`AppData`) completely outside the Git repository.
6. Use least-privilege Tauri 2 capability files (`src-tauri/capabilities/`), granting each window only the permissions it actually requires.
7. Never silently switch to a paid model or service; verify current free-tier model availability against official Google Gemini documentation before locking defaults (`gemini-4-hydrogen` default, with `gemini-3.8-flash` and `gemini-3.5-flash-lite` as verified free-tier options as of `2026-12-01`), and keep model selection configurable.
8. Protect manual edits in `My-Vocabulary.md`: never overwrite the whole file when adding a new entry, and deduplicate entries before appending.
9. Ensure the microphone is active **only** during active recording (hard-capped at 60 seconds) and released immediately on stop, cancel (`Esc`), timeout, or error.

---

## 4. Standard Milestone Workflow

For every milestone:
1. Understand the complete milestone requirements.
2. Inspect the existing project and toolchain before making changes.
3. Plan the implementation.
4. Implement all required functionality completely.
5. Review the complete implementation for quality, consistency, and security.
6. Run relevant builds and checks (`cargo check`, `cargo test`, `tsc --noEmit`, `pnpm build` / `tauri build` as applicable).
7. Resolve any discovered issues at the root cause.
8. Verify that existing functionality remains intact.
9. Update project documentation.
10. Provide a concise completion report including verification results and any remaining limitations.

### Final Quality Gate
A milestone is complete **only** when:
- All requested milestone requirements are implemented.
- Relevant builds and checks pass.
- Critical errors are resolved.
- Existing functionality is preserved.
- Code and architecture are reviewed.
- Documentation is updated.
- Remaining limitations are clearly disclosed.

Do **not** begin implementing a subsequent milestone until the current milestone has been completed, verified, and reported.

---

## 5. Active Milestone Sequence

| Milestone | Scope |
|---|---|
| 0 | Project initialization and architecture |
| 1 | Desktop shell, tray, background operation and shortcuts |
| 2 | English word lookup with Gemini |
| 3 | Automatic vocabulary dictionary, SQLite cache and history |
| 4 | Marathi speech → English translation |
| 5 | English speech → Marathi translation |
| 6 | UI polish, settings, error handling and integration |
| 7 | Final packaging and daily-use readiness |
