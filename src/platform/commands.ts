// Typed wrappers of the Rust commands (src-tauri/src/commands). The IPC boundary: arguments
// and results are checked here once, everything above works with typed values.
import { invoke, type Channel } from '@tauri-apps/api/core';
import type { BaseAnswer, DatabaseSituation } from '../core/data/types.ts';
import type { RawJson } from '../core/shared/json.ts';
import type { LcuStatus } from '../core/lcu/types.ts';
import type { UpdateInfo } from './updater.ts';

export interface DevOptions { live: boolean; roster: string | null }

export const commands = {
  databaseLoad: (lang: string) => invoke<BaseAnswer | null>('database_load', { lang }),
  databaseStatus: () => invoke<DatabaseSituation>('database_status'),

  dataReadText: (path: string) => invoke<string | null>('data_read_text', { path }),
  dataWriteText: (path: string, text: string) => invoke<void>('data_write_text', { path, text }),
  dataExists: (path: string) => invoke<boolean>('data_exists', { path }),
  dataRename: (from: string, to: string) => invoke<void>('data_rename', { from, to }),
  dataRemove: (path: string) => invoke<void>('data_remove', { path }),
  dataList: (path: string) => invoke<string[]>('data_list', { path }),
  dataModified: (path: string) => invoke<number | null>('data_modified', { path }),

  lcuStart: (leagueDir: string) => invoke<void>('lcu_start', { leagueDir }),
  lcuStatus: () => invoke<LcuStatus>('lcu_status'),
  lcuRequest: (method: string, path: string, body?: unknown) => invoke<RawJson>('lcu_request', { method, path, body: body ?? null }),
  liveGameData: () => invoke<RawJson | null>('live_game_data'),

  overlayApply: (visible: boolean, interactive: boolean) => invoke<void>('overlay_apply', { visible, interactive }),
  overlayPlace: (x: number, y: number) => invoke<void>('overlay_place', { x, y }),
  overlayResize: (height: number, dragHeight: number, button: [number, number, number, number]) =>
    invoke<void>('overlay_resize', { height, dragHeight, button }),
  overlayScale: (scale: number) => invoke<void>('overlay_scale', { scale }),
  overlayReload: () => invoke<void>('overlay_reload'),

  updateCheck: () => invoke<UpdateInfo | null>('update_check'),
  updateDownload: (onProgress: Channel<number>) => invoke<void>('update_download', { onProgress }),
  updateInstall: () => invoke<void>('update_install'),

  devOptions: () => invoke<DevOptions>('dev_options'),
};

// Errors from Rust arrive as their message string.
export const errorMessage = (e: unknown) => (e instanceof Error ? e.message : String(e));
