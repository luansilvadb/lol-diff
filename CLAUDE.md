# loldiff — the LoL Diff code repository

- Stack conventions: Tauri 2 (Rust) + React 19 + TypeScript (Vite), tests on Vitest

## Architecture

```
src/
  app/            main window shell: entries (main.tsx, overlay.tsx), service wiring (services.ts),
                  start-up (startApp.ts), title bar, sidebar (Now, History, Library, Settings),
                  view switch, auto-navigation
  features/       one folder per feature; other features import only its index.ts
    account/        the League account the data belongs to (profile folders)
    appUpdate/      self-update: service (downloads by itself), banner, Settings section
    builds/         engine in the app's context, exports to the client, Build view, loadout panels
    champSelect/    Now, draft step (Draft view): counter-picks, team notes, manual draft
    client/         League client state (LcuWatcher over the Rust connection)
    database/       champion/item database: loading, updating, UI model, icons, Library views
    liveGame/       running match: polling, recording, simulation, pre-game and in-game views
    matchHistory/   recorded matches + client match history, post-game and History views, player sheet
    settings/       settings service and Settings view (four tabs)
    widget/         in-game widget: behaviour (OverlayService) and its window (WidgetApp)
  core/           pure logic, no React or Tauri imports; every module has tests in test/core
    data/ engine/ lcu/ live/ matches/ history/ navigation/ settings/ profiles/ demo/ shared/
  platform/       the only place importing @tauri-apps/* (commands, events, storage, windows,
                  hotkeys, updater, database files)
  shared/         ui/ (components, charts, motion/ (Motion: transitions, sliding marks, entrances),
                  modal/tooltip/toast, art backdrop, title bar), hooks/,
                  i18n/, lib/
  lang/           pt-BR.json, en.json (translation keys)
  styles/         CSS: tokens.css (colours, radii, type), shared sheets, then one or more per screen;
                  main.tsx and overlay.tsx set the order
src-tauri/src/
  main.rs lib.rs setup.rs error.rs
  commands/       thin #[tauri::command] wrappers (client, files, downloads, widget, update, dev)
  lcu/            lockfile/process discovery, HTTPS + WebSocket with Riot's self-signed cert, live game
  storage/        data folder paths (no path may leave it), atomic writes
  updater/        Velopack: check GitHub Releases, download, apply after exit
  window/         widget window, Win32 calls (show without focus, topmost, cursor), tracker thread
src-tauri/crates/ Cargo workspace members (no Tauri, no Windows: they also build on Linux); each has
                  its own tests/ folder
  gamedata/       the contract of the database: serde types of core/data/types.ts, SCHEMA, locales;
                  cdn/ (how it is published: index, manifests, files named by hash, safe paths)
  gamedata-builder/  library + binary that builds the database: source/ (HTTP or recorded answers),
                  model/ (source shapes), text/ (reading the texts), assemble/ (records), output/
                  (files, icons), js/ (JavaScript behaviour the output depends on)
  gamedata-publisher/  library + binary, the data robot: net/ (sources, retries, recorded answers),
                  candidate/ (build, icon reuse), validate/ (hard rules, then change rules),
                  commands/ (check, approve, rollback), site/ (the published tree), state/,
                  report/; every threshold is in limits.rs
  gamedata-client/  library + binary for the player's PC: Bases (install, repair, cleanup of
                  `<root>/<release>/`, choosing between them and the bundled one), net/ (https only),
                  status and schedule; the binary downloads a release into a folder for the installer
test/             tests mirroring src (core/, features/, shared/, lang/) and scripts/
publicar.ps1      the release command: a short entry point to scripts/release.ts
scripts/          fetch-data.ts, parity.ts, dist.ts, release.ts, make-icon.ps1,
                  engine-check.ts (the publisher runs the TS engine over a candidate database)
  lib/            shared by dist and release: tools, tests, vpk, Velopack pack, git, release plan;
                  engineCheck.ts (what engine-check.ts does)
.github/workflows/gamedata.yml  hourly: runs gamedata-publisher and deploys GitHub Pages
```

The database is built twice for now: the app and `fetch-data` use core/data/builder (TypeScript);
gamedata-builder is its Rust port and writes the same bytes from the same inputs. Until the
TypeScript one is removed, a change to either goes into both (`npm run parity` checks it). The app
stays the root package of the workspace, so `cargo build` and `tauri build` do not compile the
builder. One difference: the Rust builder leaves a malformed Meraki entry out with a warning (more
than 5% of a file is an error), the TypeScript one has no such tolerance (same bytes whenever the
sources are well formed).

Published database: GitHub Pages serves the tree of the orphan branch `gamedata`, which only the
workflow writes. `v6/index.json` is the only file that changes; `v6/manifests/<release>.json` lists
every file of a release; `v6/files/<sha256>.<ext>` never changes. `robot/v6/` is the publisher's
memory. A new database format (SCHEMA) gets a new folder, and the old one stays for older apps.
New data that fails a check is held (one run fails for each problem, the same one at most once a
day): the workflow's `approve` publishes it unless
a hard rule failed; `rollback` publishes an earlier release again and pins it until `approve`.

Data folder: `%APPDATA%\LoL Diff` (settings.json, profiles/<puuid>/…, data/ = a downloaded database,
webview/ = the WebView2 profile of both windows; the windows are created in Rust with it, so nothing
of the app's goes to the default profile under %LOCALAPPDATA%). `LOLDIFF_USERDATA` overrides it.

Installer and updates: Velopack, no code signing. It installs in `%LOCALAPPDATA%\LoLDiff\current`
(the program and `database\`, the bundled database) and replaces that folder on every update, so the
app never writes there. Uninstall leaves the data folder. `VelopackApp::build().run()` stays the
first statement of main.rs. The velopack crate line in src-tauri/Cargo.toml is the only place the
Velopack version is written: dist and release install the global `vpk` tool at that version.

## Code structure

1. File size: aim ≤150 lines, hard limit 200 (lang/JSON/data files excepted). Split before reaching it.
2. One responsibility per file. One React component per file (tiny private helpers <30 lines ok).
   File named after its main export: PascalCase.tsx for components/classes, camelCase.ts for modules.
3. Feature folders: `src/app/`, `src/features/<feature>/` (components/, hooks/, views/, services or
   classes, types.ts, index.ts public API), `src/shared/{ui,hooks,i18n,lib}/`, `src/core/<domain>/`
   (pure logic, no React/Tauri imports), `src/platform/` (the ONLY place importing @tauri-apps/*),
   `src/lang/`, `src/styles/` (class names kept).
4. Classes for stateful services/stores (client facade, settings, database, updater…) with
   dependencies injected via the constructor; plain pure functions for calculations.
5. TypeScript strict; no `any` except at JSON/IPC boundaries (`RawJson` in core/shared/json.ts),
   wrapped by typed functions; types in each feature's or domain's types.ts.
6. React: function components + hooks; components mostly render, logic in hooks/services; global
   state in small stores owned by services (`Store`, read with `useStore`), no mutable module globals.
7. Features import each other only through index.ts (no deep imports across features).
8. Rust: main.rs only wiring (≤60 lines); one module folder per area (commands/, lcu/, storage/,
   window/…), small files, one error type implementing serde::Serialize, no unwrap/expect in
   command paths.
9. Tests mirror the src tree (test/core/..., test/features/...); every pure module has tests.
10. English code and comments; comments explain why, not what.

## Commands

- `npm test` — Vitest (needs `npm run fetch-data` once for resources/data)
- `npm run typecheck` — tsc for src and tests; `npm run build` — tsc + vite build
- `npm run dist` — the Velopack installer into release/ (needs Rust + MSVC + .NET SDK 8); publishes nothing
- `.\publicar.ps1` — publishes a new version from a clean main (`minor`, `major`, `-DryRun`;
  `publish` retries a failed upload); release notes are the commit titles since the last tag
- `npm start` — `tauri dev` (needs Rust + MSVC on Windows)
- in src-tauri: `cargo test --workspace`, `cargo clippy --workspace --all-targets`
- `npm run parity` — TypeScript and Rust builders over the same sources, compared byte for byte
  (cached in src-tauri/target/parity; delete it to fetch them again)
- in src-tauri: `cargo run --release -p gamedata-builder -- --out <folder>` — builds a database with
  the Rust builder (`--inputs`, `--record`, `--no-icons`; `--help` lists them)
- in src-tauri: `cargo run --release -p gamedata-publisher -- check --site target/sim/site
  --work target/sim/work --engine ../scripts/engine-check.ts --builder-id local` — a local run of
  the robot (`approve`, `rollback`, `--inputs`, `--record`; `--help` lists them)
- in src-tauri: `cargo run --release -p gamedata-client -- --out <folder>` — downloads the published
  database into a folder, with its manifest.json (`--url` for another site)
