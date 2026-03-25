import { createSignal, createResource, For } from 'solid-js';
import { invoke } from '@tauri-apps/api/core';

interface MarketplacePlugin {
  id: string;
  name: string;
  description: string;
  author: string;
  version: string;
  downloads: number;
  verified: boolean;
  category: string;
}

const CATEGORIES = ['All', 'Utility', 'Theme', 'Champion Tools', 'UI'];

export default function Marketplace() {
  const [search, setSearch] = createSignal('');
  const [category, setCategory] = createSignal('All');

  const [results] = createResource(
    () => ({ search: search(), category: category() }),
    async ({ search, category }) => {
      try {
        return await invoke<MarketplacePlugin[]>('search_plugins', {
          query: search,
          category: category === 'All' ? null : category,
        });
      } catch {
        return MOCK_PLUGINS;
      }
    }
  );

  async function handleInstall(id: string) {
    try {
      await invoke('install_from_marketplace', { id, version: 'latest' });
    } catch (err) {
      console.error('Install error:', err);
    }
  }

  return (
    <div class="p-8">
      <div class="max-w-3xl mx-auto">
        <h1 class="text-2xl font-bold text-gray-100 mb-2">Marketplace</h1>
        <p class="text-gray-500 mb-6">Discover and install community plugins</p>

        {/* Search */}
        <input
          type="text"
          placeholder="Search marketplace..."
          value={search()}
          onInput={(e) => setSearch(e.currentTarget.value)}
          class="w-full bg-gray-900 border border-gray-800 text-gray-100 placeholder-gray-600 rounded-xl px-4 py-2.5 mb-4 focus:outline-none focus:border-amber-500/50"
        />

        {/* Category filter */}
        <div class="flex gap-2 mb-6 overflow-x-auto pb-1">
          <For each={CATEGORIES}>
            {(cat) => (
              <button
                onClick={() => setCategory(cat)}
                class={`
                  px-4 py-1.5 rounded-full text-sm font-medium whitespace-nowrap transition-colors
                  ${
                    category() === cat
                      ? 'bg-amber-500 text-gray-900'
                      : 'bg-gray-800 text-gray-400 hover:text-gray-100'
                  }
                `}
              >
                {cat}
              </button>
            )}
          </For>
        </div>

        {/* Results */}
        <div class="space-y-3">
          <For each={results() ?? MOCK_PLUGINS}>
            {(plugin) => (
              <div class="bg-gray-900 border border-gray-800 rounded-xl p-4 flex items-start gap-4 hover:border-gray-700 transition-colors">
                <div class="w-12 h-12 bg-amber-500/10 border border-amber-500/20 rounded-lg flex items-center justify-center text-amber-500 font-bold text-lg shrink-0">
                  {plugin.name.charAt(0)}
                </div>
                <div class="flex-1 min-w-0">
                  <div class="flex items-center gap-2">
                    <h3 class="font-semibold text-gray-100">{plugin.name}</h3>
                    {plugin.verified && (
                      <span class="text-xs bg-amber-500/20 text-amber-400 px-1.5 py-0.5 rounded">
                        Verified
                      </span>
                    )}
                  </div>
                  <p class="text-xs text-gray-500 mt-0.5">
                    {plugin.author} · v{plugin.version} · {plugin.downloads.toLocaleString()} downloads
                  </p>
                  <p class="text-sm text-gray-400 mt-1 line-clamp-2">{plugin.description}</p>
                </div>
                <button
                  onClick={() => handleInstall(plugin.id)}
                  class="bg-amber-500/10 hover:bg-amber-500/20 text-amber-400 border border-amber-500/30 px-4 py-1.5 rounded-lg text-sm font-medium transition-colors shrink-0"
                >
                  Install
                </button>
              </div>
            )}
          </For>
        </div>
      </div>
    </div>
  );
}

const MOCK_PLUGINS: MarketplacePlugin[] = [
  {
    id: 'com.example.custom-theme',
    name: 'Custom Theme',
    description: 'Re-theme the League of Legends client with a custom color palette and modern UI.',
    author: 'example',
    version: '1.2.0',
    downloads: 15420,
    verified: true,
    category: 'Theme',
  },
  {
    id: 'com.example.champ-stats',
    name: 'Champion Stats',
    description: 'Display champion win rates and stats directly in champion select.',
    author: 'example',
    version: '0.9.3',
    downloads: 8201,
    verified: true,
    category: 'Champion Tools',
  },
  {
    id: 'com.example.auto-accept',
    name: 'Auto Accept',
    description: 'Automatically accept match queue pop.',
    author: 'example',
    version: '1.0.0',
    downloads: 22100,
    verified: false,
    category: 'Utility',
  },
];
