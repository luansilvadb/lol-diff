import { describe, expect, it } from 'vitest';
import { openingTab, SETTINGS_TABS } from '../../../src/features/settings/tabs';

describe('openingTab', () => {
  it('returns to the last tab when there is a database', () => {
    for (const tab of SETTINGS_TABS) expect(openingTab(true, tab)).toBe(tab);
  });

  it('opens where the database is downloaded when there is none', () => {
    expect(openingTab(false, 'game')).toBe('updates');
    expect(openingTab(false, 'widget')).toBe('updates');
  });
});
