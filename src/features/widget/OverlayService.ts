// The in-game widget's behaviour, run in the main window: shown only while a match runs (or in
// preview / move mode), hidden with a global hotkey, moved after a press on its move button,
// placed where the player left it.
// The widget window itself only renders what it is sent (WidgetApp).
import type { PlayingGame } from '../../core/live/types.ts';
import type { MatchAnswer } from '../../core/recommendation/generatedTypes.ts';
import { nativeEvents, registerHotkeys, widgetWindow, windowMessages } from '../../platform/index.ts';
import { Store } from '../../shared/lib/Store.ts';
import { StaleBase, type EngineService } from '../builds/index.ts';
import type { DatabaseService } from '../database/index.ts';
import { enemyNow, isPlaying, matchInput, NO_BUILD, NOTHING_YET, onAir, type LiveGameService, type OnAir } from '../liveGame/index.ts';
import type { SettingsService } from '../settings/index.ts';
import { SCALE_MAX, SCALE_MIN, WIDGET_READY, WIDGET_SCALE, WIDGET_UPDATE, type WidgetState, type WidgetUpdate } from './types.ts';
import { widgetKey } from './widgetKey.ts';

const SAVE_DELAY_MS = 400;

export class OverlayService {
  readonly store = new Store<WidgetState>({ gameActive: false, moveMode: false, preview: false, userHidden: false, opacity: 0.92 });
  private shown = NOTHING_YET;
  // Empty when it has to be asked again.
  private modelKey = '';
  // The gold the build is worked out with: that of the last change of what it depends on.
  private built = { key: '', gold: 0 };
  private saveTimer: ReturnType<typeof setTimeout> | undefined;

  constructor(
    private readonly settings: SettingsService,
    private readonly live: LiveGameService,
    private readonly engine: EngineService,
    private readonly database: DatabaseService,
  ) {}

  async init() {
    const { bounds, scale } = this.settings.value.overlay;
    await widgetWindow.scale(scale);
    if (bounds) await widgetWindow.place(bounds.x, bounds.y);
    await this.registerShortcuts();
    this.live.store.subscribe(() => { void this.onGame(); });
    // A new database changes the build of the same match.
    let data = this.database.data;
    this.database.store.subscribe(() => {
      if (this.database.data === data) return;
      data = this.database.data;
      void this.push();
    });
    void nativeEvents.overlayMoved((pos) => this.rememberBounds(pos));
    void nativeEvents.overlayMoveButton(() => this.toggleMove());
    // A reloaded widget page starts at 100% again.
    void windowMessages.listen(WIDGET_READY, () => { void widgetWindow.scale(this.settings.value.overlay.scale); void this.push(); });
    void windowMessages.listen<number>(WIDGET_SCALE, (scale) => this.setScale(scale));
    this.update();
  }

  private registerShortcuts(): Promise<string[]> {
    return registerHotkeys([[this.settings.value.overlay.toggleKey, () => this.toggleVisible()]]);
  }

  private rememberBounds(pos: { x: number; y: number }) {
    clearTimeout(this.saveTimer);
    this.saveTimer = setTimeout(() => {
      this.settings.set({ overlay: { ...this.settings.value.overlay, bounds: { x: Math.round(pos.x), y: Math.round(pos.y) } } });
    }, SAVE_DELAY_MS);
  }

  // A simulated match is never shown over the desktop. A match is over once the game reports its
  // end (the client stays InProgress on the victory screen): the widget goes, move mode with it
  // (the preview keeps its own).
  private async onGame() {
    const { game } = this.live.store.get();
    const active = isPlaying(game) && !game.demo && !game.result;
    const s = this.store.get();
    if (active !== s.gameActive) {
      this.store.set({ gameActive: active, ...(active ? {} : { userHidden: false, moveMode: s.preview }) });
      this.update();
    }
    await this.push();
  }

  private update() {
    const { enabled, opacity } = this.settings.value.overlay;
    const s = this.store.get();
    const visible = enabled && !s.userHidden && (s.gameActive || s.moveMode || s.preview);
    this.store.set({ opacity });
    void widgetWindow.apply(visible, s.moveMode);
    void this.push();
  }

  // Sends the widget what it shows; the build is recomputed only when it can change.
  private async push() {
    const { game } = this.live.store.get();
    const playing = isPlaying(game) && !game.demo && !game.result ? game : null;
    const data = this.database.data;
    if (playing && data) {
      const build = `${data.version} ${widgetKey(playing)}`;
      // The points spent change which ability is next without changing the build.
      const key = `${build} ${JSON.stringify(playing.me.abilities)}`;
      if (key !== this.modelKey) {
        this.modelKey = key;
        if (build !== this.built.key) this.built = { key: build, gold: playing.me.gold };
        const answer = await this.ask(playing, (partial) => {
          if (key !== this.modelKey) return;
          this.shown = partial;
          void this.send(playing);
        });
        // A later push asked for something else meanwhile, and sends it.
        if (key !== this.modelKey) return;
        this.shown = answer;
        // The next poll asks again for what could not be worked out.
        if (answer.found.failed) this.modelKey = '';
      }
    } else {
      this.shown = NOTHING_YET;
      this.modelKey = '';
    }
    await this.send(playing);
  }

  private async send(game: PlayingGame | null) {
    const { language, overlay } = this.settings.value;
    const { opp, data: model, found } = this.shown;
    const update: WidgetUpdate = { state: this.store.get(), language, overlay, game, opp: game && enemyNow(game, opp), model, found };
    await windowMessages.send('overlay', WIDGET_UPDATE, update).catch(() => {});
  }

  // `show` gets each step of the answer while the rest is worked out.
  private async ask(game: PlayingGame, show: (partial: OnAir) => void): Promise<OnAir> {
    const last = this.shown;
    const tuned = (answer: MatchAnswer) => onAir(game, answer, last);
    try {
      return tuned(await this.engine.match(matchInput(game, this.built.gold), (partial) => show(tuned(partial))));
    } catch (error) {
      // Another database came up meanwhile, and that asks again by itself.
      if (error instanceof StaleBase) return last;
      console.error('[engine]', error);
      return { ...NO_BUILD, opp: last.opp };
    }
  }

  toggleVisible() {
    this.store.set({ userHidden: !this.store.get().userHidden });
    this.update();
  }

  toggleMove() {
    const moveMode = !this.store.get().moveMode;
    this.store.set({ moveMode, ...(moveMode ? { userHidden: false } : {}) });
    this.update();
  }

  setPreview(on: boolean) {
    this.store.set({ preview: on, moveMode: on });
    this.update();
  }

  setScale(value: number) {
    const scale = Math.min(SCALE_MAX, Math.max(SCALE_MIN, Number(value) || 1));
    this.settings.set({ overlay: { ...this.settings.value.overlay, scale } });
    void widgetWindow.scale(scale);
    void this.push();
  }

  // After a settings change: hotkeys again, visibility and a fresh widget (language).
  async applySettings(): Promise<string[]> {
    const failed = await this.registerShortcuts();
    this.update();
    await widgetWindow.reload();
    return failed;
  }

  reload() { void widgetWindow.reload(); }
}
