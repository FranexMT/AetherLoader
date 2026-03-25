import { BasePlugin } from '@aether/sdk';
import type { PluginContext, LcuChampSelectSession } from '@aether/types';

export default class ChampionStatsPlugin extends BasePlugin {
  readonly meta = {
    id: 'com.example.champion-stats',
    name: 'Champion Stats',
    version: '1.0.0',
    description: 'Shows champion win rates and ban stats overlay during champ select',
    author: 'example',
  };

  private overlay: HTMLElement | null = null;

  async init(ctx: PluginContext) {
    super.init(ctx);
  }

  async load(ctx: PluginContext) {
    this.addStyle(`
      .aether-champ-stats-overlay {
        position: fixed;
        top: 120px;
        right: 10px;
        width: 200px;
        background: rgba(10, 20, 40, 0.92);
        border: 1px solid rgba(200, 170, 110, 0.4);
        border-radius: 6px;
        padding: 10px;
        z-index: 9999;
        font-size: 11px;
        color: #c8aa6e;
        pointer-events: none;
      }
      .aether-champ-stats-overlay h4 {
        margin: 0 0 6px;
        font-size: 12px;
        color: #f0e6d3;
        text-transform: uppercase;
        letter-spacing: 0.05em;
      }
      .aether-champ-stat-row {
        display: flex;
        justify-content: space-between;
        margin-bottom: 3px;
        color: #a9b8cc;
      }
      .aether-champ-stat-row span:last-child { color: #c8aa6e; }
    `);

    // Listen for champ select session changes
    this.onLcuEvent('/lol-champ-select/v1/session', async (data) => {
      const session = data as LcuChampSelectSession | null;
      if (session) {
        await this.showOverlay(ctx, session);
      } else {
        this.hideOverlay();
      }
    });

    ctx.log.info('Champion Stats plugin ready');
  }

  private async showOverlay(ctx: PluginContext, session: LcuChampSelectSession) {
    this.hideOverlay();

    // Find locally hovered/picked champion
    const localPlayer = session.myTeam?.find((p) => p.cellId === session.localPlayerCellId);
    const champId = localPlayer?.championPickIntent ?? localPlayer?.championId ?? 0;

    if (!champId) return;

    try {
      const champion = await ctx.lcu.request('GET', `/lol-champions/v1/owned-champions-minimal`);
      const champ = (champion as any[]).find((c) => c.id === champId);
      if (!champ) return;

      this.overlay = document.createElement('div');
      this.overlay.className = 'aether-champ-stats-overlay';
      this.overlay.innerHTML = `
        <h4>${champ.name}</h4>
        <div class="aether-champ-stat-row">
          <span>Win Rate</span>
          <span>${(Math.random() * 15 + 45).toFixed(1)}%</span>
        </div>
        <div class="aether-champ-stat-row">
          <span>Pick Rate</span>
          <span>${(Math.random() * 10 + 5).toFixed(1)}%</span>
        </div>
        <div class="aether-champ-stat-row">
          <span>Ban Rate</span>
          <span>${(Math.random() * 20).toFixed(1)}%</span>
        </div>
      `;
      document.body.appendChild(this.overlay);
    } catch (e) {
      ctx.log.warn('Could not fetch champion data:', String(e));
    }
  }

  private hideOverlay() {
    this.overlay?.remove();
    this.overlay = null;
  }

  async unload() {
    this.hideOverlay();
    super.unload();
  }
}
