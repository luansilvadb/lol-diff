// Why each item: the core with the stats that matter and its reasons, and the items to buy
// instead when the match asks for them.
import type { Build, BuildItem } from '../../../core/recommendation/generatedTypes.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { useGameData } from '../../database/index.ts';
import { ReasonRow } from './ReasonRow.tsx';

export function ItemReasons({ build }: { build: Build }) {
  const t = useT();
  const data = useGameData();
  const column = (title: string, items: BuildItem[]) => {
    const known = items.filter((e) => data.item(e.id));
    return known.length ? (
      <div>
        <h3>{title}</h3>
        <ul>{known.map((e) => <ReasonRow key={e.id} entry={e} />)}</ul>
      </div>
    ) : null;
  };
  return (
    <section className="sup cp-card">
      <h2 className="cap">{t('build.why')}</h2>
      <div className="cp-reasons">
        {column(t('build.core'), build.core)}
        {column(t('build.situational'), build.situational)}
      </div>
    </section>
  );
}
