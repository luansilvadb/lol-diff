// A whole draft, pick by pick, drawn at every step of the engine: what the strip under the champion
// in focus and the details window say of the build, and when.
import { act, createElement } from 'react';
import { test } from 'vitest';
import assert from 'node:assert';
import type { Role } from '../../../src/core/data/types.ts';
import { ExportService } from '../../../src/features/builds/ExportService.ts';
import { EngineService, foundOf } from '../../../src/features/builds/index.ts';
import { ChampSelectService } from '../../../src/features/champSelect/ChampSelectService.ts';
import { DraftSetup } from '../../../src/features/champSelect/components/DraftSetup.tsx';
import { LoadoutStrip } from '../../../src/features/champSelect/components/LoadoutStrip.tsx';
import { useDraft } from '../../../src/features/champSelect/hooks/useDraft.ts';
import type { DraftModel } from '../../../src/features/champSelect/types.ts';
import { ClientService } from '../../../src/features/client/index.ts';
import { DatabaseService } from '../../../src/features/database/index.ts';
import { MatchHistoryService } from '../../../src/features/matchHistory/index.ts';
import { SettingsService } from '../../../src/features/settings/index.ts';
import { ServiceRegistry } from '../../../src/shared/hooks/services.tsx';
import { I18nService } from '../../../src/shared/i18n/I18nService.ts';
import { Translator } from '../../../src/shared/i18n/Translator.ts';
import { Store } from '../../../src/shared/lib/Store.ts';
import { ModalController } from '../../../src/shared/ui/overlays/ModalController.tsx';
import { ToastController } from '../../../src/shared/ui/overlays/ToastController.ts';
import { TooltipController } from '../../../src/shared/ui/overlays/TooltipController.ts';
import { fixture } from '../../helpers.ts';
import { renderHook } from '../../renderHook.ts';
import { data, draw, drawn, kitOf, runeNames, stagedEngine, t, USUAL, words, workedOut } from '../builds/stages.ts';

type Pick = [side: 'ally' | 'enemy', seat: number, champion: string];
interface Asked { focus: string; draft: { enemies: { championId: string | null }[]; allies: { championId: string | null }[] } }

const ROLES: Role[] = ['TOP', 'JUNGLE', 'MIDDLE', 'BOTTOM', 'SUPPORT'];
const PICKS: Pick[] = [
  ['ally', 0, 'Garen'], ['enemy', 0, 'Darius'], ['enemy', 1, 'Vi'], ['ally', 1, 'LeeSin'], ['ally', 2, 'Ahri'],
  ['enemy', 2, 'Zed'], ['enemy', 3, 'Jinx'], ['ally', 3, 'Jhin'], ['ally', 4, 'Nautilus'], ['enemy', 4, 'Thresh'],
];

const seats = (team: number) => ROLES.map((role, i) => ({ cellId: team * 5 + i, championId: null as string | null, role, isMe: !team && !i }));
const teamsOf = ({ allies, enemies }: Asked['draft']) => [...allies, ...enemies].filter((seat) => seat.championId).length;

// The build of every pick is another one, told by how many champions there are.
async function draftOf(source: 'manual') {
  const engine = stagedEngine((step, request) => {
    const { focus, draft } = request as Asked;
    return { pick: null, kitError: null, kit: kitOf(focus, 'TOP', step === 'quick' ? USUAL : workedOut(teamsOf(draft))) };
  });
  const registry = new ServiceRegistry();
  registry.add(EngineService, engine.engine);
  registry.add(I18nService, new I18nService()).store.set({ translator: new Translator('en') });
  registry.add(DatabaseService, fixture<DatabaseService>({ store: new Store({ data }), data }));
  registry.add(ClientService, fixture<ClientService>({ store: new Store({ lcu: { connected: true }, draft: null }) }));
  registry.add(MatchHistoryService, fixture<MatchHistoryService>({ store: new Store({}), learnFrom: () => [] }));
  registry.add(SettingsService, fixture<SettingsService>({ store: new Store({}) }));
  registry.add(ChampSelectService, fixture<ChampSelectService>({ store: new Store({ opponent: null, preview: null }) }));
  registry.add(ModalController, new ModalController());
  registry.add(ToastController, new ToastController());
  registry.add(TooltipController, new TooltipController());
  registry.add(ExportService, fixture<ExportService>({}));
  let model = fixture<DraftModel>({ live: false, allies: seats(0), enemies: seats(1), bans: [], myRole: 'TOP' });
  const hook = await renderHook(() => useDraft(source, model), registry);
  const nothing = () => {};
  const frame = ({ value, error, old }: typeof hook.current) => {
    const [build, found] = [value!.kit?.build ?? null, foundOf(value, error, old)];
    return draw(registry, [
      createElement(LoadoutStrip, { key: 'strip', build, found, live: false, onDetails: nothing, onBuild: nothing }),
      createElement(DraftSetup, { key: 'details', build, found, model, me: undefined }),
    ]);
  };
  return {
    ...engine,
    // Every frame of one more champion in the draft.
    async pick([side, seat, championId]: Pick) {
      const from = hook.renders.length;
      const change = (team: DraftModel['allies']) => team.map((one, i) => (i === seat ? { ...one, championId } : one));
      model = side === 'ally' ? { ...model, allies: change(model.allies) } : { ...model, enemies: change(model.enemies) };
      await act(async () => { await hook.rerender(); });
      await engine.finish();
      return hook.renders.slice(from).filter(({ value }) => value?.focus).map(frame);
    },
  };
}

const said = (key: string, frame: string) => words(frame).includes(t(key));
const whole = (n: number, frame: string) => drawn([frame], runeNames(workedOut(n))).length === 4;

test('rules 1 and 2: in a draft of ten picks no screen draws the usual build, and each pick changes the build once, whole', async () => {
  const { pick } = await draftOf('manual');
  for (const [i, next] of PICKS.entries()) {
    const n = i + 1;
    const frames = await pick(next);

    assert.deepStrictEqual(drawn(frames, runeNames(USUAL)), [], `pick ${n}: usual`);
    assert.ok(whole(n, frames[frames.length - 1]), `pick ${n}: the new one is there in the end`);
    const steps = frames.map((frame) => (whole(n, frame) ? 'new' : i && whole(i, frame) ? 'held' : 'waiting'));
    // The first pick is the player's own champion: before it there is nothing to hold.
    assert.deepStrictEqual([...new Set(steps)], [i ? 'held' : 'waiting', 'new'], `pick ${n}: ${steps}`);
    assert.strictEqual(steps.lastIndexOf('held') < steps.indexOf('new'), true, `pick ${n}: ${steps}`);
    for (const [at, frame] of frames.entries()) assert.strictEqual(said('build.searchingAgain', frame), steps[at] === 'held', `pick ${n}`);
  }
});
