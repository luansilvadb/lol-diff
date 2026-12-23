// One enemy as a band of their art: name, lane and level, the respawn countdown and the gold in
// their items. The chosen one is shown undimmed.
import { useState } from 'react';
import type { LivePlayer } from '../../../../core/live/types.ts';
import { useT, useTranslator } from '../../../../shared/i18n/useT.ts';
import { champArtUrls } from '../../../../shared/ui/backdrop/champArt.ts';
import { ActiveLine } from '../../../../shared/ui/motion/ActiveLine.tsx';
import { useGameData } from '../../../database/index.ts';
import { fmtNum } from '../../format.ts';

export function EnemyStrip({ player: p, selected, onPick }: { player: LivePlayer; selected: boolean; onPick: () => void }) {
  const t = useT();
  const { locale } = useTranslator();
  const data = useGameData();
  // The next address is tried when one does not load; without any, the band stays plain.
  const [attempt, setAttempt] = useState(0);
  const src = p.championId ? champArtUrls(p.championId)[attempt] : undefined;
  return (
    <button type="button" className={`lv-strip ${p.dead ? 'dead' : ''}`} aria-pressed={selected} onClick={onPick}>
      <span className="lv-art" aria-hidden="true">{src ? <img src={src} alt="" onError={() => setAttempt(attempt + 1)} /> : null}</span>
      <span className="lv-shade" aria-hidden="true" />
      <span className="lv-veil" aria-hidden="true" />
      <span className="lv-strip-text">
        <strong className="cap">{data.champName(p.championId)}</strong>
        <span>{p.position ? t('live.roleLevel', { role: t(`role.${p.position}`), level: p.level }) : t('live.levelN', { n: p.level })}</span>
        {p.dead ? <em>{t('live.backIn', { n: p.respawn })}</em> : null}
      </span>
      <span className="lv-strip-gold num"><strong>{fmtNum(locale, p.itemGold)}</strong> {t('live.inItemsShort')}</span>
      {selected ? <ActiveLine /> : null}
    </button>
  );
}
