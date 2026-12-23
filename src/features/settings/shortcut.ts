// The widget's global shortcut: read from the keys pressed, saved in the accelerator format the
// settings file always had ("CommandOrControl+Shift+H") and shown as keys.
export interface KeyPress { key: string; code: string; ctrlKey: boolean; altKey: boolean; shiftKey: boolean; metaKey: boolean }

export type Capture =
  | { kind: 'cancel' }
  // Tab moves on: the capture ends and the key does what it always does.
  | { kind: 'leave' }
  | { kind: 'wait' }
  | { kind: 'needsModifier' }
  | { kind: 'unsupported' }
  | { kind: 'done'; accelerator: string };

const MODIFIER_KEYS = ['Control', 'Shift', 'Alt', 'Meta', 'AltGraph', 'CapsLock', 'Dead'];

// The names the global-hotkey parser accepts, by KeyboardEvent.code.
const NAMED: Record<string, string> = {
  Space: 'Space', ArrowUp: 'Up', ArrowDown: 'Down', ArrowLeft: 'Left', ArrowRight: 'Right',
  Backquote: '`', Backslash: '\\', BracketLeft: '[', BracketRight: ']', Comma: ',', Equal: '=', Minus: '-', Period: '.', Quote: "'", Semicolon: ';', Slash: '/',
  Backspace: 'Backspace', Delete: 'Delete', Enter: 'Enter', Tab: 'Tab', Insert: 'Insert', Home: 'Home', End: 'End', PageUp: 'PageUp', PageDown: 'PageDown',
  Pause: 'Pause', PrintScreen: 'PrintScreen', ScrollLock: 'ScrollLock', Escape: 'Escape',
  NumpadAdd: 'NumAdd', NumpadSubtract: 'NumSubtract', NumpadMultiply: 'NumMultiply', NumpadDivide: 'NumDivide', NumpadDecimal: 'NumDecimal', NumpadEnter: 'NumEnter',
};

function keyName(code: string): string | null {
  const plain = /^(?:Key([A-Z])|Digit([0-9])|(F(?:[1-9]|1[0-9]|2[0-4])))$/.exec(code);
  if (plain) return plain[1] || plain[2] || plain[3];
  const pad = /^Numpad([0-9])$/.exec(code);
  return pad ? `Num${pad[1]}` : NAMED[code] ?? null;
}

// The modifiers held, in the order the accelerator writes them.
function heldModifiers(e: KeyPress): string[] {
  return [e.ctrlKey && 'CommandOrControl', e.altKey && 'Alt', e.shiftKey && 'Shift', e.metaKey && 'Super'].filter(Boolean) as string[];
}

// A combination needs Ctrl, Alt, Shift or Win; an F key works alone. Esc gives up, and Tab or
// Shift+Tab are never a shortcut: they are how the keyboard gets out.
export function readShortcut(e: KeyPress): Capture {
  const mods = heldModifiers(e);
  if (e.key === 'Escape' && !mods.length) return { kind: 'cancel' };
  if (e.key === 'Tab' && !e.ctrlKey && !e.altKey && !e.metaKey) return { kind: 'leave' };
  if (MODIFIER_KEYS.includes(e.key)) return { kind: 'wait' };
  const name = keyName(e.code);
  if (!name) return { kind: 'unsupported' };
  if (!mods.length && !/^F\d+$/.test(name)) return { kind: 'needsModifier' };
  return { kind: 'done', accelerator: [...mods, name].join('+') };
}

const LABELS: Record<string, string> = {
  commandorcontrol: 'Ctrl', commandorctrl: 'Ctrl', cmdorctrl: 'Ctrl', cmdorcontrol: 'Ctrl', control: 'Ctrl', ctrl: 'Ctrl',
  alt: 'Alt', option: 'Alt', shift: 'Shift', super: 'Win', command: 'Win', cmd: 'Win',
};

// `space`: the word for the space bar in the current language.
export function shortcutKeys(accelerator: string, space: string): string[] {
  return accelerator.split('+').map((part) => part.trim()).filter(Boolean).map((part) => {
    const lower = part.toLowerCase();
    if (lower === 'space') return space;
    return LABELS[lower] ?? (part.length === 1 ? part.toUpperCase() : part);
  });
}
