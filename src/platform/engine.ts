// The recommendation engine in Rust (src-tauri/src/commands/engine.rs): one call per screen.
import { invoke } from '@tauri-apps/api/core';
import type {
  Answered, Asker, ChampionAnswer, ChampionRequest, DraftBoard, DraftFocus, DraftFocusRequest, DraftRequest, HistoryRequest,
  LoadingAnswer, LoadingRequest, MatchAnswer, MatchRequest, Progress, RolesAnswer, RolesRequest, WhyCard, WhyRequest,
} from '../core/recommendation/generatedTypes.ts';

export interface EngineSource {
  // Keeps the saved matches and answers the version the requests name them by.
  history(request: HistoryRequest): Promise<number>;
  draft(request: DraftRequest): Promise<Answered<DraftBoard>>;
  // The three with items are asked for as much of them as the screen will wait for (`items`).
  focus(request: DraftFocusRequest, items: Progress, by: Asker): Promise<Answered<DraftFocus>>;
  champion(request: ChampionRequest, items: Progress): Promise<Answered<ChampionAnswer>>;
  match(request: MatchRequest, items: Progress): Promise<Answered<MatchAnswer>>;
  loading(request: LoadingRequest): Promise<Answered<LoadingAnswer>>;
  roles(request: RolesRequest): Promise<Answered<RolesAnswer>>;
  // What weighed in a choice: what is known of it already or, with `whole`, all of it.
  why(request: WhyRequest, whole: boolean): Promise<Answered<WhyCard>>;
}

// The refusal of a request that named saved matches replaced meanwhile (src-tauri/src/error.rs).
export const isStaleHistory = (error: unknown) => String(error).includes('history out of date');

// The end of a wait for items that a newer question of the same screen took over (same file).
export const isSuperseded = (error: unknown) => String(error).includes('superseded by a newer question');

export const engineSource: EngineSource = {
  history: (request) => invoke('engine_history', { request }),
  draft: (request) => invoke('engine_draft', { request }),
  focus: (request, items, by) => invoke('engine_focus', { request, items, by }),
  champion: (request, items) => invoke('engine_champion', { request, items }),
  match: (request, items) => invoke('engine_match', { request, items }),
  loading: (request) => invoke('engine_loading', { request }),
  roles: (request) => invoke('engine_roles', { request }),
  why: (request, whole) => invoke('engine_why', { request, whole }),
};
