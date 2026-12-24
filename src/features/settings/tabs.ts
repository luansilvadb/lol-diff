// The four tabs of Settings.
export const SETTINGS_TABS = ['game', 'widget', 'app', 'updates'] as const;
export type SettingsTab = (typeof SETTINGS_TABS)[number];

export const TAB_MEMORY = 'settings.tab';
