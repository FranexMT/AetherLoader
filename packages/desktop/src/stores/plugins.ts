import { createStore } from 'solid-js/store';
import { invoke } from '@tauri-apps/api/core';

export interface InstalledPlugin {
  id: string;
  name: string;
  version: string;
  description: string;
  author: string;
  enabled: boolean;
  entry: string;
  permissions: string[];
}

interface PluginStore {
  installed: InstalledPlugin[];
  loading: boolean;
  error: string | null;
}

const [pluginStore, setPluginStore] = createStore<PluginStore>({
  installed: [],
  loading: false,
  error: null,
});

export { pluginStore };

export async function loadInstalledPlugins() {
  setPluginStore('loading', true);
  setPluginStore('error', null);
  try {
    const plugins = await invoke<InstalledPlugin[]>('list_installed_plugins');
    setPluginStore('installed', plugins);
  } catch (e) {
    setPluginStore('error', String(e));
  } finally {
    setPluginStore('loading', false);
  }
}

export async function togglePlugin(id: string, enabled: boolean) {
  try {
    if (enabled) {
      await invoke('enable_plugin', { id });
    } else {
      await invoke('disable_plugin', { id });
    }
    setPluginStore('installed', (p) => p.id === id, 'enabled', enabled);
  } catch (e) {
    setPluginStore('error', String(e));
  }
}

export async function uninstallPlugin(id: string) {
  try {
    await invoke('uninstall_plugin', { id });
    setPluginStore('installed', (list) => list.filter((p) => p.id !== id));
  } catch (e) {
    setPluginStore('error', String(e));
  }
}
