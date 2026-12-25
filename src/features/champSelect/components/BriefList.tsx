// What every champion of both teams does in a fight.
import type { Brief } from '../../../core/recommendation/generatedTypes.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { ChampIcon, useGameData } from '../../database/index.ts';
import { championIds } from '../draftModel.ts';
import type { DraftModel } from '../types.ts';
import { BriefLine } from './BriefLine.tsx';

export function BriefList({ model, briefs }: { model: DraftModel; briefs: Record<string, Brief | null> }) {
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
                <div><strong>{data.champName(id)}</strong><BriefLine brief={briefs[id] ?? null} /></div>
              </li>
            ))}
          </ul>
        </section>
      ) : null))}
    </>
  );
}
