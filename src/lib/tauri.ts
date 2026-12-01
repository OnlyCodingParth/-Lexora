import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import {
  disable as disableAutostart,
  enable as enableAutostart,
  isEnabled as isAutostartEnabled,
} from "@tauri-apps/plugin-autostart";
import type {
  ApiKeyStatus,
  GeminiConfigStatus,
  IpcError,
  MainStateSnapshot,
  MainTab,
  PanelMode,
  PanelStateSnapshot,
  ShortcutRegistrationStatus,
  WordLookupResult,
  SecurityStatus,
} from "../types/ipc";

const EVENT_PANEL_STATE = "lexora://panel-state";
const EVENT_MAIN_TAB = "lexora://main-tab";
const EVENT_SECURITY_LOCKED = "lexora://security-locked";

export function parseIpcError(err: unknown): IpcError {
  if (
    typeof err === "object" &&
    err !== null &&
    "code" in err &&
    "message" in err &&
    typeof (err as { code: unknown }).code === "string" &&
    typeof (err as { message: unknown }).message === "string"
  ) {
    return {
      code: (err as { code: string }).code,
      message: (err as { message: string }).message,
    };
  }

  if (typeof err === "string") {
    try {
      const parsed = JSON.parse(err) as unknown;
      if (
        typeof parsed === "object" &&
        parsed !== null &&
        "message" in parsed &&
        typeof (parsed as { message: unknown }).message === "string"
      ) {
        return {
          code:
            "code" in parsed && typeof (parsed as { code: unknown }).code === "string"
              ? (parsed as { code: string }).code
              : "UNKNOWN_ERROR",
          message: (parsed as { message: string }).message,
        };
      }
    } catch {
      // Fall through to plain string message
    }
    return { code: "UNKNOWN_ERROR", message: err };
  }

  if (err instanceof Error) {
    return { code: "UNKNOWN_ERROR", message: err.message };
  }

  return { code: "UNKNOWN_ERROR", message: "An unexpected error occurred." };
}

export function getWindowLabel(): string {
  return getCurrentWebviewWindow().label;
}

export async function getPanelState(): Promise<PanelStateSnapshot> {
  return invoke<PanelStateSnapshot>("get_panel_state");
}

export async function setPanelMode(mode: PanelMode): Promise<PanelStateSnapshot> {
  return invoke<PanelStateSnapshot>("set_panel_mode", { mode });
}

export async function hidePanelWindow(): Promise<void> {
  return invoke<void>("hide_panel_window");
}

export async function openMainWindow(tab: MainTab): Promise<void> {
  return invoke<void>("open_main_window", { tab });
}

export async function getMainState(): Promise<MainStateSnapshot> {
  return invoke<MainStateSnapshot>("get_main_state");
}

export async function getShortcutStatuses(): Promise<ShortcutRegistrationStatus[]> {
  return invoke<ShortcutRegistrationStatus[]>("get_shortcut_statuses");
}

export async function getApiKeyStatus(): Promise<ApiKeyStatus> {
  return invoke<ApiKeyStatus>("get_api_key_status");
}

export async function saveApiKey(apiKey: string): Promise<ApiKeyStatus> {
  return invoke<ApiKeyStatus>("save_api_key", { apiKey });
}

export async function deleteApiKey(): Promise<ApiKeyStatus> {
  return invoke<ApiKeyStatus>("delete_api_key");
}

export async function getGeminiConfig(): Promise<GeminiConfigStatus> {
  return invoke<GeminiConfigStatus>("get_gemini_config");
}

export async function setGeminiModel(modelId: string): Promise<GeminiConfigStatus> {
  return invoke<GeminiConfigStatus>("set_gemini_model", { modelId });
}

export async function testGeminiConnection(
  apiKeyOverride?: string,
): Promise<string> {
  return invoke<string>("test_gemini_connection", {
    apiKeyOverride: apiKeyOverride ?? null,
  });
}

export async function lookupWord(word: string): Promise<WordLookupResult> {
  return invoke<WordLookupResult>("lookup_word", { word });
}

export async function copyToClipboard(text: string): Promise<void> {
  return invoke<void>("copy_to_clipboard", { text });
}

export async function quitApp(): Promise<void> {
  return invoke<void>("quit_app");
}

export async function getSecurityStatus(): Promise<SecurityStatus> {
  return invoke<SecurityStatus>("get_security_status");
}

export async function setupMasterPassword(password: string, confirmation: string): Promise<void> {
  return invoke<void>("setup_master_password", { password, confirmation });
}

export async function unlockLexora(password: string): Promise<void> {
  return invoke<void>("unlock_lexora", { password });
}

export async function changeMasterPassword(
  currentPassword: string,
  newPassword: string,
  confirmation: string,
): Promise<void> {
  return invoke<void>("change_master_password", {
    currentPassword,
    newPassword,
    confirmation,
  });
}

export async function lockLexora(): Promise<void> {
  return invoke<void>("lock_lexora");
}

export async function setInactivityTimeout(timeoutSeconds: number): Promise<number> {
  return invoke<number>("set_inactivity_timeout", { timeoutSeconds });
}

export async function recordUserActivity(): Promise<void> {
  return invoke<void>("record_user_activity");
}

export async function onSecurityLocked(handler: () => void): Promise<UnlistenFn> {
  return listen(EVENT_SECURITY_LOCKED, handler);
}

export async function onPanelState(
  handler: (snapshot: PanelStateSnapshot) => void,
): Promise<UnlistenFn> {
  return listen<PanelStateSnapshot>(EVENT_PANEL_STATE, (event) => {
    handler(event.payload);
  });
}

export async function onMainTab(handler: (tab: MainTab) => void): Promise<UnlistenFn> {
  return listen<{ tab: MainTab }>(EVENT_MAIN_TAB, (event) => {
    handler(event.payload.tab);
  });
}

export async function getAutostartEnabled(): Promise<boolean> {
  return isAutostartEnabled();
}

export async function setAutostartEnabled(enabled: boolean): Promise<boolean> {
  if (enabled) {
    await enableAutostart();
  } else {
    await disableAutostart();
  }
  return isAutostartEnabled();
}
