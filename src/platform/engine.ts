// The recommendation engine in Rust (src-tauri/src/commands/engine.rs): one call per screen.
import { invoke } from '@tauri-apps/api/core';
import type {
  Answered, ChampionAnswer, ChampionRequest, DraftBoard, DraftFocus, DraftFocusRequest, DraftRequest, HistoryRequest,
  LoadingAnswer, LoadingRequest, MatchAnswer, MatchRequest, RolesAnswer, RolesRequest,
} from '../core/recommendation/generatedTypes.ts';

export interface EngineSource {
  // Keeps the saved matches and answers the version the requests name them by.
  history(request: HistoryRequest): Promise<number>;
  draft(request: DraftRequest): Promise<Answered<DraftBoard>>;
  focus(request: DraftFocusRequest): Promise<Answered<DraftFocus>>;
  champion(request: ChampionRequest): Promise<Answered<ChampionAnswer>>;
  match(request: MatchRequest): Promise<Answered<MatchAnswer>>;
  loading(request: LoadingRequest): Promise<Answered<LoadingAnswer>>;
  roles(request: RolesRequest): Promise<Answered<RolesAnswer>>;
}

// The refusal of a request that named saved matches replaced meanwhile (src-tauri/src/error.rs).
export const isStaleHistory = (error: unknown) => String(error).includes('history out of date');

export const engineSource: EngineSource = {
  history: (request) => invoke('engine_history', { request }),
  draft: (request) => invoke('engine_draft', { request }),
  focus: (request) => invoke('engine_focus', { request }),
  champion: (request) => invoke('engine_champion', { request }),
  match: (request) => invoke('engine_match', { request }),
  loading: (request) => invoke('engine_loading', { request }),
  roles: (request) => invoke('engine_roles', { request }),
};
