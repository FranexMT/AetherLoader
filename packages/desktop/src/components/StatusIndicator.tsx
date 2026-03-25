import { createSignal, onMount } from 'solid-js';
import { invoke } from '@tauri-apps/api/core';

type Status = 'disconnected' | 'injecting' | 'connected' | 'error';

export default function StatusIndicator() {
  const [status, setStatus] = createSignal<Status>('disconnected');

  onMount(async () => {
    try {
      const s = await invoke<Status>('get_injection_status');
      setStatus(s);
    } catch {
      setStatus('error');
    }
  });

  const statusConfig: Record<Status, { color: string; label: string }> = {
    disconnected: { color: 'bg-gray-500', label: 'Not injected' },
    injecting: { color: 'bg-yellow-500 animate-pulse', label: 'Injecting...' },
    connected: { color: 'bg-green-500', label: 'Connected' },
    error: { color: 'bg-red-500', label: 'Error' },
  };

  const config = () => statusConfig[status()];

  return (
    <div class="flex items-center gap-2 text-xs">
      <div class={`w-2 h-2 rounded-full ${config().color}`} />
      <span class="text-gray-400">{config().label}</span>
    </div>
  );
}
