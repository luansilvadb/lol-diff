// Whether the screen follows the client's champion select or the draft set by hand.
import { useService } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { cx } from '../../../shared/lib/format.ts';
import { ActivePill } from '../../../shared/ui/motion/ActivePill.tsx';
import { ChampSelectService } from '../ChampSelectService.ts';
import type { Source } from '../types.ts';

const SOURCES: Source[] = ['live', 'manual'];

export function DraftOrigin({ source }: { source: Source }) {
  const t = useT();
  const service = useService(ChampSelectService);
  return (
    <div className="tabs pill-tabs draft-origin" role="group" aria-label={t('draft.origin')}>
      {SOURCES.map((s) => (
        <button key={s} type="button" className={cx('tab', s === source && 'active')} aria-pressed={s === source} onClick={() => service.setSource(s)}>
          {s === source ? <ActivePill group="draft" /> : null}
          {t(`draft.${s}`)}
        </button>
      ))}
    </div>
  );
}
