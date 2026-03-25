import type { FileSystemAPI } from './api';
import type { LcuAPI } from './lcu';
import type { EventAPI } from './events';
import type { RcpAPI } from './rcp';

/**
 * Core interface that every AetherLoader plugin must implement.
 */
export interface AetherPlugin {
  /** Plugin metadata. Must be a static object. */
  readonly meta: PluginMeta;

  /**
   * Called once when the plugin is first loaded.
   * Use this to set up state and register RCP hooks (before client UI loads).
   */
  init?(context: PluginContext): void | Promise<void>;

  /**
   * Called when the League Client UI is fully loaded (DOMContentLoaded equivalent).
   * Use this to modify the UI, start features, etc.
   */
  load?(context: PluginContext): void | Promise<void>;

  /**
   * Called when the plugin is disabled or the client closes.
   * Clean up event listeners, DOM modifications, and other resources.
   */
  unload?(): void | Promise<void>;
}

export interface PluginMeta {
  /** Unique plugin identifier in reverse-domain notation: "com.author.plugin-name" */
  id: string;
  /** Human-readable plugin name */
  name: string;
  /** SemVer version string */
  version: string;
  description?: string;
  author?: string;
  /** Homepage or repository URL */
  url?: string;
}

/**
 * Context object passed to plugin lifecycle methods.
 * Contains only the APIs the plugin has permission to use.
 */
export interface PluginContext {
  /** Plugin metadata */
  readonly meta: PluginMeta;
  /** Sandboxed filesystem access */
  readonly fs: FileSystemAPI;
  /** LCU REST and WebSocket API */
  readonly lcu: LcuAPI;
  /** Cross-plugin event system */
  readonly events: EventAPI;
  /** Persistent key-value storage */
  readonly datastore: DataStoreAPI;
  /** Riot Client Platform hook system */
  readonly rcp: RcpAPI;
  /** Structured logging */
  readonly log: LogAPI;
}

/**
 * Permissions that a plugin can request in its manifest.json.
 * Users are informed of requested permissions before installing.
 */
export type Permission =
  | 'fs:read'           // Read files from plugin data dir
  | 'fs:write'          // Write files to plugin data dir
  | 'lcu:read'          // Read LCU API endpoints
  | 'lcu:write'         // Modify LCU state (POST/PUT/DELETE)
  | 'devtools'          // Open Chrome DevTools
  | 'rcp:hook'          // Intercept Riot Client Platform plugins
  | 'network'           // Make requests to external URLs
  | 'dom:unrestricted'; // Direct DOM access (disables Worker sandbox)

export interface DataStoreAPI {
  get<T = unknown>(key: string): Promise<T | null>;
  set<T = unknown>(key: string, value: T): Promise<void>;
  delete(key: string): Promise<void>;
  clear(): Promise<void>;
}

export interface LogAPI {
  debug(...args: unknown[]): void;
  info(...args: unknown[]): void;
  warn(...args: unknown[]): void;
  error(...args: unknown[]): void;
}
