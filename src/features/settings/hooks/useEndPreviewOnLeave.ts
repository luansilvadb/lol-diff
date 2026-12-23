// The widget in move mode belongs to the widget tab: leaving it puts the widget away.
import { useEffect } from 'react';
import { useService } from '../../../shared/hooks/services.tsx';
import { OverlayService } from '../../widget/index.ts';

export function useEndPreviewOnLeave() {
  const overlay = useService(OverlayService);
  useEffect(() => () => { if (overlay.store.get().preview) overlay.setPreview(false); }, [overlay]);
}
