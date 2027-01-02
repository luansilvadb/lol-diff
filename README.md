# LoL Diff

[![Latest release](https://img.shields.io/github/v/release/luansilvadb/lol-diff)](https://github.com/luansilvadb/lol-diff/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

A Windows app for **League of Legends**: what to pick against your lane opponent and what to buy during the match.

![Draft screen](pages/img/draft.webp)

**[Download](https://luansilvadb.github.io/lol-diff/)**: free, in Brazilian Portuguese and English, updates itself. Windows may warn that the installer is not signed: *More info → Run anyway*.

## What it does

- **Draft:** how often each pick wins against your lane opponent, counted from real matches, with the reasons. Works by hand without the client too.
- **Build:** made on the spot for your match. It starts from what the champion goes for in your lane, and a dozen plain rules move it to what the five enemies are; each item says why it is there. Items, runes and spells go to the League client with a button each.
- **Match:** the next item to buy, following what the enemies bought, in the app and in a widget over the game.
- **History:** your matches, kept on your computer. The suggestions of who to pick learn from them.
- **Library:** every champion and item, offline, kept on the current patch by itself.

For Summoner's Rift: queues with roles, custom games and the Practice Tool. The widget needs the game in **Borderless** or **Windowed** mode.

## Development

Tauri 2 (Rust), React 19 and TypeScript. Needs Node.js 22.12+, Rust and MSVC; the installer also needs the .NET SDK 8, and publishing the GitHub CLI (`gh auth login`).

```bash
npm install
npm run fetch-data   # the published game data, needed by the tests and the app
npm start            # the app in development
npm test
npm run dist         # the installer, into release/
.\publicar.ps1       # publishes a new version (minor, major, -DryRun)
```

The interface is in `src/`; what it recommends is decided in Rust, in `src-tauri/crates/`:

- `engine` makes the builds and the draft suggestions. Its rules are in `src/builds/rules.rs`.
- `gamedata-builder` makes the database from the game's files. What each champion starts from in each lane is `data/lanes.json`, counted once from real matches and mended by hand.
- `gamedata-publisher` is the robot that looks for news every hour and publishes them. New items and champions enter by themselves, and it opens an issue to say so. Data that looks wrong is not published, and it says that too: run the *Game data* workflow with `force` to publish it all the same, or with `rollback` to take back a release that did go out.
- `gamedata-client` is how the app downloads the database.

`test/size.test.ts` holds the size of the code to a ceiling, so that the app stays small.

## Legal

LoL Diff isn't endorsed by Riot Games and doesn't reflect the views or opinions of Riot Games or anyone
officially involved in producing or managing League of Legends. League of Legends and Riot Games are
trademarks or registered trademarks of Riot Games, Inc.

Game data and images: [CommunityDragon](https://www.communitydragon.org). Source code: [MIT](LICENSE).
