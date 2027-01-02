// The recommendation engine in Rust (src-tauri/src/commands/engine.rs): one call per screen.
import { invoke } from '@tauri-apps/api/core';
import type {
  Answered, ChampionAnswer, ChampionRequest, DraftBoard, DraftFocus, DraftFocusRequest, DraftRequest,
  LoadingAnswer, LoadingRequest, MatchAnswer, MatchRequest, RolesAnswer, RolesRequest,
} from '../core/recommendation/generatedTypes.ts';

export interface EngineSource {
  draft(request: DraftRequest): Promise<Answered<DraftBoard>>;
  focus(request: DraftFocusRequest): Promise<Answered<DraftFocus>>;
  champion(request: ChampionRequest): Promise<Answered<ChampionAnswer>>;
  match(request: MatchRequest): Promise<Answered<MatchAnswer>>;
  loading(request: LoadingRequest): Promise<Answered<LoadingAnswer>>;
  roles(request: RolesRequest): Promise<Answered<RolesAnswer>>;
}

export const engineSource: EngineSource = {
  draft: (request) => invoke('engine_draft', { request }),
  focus: (request) => invoke('engine_focus', { request }),
  champion: (request) => invoke('engine_champion', { request }),
  match: (request) => invoke('engine_match', { request }),
  loading: (request) => invoke('engine_loading', { request }),
  roles: (request) => invoke('engine_roles', { request }),
};
