import type {
  AetherPlugin,
  PluginMeta,
  PluginContext,
  LcuEventListener,
} from '@aether/types';

/**
 * Base class for AetherLoader plugins.
 * Provides automatic cleanup of subscriptions and styles on unload.
 */
export abstract class BasePlugin implements AetherPlugin {
  abstract readonly meta: PluginMeta;

  protected ctx!: PluginContext;
  private _cleanups: Array<() => void> = [];
  private _styles: HTMLStyleElement[] = [];

  init(context: PluginContext): void {
    this.ctx = context;
  }

  /**
   * Subscribe to a LCU event. Automatically unsubscribes on plugin unload.
   */
  protected onLcuEvent<T>(
    path: string,
    handler: LcuEventListener<T>,
  ): void {
    const unsub = this.ctx.lcu.subscribe(path, handler);
    this._cleanups.push(unsub);
  }

  /**
   * Subscribe to an AetherLoader event. Automatically unsubscribes on plugin unload.
   */
  protected onEvent<T>(event: string, handler: (data: T) => void): void {
    const unsub = this.ctx.events.on(event, handler);
    this._cleanups.push(unsub);
  }

  /**
   * Inject CSS into the League Client UI.
   * Automatically removed on plugin unload.
   */
  protected addStyle(cssText: string): HTMLStyleElement {
    const style = document.createElement('style');
    style.setAttribute('data-aether-plugin', this.meta.id);
    style.textContent = cssText;
    document.head.appendChild(style);
    this._styles.push(style);
    return style;
  }

  /**
   * Register a cleanup function to run on plugin unload.
   */
  protected onUnload(fn: () => void): void {
    this._cleanups.push(fn);
  }

  unload(): void {
    // Remove injected styles
    for (const style of this._styles) {
      style.remove();
    }
    this._styles = [];

    // Run registered cleanups
    for (const cleanup of this._cleanups) {
      try {
        cleanup();
      } catch (e) {
        console.error(`[${this.meta.id}] Cleanup error:`, e);
      }
    }
    this._cleanups = [];
  }
}
