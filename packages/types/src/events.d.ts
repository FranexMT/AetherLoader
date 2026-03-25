import type { Unsubscribe } from './lcu';

/**
 * Cross-plugin event system.
 */
export interface EventAPI {
  /** Subscribe to an event. Returns an unsubscribe function. */
  on<T = unknown>(event: string, handler: EventHandler<T>): Unsubscribe;

  /** Subscribe to an event once. Automatically unsubscribes after first call. */
  once<T = unknown>(event: string, handler: EventHandler<T>): Unsubscribe;

  /** Emit an event to all subscribers. */
  emit<T = unknown>(event: string, data?: T): void;

  /** Remove a handler by the unsubscribe function. */
  off(unsubscribe: Unsubscribe): void;
}

export type EventHandler<T = unknown> = (data: T) => void;

/**
 * Built-in AetherLoader event names.
 */
export declare const AetherEvents: {
  /** AetherLoader is ready; plugins are about to load. */
  readonly READY: 'aether:ready';
  /** A plugin was successfully loaded. */
  readonly PLUGIN_LOADED: 'aether:plugin-loaded';
  /** A plugin was unloaded. */
  readonly PLUGIN_UNLOADED: 'aether:plugin-unloaded';
  /** LCU connection established. */
  readonly LCU_CONNECTED: 'lcu:connected';
  /** LCU connection lost. */
  readonly LCU_DISCONNECTED: 'lcu:disconnected';
  /** The client navigated to a new screen. */
  readonly CLIENT_NAVIGATE: 'client:navigate';
};
