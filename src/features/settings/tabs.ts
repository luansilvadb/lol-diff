// The tabs of Settings. Progress is there only once something was measured.
export const SETTINGS_TABS = ['game', 'widget', 'app', 'updates', 'progress'] as const;
export type SettingsTab = (typeof SETTINGS_TABS)[number];

export const TAB_MEMORY = 'settings.tab';
