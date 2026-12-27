// The tab, or what it says while nothing was measured: a base from before the first reading is as
// good as any for the rest of the app.
import { useT } from '../../../shared/i18n/useT.ts';
import { StageEmpty } from '../../../shared/ui/StageEmpty.tsx';
import { useMaybeGameData } from '../../database/index.ts';
import type { Pool } from '../standings.ts';
import { ProgressBoard } from './ProgressBoard.tsx';

export function ProgressTab({ pool }: { pool: Pool }) {
  const t = useT();
  const data = useMaybeGameData();
  if (data?.progress.length) return <ProgressBoard data={data} pool={pool} />;
  return (
    <div className="empty-fill">
      <StageEmpty title={t('progress.none')} hint={t('progress.noneHint')} />
    </div>
  );
}
