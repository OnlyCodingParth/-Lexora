export type PanelMode = "lookup" | "marathi_to_english" | "english_to_marathi";

export type MainTab = "vocabulary" | "history" | "settings";

export type ThemePreference = "system" | "light" | "dark";

export interface PanelStateSnapshot {
  mode: PanelMode;
  holdActive: boolean;
  activeVoiceMode: PanelMode | null;
}

export interface MainStateSnapshot {
  tab: MainTab;
}

export interface ShortcutRegistrationStatus {
  id: string;
  accelerator: string;
  action: string;
  registered: boolean;
  fallbackActive: boolean;
  error: string | null;
}

export interface IpcError {
  code: string;
  message: string;
}

export interface SecurityStatus {
  storageAvailable: boolean;
  storageRoot: string;
  configured: boolean;
  unlocked: boolean;
  secretAuthorized: boolean;
  timeoutSeconds: number;
  message: string | null;
}

export interface ApiKeyStatus {
  configured: boolean;
  maskedPreview: string | null;
}

export interface GeminiModelOption {
  id: string;
  displayName: string;
  description: string;
  freeTier: boolean;
}

export interface GeminiConfigStatus {
  selectedModel: string;
  availableModels: GeminiModelOption[];
}

export interface WordLookupResult {
  word: string;
  pronunciation: string | null;
  partOfSpeech: string;
  marathiMeaning: string;
  marathiExplanation: string;
  englishExplanation: string;
  exampleSentence: string;
  modelUsed: string;
}
