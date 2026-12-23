// Saves a settings change and says so.
import { useContext } from 'react';
import type { SettingsData } from '../../../core/settings/defaults.ts';
import { useService } from '../../../shared/hooks/services.tsx';
import { SettingsService } from '../SettingsService.ts';
import { SavedContext } from './savedContext.ts';

export function useSaveSettings() {
  const settings = useService(SettingsService);
  const flash = useContext(SavedContext);
  return (patch: Partial<SettingsData>) => {
    settings.set(patch);
    flash();
  };
}
