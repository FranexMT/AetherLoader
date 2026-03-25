/**
 * Sandboxed filesystem API.
 * All paths are relative to the plugin's data directory.
 */
export interface FileSystemAPI {
  /** Read a file as a UTF-8 string. */
  readFile(path: string): Promise<string>;
  /** Read a file as a Uint8Array. */
  readBinary(path: string): Promise<Uint8Array>;
  /** Write a UTF-8 string to a file. Creates parent directories as needed. */
  writeFile(path: string, content: string): Promise<void>;
  /** Write binary data to a file. */
  writeBinary(path: string, data: Uint8Array): Promise<void>;
  /** Check if a path exists. */
  exists(path: string): Promise<boolean>;
  /** List files and directories in a directory. */
  readDir(path: string): Promise<FileEntry[]>;
  /** Create a directory and all parent directories. */
  mkdir(path: string): Promise<void>;
  /** Delete a file or empty directory. */
  remove(path: string): Promise<void>;
}

export interface FileEntry {
  name: string;
  isFile: boolean;
  isDirectory: boolean;
  size?: number;
  modifiedAt?: number; // Unix timestamp
}

/**
 * DevTools API.
 * Requires the 'devtools' permission.
 */
export interface DevToolsAPI {
  /** Open Chrome DevTools in the default browser. */
  open(): void;
  /** Get the remote debugging port. */
  getPort(): number;
  /** Get the DevTools URL. */
  getUrl(): string;
}
