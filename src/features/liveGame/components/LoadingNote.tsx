// One thing to remember: a title and a line. With more to tell, the whole block opens it in a
// modal and the title previews it on hover.
import type { ReactNode } from 'react';
import { useService } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { ModalController } from '../../../shared/ui/overlays/ModalController.tsx';
import { TooltipController } from '../../../shared/ui/overlays/TooltipController.ts';
import { useTooltip } from '../../../shared/ui/overlays/useTooltip.ts';

interface Props {
  // The column it keeps even when a neighbour is missing.
  slot: number;
  side: 'ally' | 'enemy';
  title: string;
  body: string;
  tag?: ReactNode;
  detail?: () => ReactNode;
}

export function LoadingNote({ slot, side, title, body, tag, detail }: Props) {
  const t = useT();
  const modal = useService(ModalController);
  const tooltip = useService(TooltipController);
  const preview = useTooltip(detail ?? null);
  const open = () => {
    tooltip.hide();
    if (detail) modal.open({ title: t('loading.details'), body: detail(), captured: true });
  };
  return (
    <div className={`ld-note ${side} ${detail ? 'more' : ''}`} style={{ gridColumn: slot }}>
      <h3 {...preview}>
        {detail ? <button type="button" onClick={open} aria-haspopup="dialog">{title}</button> : title}
        {tag}
      </h3>
      <p>{body}</p>
    </div>
  );
}
