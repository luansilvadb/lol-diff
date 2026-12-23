// The one database job of the app, kept in the view memory so a download started here is still
// shown when the player comes back.
import { useService } from '../../../shared/hooks/services.tsx';
import { ViewMemory } from '../../../shared/lib/Navigator.ts';
import { DatabaseService } from '../../database/index.ts';
import { DatabaseJob } from '../databaseJob.ts';

const MEMORY = 'settings.databaseJob';

export function useDatabaseJob(): DatabaseJob {
  const memory = useService(ViewMemory);
  const database = useService(DatabaseService);
  let job = memory.get<DatabaseJob | null>(MEMORY, null);
  if (!job) {
    job = new DatabaseJob(database);
    memory.set(MEMORY, job);
  }
  return job;
}
