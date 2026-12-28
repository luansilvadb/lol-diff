// The newest reading of measured.json: what `coach progress` really makes of each case, only the
// items measured, only the runes, both and neither. Written by the coach's own test
// (src-tauri/crates/coach/tests/all/follow_alike.rs).
import { readFileSync } from 'node:fs';
import type { ProgressReading } from '../../../src/core/data/types.ts';

export const MEASURED: ProgressReading = JSON.parse(readFileSync(new URL('./measured.json', import.meta.url), 'utf8')).readings[0];
