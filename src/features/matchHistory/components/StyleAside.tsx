// The account's play style: the strongest trait names it, the others follow.
import type { StyleTrait } from '../../../core/matches/playStyle.ts';
import { useT, useTranslator } from '../../../shared/i18n/useT.ts';
import { traitParams } from '../historyText.ts';

const FARM = ['style.farmer', 'style.lowFarm'];

export function StyleAside({ traits }: { traits: StyleTrait[] }) {
  const t = useT();
  const { locale } = useTranslator();
  // The farming trait leads when there is one: it is the figure also shown above.
  const ordered = [...traits].sort((a, b) => Number(FARM.includes(b.key)) - Number(FARM.includes(a.key)));
  const [first] = ordered;
  return (
    <section className="sup hs-box hs-style" aria-label={t('history.style')}>
      <h2>{first ? t('history.styleIs', { style: t(first.key).toLocaleLowerCase() }) : t('history.style')}</h2>
      {ordered.map((x, i) => (
        <p key={x.key}>{i ? <strong>{`${t(x.key)}: `}</strong> : null}{t(`${x.key}Hint`, traitParams(x.value, locale))}</p>
      ))}
      {first ? null : <p>{t('history.styleNeedsGames')}</p>}
    </section>
  );
}
