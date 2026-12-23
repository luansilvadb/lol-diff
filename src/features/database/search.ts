// Search as the Library does it: accents and case do not matter.

export const plain = (text: string) => text.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase();

// Whether any of the texts contains what was typed; nothing typed matches everything.
export function matches(query: string, ...texts: string[]): boolean {
  const q = plain(query.trim());
  return !q || texts.some((text) => plain(text).includes(q));
}
