// What stands for a factor of the match without a face: my side, my gold and how far ahead anyone is.
const GLYPHS: Record<string, string> = {
  allies: 'M8 11a3 3 0 1 0 0-6a3 3 0 0 0 0 6zM3 19c0-3 2-5 5-5s5 2 5 5M16 12a2.5 2.5 0 1 0 0-5M16 14.5c3 0 5 1.7 5 4.5',
  gold: 'M12 4a8 8 0 1 0 0 16a8 8 0 0 0 0-16zM12 8v8M9.5 10h5M9.5 14h5',
  lead: 'M4 17l5-5l4 3l7-8M15 7h5v5',
};

export const FactorGlyph = ({ kind }: { kind: string }) => <svg viewBox="0 0 24 24" className="why-glyph"><path d={GLYPHS[kind] ?? ''} /></svg>;
