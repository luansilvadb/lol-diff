import { describe, expect, it } from 'vitest';
import { readShortcut, shortcutKeys, type KeyPress } from '../../../src/features/settings/shortcut';

const press = (key: string, code: string, mods: Partial<KeyPress> = {}): KeyPress =>
  ({ key, code, ctrlKey: false, altKey: false, shiftKey: false, metaKey: false, ...mods });

describe('readShortcut', () => {
  it('writes the combination in the format the settings file uses', () => {
    expect(readShortcut(press('H', 'KeyH', { ctrlKey: true, shiftKey: true }))).toEqual({ kind: 'done', accelerator: 'CommandOrControl+Shift+H' });
    expect(readShortcut(press('1', 'Digit1', { altKey: true }))).toEqual({ kind: 'done', accelerator: 'Alt+1' });
    expect(readShortcut(press(' ', 'Space', { ctrlKey: true, altKey: true }))).toEqual({ kind: 'done', accelerator: 'CommandOrControl+Alt+Space' });
    expect(readShortcut(press('7', 'Numpad7', { metaKey: true }))).toEqual({ kind: 'done', accelerator: 'Super+Num7' });
    expect(readShortcut(press('ArrowUp', 'ArrowUp', { ctrlKey: true }))).toEqual({ kind: 'done', accelerator: 'CommandOrControl+Up' });
  });

  it('accepts an F key alone and asks for a modifier otherwise', () => {
    expect(readShortcut(press('F9', 'F9'))).toEqual({ kind: 'done', accelerator: 'F9' });
    expect(readShortcut(press('h', 'KeyH'))).toEqual({ kind: 'needsModifier' });
    expect(readShortcut(press('Enter', 'Enter'))).toEqual({ kind: 'needsModifier' });
  });

  it('waits while only modifiers are down', () => {
    expect(readShortcut(press('Control', 'ControlLeft', { ctrlKey: true }))).toEqual({ kind: 'wait' });
    expect(readShortcut(press('Shift', 'ShiftLeft', { shiftKey: true }))).toEqual({ kind: 'wait' });
  });

  it('gives up on Esc alone, but takes Esc with a modifier', () => {
    expect(readShortcut(press('Escape', 'Escape'))).toEqual({ kind: 'cancel' });
    expect(readShortcut(press('Escape', 'Escape', { ctrlKey: true }))).toEqual({ kind: 'done', accelerator: 'CommandOrControl+Escape' });
  });

  it('never takes Tab or Shift+Tab, which is how the keyboard leaves', () => {
    expect(readShortcut(press('Tab', 'Tab'))).toEqual({ kind: 'leave' });
    expect(readShortcut(press('Tab', 'Tab', { shiftKey: true }))).toEqual({ kind: 'leave' });
    expect(readShortcut(press('Tab', 'Tab', { ctrlKey: true }))).toEqual({ kind: 'done', accelerator: 'CommandOrControl+Tab' });
  });

  it('refuses a key the system cannot register', () => {
    expect(readShortcut(press('ContextMenu', 'ContextMenu', { ctrlKey: true }))).toEqual({ kind: 'unsupported' });
    expect(readShortcut(press('ç', 'IntlRo', { ctrlKey: true }))).toEqual({ kind: 'unsupported' });
  });
});

describe('shortcutKeys', () => {
  it('shows an accelerator as the keys on the keyboard', () => {
    expect(shortcutKeys('CommandOrControl+Shift+H', 'Espaço')).toEqual(['Ctrl', 'Shift', 'H']);
    expect(shortcutKeys('CmdOrCtrl+Alt+Space', 'Espaço')).toEqual(['Ctrl', 'Alt', 'Espaço']);
    expect(shortcutKeys('super + f9', 'Space')).toEqual(['Win', 'f9']);
  });

  it('keeps what was typed by hand and leaves no empty key', () => {
    expect(shortcutKeys('ctrl+shift+banana', 'Space')).toEqual(['Ctrl', 'Shift', 'banana']);
    expect(shortcutKeys('', 'Space')).toEqual([]);
  });
});
