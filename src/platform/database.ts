// The database Rust keeps up to date (src-tauri/src/database): the base on screen in one answer,
// what is known about it and word of either changing. Icons load from its folder through the
// asset protocol.
import { convertFileSrc } from '@tauri-apps/api/core';
import type { BaseAnswer, DatabaseSituation } from '../core/data/types.ts';
import { commands } from './commands.ts';
import { nativeEvents, type Unlisten } from './events.ts';

export interface DatabaseSource {
  load(lang: string): Promise<BaseAnswer | null>;
  status(): Promise<DatabaseSituation>;
  onChanged(fn: () => void): Promise<Unlisten>;
  onStatus(fn: (situation: DatabaseSituation) => void): Promise<Unlisten>;
  assetUrl(dir: string, rel: string, revision: number): string;
}

export const databaseSource: DatabaseSource = {
  load: commands.databaseLoad,
  status: commands.databaseStatus,
  onChanged: nativeEvents.databaseChanged,
  onStatus: nativeEvents.databaseStatus,
  // The revision makes the webview ask again for a picture that was mended under the same name.
  assetUrl: (dir, rel, revision) => `${convertFileSrc(`${dir}\\${rel.replace(/\//g, '\\')}`)}?v=${revision}`,
};
