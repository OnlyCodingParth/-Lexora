# LEXORA V2
## Master Product & Technical Requirements

**Project:** Lexora v2  
**Platform:** Windows Desktop  
**Purpose:** Personal Information Vault + Intelligent Productivity Launcher + Smart Browser Autofill System  
**Development Environment:** VS Code + GitHub Copilot

---

# 1. PRODUCT VISION

Lexora is a private, local-first Windows desktop application that stores personal information securely and makes it instantly accessible through keyboard shortcuts.

Its three primary pillars are:

1. Personal Information Vault.
2. Intelligent Productivity Launcher.
3. Smart Browser Autofill.

It is designed for personal use on one Windows laptop.

# 2. CORE PRODUCT REQUIREMENTS

## 2.1 Personal Information Vault

Store and organize:

- Personal information.
- Academic information.
- Professional information.
- Social profiles.
- Account information.
- Project information.
- Career information.
- Important documents.

Support custom categories, custom fields and different information types.

Sensitivity levels:

- Public
- Personal
- Secret

All stored information must be encrypted.

## 2.2 Intelligent Productivity Launcher

A keyboard-first floating search interface.

Requirements:

- Global keyboard shortcut.
- Instant search.
- Fuzzy matching.
- Favorites and recent items.
- Search aliases.
- Copy information instantly.
- Type information into another application.
- Open websites, files, folders and project directories.
- Format variants.
- Keyboard navigation.

## 2.3 Smart Browser Autofill

Support Google Chrome and Microsoft Edge.

Requirements:

- Detect website form fields.
- Match fields with saved vault information.
- Display a preview before filling.
- Require user approval.
- Fill only selected fields.
- Remember previously confirmed field mappings.
- Never automatically submit forms.
- Never expose Secret information to the browser extension.

# 3. FIFTEEN INNOVATIVE FEATURES

### Everyday Productivity

1. Format Variants.
2. Type into Focused Window.
3. Answer Library.
4. Application Packs.
5. Application Tracker.

### Documents and Projects

6. Document Registry.
7. Project Kit.
8. Context-Aware Suggestions.
9. Learn from Forms.

### Advanced Features

10. Vault Health.
11. Team Roster.
12. Screen-Share-Invisible Panel.
13. Quick Actions.
14. Vault-Aware Clipboard.
15. Demo-Link Checker.

All 15 features remain in the product plan. Their implementation priority can differ.

# 4. AUTHENTICATION AND SECURITY

## 4.1 Master Password

- Lexora must have its own master password.
- Windows login alone must not unlock Lexora.
- Require authentication when accessing a locked Lexora session.
- Support optional Windows Hello authentication.
- Incorrect authentication must never reveal protected information.

## 4.2 Automatic Locking

**Inactivity timeout: 90 seconds (1.5 minutes).**

Expected behaviour:

1. Open Lexora and authenticate.
2. Use Lexora normally.
3. Opening, minimizing or closing its floating panel does not automatically lock it.
4. If there is no activity for 90 seconds, lock Lexora automatically.
5. The next access requires authentication again.
6. The timeout must be configurable in Settings.
7. Lock immediately when Windows locks or the laptop enters sleep.

## 4.3 Information Protection

- Encrypt all stored information, including Public information.
- Protect Secret information with a separate encryption key.
- Secret information must not appear in browser extensions or ordinary search previews.
- Clear sensitive encryption keys from memory when locking.
- Do not expose secrets in logs or error messages.

## 4.4 Clipboard Protection

- Exclude sensitive clipboard contents from Windows clipboard history where supported.
- Clear copied sensitive information after approximately 20 seconds, provided the clipboard has not changed.
- Never clear newer clipboard content accidentally.

## 4.5 Backup and Recovery

- Encrypted backups.
- Password-protected backup or recovery-key protection.
- Safe restoration.
- Corruption detection and verification.
- Explain recovery limitations clearly.

# 5. LOCAL STORAGE REQUIREMENTS

**Primary data location: `E:\Lexora\`**

Proposed structure:

E:\Lexora\
- Data\
- Backups\
- Documents\
- Logs\
- Settings\

Requirements:

- Encrypted database on E:.
- Encrypted backups on E:.
- Managed documents on E:.
- Avoid unnecessary storage on C: and D:.
- Never silently move sensitive information to C: or D: if E: is unavailable.
- Display a clear warning if E: is unavailable.
- Prevent unsafe writes when the storage drive is disconnected.
- Make the storage location configurable in the future.

The installed application may remain in its normal installation location. Personal data belongs on E:.

# 6. AUTOMATIC STARTUP

Lexora must:

- Start automatically after Windows login.
- Launch quietly in the background.
- Avoid unnecessarily opening the main window.
- Initialize global shortcuts.
- Remain accessible through the system tray.
- Support disabling automatic startup through Settings.

The application must remain locked until the user authenticates.

# 7. TECHNOLOGY STACK

Preserve the existing architecture wherever practical.

| Technology | Responsibility |
|---|---|
| Tauri 2 | Desktop application |
| React 19 | User interface |
| TypeScript | Frontend logic |
| Tailwind CSS | Styling |
| Rust | Backend, security and system integration |
| SQLite | Local database |

Additional components:

- Chrome extension.
- Edge extension.
- Local browser communication bridge.
- Encrypted storage system.

Avoid unnecessary frameworks and dependencies.

# 8. PRIVACY AND NETWORK REQUIREMENTS

- Personal-use application.
- Local-first operation.
- No cloud backend.
- No cloud database.
- No cloud synchronization.
- No paid APIs.
- No external AI APIs.
- No subscriptions.
- Core functionality must work offline.
- No unnecessary transmission of personal information.

Internet may be used for explicitly requested online actions, such as opening websites or checking deployed project links.

# 9. DEVELOPMENT ENVIRONMENT

Development will continue using:

- VS Code.
- GitHub Copilot.

Antigravity and Claude have reached their usage limits.

Copilot must use the approved architecture and this requirements document as its primary development references.

# 10. DEVELOPMENT ROADMAP

### Phase 0 — Repository Audit
- Inspect the existing project.
- Identify working functionality.
- Identify missing functionality.
- Review dependencies and architecture.

### Phase 1 — Foundation
- Prepare the new architecture.
- Preserve useful existing functionality.
- Remove obsolete Gemini functionality after approval.
- Configure E: drive storage.

### Phase 2 — Security and Vault
- Master password.
- Encryption.
- Locked/unlocked state.
- 90-second inactivity locking.
- Encrypted database.
- Information management.

### Phase 3 — Productivity Launcher
- Global shortcuts.
- Floating search panel.
- Fuzzy search.
- Favorites and recent items.
- Copy and type actions.

### Phase 4 — Advanced Vault
- Format Variants.
- Answer Library.
- Project Kit.
- Document Registry.
- Quick Actions.

### Phase 5 — Browser Integration
- Chrome and Edge extensions.
- Secure local communication.
- Form detection.
- User-approved autofill.

### Phase 6 — Application Management
- Application Packs.
- Application Tracker.
- Team Roster.
- Learn from Forms.

### Phase 7 — Advanced Features
- Vault Health.
- Context-Aware Suggestions.
- Screen-Share-Invisible Panel.
- Vault-Aware Clipboard.
- Demo-Link Checker.

### Phase 8 — Finalization
- Automatic startup.
- Performance improvements.
- UI refinement.
- Backup and recovery.
- Packaging and installation.

# 11. DEVELOPMENT RULES FOR COPILOT

1. Inspect existing code before making changes.
2. Never assume a feature is implemented without verifying its source.
3. Preserve working functionality unless removal is approved.
4. Never modify unrelated features unnecessarily.
5. Implement one development phase at a time.
6. Do not skip security requirements.
7. Never store sensitive information as plaintext.
8. Do not introduce paid APIs or cloud dependencies.
9. Do not silently use C: or D: for sensitive data.
10. Explain important architectural changes before implementation.
11. Provide a clear summary of modified files after each phase.
12. Do not claim successful builds or tests unless actually executed.
13. Stop and report blockers instead of making unsafe assumptions.

# 12. REAL-DATA SECURITY GATE

Do not begin storing actual personal information until:

- Master password authentication works.
- Encryption is implemented and verified.
- Automatic locking works.
- Secret information is properly protected.
- E: drive storage works safely.
- Encrypted backup and recovery have been implemented and verified.

# 13. PROJECT COMPLETION GOAL

The final application should be a polished Windows desktop productivity tool that:

- Starts automatically after Windows login.
- Runs quietly in the background.
- Opens through global keyboard shortcuts.
- Protects information behind its own authentication.
- Automatically locks after 90 seconds of inactivity.
- Stores personal information securely on E:.
- Provides instant information retrieval.
- Supports approved browser autofill.
- Works offline for its core functionality.
- Keeps personal information local.

**Final principle: Privacy, security, speed and usability must take priority over unnecessary complexity.**