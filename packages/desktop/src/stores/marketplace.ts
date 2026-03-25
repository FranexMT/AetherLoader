import { createStore } from 'solid-js/store';
import { invoke } from '@tauri-apps/api/core';

export interface MarketplacePlugin {
  id: string;
  name: string;
  description: string;
  author: string;
  version: string;
  category: string;
  downloadCount: number;
  rating: number | null;
  verified: boolean;
  tags: string[];
}

export interface SearchFilters {
  query: string;
  category: string | null;
  page: number;
}

interface MarketplaceStore {
  plugins: MarketplacePlugin[];
  total: number;
  filters: SearchFilters;
  loading: boolean;
  installing: Set<string>;
  error: string | null;
}

const [marketplaceStore, setMarketplaceStore] = createStore<MarketplaceStore>({
  plugins: [],
  total: 0,
  filters: { query: '', category: null, page: 1 },
  loading: false,
  installing: new Set(),
  error: null,
});

export { marketplaceStore };

export async function searchPlugins(filters?: Partial<SearchFilters>) {
  if (filters) {
    setMarketplaceStore('filters', (f) => ({ ...f, ...filters, page: 1 }));
  }
  setMarketplaceStore('loading', true);
  setMarketplaceStore('error', null);
  try {
    const { plugins, total } = await invoke<{ plugins: MarketplacePlugin[]; total: number }>(
      'search_plugins',
      {
        query: marketplaceStore.filters.query,
        category: marketplaceStore.filters.category,
        page: marketplaceStore.filters.page,
      },
    );
    setMarketplaceStore('plugins', plugins);
    setMarketplaceStore('total', total);
  } catch (e) {
    setMarketplaceStore('error', String(e));
  } finally {
    setMarketplaceStore('loading', false);
  }
}

export async function installPlugin(id: string) {
  setMarketplaceStore('installing', (s) => new Set([...s, id]));
  try {
    await invoke('install_from_marketplace', { id });
  } catch (e) {
    setMarketplaceStore('error', String(e));
  } finally {
    setMarketplaceStore('installing', (s) => {
      const next = new Set(s);
      next.delete(id);
      return next;
    });
  }
}

export function setPage(page: number) {
  setMarketplaceStore('filters', 'page', page);
  searchPlugins();
}
