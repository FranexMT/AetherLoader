import { createStore } from 'solid-js/store';
import { invoke } from '@tauri-apps/api/core';

export interface AppSettings {
  autoInject: boolean;
  pluginsDir: string;
  devtoolsPort: number;
  theme: 'dark' | 'light' | 'oled';
  language: string;
  checkUpdates: boolean;
  minimizeToTray: boolean;
}

const DEFAULT_SETTINGS: AppSettings = {
  autoInject: false,
  pluginsDir: '',
  devtoolsPort: 8315,
  theme: 'dark',
  language: 'en',
  checkUpdates: true,
  minimizeToTray: true,
};

interface SettingsStore {
  settings: AppSettings;
  loading: boolean;
  saved: boolean;
  error: string | null;
}

const [settingsStore, setSettingsStore] = createStore<SettingsStore>({
  settings: DEFAULT_SETTINGS,
  loading: false,
  saved: false,
  error: null,
});

export { settingsStore };

export async function loadSettings() {
  setSettingsStore('loading', true);
  try {
    const s = await invoke<AppSettings>('get_settings');
    setSettingsStore('settings', s);
  } catch (e) {
    setSettingsStore('error', String(e));
  } finally {
    setSettingsStore('loading', false);
  }
}

export async function updateSetting<K extends keyof AppSettings>(key: K, value: AppSettings[K]) {
  setSettingsStore('settings', key, value);
  setSettingsStore('saved', false);
  try {
    await invoke('update_settings', { settings: { [key]: value } });
    setSettingsStore('saved', true);
    setTimeout(() => setSettingsStore('saved', false), 2000);
  } catch (e) {
    setSettingsStore('error', String(e));
  }
}
