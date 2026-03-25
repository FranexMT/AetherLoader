import { BasePlugin } from '@aether/sdk';
import type { PluginContext } from '@aether/types';

const DARK_PURPLE_THEME = `
/* ── AetherLoader Custom Theme: Dark Purple ── */

/* Main navigation bar */
lol-uikit-navigation-bar {
  background: linear-gradient(180deg, #1a0a2e 0%, #0d0620 100%) !important;
  border-bottom: 1px solid #7b2d8b !important;
}

/* Friend list panel */
.friends-list {
  background: #0d0620 !important;
  border-left: 1px solid #2d1047 !important;
}

/* Chat input */
.chat-input {
  background: #1a0a2e !important;
  border: 1px solid #7b2d8b !important;
  color: #e0c3fc !important;
}

/* Primary buttons */
lol-uikit-flat-button[type="CONFIRM"] {
  background: linear-gradient(to bottom, #7b2d8b, #4a1060) !important;
  border-color: #9d45ae !important;
}

/* Lobby background tint */
.lol-social-friends-list__status-message {
  color: #c49fda !important;
}
`;

export default class CustomThemePlugin extends BasePlugin {
  readonly meta = {
    id: 'com.example.custom-theme',
    name: 'Custom Theme',
    version: '1.0.0',
    description: 'CSS injection example to restyle the League client UI',
    author: 'example',
  };

  async load(ctx: PluginContext) {
    // Try to load a user-supplied theme file; fall back to built-in theme
    let css = DARK_PURPLE_THEME;

    try {
      const userCss = await ctx.fs.readFile('theme.css');
      if (userCss) {
        css = userCss;
        ctx.log.info('Loaded custom theme.css');
      }
    } catch {
      ctx.log.info('No theme.css found — using built-in Dark Purple theme');
    }

    this.addStyle(css);
    ctx.log.info('Custom theme applied');
  }
}
