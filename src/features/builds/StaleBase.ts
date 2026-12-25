// An answer worked out over data no longer on screen (another database, or saved matches that
// were replaced): it is dropped, and the screen asks again for the new ones.

export class StaleBase extends Error {
  constructor() { super('The answer is from data no longer on screen'); }
}
