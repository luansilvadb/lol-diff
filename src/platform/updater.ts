// App updates from GitHub Releases through Velopack (src-tauri/src/updater): check, download
// with progress, then install and restart.
import { getVersion } from '@tauri-apps/api/app';
import { Channel } from '@tauri-apps/api/core';
import { commands } from './commands.ts';

export interface UpdateInfo { version: string }

export class UpdaterAdapter {
  appVersion(): Promise<string> { return getVersion(); }

  // The newer version, or null when this one is the latest.
  check(): Promise<UpdateInfo | null> { return commands.updateCheck(); }

  download(onProgress: (pct: number) => void): Promise<void> {
    const channel = new Channel<number>();
    channel.onmessage = onProgress;
    return commands.updateDownload(channel);
  }

  // Closes the app; the updater replaces it and starts it again.
  install(): Promise<void> { return commands.updateInstall(); }
}
