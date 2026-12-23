// What a text field holds while the player types, taking the saved value again whenever that
// changes. The field stays in the page (and keeps the focus), unlike one remounted by a key.
import { useState } from 'react';

export function useFollowedText(saved: string) {
  const [field, setField] = useState({ saved, text: saved });
  if (field.saved !== saved) setField({ saved, text: saved });
  return [field.text, (text: string) => setField({ saved, text })] as const;
}
