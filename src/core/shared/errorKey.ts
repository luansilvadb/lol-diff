// What to tell the player to do about a technical error message. The messages come from Rust and
// from fetch: "LCU 500 /path", "LCU not connected", "HTTP 404 for https://…", "error sending
// request for url (…)", "… (os error 112)". The key names the translated advice.

const CAUSES: [string, RegExp][] = [
  // The client answers 404 for the champion select session when there is none.
  ['champSelect', /^LCU 404 \/lol-champ-select\//],
  ['client', /^LCU |127\.0\.0\.1/],
  ['server', /^HTTP \d{3}\b/],
  // Windows' file errors, told apart by their number (winerror.h) because the text comes in
  // Windows' language. Before the network words, which a folder name in the message could match.
  ['missing', /os error [23]\b/],
  ['denied', /os error 5\b/],
  ['readOnly', /os error 19\b/],
  ['inUse', /os error 3[23]\b/],
  ['disk', /os error (39|112)\b/],
  // Windows numbers its network errors from 10000.
  ['offline', /os error 1\d{4}\b|error sending request|timed out|failed to fetch|network|\bdns\b|connection/i],
];

export function errorKey(message: string): string {
  return `error.${CAUSES.find(([, pattern]) => pattern.test(message))?.[0] ?? 'unknown'}`;
}
