import { BasePlugin } from '@aether/sdk';
import type { PluginContext } from '@aether/types';

const BACKGROUNDS: Record<string, string> = {
  classic: '0',      // Default Summoner's Rift
  aram: '10',        // Howling Abyss
  twisted: '21',     // Twisted Treeline
  cosmic: '105',     // Cosmic background
  battle_academia: '162',
  high_noon: '166',
};

export default class ProfileBackgroundsPlugin extends BasePlugin {
  readonly meta = {
    id: 'com.example.profile-backgrounds',
    name: 'Profile Backgrounds',
    version: '1.0.0',
    description: 'Set custom profile background images using DataStore persistence',
    author: 'example',
  };

  async init(ctx: PluginContext) {
    super.init(ctx);
  }

  async load(ctx: PluginContext) {
    // Restore previously saved background
    const savedBackground = await ctx.datastore.get<string>('background');
    if (savedBackground) {
      await this.applyBackground(ctx, savedBackground);
      ctx.log.info('Restored background:', savedBackground);
    }

    // Expose API for other plugins to use
    ctx.events.on('aether:ready', async () => {
      ctx.log.info('Profile Backgrounds ready — available themes:', Object.keys(BACKGROUNDS).join(', '));
    });

    // Listen for custom event to change background
    ctx.events.on('profile-backgrounds:set', async (theme: unknown) => {
      if (typeof theme === 'string' && BACKGROUNDS[theme]) {
        await this.setBackground(ctx, theme);
      }
    });
  }

  private async setBackground(ctx: PluginContext, theme: string) {
    const backgroundId = BACKGROUNDS[theme];
    if (!backgroundId) {
      ctx.log.warn('Unknown theme:', theme);
      return;
    }

    await this.applyBackground(ctx, backgroundId);
    await ctx.datastore.set('background', backgroundId);
    ctx.log.info('Background set to:', theme);
  }

  private async applyBackground(ctx: PluginContext, backgroundId: string) {
    try {
      // Summoner profile background ID is set via LCU
      const summoner = await ctx.lcu.request('GET', '/lol-summoner/v1/current-summoner');
      const { summonerId } = summoner as { summonerId: number };

      await ctx.lcu.request('PUT', `/lol-summoner/v1/summoners/${summonerId}`, {
        profileIconId: parseInt(backgroundId),
      });
    } catch (e) {
      ctx.log.warn('Could not set background via LCU:', String(e));
    }
  }
}
