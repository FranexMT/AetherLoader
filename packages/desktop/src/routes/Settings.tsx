import { createSignal, onMount } from 'solid-js';
import { invoke } from '@tauri-apps/api/core';

interface AppSettings {
  autoInject: boolean;
  pluginsDir: string;
  remoteDebuggingPort: number;
  theme: 'dark' | 'light' | 'oled';
  language: string;
  minimizeToTray: boolean;
  checkUpdatesOnStart: boolean;
}

export default function Settings() {
  const [settings, setSettings] = createSignal<AppSettings>({
    autoInject: true,
    pluginsDir: '%APPDATA%\\AetherLoader\\plugins',
    remoteDebuggingPort: 8315,
    theme: 'dark',
    language: 'en',
    minimizeToTray: true,
    checkUpdatesOnStart: true,
  });

  onMount(async () => {
    try {
      const s = await invoke<AppSettings>('get_settings');
      setSettings(s);
    } catch {}
  });

  async function save(partial: Partial<AppSettings>) {
    const updated = { ...settings(), ...partial };
    setSettings(updated);
    try {
      await invoke('update_settings', { settings: updated });
    } catch (err) {
      console.error('Settings save error:', err);
    }
  }

  return (
    <div class="p-8">
      <div class="max-w-2xl mx-auto">
        <h1 class="text-2xl font-bold text-gray-100 mb-8">Settings</h1>

        <div class="space-y-6">
          <Section title="Injection">
            <Toggle
              label="Auto-inject on client launch"
              description="Automatically inject AetherLoader when League of Legends starts"
              checked={settings().autoInject}
              onChange={(v) => save({ autoInject: v })}
            />
          </Section>

          <Section title="Development">
            <Setting label="Remote Debugging Port" description="Chrome DevTools port (default: 8315)">
              <input
                type="number"
                value={settings().remoteDebuggingPort}
                onBlur={(e) => save({ remoteDebuggingPort: parseInt(e.currentTarget.value) })}
                class="bg-gray-800 border border-gray-700 text-gray-100 rounded-lg px-3 py-1.5 w-24 text-sm"
              />
            </Setting>
            <Setting label="Plugins Directory" description="Where plugins are stored">
              <input
                type="text"
                value={settings().pluginsDir}
                onBlur={(e) => save({ pluginsDir: e.currentTarget.value })}
                class="bg-gray-800 border border-gray-700 text-gray-100 rounded-lg px-3 py-1.5 w-72 text-sm"
              />
            </Setting>
          </Section>

          <Section title="Application">
            <Toggle
              label="Minimize to system tray"
              description="Keep running in the background when window is closed"
              checked={settings().minimizeToTray}
              onChange={(v) => save({ minimizeToTray: v })}
            />
            <Toggle
              label="Check for updates on startup"
              checked={settings().checkUpdatesOnStart}
              onChange={(v) => save({ checkUpdatesOnStart: v })}
            />
          </Section>
        </div>
      </div>
    </div>
  );
}

function Section(props: { title: string; children: any }) {
  return (
    <div class="bg-gray-900 border border-gray-800 rounded-xl overflow-hidden">
      <div class="px-5 py-3 border-b border-gray-800 bg-gray-900/50">
        <h2 class="text-sm font-semibold text-gray-400 uppercase tracking-wider">
          {props.title}
        </h2>
      </div>
      <div class="p-4 space-y-4">{props.children}</div>
    </div>
  );
}

function Toggle(props: {
  label: string;
  description?: string;
  checked: boolean;
  onChange: (v: boolean) => void;
}) {
  return (
    <div class="flex items-center justify-between gap-4">
      <div>
        <div class="text-sm font-medium text-gray-200">{props.label}</div>
        {props.description && (
          <div class="text-xs text-gray-500 mt-0.5">{props.description}</div>
        )}
      </div>
      <button
        onClick={() => props.onChange(!props.checked)}
        class={`
          relative w-11 h-6 rounded-full transition-colors shrink-0
          ${props.checked ? 'bg-amber-500' : 'bg-gray-700'}
        `}
      >
        <span
          class={`
            absolute top-0.5 left-0.5 w-5 h-5 bg-white rounded-full shadow transition-transform
            ${props.checked ? 'translate-x-5' : 'translate-x-0'}
          `}
        />
      </button>
    </div>
  );
}

function Setting(props: { label: string; description?: string; children: any }) {
  return (
    <div class="flex items-center justify-between gap-4">
      <div>
        <div class="text-sm font-medium text-gray-200">{props.label}</div>
        {props.description && (
          <div class="text-xs text-gray-500 mt-0.5">{props.description}</div>
        )}
      </div>
      {props.children}
    </div>
  );
}
