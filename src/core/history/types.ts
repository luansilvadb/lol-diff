// What the engine learns from: a match the app recorded or a game from the client's history.
export interface LearningEntry {
  id: string;
  championId: string;
  role?: string | null;
  opponentId: string | null;
  enemies: { championId: string | null; position?: string | null; items?: number[] }[];
  items: number[];
  win: boolean | null;
}

// A match the app followed and recorded itself (with the purchase timeline).
export interface HistoryEntry extends LearningEntry {
  date: string;
  queueId: number | null;
  role: string | null;
  enemies: { championId: string | null; position: string | null; items: number[] }[];
  allies: { championId: string | null; position: string | null }[];
  purchases: { id: number; t: number }[];
  kda: { kills: number; deaths: number; assists: number };
  cs: number;
  level: number;
  duration: number;
  win: boolean;
  // Item gold of both teams once a minute: [minute, allies, enemies].
  gold: number[][];
}
