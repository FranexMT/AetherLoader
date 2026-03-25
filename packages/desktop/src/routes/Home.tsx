import { createSignal, onMount } from 'solid-js';
import { invoke } from '@tauri-apps/api/core';
import { A } from '@solidjs/router';

interface Stats {
  pluginsLoaded: number;
  pluginsEnabled: number;
  clientConnected: boolean;
  loaderVersion: string;
}

export default function Home() {
  const [stats, setStats] = createSignal<Stats | null>(null);

  onMount(async () => {
    try {
      const s = await invoke<Stats>('get_stats');
      setStats(s);
    } catch {
      // fallback to mock data in dev
      setStats({
        pluginsLoaded: 0,
        pluginsEnabled: 0,
        clientConnected: false,
        loaderVersion: '0.1.0',
      });
    }
  });

  async function handleInject() {
    try {
      await invoke('inject_into_client');
    } catch (err) {
      console.error('Inject error:', err);
    }
  }

  return (
    <div class="p-8">
      <div class="max-w-3xl mx-auto">
        <h1 class="text-2xl font-bold text-gray-100 mb-2">Dashboard</h1>
        <p class="text-gray-500 mb-8">AetherLoader — League of Legends plugin loader</p>

        {/* Quick actions */}
        <div class="grid grid-cols-2 gap-4 mb-8">
          <button
            onClick={handleInject}
            class="bg-amber-500 hover:bg-amber-400 text-gray-900 font-semibold px-6 py-3 rounded-xl transition-colors"
          >
            Inject into Client
          </button>
          <A
            href="/plugins"
            class="bg-gray-800 hover:bg-gray-700 text-gray-100 font-semibold px-6 py-3 rounded-xl transition-colors text-center"
          >
            Manage Plugins
          </A>
        </div>

        {/* Stats grid */}
        {stats() && (
          <div class="grid grid-cols-2 gap-4">
            <StatCard
              label="Plugins Loaded"
              value={stats()!.pluginsLoaded}
              icon="⊞"
            />
            <StatCard
              label="Plugins Enabled"
              value={stats()!.pluginsEnabled}
              icon="✓"
            />
            <StatCard
              label="Client Status"
              value={stats()!.clientConnected ? 'Connected' : 'Disconnected'}
              icon="⬡"
              highlight={stats()!.clientConnected}
            />
            <StatCard
              label="Loader Version"
              value={`v${stats()!.loaderVersion}`}
              icon="◈"
            />
          </div>
        )}
      </div>
    </div>
  );
}

function StatCard(props: {
  label: string;
  value: string | number;
  icon: string;
  highlight?: boolean;
}) {
  return (
    <div class="bg-gray-900 border border-gray-800 rounded-xl p-5">
      <div class="flex items-center gap-2 mb-3">
        <span class="text-amber-500">{props.icon}</span>
        <span class="text-sm text-gray-500">{props.label}</span>
      </div>
      <div
        class={`text-2xl font-bold ${
          props.highlight ? 'text-green-400' : 'text-gray-100'
        }`}
      >
        {props.value}
      </div>
    </div>
  );
}
