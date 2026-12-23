// How a tab says that a change was saved; the header of the screen shows it.
import { createContext } from 'react';

export const SavedContext = createContext<() => void>(() => {});
