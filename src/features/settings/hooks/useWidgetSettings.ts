// The widget's settings and what each change does to the widget window: the sliders are saved on
// release, since every save registers the shortcut again and reloads the widget.
import { useContext, useEffect, useState } from 'react';
import type { OverlaySettings } from '../../../core/settings/defaults.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useViewState } from '../../../shared/hooks/useViewState.ts';
import { OverlayService } from '../../widget/index.ts';
import { SettingsService } from '../SettingsService.ts';
import { SavedContext } from './savedContext.ts';
import { useSaveSettings } from './useSaveSettings.ts';

// A slider's value while it is dragged, following the setting when it changes elsewhere.
function useDraft(saved: number) {
  const [value, setValue] = useState(saved);
  useEffect(() => { setValue(saved); }, [saved]);
  return [value, setValue] as const;
}

export function useWidgetSettings() {
  const settings = useService(SettingsService);
  const o = useStore(settings.store).settings.overlay;
  const overlay = useService(OverlayService);
  const { preview } = useStore(overlay.store);
  const save = useSaveSettings();
  const flash = useContext(SavedContext);
  const [failed, setFailed] = useViewState<string[]>('settings.shortcutFailed', []);
  const [opacity, setOpacity] = useDraft(Math.round(o.opacity * 100));
  const [size, setSize] = useDraft(Math.round(o.scale * 100));

  const apply = async (patch: Partial<OverlaySettings>) => {
    // Read now: the widget may have saved its position since this render.
    save({ overlay: { ...settings.value.overlay, ...patch } });
    setFailed(await overlay.applySettings());
  };

  return {
    enabled: o.enabled,
    toggleKey: o.toggleKey,
    opacity,
    size,
    moving: preview,
    failed,
    setOpacity,
    setSize,
    commitOpacity: () => { if (opacity !== Math.round(o.opacity * 100)) void apply({ opacity: opacity / 100 }); },
    commitSize: () => {
      if (size === Math.round(o.scale * 100)) return;
      // The overlay service saves the size itself.
      overlay.setScale(size / 100);
      flash();
    },
    toggleEnabled: () => {
      if (o.enabled && preview) overlay.setPreview(false);
      void apply({ enabled: !o.enabled });
    },
    setShortcut: (toggleKey: string) => { void apply({ toggleKey }); },
    // Moving happens on the real widget window, which has to be on for that.
    toggleMoving: async () => {
      if (!preview && !o.enabled) await apply({ enabled: true });
      overlay.setPreview(!preview);
    },
  };
}
