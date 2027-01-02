// The recommendation engine (Rust) in the app's context: each screen's question with the player's
// champion pool. An answer from another database than the one on screen is refused.
import type {
  Answered, ChampionAnswer, ChampionRequest, DraftBoard, DraftFocus, DraftRequest, LoadingAnswer, LoadingRequest, MatchAnswer,
  MatchRequest,
} from '../../core/recommendation/generatedTypes.ts';
import type { EngineSource } from '../../platform/index.ts';
import type { ClientService } from '../client/index.ts';
import type { DatabaseService } from '../database/index.ts';
import type { SettingsService } from '../settings/index.ts';
import { Answers } from './Answers.ts';
import { StaleBase } from './StaleBase.ts';

export type DraftInput = Pick<DraftRequest, 'live' | 'allies' | 'enemies' | 'bans' | 'myRole' | 'marked'>;
export type ChampionInput = Pick<ChampionRequest, 'championId' | 'enemyId' | 'enemyIds' | 'role'>;

export class EngineService {
  readonly answers = new Answers();

  constructor(
    private readonly source: EngineSource,
    private readonly database: DatabaseService,
    private readonly settings: SettingsService,
    private readonly client: ClientService,
  ) {}

  // What a screen's answer depends on beyond what the screen asks about.
  depends(): string {
    return JSON.stringify([this.database.data?.version ?? 0, this.context(), this.client.connected]);
  }

  private async fresh<T>(run: () => Promise<Answered<T>>): Promise<T> {
    const data = this.database.data;
    const { release, revision, answer } = await run();
    if (release !== data?.release || revision !== data.revision) throw new StaleBase();
    return answer;
  }

  private context() {
    return { pool: this.settings.value.pool, pickableIds: this.client.pickable };
  }

  draftBoard(input: DraftInput): Promise<DraftBoard> {
    return this.fresh(() => this.source.draft({ ...input, ...this.context() }));
  }

  draftFocus(input: DraftInput, focus: string | null): Promise<DraftFocus> {
    return this.fresh(() => this.source.focus({ draft: { ...input, ...this.context() }, focus }));
  }

  champion(input: ChampionInput): Promise<ChampionAnswer> {
    return this.fresh(() => this.source.champion(input));
  }

  match(request: MatchRequest): Promise<MatchAnswer> {
    return this.fresh(() => this.source.match(request));
  }

  loading(request: LoadingRequest): Promise<LoadingAnswer> {
    return this.fresh(() => this.source.loading(request));
  }
}
