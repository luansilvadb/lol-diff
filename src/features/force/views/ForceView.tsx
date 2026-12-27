// "Always strong": the champions of a lane in groups, beside the chosen one.
import { useRef } from 'react';
import type { Force, Role } from '../../../core/data/types.ts';
import { useService } from '../../../shared/hooks/services.tsx';
import { useEntrance } from '../../../shared/hooks/useEntrance.ts';
import { useViewState } from '../../../shared/hooks/useViewState.ts';
import { useTranslator } from '../../../shared/i18n/useT.ts';
import { fmtPatch } from '../../../shared/lib/format.ts';
import { Navigator } from '../../../shared/lib/Navigator.ts';
import { BuildService } from '../../builds/index.ts';
import { ChampionsView, joinList, LibraryBar, useGameData } from '../../database/index.ts';
import { ForceDetail } from '../components/ForceDetail.tsx';
import { ForceTier } from '../components/ForceTier.tsx';
import { LaneChoice } from '../components/LaneChoice.tsx';
import { peakOf, provenLanes, reachOf, standings } from '../standings.ts';
import { TIERS } from '../tiers.ts';

interface State { role: Role; chosen: string | null }

function Lists({ force, first }: { force: Force; first: Role }) {
  const { t, locale } = useTranslator();
  const data = useGameData();
  const nav = useService(Navigator);
  const builds = useService(BuildService);
  const [{ role, chosen }, setState] = useViewState<State>('force.view', { role: first, chosen: null });
  const list = standings(data, role);
  const [reach, peak] = [reachOf(list), peakOf(list)];
  // Until the player chooses, the panel shows the first of the list.
  const one = list.find(({ id }) => id === chosen) ?? list[0] ?? null;
  const groups = useRef<HTMLElement>(null);
  const panel = useRef<HTMLElement>(null);
  useEntrance(groups, role, { items: '.force-tier', duration: 0.35 });
  useEntrance(panel, one?.id, { from: 'translateX(14px)', duration: 0.35 });
  const open = (id: string) => {
    builds.setTarget({ championId: id, enemyId: null, role });
    nav.navigate('champion', { id });
  };
  return (
    <div className="lib">
      <LibraryBar section="force" note={t('force.source', { n: force.fights.toLocaleString(locale), patch: fmtPatch(force.patch) })} />
      <div className="force-layout">
        <section ref={groups} className="sup force-list">
          <div className="force-head">
            <div>
              <h2 className="cap">{t('force.heading')}</h2>
              <p>{t('force.how', { minutes: joinList(force.minutes.map(String), t('champion.and')) })}</p>
            </div>
            <LaneChoice value={role} onChange={(next) => setState({ role: next, chosen: null })} />
          </div>
          {one ? TIERS.map((tier) => {
            const members = list.filter((standing) => standing.tier === tier);
            return members.length ? <ForceTier key={tier} tier={tier} list={members} chosen={one.id} peak={peak} onChoose={(id) => setState({ role, chosen: id })} /> : null;
          }) : <p className="force-learning" role="status">{t('force.learning')}</p>}
        </section>
        {one ? (
          <aside ref={panel} className="sup force-panel" aria-live="polite">
            <ForceDetail standing={one} role={role} of={list.length} minutes={force.minutes} reach={reach} onOpen={() => open(one.id)} />
          </aside>
        ) : null}
      </div>
    </div>
  );
}

export function ForceView() {
  const data = useGameData();
  const [first] = provenLanes(data);
  // The sidebar leads back to the list last seen, which a newer base may no longer have.
  return data.force && first ? <Lists force={data.force} first={first} /> : <ChampionsView />;
}
