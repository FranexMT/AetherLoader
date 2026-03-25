import type { RcpAPI } from '@aether/types';

/**
 * Helper to create RCP hooks with a fluent API.
 */
export function createHooks(rcp: RcpAPI) {
  return {
    /**
     * Hook into an RCP plugin after it initializes.
     * @example
     * createHooks(ctx.rcp).afterInit('rcp-fe-lol-lobby', (api) => {
     *   // api is the lobby plugin's exported API
     * });
     */
    afterInit(rcpName: string, callback: (api: unknown) => void) {
      rcp.postInit(rcpName, callback);
      return this;
    },

    /**
     * Hook into an RCP plugin before it initializes.
     */
    beforeInit(rcpName: string, callback: (api: unknown) => void) {
      rcp.preInit(rcpName, callback);
      return this;
    },

    /**
     * Wait for an RCP plugin and then run a callback.
     */
    async whenReady(rcpName: string, callback: (api: unknown) => void) {
      const api = await rcp.whenReady(rcpName);
      callback(api);
    },
  };
}
