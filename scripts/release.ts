// `.\publicar.ps1 [minor|major] [-DryRun]` (`npm run release`): checks the repository, tests,
// bumps the version, packages it (with a delta from the previous release), commits, tags, pushes
// and publishes the GitHub release. `.\publicar.ps1 publish` retries only the publication of the
// version already packaged in release/.
import fs from 'node:fs';
import path from 'node:path';
import { checkRepository, commitTagPush, head, releaseSteps, tagOnOrigin, titlesSinceLastRelease, VERSION_FILES } from './lib/git.ts';
import { emptyReleaseDir, NOTES_FILE, pack, PACK_ID, packArgs, readPackage, RELEASE_DIR, TAURI_BUILD } from './lib/pack.ts';
import { type Level, nextVersion, parseArgs, releaseNotes } from './lib/releasePlan.ts';
import { capture, commandLine, fail, main, npm, root } from './lib/run.ts';
import { runTests } from './lib/runTests.ts';
import { ensureVpk, vpk } from './lib/vpk.ts';

const pkg = readPackage();
const repoUrl = pkg.repository.url.replace(/\.git$/, '');
const downloadArgs = ['download', 'github', '--repoUrl', repoUrl, '--outputDir', RELEASE_DIR];
const uploadArgs = (tag: string) => ['upload', 'github', '--repoUrl', repoUrl, '--outputDir', RELEASE_DIR, '--publish', '--tag', tag];

// vpk takes the token from the environment: never a command line or the screen.
const githubToken = () => ({ VPK_TOKEN: capture('gh', ['auth', 'token']) });

function publish(tag: string, token: Record<string, string>) {
  try {
    vpk(uploadArgs(tag), token);
  } catch (e) {
    fail(`${(e as Error).message}
${tag} is committed, tagged and pushed; only the publication is missing. Retry it with:
  .\\publicar.ps1 publish
If GitHub kept a draft release of ${tag} from this attempt, delete the draft first: gh release delete ${tag}`);
  }
  console.log(`\n${tag} is published: ${repoUrl}/releases/tag/${tag}`);
}

function publishPackaged(dryRun: boolean) {
  const tag = `v${pkg.version}`;
  const nupkg = `${RELEASE_DIR}/${PACK_ID}-${pkg.version}-full.nupkg`;
  if (!fs.existsSync(path.join(root, nupkg))) fail(`there is no ${nupkg}: publish only retries a release whose upload failed`);
  if (!tagOnOrigin(tag)) fail(`tag ${tag} is not on origin: use .\\publicar.ps1`);
  const token = githubToken();
  const install = ensureVpk(dryRun);
  if (dryRun) {
    const commands = [...(install ? [install] : []), commandLine('vpk', uploadArgs(tag))];
    console.log(`\nDry run, nothing is published. Commands:\n  ${commands.join('\n  ')}`);
  } else publish(tag, token);
}

function release(level: Level, dryRun: boolean) {
  const next = nextVersion(pkg.version, level);
  const tag = `v${next}`;
  checkRepository(tag);
  const token = githubToken();
  const notes = releaseNotes(titlesSinceLastRelease());
  const install = ensureVpk(dryRun);

  if (dryRun) {
    const commands = [
      ...(install ? [install] : []),
      'npm run fetch-data', 'npm test', 'npm run typecheck', `npm version ${next} --no-git-tag-version`, commandLine('vpk', downloadArgs),
      commandLine('npm', TAURI_BUILD), commandLine('vpk', packArgs(next, notes !== '')),
      ...releaseSteps(tag).map((args) => commandLine('git', args)), commandLine('vpk', uploadArgs(tag)),
    ];
    console.log(`\nDry run: nothing is changed or published.\n\nVersion: ${pkg.version} -> ${next} (tag ${tag})`);
    console.log(`\nNotes:\n${notes || '(none)'}\n\nCommands:\n  ${commands.join('\n  ')}`);
    return;
  }

  runTests({ publishing: true });
  npm('run', 'typecheck');
  const base = head();
  const originals = VERSION_FILES.map((name) => ({ file: path.join(root, name), content: fs.readFileSync(path.join(root, name)) }));
  // With a listener Ctrl+C only stops the running tool, so the files are still put back.
  process.on('SIGINT', () => {});
  try {
    npm('version', next, '--no-git-tag-version');
    fs.mkdirSync(path.dirname(path.join(root, NOTES_FILE)), { recursive: true });
    fs.writeFileSync(path.join(root, NOTES_FILE), `${notes}\n`);
    emptyReleaseDir();
    vpk(downloadArgs, token);
    pack(next, notes !== '');
    commitTagPush(tag, base);
  } catch (e) {
    for (const { file, content } of originals) fs.writeFileSync(file, content);
    throw e;
  }
  publish(tag, token);
}

main(() => {
  // `npm run release --dry-run` (without "--") is taken by npm: it must not release for real.
  const npmDryRun = process.env.npm_config_dry_run === 'true' ? ['--dry-run'] : [];
  const { publishOnly, level, dryRun } = parseArgs([...new Set([...process.argv.slice(2), ...npmDryRun])]);
  if (publishOnly) publishPackaged(dryRun);
  else release(level, dryRun);
});
