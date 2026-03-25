import { createSignal, createResource, For } from 'solid-js';
import { invoke } from '@tauri-apps/api/core';
import PluginCard, { Plugin } from '../components/PluginCard';

export default function Plugins() {
  const [plugins, { refetch }] = createResource<Plugin[]>(
    async () => {
      try {
        return await invoke<Plugin[]>('list_installed_plugins');
      } catch {
        return [];
      }
    }
  );

  const [search, setSearch] = createSignal('');

  const filtered = () =>
    (plugins() ?? []).filter((p) =>
      p.name.toLowerCase().includes(search().toLowerCase())
    );

  return (
    <div class="p-8">
      <div class="max-w-3xl mx-auto">
        <div class="flex items-center justify-between mb-6">
          <div>
            <h1 class="text-2xl font-bold text-gray-100">Plugins</h1>
            <p class="text-sm text-gray-500 mt-1">
              {plugins()?.length ?? 0} installed
            </p>
          </div>
        </div>

        {/* Search */}
        <input
          type="text"
          placeholder="Search plugins..."
          value={search()}
          onInput={(e) => setSearch(e.currentTarget.value)}
          class="w-full bg-gray-900 border border-gray-800 text-gray-100 placeholder-gray-600 rounded-xl px-4 py-2.5 mb-6 focus:outline-none focus:border-amber-500/50"
        />

        {/* Plugin list */}
        <div class="space-y-3">
          <For
            each={filtered()}
            fallback={
              <div class="text-center py-16 text-gray-600">
                <div class="text-4xl mb-3">⊞</div>
                <p class="text-lg">No plugins installed</p>
                <p class="text-sm mt-1">Browse the marketplace to find plugins</p>
              </div>
            }
          >
            {(plugin) => (
              <PluginCard plugin={plugin} onToggle={() => refetch()} />
            )}
          </For>
        </div>
      </div>
    </div>
  );
}
