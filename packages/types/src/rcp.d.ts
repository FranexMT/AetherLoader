/**
 * Riot Client Platform (RCP) hook system.
 * Allows intercepting Riot's internal UI plugin registrations.
 * Requires the 'rcp:hook' permission.
 */
export interface RcpAPI {
  /**
   * Register a callback to run BEFORE the target RCP plugin initializes.
   * Use this to patch or replace Riot's APIs before they're set up.
   */
  preInit(rcpName: string, callback: RcpCallback): void;

  /**
   * Register a callback to run AFTER the target RCP plugin initializes.
   * Use this to extend or modify Riot's already-set-up APIs.
   */
  postInit(rcpName: string, callback: RcpCallback): void;

  /**
   * Returns a Promise that resolves when the target RCP plugin is ready.
   * Useful for awaiting a specific plugin before running code.
   */
  whenReady(rcpName: string): Promise<unknown>;

  /**
   * Get a reference to an already-loaded RCP plugin.
   * Returns null if the plugin hasn't loaded yet.
   */
  get(rcpName: string): unknown | null;
}

export type RcpCallback = (api: unknown) => void | unknown;

/**
 * Common Riot Client Platform plugin names.
 */
export declare const RcpPlugins: {
  readonly FE_LOBBY: 'rcp-fe-lol-lobby';
  readonly FE_CHAMP_SELECT: 'rcp-fe-lol-champ-select';
  readonly FE_PREGAME: 'rcp-fe-lol-pre-end-of-game';
  readonly FE_END_OF_GAME: 'rcp-fe-lol-end-of-game';
  readonly FE_PROFILE: 'rcp-fe-lol-social';
  readonly FE_MATCH_HISTORY: 'rcp-fe-lol-match-history';
  readonly FE_STORE: 'rcp-fe-lol-store';
  readonly FE_RANKED: 'rcp-fe-lol-ranked';
  readonly FE_NAVIGATION: 'rcp-fe-lol-navigation';
  readonly FE_HOME: 'rcp-fe-lol-home';
};
