import { useParams } from '@solidjs/router';
import { createResource } from 'solid-js';
import { invoke } from '@tauri-apps/api/core';
import type { Plugin } from '../components/PluginCard';

export default function PluginDetail() {
  const params = useParams();
  const [plugin] = createResource<Plugin>(async () => {
    return await invoke<Plugin>('get_plugin_details', { id: params.id });
  });

  async function handleUninstall() {
    try {
      await invoke('uninstall_plugin', { id: params.id });
      window.history.back();
    } catch (err) {
      console.error('Uninstall error:', err);
    }
  }

  return (
    <div class="p-8">
      <div class="max-w-2xl mx-auto">
        <button
          onClick={() => window.history.back()}
          class="text-gray-500 hover:text-gray-300 text-sm mb-6 flex items-center gap-1"
        >
          ← Back
        </button>

        {plugin() && (
          <div>
            <div class="flex items-start gap-4 mb-8">
              <div class="w-16 h-16 bg-amber-500/10 border border-amber-500/20 rounded-xl flex items-center justify-center text-amber-500 font-bold text-2xl">
                {plugin()!.name.charAt(0)}
              </div>
              <div>
                <h1 class="text-2xl font-bold text-gray-100">{plugin()!.name}</h1>
                <p class="text-gray-500 text-sm mt-1">
                  v{plugin()!.version} · {plugin()!.author ?? 'Unknown author'}
                </p>
                {plugin()!.description && (
                  <p class="text-gray-400 mt-2">{plugin()!.description}</p>
                )}
              </div>
            </div>

            <div class="flex gap-3">
              <button
                onClick={handleUninstall}
                class="bg-red-500/10 hover:bg-red-500/20 text-red-400 border border-red-500/30 px-4 py-2 rounded-lg text-sm font-medium transition-colors"
              >
                Uninstall
              </button>
            </div>
          </div>
        )}
      </div>
    </div>
  );
}
