/**
 * JS-side API bridge.
 * Wraps the raw native functions exposed by Rust into ergonomic async APIs.
 */
export function setupApiBridge(): void {
  const native = (window as any).__AetherNative;
  if (!native) return;

  const Aether = (window as any).Aether;
  if (!Aether) return;

  // Filesystem API
  Aether.fs = {
    readFile: (path: string) => native.fsReadFile(path),
    readBinary: (path: string) => native.fsReadBinary(path),
    writeFile: (path: string, content: string) => native.fsWriteFile(path, content),
    writeBinary: (path: string, data: Uint8Array) => native.fsWriteBinary(path, data),
    exists: (path: string) => native.fsExists(path),
    readDir: (path: string) => native.fsReadDir(path),
    mkdir: (path: string) => native.fsMkdir(path),
    remove: (path: string) => native.fsRemove(path),
  };

  // LCU API
  const lcuListeners = new Map<string, Set<Function>>();

  Aether.lcu = {
    request: (method: string, endpoint: string, body?: unknown) =>
      native.lcuRequest(method, endpoint, body ? JSON.stringify(body) : undefined),

    subscribe: (eventPath: string, listener: Function) => {
      if (!lcuListeners.has(eventPath)) {
        lcuListeners.set(eventPath, new Set());
        native.lcuSubscribe(eventPath, (rawEvent: string) => {
          const event = JSON.parse(rawEvent);
          lcuListeners.get(eventPath)?.forEach((h) => h(event));
        });
      }
      lcuListeners.get(eventPath)!.add(listener);
      return () => lcuListeners.get(eventPath)?.delete(listener);
    },

    onConnect: (listener: Function) => {
      const unsub = Aether.events.on('lcu:connected', listener);
      return unsub;
    },

    onDisconnect: (listener: Function) => {
      const unsub = Aether.events.on('lcu:disconnected', listener);
      return unsub;
    },

    get isConnected() {
      return native.lcuIsConnected?.() ?? false;
    },
  };

  // Event bus API
  const eventListeners = new Map<string, Map<number, Function>>();
  let nextId = 0;

  Aether.events = {
    on: (event: string, handler: Function) => {
      const id = nextId++;
      if (!eventListeners.has(event)) eventListeners.set(event, new Map());
      eventListeners.get(event)!.set(id, handler);
      return () => eventListeners.get(event)?.delete(id);
    },
    once: (event: string, handler: Function) => {
      let unsub: Function;
      const wrapped = (data: unknown) => { handler(data); unsub(); };
      unsub = Aether.events.on(event, wrapped);
      return unsub;
    },
    emit: (event: string, data?: unknown) => {
      eventListeners.get(event)?.forEach((h) => {
        try { h(data); } catch (e) { console.error('[AetherLoader] Event handler error:', e); }
      });
      // Also notify native layer for cross-context events
      native.eventsEmit?.(event, data ? JSON.stringify(data) : '{}');
    },
    off: (unsub: Function) => unsub(),
  };

  // DataStore API
  Aether.datastore = {
    get: (key: string) =>
      native.datastoreGet(key).then((v: string | null) => v ? JSON.parse(v) : null),
    set: (key: string, value: unknown) =>
      native.datastoreSet(key, JSON.stringify(value)),
    delete: (key: string) => native.datastoreDelete(key),
    clear: () => native.datastoreClear(),
  };

  // DevTools API
  Aether.devtools = {
    open: () => native.devtoolsOpen?.(),
    getPort: () => native.devtoolsGetPort?.() ?? 8315,
    getUrl: () => `http://localhost:${Aether.devtools.getPort()}`,
  };

  // RCP API
  Aether.rcp = {
    preInit: (name: string, cb: Function) => native.rcpPreInit?.(name, cb),
    postInit: (name: string, cb: Function) => native.rcpPostInit?.(name, cb),
    whenReady: (name: string) => new Promise((resolve) => {
      native.rcpPostInit?.(name, resolve);
    }),
    get: (name: string) => native.rcpGet?.(name) ?? null,
  };
}
