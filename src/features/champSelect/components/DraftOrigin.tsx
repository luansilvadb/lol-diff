// Whether the screen follows the client's champion select or the draft set by hand.
import { useService } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { FilterChip } from '../../../shared/ui/FilterChip.tsx';
import { ChampSelectService } from '../ChampSelectService.ts';
import type { Source } from '../types.ts';

const SOURCES: Source[] = ['live', 'manual'];

export function DraftOrigin({ source }: { source: Source }) {
  const t = useT();
  const service = useService(ChampSelectService);
  return (
    <div className="draft-origin" role="group" aria-label={t('draft.origin')}>
      {SOURCES.map((s) => (
        <FilterChip key={s} group="draft" active={s === source} onClick={() => service.setSource(s)}>{t(`draft.${s}`)}</FilterChip>
      ))}
    </div>
  );
}
