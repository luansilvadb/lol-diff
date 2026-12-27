// The recommended summoner spells, and how the player's own compare in champion select.
import type { Build } from '../../../core/recommendation/generatedTypes.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { joinList, SummonerIcon, useGameData } from '../../database/index.ts';
import type { Found } from '../tuning.ts';
import { spellVerdict } from '../verdicts.ts';
import { Ghost } from './Ghost.tsx';

interface Props { build: Build | null; found: Found; current: (number | null)[] | null | undefined }

export function SpellsCard({ build, found, current }: Props) {
  const t = useT();
  const data = useGameData();
  const ids = found.runes && build ? build.spells.ids : null;
  const names = (ids ?? []).map((id) => data.summoner(id)?.name || '').filter(Boolean);
  const verdict = ids ? spellVerdict(ids, current) : null;
  return (
    <section className="sup cp-card cp-spells" aria-label={t('loadout.spells')} aria-busy={!ids}>
      <div className="cp-spells-main">
        {ids ? ids.map((id) => <SummonerIcon key={id} id={id} />) : <Ghost shape="item-icon" count={2} />}
        {ids ? <h2>{joinList(names, t('champion.and'))}</h2> : <Ghost shape="line" />}
      </div>
      {verdict && current ? (
        <div className={`cp-verdict ${verdict}`}>
          {t('loadout.yourSpells')}
          {current.map((id, i) => <span key={i} className="cp-own-spell"><SummonerIcon id={id} /><kbd>{i ? 'F' : 'D'}</kbd></span>)}
          <span>{t(`loadout.${verdict}`)}</span>
        </div>
      ) : null}
    </section>
  );
}
