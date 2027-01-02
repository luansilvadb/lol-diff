// The in-game widget's behaviour, run in the main window: shown only while a match runs (or in
// preview / move mode), hidden with a global hotkey, moved after a press on its move button,
// placed where the player left it.
// The widget window itself only renders what it is sent (WidgetApp).
import type { PlayingGame } from '../../core/live/types.ts';
import { nativeEvents, registerHotkeys, widgetWindow, windowMessages } from '../../platform/index.ts';
import { Store } from '../../shared/lib/Store.ts';
import { StaleBase, type EngineService } from '../builds/index.ts';
import type { DatabaseService } from '../database/index.ts';
import { isPlaying, matchInput, onAir, type LiveGameService, type OnAir } from '../liveGame/index.ts';
import type { SettingsService } from '../settings/index.ts';
import { SCALE_MAX, SCALE_MIN, WIDGET_READY, WIDGET_SCALE, WIDGET_UPDATE, type WidgetState, type WidgetUpdate } from './types.ts';

const SAVE_DELAY_MS = 400;
const NO_BUILD: OnAir = { role: null, opp: null, data: null };

export class OverlayService {
  readonly store = new Store<WidgetState>({ gameActive: false, moveMode: false, preview: false, userHidden: false, opacity: 0.92 });
  private shown = NO_BUILD;
  private pushed = 0;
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

  // Sends the widget what it shows. Of two at once, the later one sends.
  private async push() {
    const turn = ++this.pushed;
    const { game: live } = this.live.store.get();
    const game = isPlaying(live) && !live.demo && !live.result ? live : null;
    const shown = game && this.database.data ? await this.ask(game) : NO_BUILD;
    if (turn !== this.pushed) return;
    this.shown = shown;
    const { language, overlay } = this.settings.value;
    const update: WidgetUpdate = { state: this.store.get(), language, overlay, game, opp: shown.opp, model: shown.data };
    await windowMessages.send('overlay', WIDGET_UPDATE, update).catch(() => {});
  }

  private async ask(game: PlayingGame): Promise<OnAir> {
    try {
      return onAir(game, await this.engine.match(matchInput(game)));
    } catch (error) {
      // Another database came up meanwhile, and that asks again by itself.
      if (error instanceof StaleBase) return this.shown;
      console.error('[engine]', error);
      return NO_BUILD;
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
