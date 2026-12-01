# Lexora v2 Architecture Alignment Report

## Review Scope and Method

This is a read-only alignment review of:

- [`LEXORA_V2_MASTER_REQUIREMENTS.md`](./LEXORA_V2_MASTER_REQUIREMENTS.md)
- [`ARCHITECTURE.md`](./ARCHITECTURE.md)
- [`ROADMAP.md`](./ROADMAP.md)
- [`README.md`](../README.md)
- [`SETUP.md`](./SETUP.md)
- [`DEVELOPMENT.md`](./DEVELOPMENT.md)
- The current Tauri, Rust, React, TypeScript, capability, and dependency files

No source files, dependency manifests, configuration files, or existing documentation were modified. No dependencies were installed and no build or test command was run. No Claude architecture proposal was found in the workspace.

Statements labelled **Verified** are supported by the current repository. Statements labelled **Proposed**, **Risk**, or **Decision required** are architectural recommendations or unresolved questions, not claims about existing behavior.

## Executive Summary

The current repository is a working foundation for a small Tauri language assistant, not an implementation of the Lexora v2 Personal Information Vault, Productivity Launcher, and Browser Autofill System.

### Verified current state

The application currently provides:

- Tauri 2 with React, TypeScript, Tailwind CSS, and Rust.
- A hidden main utility window and hidden floating panel.
- System tray operation, close-to-tray behavior, single-instance handling, and Windows autostart controls.
- Global lookup and voice-mode shortcuts with a Windows low-level keyboard fallback.
- Gemini-backed English word lookup.
- Windows Credential Manager storage for the Gemini API key.
- Clipboard write support and theme selection.

These capabilities are concentrated in [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs), [`src-tauri/src/app/`](../src-tauri/src/app), [`src-tauri/src/commands/mod.rs`](../src-tauri/src/commands/mod.rs), [`src-tauri/src/gemini/`](../src-tauri/src/gemini), and [`src/`](../src).

### Major alignment gap

The v2 requirements require:

- An encrypted personal information vault.
- A master password independent of Windows login.
- Separate Secret protection.
- A 90-second configurable inactivity lock.
- Locking on Windows lock and sleep.
- Encrypted E: drive storage, backups, and managed documents.
- Chrome and Edge browser extensions with approval-based autofill.
- Offline operation of core functionality.
- Removal of external AI APIs.

None of these security or product foundations is implemented today.

### Recommended conclusion

Do not begin feature implementation on the current Gemini or placeholder vocabulary/voice flows. First approve the v2 security and storage architecture, then implement the security foundation and encrypted storage before allowing real personal data into the application.

## 1. Current Architecture Assessment

### 1.1 Technology and process architecture

**Verified:**

- Frontend: React 19, TypeScript with `strict: true`, Vite, and Tailwind CSS v4.
- Native backend: Rust with Tauri 2.
- Existing configuration: [`package.json`](../package.json), [`src-tauri/Cargo.toml`](../src-tauri/Cargo.toml), [`src-tauri/tauri.conf.json`](../src-tauri/tauri.conf.json).
- The current Tauri configuration defines `main` and `panel` windows, both initially hidden.
- The frontend communicates with Rust through Tauri `invoke` calls and events in [`src/lib/tauri.ts`](../src/lib/tauri.ts).
- Capabilities are separated into [`src-tauri/capabilities/main.json`](../src-tauri/capabilities/main.json) and [`src-tauri/capabilities/panel.json`](../src-tauri/capabilities/panel.json).

### 1.2 Existing desktop shell

**Verified:**

- System tray menu includes lookup, voice-mode entries, Vocabulary, History, Settings, and Quit.
- Single-instance handling is registered in [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs).
- Autostart is exposed through the Tauri autostart plugin and Settings UI.
- The application hides windows instead of exiting when a window is closed.
- Global shortcuts are registered in [`src-tauri/src/app/shortcuts.rs`](../src-tauri/src/app/shortcuts.rs).
- The floating panel is positioned using cursor monitor, work-area, and scale-factor information in [`src-tauri/src/app/windows.rs`](../src-tauri/src/app/windows.rs).

**Partial alignment:**

- The shell can start in the background and expose a tray icon.
- Autostart is a user-controlled toggle, but the repository does not establish that it is enabled by default.
- The shell has no lock-state gate. Starting the process does not produce a locked v2 vault session because no vault session exists.

### 1.3 Existing product functionality

**Verified:**

- English word lookup is implemented through Gemini.
- The frontend renders structured Marathi and English explanations.
- Voice modes currently display shell state only. Microphone capture, audio encoding, translation, and translation history are not implemented.
- Vocabulary and History pages are placeholders that explicitly describe future milestones.

Relevant files are [`src/features/lookup/LookupView.tsx`](../src/features/lookup/LookupView.tsx), [`src/features/panel/FloatingPanel.tsx`](../src/features/panel/FloatingPanel.tsx), and [`src/features/main/MainWindow.tsx`](../src/features/main/MainWindow.tsx).

### 1.4 Existing storage and security

**Verified:**

- No SQLite crate, database module, migration system, vault schema, or managed-document storage exists.
- No application data path rooted at `E:\Lexora\` exists.
- No master password, password KDF, encryption key lifecycle, lock manager, backup manager, or recovery flow exists.
- The only secret storage currently implemented is the Gemini API key wrapper in [`src-tauri/src/security/keyring.rs`](../src-tauri/src/security/keyring.rs).
- The current architecture documentation proposes `%LOCALAPPDATA%` SQLite and a Documents Markdown vocabulary file, which conflicts with the v2 E: drive requirement.

## 2. Requirements Comparison

### Status legend

- **Supported:** Existing implementation directly satisfies the requirement.
- **Partial:** Some related infrastructure exists, but the requirement is not complete.
- **Missing:** No relevant implementation was found.
- **Conflict:** Existing design actively contradicts the v2 requirement.

### 2.1 Personal Information Vault

| Requirement | Status | Evidence and assessment |
|---|---|---|
| Store personal, academic, professional, social, account, project, career, and document information | Missing | No vault domain model, forms, commands, or storage module exists. |
| Custom categories and custom fields | Missing | No schema or UI exists. |
| Public, Personal, and Secret sensitivity levels | Missing | No sensitivity model or access policy exists. |
| Encrypt all stored information | Missing | No encrypted database or document layer exists. |
| Separate protection for Secret information | Missing | No second key or authorization boundary exists. |

### 2.2 Productivity Launcher

| Requirement | Status | Evidence and assessment |
|---|---|---|
| Keyboard-first floating interface | Partial | The floating panel and global shortcuts exist, but they are lookup-specific. |
| Instant search and fuzzy matching | Missing | Current lookup submits a word to Gemini; no local index or fuzzy search exists. |
| Favorites, recents, aliases | Missing | No data model or UI exists. |
| Copy information instantly | Partial | Clipboard write exists for lookup results only. |
| Type into another application | Missing | No safe Windows text injection action exists. |
| Open websites, files, folders, project directories | Missing | No launcher action model exists. |
| Format variants and keyboard navigation | Missing/Partial | Keyboard interaction exists for lookup, but no format-variant or launcher navigation model exists. |

### 2.3 Browser Autofill

| Requirement | Status | Evidence and assessment |
|---|---|---|
| Chrome and Edge support | Missing | No extension projects or browser bridge exist. |
| Detect form fields | Missing | No browser-side code exists. |
| Match fields with vault information | Missing | No vault or mapping engine exists. |
| Preview and user approval | Missing | No communication or approval flow exists. |
| Fill only selected fields | Missing | No fill protocol exists. |
| Remember confirmed mappings | Missing | No mapping storage exists. |
| Never submit forms | Missing | Must be enforced by protocol and extension code; not currently present. |
| Never expose Secret information to extensions | Missing | No extension boundary or Secret filtering exists. |

### 2.4 Fifteen Innovative Features

All 15 remain in the master requirements and none has a complete implementation. The current mapping is:

| Feature | Status |
|---|---|
| Format Variants | Missing |
| Type into Focused Window | Missing |
| Answer Library | Missing |
| Application Packs | Missing |
| Application Tracker | Missing |
| Document Registry | Missing |
| Project Kit | Missing |
| Context-Aware Suggestions | Missing |
| Learn from Forms | Missing |
| Vault Health | Missing |
| Team Roster | Missing |
| Screen-Share-Invisible Panel | Missing |
| Quick Actions | Missing |
| Vault-Aware Clipboard | Missing |
| Demo-Link Checker | Missing |

The requirements now provide the feature list that was absent from the earlier architecture document. Priority may vary, but none should be silently dropped.

### 2.5 Authentication and locking

| Requirement | Status |
|---|---|
| Lexora master password | Missing |
| Windows login must not unlock Lexora | Missing |
| Optional Windows Hello | Missing |
| Incorrect authentication must not reveal data | Missing |
| 90-second inactivity lock | Missing |
| Configurable timeout | Missing |
| Panel open/minimize/close does not itself lock | Missing |
| Lock on Windows lock | Missing |
| Lock on sleep | Missing |
| Clear encryption keys from memory | Missing |

The current `AppState` in [`src-tauri/src/state.rs`](../src-tauri/src/state.rs) contains panel, tab, shortcut, and Gemini model state only. It has no authenticated-session or lock state.

### 2.6 Clipboard, backup, and recovery

| Requirement | Status |
|---|---|
| Exclude sensitive clipboard content from Windows history where supported | Missing |
| Clear sensitive copied data after approximately 20 seconds if unchanged | Missing |
| Never clear newer clipboard content | Missing |
| Encrypted backups | Missing |
| Password/recovery-key protection | Missing |
| Safe restoration and corruption verification | Missing |

The existing [`CopyButton.tsx`](../src/components/ui/CopyButton.tsx) catches clipboard failures silently and only writes text. It has no sensitivity classification, delayed clearing, or change detection.

### 2.7 E: drive storage

| Requirement | Status |
|---|---|
| Primary path `E:\Lexora\` | Missing |
| Data, Backups, Documents, Logs, Settings structure | Missing |
| Encrypted database on E: | Missing |
| Encrypted backups on E: | Missing |
| Managed documents on E: | Missing |
| Clear warning when E: is unavailable | Missing |
| Prevent unsafe writes after disconnect | Missing |
| No silent C:/D: fallback | Missing |
| Future configurable location | Missing |

The existing architecture explicitly proposes OS-assigned Local AppData and a Documents Markdown file. That is a direct conflict, not merely an incomplete implementation.

### 2.8 Startup and offline operation

| Requirement | Status |
|---|---|
| Start after Windows login | Partial |
| Start quietly in the background | Supported by current hidden-window/tray design |
| Initialize shortcuts | Supported |
| Remain locked until authentication | Missing |
| Disable startup in Settings | Partial |
| No external AI APIs | Conflict |
| Core functionality offline | Missing |

The current lookup path requires a Gemini API key and network access. The existing Gemini code and API-key UI must not remain part of the v2 core path if the no-external-AI requirement is final.

## 3. Conflicts and Proposed Resolutions

### 3.1 Gemini versus no external AI APIs

**Verified conflict:** [`src-tauri/src/gemini/`](../src-tauri/src/gemini), `reqwest`, Gemini model selection, API-key management, and Gemini UI are central to the current application. The master requirements prohibit external AI APIs.

**Recommendation:** Remove Gemini from the v2 product architecture after explicit approval. Preserve the existing lookup code only in version history until removal is approved. Do not replace it with another hosted AI service.

**Decision required:** Whether word lookup and voice translation are:

1. Removed from v2;
2. Replaced with fully local/offline functionality; or
3. Retained as an explicitly separate, opt-in non-core feature.

Option 2 is the strongest alignment with the requirements but may require local dictionaries or local models and additional resource/performance decisions.

### 3.2 AppData/Documents versus E: drive

**Verified conflict:** [`docs/ARCHITECTURE.md`](./ARCHITECTURE.md) proposes AppData SQLite and a Documents Markdown file. The master requirements require E: for personal data and prohibit silent fallback.

**Recommendation:** Create one Rust-owned storage service that resolves, validates, and monitors the configured data root. No vault command should operate unless the storage root is available and safe.

### 3.3 API key Credential Manager versus master-password vault

The current Credential Manager design protects a Gemini API key, not application data. It does not satisfy the master-password requirement.

**Recommendation:** Use a password-derived root key for vault encryption. Windows Hello may be an optional unlock mechanism that unwraps or authorizes the vault key; it must not silently replace the master password as the recovery authority.

### 3.4 Browser extension trust boundary

The requirement that Secret data never reaches an extension is compatible with a local extension, but only if the protocol enforces a strict data classification boundary.

**Recommendation:**

- Extensions request field metadata, not vault contents.
- Rust performs matching and returns only user-approved, non-Secret values.
- Secret values are never serialized to extension IPC.
- Every fill operation requires a visible preview and explicit approval.
- The bridge must authenticate the requesting browser extension and bind requests to the active browser tab.

### 3.5 Automatic startup versus locked state

Autostart and locked startup are compatible. The process may initialize tray and shortcut infrastructure, but vault reads and launcher results containing protected data must be unavailable until authentication succeeds.

## 4. Security Concerns and Technical Risks

### Critical risks

1. No encryption exists for application data.
2. No master-password authentication exists.
3. No lock state or key eviction exists.
4. No protection exists for Secret data because Secret data is not modelled.
5. No safe E: disconnect behavior exists.
6. No encrypted backup or recovery verification exists.
7. Current Gemini architecture violates the no-external-AI requirement.
8. Browser integration would be unsafe if implemented before the vault trust boundary.

### Important implementation risks

- Password KDF parameters must balance brute-force resistance and acceptable unlock time.
- Encryption must provide authenticated integrity, not only confidentiality.
- Database journaling, temporary files, backups, crash dumps, and logs must not leak plaintext.
- Rust and frontend memory may retain sensitive values longer than intended.
- Windows sleep, lock, suspend, resume, fast-user switching, and workstation unlock events require careful native integration and tests.
- E: removal during a transaction can cause partial writes or corruption unless the storage service fails closed.
- Clipboard clearing must compare current clipboard content before clearing.
- “Screen-share-invisible panel” is technically platform- and capture-mode-dependent; it cannot be guaranteed for every screen-capture application.
- Browser field detection and mapping differ between Chrome and Edge and can be affected by iframes, shadow DOM, autofill protections, and hostile pages.
- “Learn from Forms” must not collect or retain arbitrary sensitive form contents.
- Application and project indexing may expose filenames or metadata unless it is also treated as protected data.

## 5. Dependency Recommendations

### Preserve

- Tauri 2
- React 19
- TypeScript
- Tailwind CSS
- Rust
- SQLite
- Existing tray, single-instance, shortcut, autostart, and window-management patterns where they fit the locked v2 design

### Add after architecture approval

Exact crate choices should be selected during Phase 1, but the design needs:

- A bundled SQLite implementation.
- A memory-hard password KDF, preferably Argon2id.
- An authenticated encryption implementation such as AES-GCM or ChaCha20-Poly1305.
- Secure random nonce/key generation.
- Atomic file and backup handling.
- Windows workstation/session and power-event integration.
- Optional Windows Hello integration.
- A secure local browser bridge and extension projects.

### Remove or reconsider

- `reqwest` and Gemini-specific modules if external AI is removed.
- Gemini API-key UI and Credential Manager code if no remaining credential needs exist.
- Planned `cpal`, `hound`, and `base64` audio dependencies unless offline voice translation is explicitly approved.
- The Markdown vocabulary storage plan, because it does not meet the encrypted E: drive vault requirement.

Do not install or change dependencies as part of this audit.

## 6. Missing Decisions Before Implementation

These decisions should be approved before Phase 1:

1. **Offline lookup strategy:** remove lookup, use a bundled/local dictionary, or support a local model.
2. **Voice translation scope:** remove it, implement fully offline, or defer it.
3. **Master-password recovery:** recovery key, password-protected backup, Windows Hello-assisted recovery, or intentionally unrecoverable vault.
4. **Encryption scope:** one encrypted database, encrypted per-record fields, encrypted document blobs, or a combination.
5. **Secret key model:** separate derived key, separately wrapped key, or separate vault database.
6. **E: unavailable behavior:** block all vault access, permit only non-sensitive shell operations, or support a user-selected future root.
7. **Initial storage root:** hard-coded E: for v2 or configurable from first launch.
8. **Browser bridge transport:** localhost named pipe, authenticated localhost socket, or another local-only mechanism.
9. **Extension distribution:** unpacked development extensions only, privately installed extensions, or store distribution.
10. **Windows Hello role:** optional convenience unlock or a required second factor.
11. **Search index protection:** encrypted index, in-memory-only index, or limited metadata index.
12. **Backup retention and locations:** E: only, removable media, or user-selected encrypted destinations.
13. **Screen capture behavior:** best-effort exclusion with a visible limitation, or feature exclusion where unsupported.
14. **“Learn from Forms” privacy boundary:** what metadata may be learned, for how long, and how the user reviews/deletes it.
15. **First-run behavior:** whether the application can start without E: and whether setup may create the root directory.

## 7. Recommended Implementation Sequence

### Phase 0 — Audit and decisions

Complete this alignment review, approve the missing decisions, and freeze the v2 domain/security contract.

### Phase 1 — Foundation and storage gate

Dependencies: Phase 0.

- Establish Rust module boundaries for auth, crypto, storage, lock state, backup, and browser bridge.
- Implement E: root discovery and fail-closed availability checks.
- Define encrypted database schema and migration strategy.
- Add test-only storage roots for automated tests.
- Remove or isolate obsolete Gemini dependencies only after approval.

No real personal data should be stored before this phase is verified.

### Phase 2 — Authentication and vault security

Dependencies: encrypted storage design from Phase 1.

- Master password setup, unlock, change, and lock.
- KDF and authenticated encryption.
- Locked/unlocked session state in Rust.
- Key eviction on lock.
- Configurable inactivity timeout with a 90-second default.
- Windows lock and sleep event handling.
- Secret-area authorization.

This phase must pass the Real-Data Security Gate in the master requirements.

### Phase 3 — Core vault

Dependencies: Phase 2.

- Categories, custom fields, sensitivity levels, search, editing, and deletion.
- Encrypted documents on E:.
- Audit-safe error handling and no sensitive logs.

### Phase 4 — Productivity launcher

Dependencies: vault read APIs and lock policy from Phases 2–3.

- Local fuzzy index.
- Favorites, recents, aliases, and keyboard navigation.
- Copy and type actions.
- Website/file/folder/project actions.
- Format variants and Quick Actions.

The launcher must return no protected data while locked and must filter Secret data from ordinary previews.

### Phase 5 — Advanced vault features

Dependencies: stable vault schema and launcher APIs.

- Answer Library.
- Project Kit.
- Document Registry.
- Application Tracker.
- Application Packs.
- Team Roster.
- Vault Health.

### Phase 6 — Browser integration

Dependencies: stable encrypted vault, classification rules, and local bridge security.

- Chrome and Edge extension shells.
- Authenticated local communication.
- Field detection and mapping.
- Preview and explicit approval.
- Selected-field-only fill.
- No submit action.
- Strict Secret exclusion.

### Phase 7 — Privacy-sensitive advanced features

Dependencies: Phases 2–6 and explicit privacy decisions.

- Context-Aware Suggestions.
- Learn from Forms.
- Vault-Aware Clipboard.
- Demo-Link Checker.
- Screen-Share-Invisible Panel, with documented platform limitations.

### Phase 8 — Backup, recovery, startup, and release

Dependencies: all data formats and security behavior finalized.

- Encrypted backups and restore verification.
- Recovery workflow and limitation messaging.
- Automatic startup while remaining locked.
- Packaging, clean installation, migration, performance, and Windows 11 regression testing.

## 8. Exact First Implementation Milestone

### Milestone: Secure E: Storage and Locked Session Foundation

This should be the first implementation milestone after approval.

#### Required deliverables

1. Rust-owned storage-root resolver for `E:\Lexora\`.
2. Safe creation and validation of `Data`, `Backups`, `Documents`, `Logs`, and `Settings`.
3. Explicit unavailable-drive state and user-visible warning.
4. Fail-closed behavior that prevents sensitive reads and writes when E: is absent or invalid.
5. Master-password setup and unlock flow.
6. Argon2id-derived key material and authenticated encryption primitives.
7. Locked/unlocked state owned by Rust.
8. Configurable inactivity timeout with a 90-second default.
9. Lock on Windows workstation lock and sleep.
10. Key removal from active session state when locking.
11. Minimal encrypted SQLite schema and migration harness.
12. Focused tests for wrong passwords, corrupted ciphertext, drive removal, timeout, relock, and lock-event handling.

#### Exit criteria

- No real personal information is accepted before authentication and storage validation.
- Wrong authentication never exposes protected data.
- The application remains locked after automatic startup.
- E: absence never causes silent C:/D: fallback.
- The default timeout is exactly 90 seconds and can be configured.
- Locking evicts active encryption keys.
- Database and document writes are encrypted and integrity-checked.
- Backup/recovery behavior is either implemented or explicitly blocked before real-data use.

## Final Assessment

The current Tauri shell is reusable and should be preserved where compatible. The Gemini language-assistant architecture, AppData/Markdown storage plan, placeholder voice flow, and current settings model are not aligned with Lexora v2. The safest path is to establish the E: storage gate, authentication, encryption, and locking foundation before implementing the launcher, vault features, or browser extensions.
