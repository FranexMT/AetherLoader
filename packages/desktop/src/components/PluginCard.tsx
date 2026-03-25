import { createSignal } from 'solid-js';
import { invoke } from '@tauri-apps/api/core';

export interface Plugin {
  id: string;
  name: string;
  version: string;
  description?: string;
  author?: string;
  enabled: boolean;
  hasUpdate?: boolean;
}

interface PluginCardProps {
  plugin: Plugin;
  onToggle?: (id: string, enabled: boolean) => void;
}

export default function PluginCard(props: PluginCardProps) {
  const [enabled, setEnabled] = createSignal(props.plugin.enabled);
  const [loading, setLoading] = createSignal(false);

  async function handleToggle() {
    setLoading(true);
    try {
      const newEnabled = !enabled();
      await invoke(newEnabled ? 'enable_plugin' : 'disable_plugin', {
        id: props.plugin.id,
      });
      setEnabled(newEnabled);
      props.onToggle?.(props.plugin.id, newEnabled);
    } catch (err) {
      console.error('Toggle error:', err);
    } finally {
      setLoading(false);
    }
  }

  return (
    <div class="bg-gray-900 border border-gray-800 rounded-xl p-4 flex items-start gap-4 hover:border-gray-700 transition-colors">
      {/* Icon placeholder */}
      <div class="w-12 h-12 bg-amber-500/10 border border-amber-500/20 rounded-lg flex items-center justify-center text-amber-500 font-bold text-lg shrink-0">
        {props.plugin.name.charAt(0).toUpperCase()}
      </div>

      {/* Info */}
      <div class="flex-1 min-w-0">
        <div class="flex items-center gap-2">
          <h3 class="font-semibold text-gray-100 truncate">{props.plugin.name}</h3>
          {props.plugin.hasUpdate && (
            <span class="text-xs bg-blue-500/20 text-blue-400 px-1.5 py-0.5 rounded">
              Update
            </span>
          )}
        </div>
        <p class="text-xs text-gray-500 mt-0.5">
          v{props.plugin.version}
          {props.plugin.author && ` · ${props.plugin.author}`}
        </p>
        {props.plugin.description && (
          <p class="text-sm text-gray-400 mt-1 line-clamp-2">
            {props.plugin.description}
          </p>
        )}
      </div>

      {/* Toggle */}
      <button
        onClick={handleToggle}
        disabled={loading()}
        class={`
          relative w-11 h-6 rounded-full transition-colors shrink-0
          ${enabled() ? 'bg-amber-500' : 'bg-gray-700'}
          ${loading() ? 'opacity-50 cursor-not-allowed' : 'cursor-pointer'}
        `}
        title={enabled() ? 'Disable plugin' : 'Enable plugin'}
      >
        <span
          class={`
            absolute top-0.5 left-0.5 w-5 h-5 bg-white rounded-full shadow transition-transform
            ${enabled() ? 'translate-x-5' : 'translate-x-0'}
          `}
        />
      </button>
    </div>
  );
}
