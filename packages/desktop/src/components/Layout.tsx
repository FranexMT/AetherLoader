import { JSX } from 'solid-js';
import { A } from '@solidjs/router';
import StatusIndicator from './StatusIndicator';

interface LayoutProps {
  children: JSX.Element;
}

export default function Layout(props: LayoutProps) {
  return (
    <div class="min-h-screen bg-gray-950 text-gray-100 flex">
      {/* Sidebar */}
      <nav class="w-64 bg-gray-900 border-r border-gray-800 flex flex-col">
        {/* Logo */}
        <div class="p-6 border-b border-gray-800">
          <div class="flex items-center gap-3">
            <div class="w-8 h-8 bg-amber-500 rounded-lg flex items-center justify-center font-bold text-gray-900">
              A
            </div>
            <span class="font-semibold text-lg text-amber-400">AetherLoader</span>
          </div>
          <div class="mt-2">
            <StatusIndicator />
          </div>
        </div>

        {/* Navigation */}
        <div class="flex-1 p-4 space-y-1">
          <NavLink href="/" label="Dashboard" icon="⬡" />
          <NavLink href="/plugins" label="Plugins" icon="⊞" />
          <NavLink href="/marketplace" label="Marketplace" icon="⊕" />
          <NavLink href="/settings" label="Settings" icon="⚙" />
        </div>

        {/* Version */}
        <div class="p-4 border-t border-gray-800 text-xs text-gray-500">
          v0.1.0
        </div>
      </nav>

      {/* Main content */}
      <main class="flex-1 overflow-auto">
        {props.children}
      </main>
    </div>
  );
}

function NavLink(props: { href: string; label: string; icon: string }) {
  return (
    <A
      href={props.href}
      class="flex items-center gap-3 px-3 py-2 rounded-lg text-gray-400 hover:text-gray-100 hover:bg-gray-800 transition-colors"
      activeClass="bg-amber-500/10 text-amber-400"
    >
      <span class="text-lg">{props.icon}</span>
      <span class="text-sm font-medium">{props.label}</span>
    </A>
  );
}
