// How the app was built and started: packaged or not, plus the development switches read by Rust.
import { commands, type DevOptions } from './commands.ts';

// A release build without the debug switches; development builds report `import.meta.env.DEV`.
export const isPackaged = () => !import.meta.env.DEV;

export async function devOptions(): Promise<DevOptions> {
  try { return await commands.devOptions(); } catch { return { live: false, roster: null }; }
}

export const liveGameData = () => commands.liveGameData();
