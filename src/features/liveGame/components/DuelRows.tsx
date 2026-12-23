// The figures a duel compares, the same wherever me is put against another player.
import type { LivePlayer } from '../../../core/live/types.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { DuelRow } from './DuelRow.tsx';

export function DuelRows({ me, other }: { me: LivePlayer; other: LivePlayer }) {
  const t = useT();
  return (
    <>
      <DuelRow label={t('live.itemGoldShort')} a={me.itemGold} b={other.itemGold} />
      <DuelRow label="CS" a={me.scores.creepScore} b={other.scores.creepScore} />
      <DuelRow label={t('live.level')} a={me.level} b={other.level} />
      <DuelRow label={t('live.kills')} a={me.scores.kills} b={other.scores.kills} />
    </>
  );
}
