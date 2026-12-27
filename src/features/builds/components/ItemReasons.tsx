// Why each item: the core with the stats that matter and its reasons, and the items to buy
// instead when the match asks for them. The last thing to be worked out, and drawn only then.
import type { Build, BuildItem } from '../../../core/recommendation/generatedTypes.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { useGameData } from '../../database/index.ts';
import type { Found } from '../tuning.ts';
import { Ghost } from './Ghost.tsx';
import { ReasonRow } from './ReasonRow.tsx';

// As many as a build usually has of each.
const [CORE, SITUATIONAL] = [3, 5];

const GhostRows = ({ count }: { count: number }) => (
  <div aria-hidden="true">
    <h3><Ghost shape="line" /></h3>
    <ul>{Array.from({ length: count }, (_, i) => <li key={i} className="cp-reason"><Ghost shape="item-icon" /><div><Ghost shape="line wide" count={3} /></div></li>)}</ul>
  </div>
);

export function ItemReasons({ build, found }: { build: Build | null; found: Found }) {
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
    <section className="sup cp-card" aria-busy={!found.reasons}>
      <h2 className="cap">{t('build.why')}</h2>
      <div className="cp-reasons">
        {build && found.reasons ? (
          <>
            {column(t('build.core'), build.core)}
            {column(t('build.situational'), build.situational)}
          </>
        ) : <><GhostRows count={CORE} /><GhostRows count={SITUATIONAL} /></>}
      </div>
    </section>
  );
}
