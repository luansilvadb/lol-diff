// A champion's brief: the class line and the standout traits.
import type { Brief } from '../../../core/recommendation/generatedTypes.ts';
import { useT } from '../../../shared/i18n/useT.ts';

export function BriefLine({ brief }: { brief: Brief | null | undefined }) {
  const t = useT();
  if (!brief) return null;
  const traits = brief.traits.map((k) => t(k)).join(' · ');
  return (
    <div className="brief">
      <span className="brief-class">{t(brief.key)}</span>
      {traits ? <span className="brief-traits">{traits}</span> : null}
    </div>
  );
}
