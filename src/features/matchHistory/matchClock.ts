// How long the match on screen lasted, for the player sheet opened from its teams: the sheet's
// caller has each player's figures but not the clock.
import { createContext } from 'react';

export const MatchMinutes = createContext<number | null>(null);
