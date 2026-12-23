// One champion of the table. Ordered another way, the row moves to its new place.
import * as m from 'motion/react-m';
import { useT, useTranslator } from '../../../shared/i18n/useT.ts';
import { GLIDE } from '../../../shared/ui/motion/transitions.ts';
import { ChampIcon, useGameData } from '../../database/index.ts';
import type { ChampionLine } from '../figures.ts';
import { oneDecimal, whole } from '../historyText.ts';

export function ChampionLineRow({ line: c, place, onOpen }: { line: ChampionLine; place: number; onOpen: (id: string) => void }) {
  const t = useT();
  const { locale } = useTranslator();
  const data = useGameData();
  const number = (v: number | null) => (v === null ? '—' : Math.round(v).toLocaleString(locale));
  return (
    <m.tr onClick={() => onOpen(c.id)} layout="position" layoutDependency={place} transition={GLIDE}>
      <th scope="row">
        <button type="button" title={t('history.showMatches')}>
          <span className="hs-face" aria-hidden="true"><ChampIcon id={c.id} size="sm" /></span>{data.champName(c.id)}
        </button>
      </th>
      <td>{c.games}</td>
      <td><span className={(c.winrate ?? 0) >= 0.5 ? 'win' : 'loss'}>{whole(c.winrate)}</span> <span className="hs-soft">{t('history.recordShort', { wins: c.wins, losses: c.losses })}</span></td>
      <td>{oneDecimal(c.kda, locale)} <span className="hs-soft">{[c.k, c.d, c.a].map((v) => oneDecimal(v, locale)).join(' / ')}</span></td>
      <td>{oneDecimal(c.csm, locale)}</td>
      <td>{number(c.dpm)}</td>
      <td>{whole(c.kp)}</td>
    </m.tr>
  );
}
