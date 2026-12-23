// What every champion of both teams does in a fight.
import { championBrief } from '../../../core/engine/team/briefs.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { ChampIcon, useGameData } from '../../database/index.ts';
import { championIds } from '../draftModel.ts';
import type { DraftModel } from '../types.ts';
import { BriefLine } from './BriefLine.tsx';

export function BriefList({ model }: { model: DraftModel }) {
  const t = useT();
  const data = useGameData();
  const teams = [['draft.allies', championIds(model.allies)], ['draft.enemies', championIds(model.enemies)]] as const;
  return (
    <>
      {teams.map(([title, ids]) => (ids.length ? (
        <section key={title}>
          <h3 className="sub">{t(title)}</h3>
          <ul className="draft-briefs">
            {ids.map((id) => (
              <li key={id}>
                <ChampIcon id={id} size="sm" />
                <div><strong>{data.champName(id)}</strong><BriefLine brief={championBrief(data.db.byId[id])} /></div>
              </li>
            ))}
          </ul>
        </section>
      ) : null))}
    </>
  );
}
