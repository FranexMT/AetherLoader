import type { AetherPlugin, PluginManifest as PluginMeta } from '@aether/types';

interface PluginManifest {
  id: string;
  name: string;
  version: string;
  entry: string;
  dependencies?: Record<string, string>;
  permissions?: string[];
}

interface PluginInstance {
  manifest: PluginManifest;
  plugin: AetherPlugin | null;
  state: 'pending' | 'init' | 'loaded' | 'error' | 'unloaded';
  error?: string;
}

export class ModuleLoader {
  private loaded = new Map<string, PluginInstance>();

  /**
   * Load all enabled plugins from the plugins directory.
   */
  async loadAll(): Promise<void> {
    const native = (window as any).__AetherNative;
    if (!native) {
      console.error('[AetherLoader] Native bridge not available');
      return;
    }

    // Get plugin list from native layer
    const manifests: PluginManifest[] = await native.getPluginManifests?.() ?? [];

    // Resolve load order (topological sort by dependencies)
    const ordered = this.resolveLoadOrder(manifests);

    for (const manifest of ordered) {
      await this.loadPlugin(manifest);
    }
  }

  async loadPlugin(manifest: PluginManifest): Promise<void> {
    if (this.loaded.has(manifest.id)) {
      console.warn(`[AetherLoader] Plugin ${manifest.id} already loaded`);
      return;
    }

    const instance: PluginInstance = {
      manifest,
      plugin: null,
      state: 'pending',
    };

    this.loaded.set(manifest.id, instance);

    try {
      // Read the compiled plugin bundle
      const bundle = await this.readBundle(manifest);

      // Create sandbox context
      const context = await this.createContext(manifest);

      // Execute the plugin bundle
      // The bundle sets __aether_plugin__ on the global scope (IIFE format)
      const fn = new Function('Aether', `${bundle}\nreturn __aether_plugin__;`);
      const PluginClass = fn((window as any).Aether);

      if (typeof PluginClass !== 'function') {
        throw new Error(`Plugin ${manifest.id} did not export a class`);
      }

      const plugin: AetherPlugin = new PluginClass();
      instance.plugin = plugin;

      // Run init lifecycle
      if (plugin.init) {
        await plugin.init(context as any);
      }
      instance.state = 'init';

      // Run load lifecycle (client UI is ready at this point)
      if (plugin.load) {
        await plugin.load(context as any);
      }
      instance.state = 'loaded';

      console.log(`[AetherLoader] Plugin loaded: ${manifest.name} v${manifest.version}`);
      (window as any).Aether?.events?.emit('aether:plugin-loaded', { id: manifest.id });

    } catch (err) {
      instance.state = 'error';
      instance.error = String(err);
      console.error(`[AetherLoader] Failed to load plugin ${manifest.id}:`, err);
    }
  }

  async unloadPlugin(id: string): Promise<void> {
    const instance = this.loaded.get(id);
    if (!instance || instance.state === 'unloaded') return;

    try {
      if (instance.plugin?.unload) {
        await instance.plugin.unload();
      }
      instance.state = 'unloaded';
      this.loaded.delete(id);
      console.log(`[AetherLoader] Plugin unloaded: ${id}`);
      (window as any).Aether?.events?.emit('aether:plugin-unloaded', { id });
    } catch (err) {
      console.error(`[AetherLoader] Error unloading plugin ${id}:`, err);
    }
  }

  /**
   * Hot-reload a specific plugin (called by the dev CLI).
   */
  async hotReload(id: string, bundlePath: string): Promise<void> {
    console.log(`[AetherLoader] Hot-reloading: ${id}`);
    const instance = this.loaded.get(id);
    if (instance) {
      await this.unloadPlugin(id);
    }

    // The new bundle has already been read by the time we get here
    if (instance) {
      await this.loadPlugin(instance.manifest);
    }
  }

  private async readBundle(manifest: PluginManifest): Promise<string> {
    const native = (window as any).__AetherNative;
    return await native.readPluginBundle?.(manifest.id, manifest.entry) ?? '';
  }

  private async createContext(manifest: PluginManifest): Promise<object> {
    const native = (window as any).__AetherNative;
    const perms = new Set(manifest.permissions ?? []);

    return {
      meta: { id: manifest.id, name: manifest.name, version: manifest.version },
      fs: perms.has('fs:read') || perms.has('fs:write')
        ? native.fs
        : createDeniedProxy('fs', manifest.id),
      lcu: perms.has('lcu:read') || perms.has('lcu:write')
        ? native.lcu
        : createDeniedProxy('lcu', manifest.id),
      events: native.events,
      datastore: native.datastore,
      rcp: perms.has('rcp:hook')
        ? native.rcp
        : createDeniedProxy('rcp', manifest.id),
      devtools: perms.has('devtools')
        ? native.devtools
        : createDeniedProxy('devtools', manifest.id),
      log: createLogger(manifest.id),
    };
  }

  private resolveLoadOrder(manifests: PluginManifest[]): PluginManifest[] {
    const byId = new Map(manifests.map((m) => [m.id, m]));
    const visited = new Set<string>();
    const order: PluginManifest[] = [];

    const visit = (manifest: PluginManifest, path: Set<string>) => {
      if (visited.has(manifest.id)) return;
      if (path.has(manifest.id)) {
        console.warn(`[AetherLoader] Circular dependency: ${manifest.id}`);
        return;
      }

      path.add(manifest.id);
      for (const depId of Object.keys(manifest.dependencies ?? {})) {
        const dep = byId.get(depId);
        if (dep) visit(dep, path);
      }
      path.delete(manifest.id);
      visited.add(manifest.id);
      order.push(manifest);
    };

    for (const m of manifests) visit(m, new Set());
    return order;
  }
}

function createDeniedProxy(apiName: string, pluginId: string): object {
  return new Proxy({}, {
    get() {
      return () => {
        throw new Error(
          `Plugin '${pluginId}' does not have permission to access '${apiName}'. ` +
          `Add the required permission to manifest.json`
        );
      };
    },
  });
}

function createLogger(pluginId: string) {
  const prefix = `[${pluginId}]`;
  return {
    debug: (...a: unknown[]) => console.debug(prefix, ...a),
    info: (...a: unknown[]) => console.info(prefix, ...a),
    warn: (...a: unknown[]) => console.warn(prefix, ...a),
    error: (...a: unknown[]) => console.error(prefix, ...a),
  };
}
