// Escape goes back from an opened screen wherever the focus is (a click on an empty spot leaves it
// nowhere), unless a window is open on top of it, which Escape closes first.
import { useEffect } from 'react';
import { useService } from '../../../shared/hooks/services.tsx';
import { ModalController } from '../../../shared/ui/overlays/ModalController.tsx';

export function useEscapeBack(onBack: () => void) {
  const modal = useService(ModalController);
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => { if (e.key === 'Escape' && !modal.store.get().modal) onBack(); };
    // Read while captured on the window: the modal closes itself on the same key, further down.
    window.addEventListener('keydown', onKey, true);
    return () => window.removeEventListener('keydown', onKey, true);
  }, [modal, onBack]);
}
