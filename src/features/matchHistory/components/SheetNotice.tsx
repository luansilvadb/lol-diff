// The place of the recent games when there are none: the reason, said in words.
export function SheetNotice({ text }: { text: string }) {
  return (
    <div className="ficha-notice" role="status">
      <svg aria-hidden="true" width="44" height="44" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round"><path d="M4 12a8 8 0 1 0 2.6-5.9M4 4.5V8h3.5M12 8v4.4l3 1.8" /></svg>
      <p>{text}</p>
    </div>
  );
}
