import { BasePlugin } from '@aether/sdk';
import type { PluginContext } from '@aether/types';

export default class HelloWorldPlugin extends BasePlugin {
  readonly meta = {
    id: 'com.example.hello-world',
    name: 'Hello World',
    version: '1.0.0',
    description: 'Minimal AetherLoader plugin example',
    author: 'example',
  };

  async init(ctx: PluginContext) {
    super.init(ctx);
    ctx.log.info('Hello from AetherLoader!');
  }

  async load(ctx: PluginContext) {
    // Inject a small badge into the client UI
    this.addStyle(`
      .aether-badge {
        position: fixed;
        bottom: 16px;
        right: 16px;
        background: rgba(245, 158, 11, 0.9);
        color: #1a1a1a;
        font-size: 11px;
        font-weight: 600;
        padding: 4px 10px;
        border-radius: 20px;
        z-index: 9999;
        pointer-events: none;
      }
    `);

    const badge = document.createElement('div');
    badge.className = 'aether-badge';
    badge.textContent = '✦ AetherLoader';
    document.body.appendChild(badge);

    this.onUnload(() => badge.remove());

    // Example: read current summoner via LCU
    try {
      const summoner = await ctx.lcu.request('GET', '/lol-summoner/v1/current-summoner');
      ctx.log.info('Current summoner:', (summoner as any).displayName);
    } catch {
      ctx.log.warn('LCU not connected yet');
    }
  }
}
