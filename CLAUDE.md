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
    builds/         the engine's questions in the app's context (EngineService, useEngine), exports to
                    the client, Build view, loadout panels
    champSelect/    Now, draft step (Draft view): counter-picks, team notes, manual draft
    client/         League client state (LcuWatcher over the Rust connection)
    database/       champion/item database: loading (it follows Rust by itself), UI model, icons,
                    preparation screen, Library views
    liveGame/       running match: polling, recording, simulation, pre-game and in-game views
    matchHistory/   recorded matches + client match history, post-game and History views, player sheet
    settings/       settings service and Settings view (four tabs)
    widget/         in-game widget: behaviour (OverlayService) and its window (WidgetApp)
  core/           pure logic, no React or Tauri imports; every module has tests in test/core
    data/ lcu/ live/ matches/ history/ navigation/ settings/ profiles/ demo/ shared/
    recommendation/ (the types of what the screens ask the engine and are answered)
    (data/generatedTypes.ts is written by the gamedata crate, recommendation/generatedTypes.ts by
    the engine crate: never by hand)
  platform/       the only place importing @tauri-apps/* (commands, events, storage, windows,
                  hotkeys, updater, database, engine)
  shared/         ui/ (components, charts, motion/ (Motion: transitions, sliding marks, entrances),
                  modal/tooltip/toast, art backdrop, title bar), hooks/,
                  i18n/, lib/
  lang/           pt-BR.json, en.json (translation keys)
  styles/         CSS: tokens.css (colours, radii, type), shared sheets, then one or more per screen;
                  main.tsx and overlay.tsx set the order
src-tauri/src/
  main.rs lib.rs setup.rs error.rs
  commands/       thin #[tauri::command] wrappers (client, files, widget, update, database, engine,
                  dev)
  database/       the game data: the thread that owns gamedata-client, what it shows (state.rs),
                  the answer to a window (payload.rs), removal of the old format (legacy.rs)
  engine/         what the recommendations are worked out over: the base on screen, read into
                  crates/engine (load.rs), and the saved matches the windows uploaded (history.rs)
  lcu/            lockfile/process discovery, HTTPS + WebSocket with Riot's self-signed cert, live game
  storage/        data folder paths (no path may leave it), atomic writes
  updater/        Velopack: check GitHub Releases, download, apply after exit
  window/         widget window, Win32 calls (show without focus, topmost, cursor), tracker thread
src-tauri/crates/ Cargo workspace members (no Tauri, no Windows: they also build on Linux); each has
                  its own tests/ folder
  gamedata/       the contract of the database: its types (serde), SCHEMA, locales; cdn/ (how it
                  is published: index, manifests, files named by hash, safe paths). Its tests
                  compare src/core/data/generatedTypes.ts with the types
  engine/         the recommendation engine, pure functions over the database: builds/,
                  counters/, loadout/, live/, team/, history/ (learning), knowledge/ (curated
                  tables), types/; screens/ = what each screen asks and is answered (its tests
                  write src/core/recommendation/generatedTypes.ts)
  gamedata-builder/  library + binary that builds the database: source/ (HTTP or recorded answers),
                  model/ (source shapes), text/ (reading the texts), assemble/ (records), output/
                  (files, icons), js/ (JavaScript behaviour the output depends on)
  gamedata-publisher/  library + binary, the data robot: net/ (sources, retries, recorded answers),
                  candidate/ (build, icon reuse), validate/ (hard rules, then change rules),
                  commands/ (check, approve, rollback), site/ (the published tree), state/,
                  report/, engine/ (crates/engine swept over a candidate, in this process); every
                  threshold is in limits.rs
  gamedata-client/  library + binary for the player's PC: Bases (install, repair, cleanup of
                  `<root>/<release>/`, choosing between them and the bundled one), Keeper (what the
                  app's thread runs), net/ (https only; http for this machine), status and schedule;
                  the binary downloads a release into a folder for the installer, or seals a folder
                  built here
test/             tests mirroring src (core/, features/, shared/, lang/) and scripts/
publicar.ps1      the release command: a short entry point to scripts/release.ts
scripts/          fetch-data.ts, dist.ts, release.ts, make-icon.ps1
  lib/            shared by dist and release: tools, tests, vpk, Velopack pack, git, release plan,
                  the installer's database (bundledDatabase.ts); fetchData.ts (what that script
                  does)
.github/workflows/gamedata.yml  hourly: runs gamedata-publisher and deploys GitHub Pages
```

The database is built only in Rust (gamedata-builder), by the robot; the app never builds it. The
app stays the root package of the workspace, so `cargo build` and `tauri build` do not compile the
builder.

The recommendations are in Rust too (crates/engine): the screens are only the interface, and what
is in focus or selected is all they decide. One command per screen (commands/engine.rs), all over
the same base, each answer naming its release and revision so a screen drops one from a base it no
longer shows. The frontend asks through EngineService and useEngine (features/builds), which keep
the previous answer on screen until the new one arrives. The saved matches are uploaded once per
change (engine_history) and named by version in each request. The League client's pages of
recommended runes are read in TypeScript and chosen among in Rust.

Its sources (gamedata-builder `source/`, `model/`):
- Data Dragon: the champion list, stats, texts, items, runes and spells.
- The game's files on CommunityDragon, always in the folder of Data Dragon's patch, never `latest`:
  damage and attack type, ratings, pick rates by position; the item records (items.cdtb.bin.json:
  data values and formulas) and the string tables of each app language (both under
  `<locale>/data/menu/en_us`), from which come the item effects with their numbers, `features.values`
  and part of the flags (`text/game/`, `text/effects/`). A patch folder that is not there yet, or
  still lacks more than a few champions or items, is a source that is down (waits; fails after 24 h).
- The daily updated fork of Meraki's lolstaticdata (Timmsy1998/lolstaticdata, champions.json):
  subclasses, base positions, resource, ability scaling.

A malformed entry of the fork, of the item records or among the game's champion files is left out
with a warning (more than 5% of them is an error). A number of an item that cannot be worked out
leaves that language's effects of the item out (the app shows Data Dragon's description), with a
warning; a formula type the builder does not know in more than 5% of the items is an error.
An item's `features.values` are what its effects yield on average in a fight, not their maximum:
a bonus that grows with a condition counts as half, one against targets below H% health as H% of
it, an empowered attack's damage as a third per attack (text/effects/).

How the app gets it (src-tauri/src/database): at start, one plain thread (never the async runtime:
the client blocks) picks the newest usable base, repairs what is damaged and then looks at the
published site every hour (sooner after a failure, sooner still with no base). A newer release is
shown at once: the event `database://changed` makes both windows call `database_load(lang)` again,
and everything derived from the data is keyed by `GameData.version`. `database://status` and
`database_status` carry why the data is outdated or not there yet. Debug builds only:
`LOLDIFF_GAMEDATA_URL` replaces the site, `LOLDIFF_GAMEDATA_INTERVAL` (seconds) caps the waits.

Published database: GitHub Pages serves the tree of the orphan branch `gamedata`, which only the
workflow writes. `v6/index.json` is the only file that changes; `v6/manifests/<release>.json` lists
every file of a release; `v6/files/<sha256>.<ext>` never changes. `robot/v6/` is the publisher's
memory. A new database format (SCHEMA) gets a new folder, and the old one stays for older apps.
New data that fails a check is held (one run fails for each problem, the same one at most once a
day): the workflow's `approve` publishes it unless
a hard rule failed; `rollback` publishes an earlier release again and pins it until `approve`.
The engine check is a hard rule: crates/engine computes every build and counter list, and an error
or a panic of it is a failure. So the publisher is built with the `robot` cargo profile (release,
but panics unwind) and refuses to compile with the app's `panic = "abort"`.

Data folder: `%APPDATA%\LoL Diff` (settings.json, profiles/<puuid>/…, gamedata/<release>/ =
downloaded databases, webview/ = the WebView2 profile of both windows; the windows are created in
Rust with it, so nothing of the app's goes to the default profile under %LOCALAPPDATA%).
`LOLDIFF_USERDATA` overrides it. The data/ and data-tmp/ of versions that built the database are
removed once there is a base in the new format, only if they hold nothing else.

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
- `npm run fetch-data` — the published database into resources/data, with its manifest.json (needs
  Rust); `-- --local` builds it from the sources and seals it as release 0 (any published one is
  newer; `dist` accepts it with a warning, `release` never)
- `npm run typecheck` — tsc for src and tests; `npm run build` — tsc + vite build
- `npm run dist` — the Velopack installer into release/ (needs Rust + MSVC + .NET SDK 8); publishes nothing
- `.\publicar.ps1` — publishes a new version from a clean main (`minor`, `major`, `-DryRun`;
  `publish` retries a failed upload); release notes are the commit titles since the last tag
- `npm start` — `tauri dev` (needs Rust + MSVC on Windows)
- in src-tauri: `cargo test --workspace`, `cargo clippy --workspace --all-targets`
- in src-tauri: `UPDATE_TYPES=1 cargo test -p gamedata` — rewrites generatedTypes.ts after a change
  to the types of the database
- in src-tauri: `UPDATE_TYPES=1 cargo test -p engine` — the same for the types of the screens'
  requests and answers
- in src-tauri: `cargo run --release -p gamedata-builder -- --out <folder>` — builds a database
  (`--inputs`, `--record`, `--no-icons`; `--help` lists them)
- in src-tauri: `cargo run --profile robot -p gamedata-publisher -- check --site target/sim/site
  --work target/sim/work --builder-id local` — a local run of the robot (`approve`, `rollback`,
  `--inputs`, `--record`; `--help` lists them)
- in src-tauri: `cargo run --release -p gamedata-client -- --out <folder>` — downloads the published
  database into a folder, with its manifest.json (`--url` for another site; `--seal <folder>`
  writes the manifest of a database built here)
