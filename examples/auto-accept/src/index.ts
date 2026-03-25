import { BasePlugin } from '@aether/sdk';
import type { PluginContext } from '@aether/types';

export default class AutoAcceptPlugin extends BasePlugin {
  readonly meta = {
    id: 'com.example.auto-accept',
    name: 'Auto Accept',
    version: '1.0.0',
    description: 'Automatically accepts match-found popups via LCU WebSocket',
    author: 'example',
  };

  async init(ctx: PluginContext) {
    super.init(ctx);
  }

  async load(ctx: PluginContext) {
    ctx.log.info('Auto Accept plugin loaded — listening for ReadyCheck events');

    // Subscribe to gameflow ReadyCheck state
    this.onLcuEvent('/lol-matchmaking/v1/ready-check', async (data) => {
      const state = (data as any)?.state;
      const playerResponse = (data as any)?.playerResponse;

      if (state === 'InProgress' && playerResponse === 'None') {
        ctx.log.info('Match found — auto-accepting');
        try {
          await ctx.lcu.request('POST', '/lol-matchmaking/v1/ready-check/accept');
          ctx.log.info('Match accepted!');
        } catch (e) {
          ctx.log.warn('Failed to accept match:', String(e));
        }
      }
    });
  }
}
