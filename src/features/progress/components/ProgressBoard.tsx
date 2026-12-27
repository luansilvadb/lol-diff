// The album of champions, and beside it what was found over all of them or of the one chosen.
import { useMemo, useRef, useState } from 'react';
import { useT } from '../../../shared/i18n/useT.ts';
import { cx } from '../../../shared/lib/format.ts';
import type { GameData } from '../../database/index.ts';
import { movesOf } from '../moves.ts';
import { standingIn, standings, type Picked, type Pool } from '../standings.ts';
import { tierRows } from '../tiers.ts';
import { Album } from './Album.tsx';
import { ChampionDetail } from './ChampionDetail.tsx';
import { Headline } from './Headline.tsx';
import { Moves } from './Moves.tsx';
import { Tiers } from './Tiers.tsx';

export function ProgressBoard({ data, pool }: { data: GameData; pool: Pool }) {
  const t = useT();
  const [picked, setPicked] = useState<Picked | null>(null);
  const album = useRef<HTMLElement>(null);
  const readings = data.progress;
  const latest = readings[readings.length - 1];
  const everyone = useMemo(() => standings(data.champions, latest), [data, latest]);
  const moves = useMemo(() => movesOf(data.champions, readings), [data, readings]);
  const tiers = tierRows(latest);
  const champion = data.champ(picked?.id);
  const back = () => {
    // The button that was pressed goes away with the champion.
    album.current?.querySelector<HTMLElement>('.pr-cell[aria-pressed="true"]')?.focus();
    setPicked(null);
  };
  return (
    <div className={cx('pr-board', !champion && !moves && !tiers.length && 'alone')}>
      <section ref={album} className="sup set-panel pr-album" aria-label={t('settings.tab.progress')}>
        <Headline list={everyone} />
        <Album data={data} reading={latest} pool={pool} picked={picked} onPick={setPicked} />
      </section>
      <div className="pr-side" aria-live="polite">
        {champion && picked ? (
          <ChampionDetail key={`${picked.id} ${picked.role}`} one={standingIn(champion, latest, picked.role)} readings={readings} onBack={back} />
        ) : (
          <>
            {tiers.length ? <Tiers rows={tiers} /> : null}
            {moves ? <Moves moves={moves} onPick={setPicked} /> : null}
          </>
        )}
      </div>
    </div>
  );
}
