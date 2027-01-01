# Development

## Layout

See [spec §4](spec.md#4-workspace). In short:

| Path | What |
|---|---|
| `crates/taful-core` | Domain model. No IO, no UI, builds for `wasm32-unknown-unknown`. |
| `crates/taful-solver` | Library format, river solver, best response. WASM-safe, no AGPL. |
| `crates/taful-content` | Lesson/quiz loader and content checks. |
| `crates/taful-store` | SQLite schema, migrations, backups. |
| `crates/taful-app` | Application services, i18n (Fluent), theme tokens. The only crate the UI uses. |
| `apps/desktop` | GPUI app, binary `taful`. Windows only for now. |
| `tools/arch-check` | Dependency-direction and license checks over `cargo metadata`. |
| `tools/content-check` | Runs the content checks over `content/`. |
| `tools/library-build` | Offline library build: preflop solver (M3), postflop batch (M4). The only crate allowed to link `postflop-solver` (pinned git rev, no default features). |
| `tools/lesson-spots` | Offline: looks up the lessons' solver spots (D33) in a library folder and prints each one's frequencies and EVs, or why it does not resolve. |
| `tools/profile-stats` | Offline: HUD stats of the bot profiles over the library and auto-tuning of `content/bots/*.toml` toward `targets.toml` (#31). Core + solver only. |
| `library/` | Built library files in the static layout of spec §7.6 (`v1/<config key>/…`). In git: the preflop charts (embedded by `taful-app`) and `flops.txt`. The postflop files are too big for git and live in the app's library folder. |
| `content/` | Bot profiles (`bots/*.toml`), themes, `catalog.toml` (lesson levels and themes, D23), lessons (`lessons/<locale>/*.md`), quizzes (`quizzes/*.toml`) and their render snapshots (`.snapshots/`), guided hands (`guided/*.toml`, D26), level tests (`tests/<level>.toml`, D24). Embedded into `taful-app` by its `build.rs`. |
| `config/` | Tunable numbers loaded at runtime: `grading.toml` (D3 thresholds), `calc.toml` (trainer tolerances and target times). Tests pin them to the code defaults. |
| `i18n/<locale>/*.ftl` | Fluent strings. en-US is the source, pt-BR ships. |

## Commands

```sh
cargo fmt --all
cargo run -p taful-arch-check                        # architecture rules
cargo clippy --workspace --exclude taful-desktop --all-targets -- -D warnings
cargo test --workspace --exclude taful-desktop       # UI-free crates and tools
cargo test --release -p taful-core -- --include-ignored  # + exhaustive evaluator/equity tests
cargo run -p taful-content-check -- content
cargo run -p taful-content-check -- --bless content   # after an intended change to a rendered value

# Windows only (gpui 0.2.2 does not build on Linux/macOS, see docs/spikes/9.1-gpui-table.md):
cargo test -p taful-desktop                          # color-literal lint, Fluent ids
cargo run --release -p taful-desktop                 # TAFUL_LOCALE=en-US for English
```

CI (`.github/workflows/ci.yml`) runs the Linux block on `ubuntu-latest` (plus a `wasm32` build of `taful-core` and `taful-solver`) and the Windows block on `windows-latest`, which also launches the app, builds the installer, runs it through install/upgrade/uninstall, and uploads `taful.exe`, the installer and a screenshot as artifacts.

## Windows installer (D14)

CI builds `taful-setup-<version>.exe` with [Inno Setup 6](https://jrsoftware.org/isinfo.php) from `installer/taful.iss` and uploads it as the `taful-setup-<version>` artifact of the Windows job (every main build and every PR that is not docs-only). The version is the workspace version in `Cargo.toml` plus a pre-release suffix (see [Releases and auto-update](#releases-and-auto-update-d18)); the app shows it in the nav footer.

- **Unsigned.** The postflop library is not bundled: pick its folder in Settings.
- **Per user**, no admin prompt: the app goes to `%LOCALAPPDATA%\Programs\Taful`, the shortcut to your Start menu. Per user is the simpler choice because the data folder is per user anyway (`%APPDATA%\Taful`), and it needs no elevation for installs or upgrades.
- **Data is never touched.** Install, upgrade and uninstall only write `%LOCALAPPDATA%\Programs\Taful` and the shortcut; `%APPDATA%\Taful` (database, backups, default library folder) stays as it is. `installer/check.ps1` checks this in CI: it installs, installs again over it, uninstalls, and compares a hash of every file in the data folder after each step.

**Installing:**

1. Download `taful-setup-<version>.exe` from the newest [release](https://github.com/fernandolisboa/taful/releases) (or a CI run's *Artifacts*).
2. Run it. Windows SmartScreen says "Windows protected your PC" because the file is unsigned: click **More info**, then **Run anyway**.
3. Launch Taful from the Start menu.

**Upgrading:** the app updates itself (below). By hand: run the newer setup over the old one (Taful closes if it is open). **Uninstalling:** Settings → Apps → Installed apps → Taful → Uninstall. To remove your data too, delete `%APPDATA%\Taful` by hand.

Build it locally (Windows): `cargo build --release -p taful-desktop`, then `ISCC /DAppVersion=0.1.0 installer\taful.iss`; the setup lands in `target\installer\`.

## App icon (D20)

The mark and the app icon are drawn as SVG in `apps/desktop/assets/icon/`. `taful.ico` is rendered from `icon-small.svg` (16, 20, 24 and 32 px) and `icon.svg` (40, 48, 64, 128 and 256 px); render it again whenever one of them changes. Entries below 256 px are 32-bit bitmaps and the 256 px one is a PNG, the layout every Windows tool reads.

`apps/desktop/build.rs` compiles `apps/desktop/taful.rc` into `taful.exe` (Windows builds only; it needs `rc.exe` from the Windows SDK, which the MSVC toolchain already requires). The installer takes the same file as its own icon. The notification-area icon is not a file: `taful_app::logo` paints the small cut from a copy of the outline in `mark-small.svg`, and a test fails when the two differ.

## Releases and auto-update (D18)

The `release` job of CI publishes GitHub Releases the app updates from:

| Trigger | Version | Release |
|---|---|---|
| push to `main` (CI green) | `<workspace>-<run>.alpha` | pre-release; only the 10 newest alphas are kept |
| *Run workflow* on `main`, `release: beta` | `<workspace>-<run>.beta` | pre-release |
| *Run workflow* on `main`, `release: stable` | `<workspace>` | latest release; bump the workspace version afterwards |
| pull request | `<workspace>-0.pr<n>.<run>` | none (artifact only) |

Each release has the installer and `<installer>.sha256`. The app (Settings › Updates) checks at startup and every 6 hours, downloads to `%LOCALAPPDATA%\Taful\updates`, verifies the hash, and runs the installer with `/WAITPID=<pid>` (the installer waits for the app to exit) and `/RELAUNCH=1` for *Restart and update*. The tray icon's menu has *Check for updates*.

Dev overrides: `TAFUL_VERSION` (build time) sets the app's version; `TAFUL_UPDATE_URL` points the check at another release list (e.g. a local `python -m http.server` serving a JSON file shaped like the GitHub API); `TAFUL_SETTINGS_TAB=updates` opens that settings tab; `TAFUL_SCREEN=ranges TAFUL_RANGES_SPOT=<n>` opens the range trainer on the n-th spot of the chart's list (a fixed spot for screenshots; `<n>g` paints it with a few mistakes and grades it); `TAFUL_RANGES_MODE=hands` opens the hand-by-hand mode and `TAFUL_RANGES_HANDS=<n>` answers its first n hands, every third one wrong (`20` shows the summary).

## Rules enforced by tests

- **Dependency direction** (`tools/arch-check`): `core ← solver ← app ← desktop`, `core ← content ← app`, `store ← app`. A new workspace crate must be added to `RULES` in `tools/arch-check/src/main.rs`.
- **No copyleft in shipped crates** (D11): no shipped crate may reach `postflop-solver` or a GPL/AGPL-only package.
- **No color literals** in `apps/desktop/src` outside `theme.rs`; use a token from `content/themes/*.json`.
- **Theme rules** (every file in `content/themes/`): `Theme::warnings` must be empty: WCAG AA contrast for text and grade tokens over their backgrounds (4.5:1, or 3:1 for large card ranks), no red token, and grade colors at least 60 apart in RGB. A widget that draws text on a new background adds the pair to `Theme::text_pairs`. User themes from the in-app editor run the same checks live as warnings only (D7 amendment) and are stored in the `themes` table. The editor's color helpers live in `apps/desktop/src/theme.rs` (`token_color`, `hsl_of`) because the color-literal lint flags HSL/RGBA calls anywhere else.
- **i18n**: every `.ftl` parses, en-US and pt-BR have the same keys, every file is embedded, and every Fluent id the desktop UI names exists.

## taful-core notes

- **Card and combo encoding** (`cards.rs`): `Card(rank * 4 + suit)`, suits `c d h s`; combo index is the triangular index of the two card ids. Shared with the library format, so changing it means a library `format_version` bump.
- **WASM:** `rs_poker` pulls `rand 0.10` → `getrandom 0.4`, which refuses to build for `wasm32-unknown-unknown` without a backend. `taful-core` enables getrandom's `wasm_js` feature for that target only. Nothing in Taful asks for OS entropy; every random draw is a seeded `ChaCha8Rng`.
- **`GameConfig::key()`** is pinned by a test. If it changes, every library key changes: bump `MODEL_VERSION` and the library format together.
- **Engine** (`engine.rs`): the driver deals the board (`deal_next` from the seeded deck, or `deal_board` for library flops, D13). Rules decisions not spelled out in the spec are listed in the module docs (short blinds, big-blind ante as dead money, cumulative short all-ins reopening).

## Preflop charts (M3)

The app embeds `library/v1/<config key>/preflop.tafl`. To rebuild it after changing the manifest or the solver:

```sh
cargo run --release -p taful-library-build -- preflop tools/library-build/manifests/preflop-6max-100bb.toml library
cargo run --release -p taful-library-build -- summary library/v1/*/preflop.tafl 3   # sanity check
```

About 5 minutes on 4 vCPU (the 169×169 equity table is cached in `library/cache/`, which is git-ignored). A test fails if the committed chart was built from a different manifest. Model and format details: spec §6 and §7.5.

The same run writes one best-response chart per bot profile listed in the manifest's `[profiles]` (`preflop-<id>.tafl`, spec §9). Edit a profile in `content/bots/` → rerun the command above: the reference chart comes out byte-identical (profiles are not in its hash) and only the profile charts change; a test fails if a profile changed without a rebuild. A new profile also needs its `bot-profile-<id>` and `bot-profile-<id>-about` messages and an entry in `BUILTIN_PROFILE_CHARTS` (`crates/taful-app/src/preflop.rs`).

It also writes `preflop-full.tafl` (the chart without pruning) and `preflop-equity.bin` (the equity table the tree was built on), which the app embeds to compute mixed tables' best responses on demand (#29, spec §9). Commit them with the chart. `cargo run --release -p taful-library-build -- preflop-mixed-bench tools/library-build/manifests/preflop-6max-100bb.toml <scratch dir>` re-solves the manifest and times those best responses.

The desktop table screen opens directly with `TAFUL_SCREEN=table` (any `nav-<id>` works). `TAFUL_THEME=<id>` and `TAFUL_LAYOUT=<preset>` override the saved theme and layout (screenshots; the preset is one of the active style's panel set, D32).

## Postflop library (M4)

Built on the author's PC (spec §7.3, Q4), never in CI. Files land in `<out>/v1/<config key>/<spot>/<flop>.tafl` plus `<out>/manifest.json` (size + BLAKE3 per file). The app reads the folder in `TAFUL_LIBRARY_DIR`, else `<data dir>/library`.

```sh
# Memory estimate of every pending solve (cheap, no solving):
cargo run --release -p taful-library-build -- postflop tools/library-build/manifests/postflop-6max-100bb.toml <out> --estimate
# Daytime, light: 3-bet pots only, 4 threads, nothing above 6 GB, at most 10 solves:
cargo run --release -p taful-library-build -- postflop tools/library-build/manifests/postflop-6max-100bb.toml <out> \
  --only btn-sb-3bp,co-btn-3bp --threads 4 --max-mem-gb 6 --limit 10
# Night: everything (one solve at a time, all threads):
cargo run --release -p taful-library-build -- postflop tools/library-build/manifests/postflop-6max-100bb.toml <out>
```

- **Windows, without help:** `tools/library-build/night-run.ps1` starts a detached runner that builds one flop per process (`--limit 1`: a long-lived build slows down solve after solve, heavy SRP flops from ~2.8 to ~14 s/iteration over a night), kills a build above `-KillGb`, and creates `PAUSE` at `-PauseAt`, after which the flop in progress finishes and the runner stops, so it survives closing the terminal or the Claude app. From the repo: `powershell -ExecutionPolicy Bypass -File tools\library-build\night-run.ps1 -PauseAt 06:45`; also `-Status`, `-Pause`, `-Stop`. Defaults: output `..\taful-library-out-v6`, the manifest's 49 flops per spot (grow with `-Flops N`: built files are kept), 32 threads, kill at 58 GB, no `--max-mem-gb` (set `-MaxMemGb`). It uses the existing `target\release` binary and never rebuilds.
- **Resumable:** finished files are skipped; a file appears only when complete. Stopping the process loses at most the current solve.
- **Pause:** create `<out>/PAUSE` and the run waits before its next solve; delete it to continue.
- **Priority:** the run lowers itself to below-normal priority (PowerShell on Windows, `renice` elsewhere).
- **Log:** one JSON line per solve in `<out>/build-log.jsonl` (iterations, exploitability, time, estimated memory, nodes, file size).
- **Flop order:** `library/flops.txt` (all 1,755 canonical flops; the first 49 are the stratified first slice). Regenerate with `taful-library-build flops library/flops.txt` only if no solved flop moves; a test pins it.
- **Mixed flop lists:** after the first slice, `flops.txt` runs through ~270 unpaired rainbow flops, so growing in that order skews the deal. The v6 library (200 flops per spot, 2026-12) was built from `library/flop-lists/v6-200-mixed.txt` (texture mix tracks real flops), made by `tools/library-build/scripts/make-flop-list.py` (rerun command in its header) and passed as `postflop <manifest> <out> --flop-list <the list, comma-separated> --limit 1`, one process per solve.
- **River solver validation** (`tools/library-build/src/postflop/validate.rs`): Taful's river solver against postflop-solver on fixed spots. Fast, so it runs with the normal tests.
- **App test fixture:** `crates/taful-app/tests/fixtures/postflop` is a tiny library (coarse tree, few iterations) from `manifests/fixture.toml`; rebuild with the command at the top of that manifest.
- **Bot profiles (#27):** a `[profiles]` table (`dir` relative to the manifest, `ids`) makes every solve also store each profile's flop/turn strategy and hero's best-response EVs (format v3, spec §7.5, §9). Profiles are part of the postflop hash, so editing one means rebuilding. The shipped manifest lists the four profiles with `solve.profile_seed` on (#31, D15), so its hash differs from the reference-only 245: build into a **fresh output folder**, because finished files are skipped by existence and old reference-only files would otherwise stay. Seeded solves take ~7.5 min each against ~4 without, and dry SRP flops peak at ~26 GB (night only). Files grow about 5× with the four profiles. `crates/taful-app/tests/fixtures/postflop-profiles` is the fixture with profile data, from `manifests/fixture-profiles.toml`.

## Bot profile calibration (#31)

`tools/profile-stats` measures what a HUD would show for each bot and tunes the profile knobs toward `tools/profile-stats/targets.toml` (usual HUD reads per player type, 6-max 100bb), so nobody has to calibrate by playing.

```sh
cargo run --release -p taful-profile-stats -- preflop                     # VPIP, PFR, 3-bet, fold to 3-bet, open %
cargo run --release -p taful-profile-stats -- postflop --library <out>    # flop c-bet, fold to c-bet, aggression, per spot
cargo run --release -p taful-profile-stats -- turn --library <out>        # how often a turn all-in is the best response to each bot (D34)
cargo run --release -p taful-profile-stats -- check --library <out>       # recomputed vs stored profile strategies
cargo run --release -p taful-profile-stats -- tune --library <out>        # search; add --write to rewrite content/bots
```

- **Preflop** is exact: the bot sits in each seat at a table of five reference players and every line of the published `preflop.tafl` (the chart the app's bots play) is walked once (card removal between players ignored). Takes well under a second.
- **Flop** reads only the flop of each library file and recomputes the bot's strategy from the stored reference strategy and EVs, so knobs can be tried without re-solving. Its flop range is its own preflop range (D15). Files weigh by orbit size, spots by how often the bot plays the spot's line from that seat. The reference stores no rows for the seeded combos a loose bot adds (D15), so those combos play the strategy the build stored for that profile (`fixed%`: they don't follow a knob change) or, without one, are left out (`nodata%`). After rebuilding with new knobs, `postflop --stored` measures exactly what the build stored.
- **Tuning** is coordinate-wise bisection: `threebet_mult` → 3-bet, `vpip_mult` → VPIP, `pfr_mult` → PFR, then `fold_to_cbet` → fold to c-bet and `aggression` → flop aggression factor. Fold to 3-bet and flop c-bet follow from those and are only reported. `fold_to_raise`, `bluff_value_shift` and sizing have no HUD target and stay as they are.
- `--same-flops <other library>` keeps only the files the other library also has, to compare two builds on the same flops.
- Writing new knobs changes both builds: rebuild the preflop best-response charts (`taful-library-build preflop`, a test checks `preflop-<id>.tafl` against the profiles) and the postflop library into a fresh folder.

## Full hands, reviews and leaks (M5)

- `taful-app::hand` (full-hand driver), `walk` (library tree + in-app river), `template` (spot templates, leak buckets), `training` (`Trainers`, drills, storage of hands/decisions, leaks, hand review). The desktop table screen emits `TableEvent`s and the shell stores them.
- Schema v2 (`0002_hand_review.sql`): `hands.replay` (JSON), `hands.hero_net`, and the decision context columns used by the review queue and leak buckets.
- Debug builds solve rivers coarsely (60 iterations) so tests stay fast; use a release build to judge river strategies.
- `TAFUL_TABLE_SEED` fixes the table screen's first seed (screenshots); `TAFUL_TABLE_KIND=<spot kind id>` and `TAFUL_TABLE_OPPONENT=<profile id>` preselect spot mode's kind and opponent.

## Data and content (M2)

- **Data dir:** `TAFUL_DATA_DIR`, else `%APPDATA%\Taful`, else `$XDG_DATA_HOME/taful`, else `~/.local/share/taful`. One `taful.sqlite` plus `backups/` (the folder can be changed in settings).
- **Failures (#157):** use `taful_app::log_error!`, never `eprintln!`: it also writes `<data dir>/logs/taful.log` (512 KB, then `taful.old.log`), the only trace in a Windows release. Log error messages, ids and paths, never a hand, an answer or typed text. When something the user did was not stored and the screen does not already say so, call `Shell::save_failed`, which logs and shows the message of `notice.rs`.
- **Startup:** `instance.rs` holds `<data dir>/taful.lock` while the app runs; a second start writes `taful.show`, which the first answers by coming to the front. If the database does not open, `failure.rs` shows why and where the backups are. `placement.rs` stores the window's place in the `ui.window` setting (not with `TAFUL_WINDOW` set). gpui 0.2.2 converts a position with the main screen's scale, so a window left on a screen of another scale opens on the main one. `apps/desktop/window-check.ps1` checks all of this on Windows in CI.
- **Schema changes:** add `crates/taful-store/src/migrations/NNNN_*.sql` and list it in `schema::MIGRATIONS`. Never edit a shipped migration. `schema_rules` checks the D9 columns and `migrates_from_every_past_version` runs every prefix.
- **A new lesson:** write it in both locales with the same front matter, add it to `content/catalog.toml` with its level and theme (in Jornada order, after its prerequisites), with `practice = "none"` if the table cannot practice it yet, give it a quiz (or a drill unlock once spot templates exist), add its quiz questions to the level test in `content/tests/<level>.toml`, add any glossary terms to both `glossary.ftl`, then run `content-check --bless` and review the snapshot diff.
- **A new theme:** add `content/themes/<id>.json` (schema 2, every token), list it in `taful_app::theme::BUILTIN_THEMES`, and add `theme-<id>` to both `settings.ftl`. Tests check AA contrast for every text pair (including the grade colors), no red, and distinct grade colors. A new token bumps `theme::SCHEMA_VERSION` and adds a step to `Theme::from_json` that fills it for older files.
- **A new layout preset:** add `content/layouts/<id>.json` (48 × 27 grid, all four panels), list it in `taful_app::layout::BUILTIN_LAYOUTS`, and add `layout-<id>` to both `settings.ftl`. A new panel id goes in `layout::PanelId` and gets a place in every preset; older saved layouts pick it up from the default preset.
- **Slow work in the UI:** anything that can solve a river or read a library file runs on `cx.background_executor()`; see `TableScreen::run` and `Shell::review_step`. A type that crosses that boundary is added to the `thread_safety` test in `taful-app`.
- **Text fields:** GPUI has none; `apps/desktop/src/text_input.rs` is a one-line field (from GPUI's `input` example) that takes text through the platform input handler, so dead keys and IME work. Its editing keys are bound in `text_input::bind_keys`. While it has the keyboard, the shell's `on_key` steps aside (see `Shell::glossary_typing`) so screen shortcuts do not fire.
- **Glossário tab (D28):** a third "Ver por" view (`ViewBy::Glossary`). `App::glossary_entries` lists every term with the lessons whose `glossary` names it; `glossary::Entry::matches` is the search (every word, in name or definition, ignoring case and accents). The layout is shared (`apps/desktop/src/glossary_tab.rs`) and each style dresses it with a `glossary_look`. `TAFUL_LESSONS_VIEW=glossary` opens the lessons screen on the tab (screenshots).
- **A new placeholder function:** add it to `FUNCTIONS` and `eval` in `crates/taful-content/src/expr.rs`; it must be a pure call into `taful-core`.

## Running the desktop on Linux (unsupported, for screenshots)

gpui 0.2.2 fails on Linux because `xattr` 0.2.3 uses `ENOATTR`. A local copy of the crate with `ENOATTR` → `ENODATA` in `src/sys/mod.rs`, wired in through `--config 'patch.crates-io.xattr.path="…"'`, builds it. Never commit that patch or the `Cargo.lock` it produces. Running under Xvfb needs `libxkbcommon-x11-dev`, `mesa-vulkan-drivers` and `libvulkan1`, and the first frame needs a mouse move (`xdotool mousemove`).

## Hand import and live logger (D31)

`TAFUL_HAND_LOG=<stage>` opens hand review's live logger on a sample hand at 1/2 (hero opens the button with QdJd, the small blind 3-bets, hero calls, the test library's flop): `setup`, `preflop`, `flop`, `turn`, `end`, `saved` (graded and opened in hand review), or `nine` (a 9-handed table). Pair it with `TAFUL_SCREEN=hand-review` and `TAFUL_LIBRARY_DIR=crates/taful-app/tests/fixtures/postflop`.

## Hand review (#153)

Two pages on one screen (`apps/desktop/src/screens/hand_review.rs`):

- **The list** of every stored hand. `App::hands` reads all summaries once (one extra query for the grades); `HandFilter` (mistakes, source, position, sort) filters and sorts them in memory, and the page size follows what the window leaves the rows (measured as drawn, so filters that wrap never push the pager out). The list is shared by the four styles: it is dressed with the review frame's `Look` (#152) and the style's widgets, plus the hooks `HAND_LIST_CARD`, `hand_list_foot` and `hand_ink`.
- **The open hand** (`screens/hand_open.rs`): the review screen's frame around a stored hand. The parts (strip, step buttons, timeline, decisions, notes) are shared; `Shell::hand_open_layout` lays them out for Classic, Salão and Baralho, and Cockpit lays them out in its own panels (`cockpit/hands.rs`, the `hand_open` hook). The side panel explains the last decision hero had reached at the step on screen. Cockpit has no range matrix here: a stored hand keeps the action numbers, not the whole range.
- **The live hand entry** (`screens/hand_log.rs`, #107): the setup form, then the style's table (the `log_table` hook; Cockpit's has the hand's line under it) with the entry panel beside it, or under it in a narrow page. The panel's width follows the card picker's thirteen columns.
- Keys: the list takes ↑ ↓, Page Up/Down, Home/End and Enter; the open hand takes ← → (a step), ↑ ↓ (a decision), Home/End, Page Up/Down (the neighbor hand in the list's order) and Esc.
- Dev hooks (screenshots): `TAFUL_HAND_OPEN=<n>[:<step>]` opens the list's n-th hand (0: stay on the list), `TAFUL_HAND_SORT=ev` sorts by EV lost first.

## Guided hands (D26)

A guided hand is a scripted hand played on the real table: fixed seats, cards, board and opponent actions, a coach line at each pause, and one right button at each of hero's turns. A wrong button is explained and taken back; nothing is graded or stored but the fact that the hand was finished.

- **Format:** `content/guided/<id>.toml`, documented at the top of `crates/taful-content/src/guided.rs` (with an example). Amounts are chips (100 = 1 bb). The board comes out as soon as a betting round closes, so a line right after a street's last action talks about the new cards.
- **Checks** (`content-check`): both locales for every line, every action legal and in turn, the right action among the buttons, every `wrong` entry a wrong button, the hand played to its end with every board card dealt, and every player at showdown scripted.
- **Lessons:** `guided = "<id>"` in a lesson's front matter. The lesson is done once its quiz is passed and the hand finished, in either order (`App::finish_guided`, table `guided_hands`).
- **Table:** `Mode::Guided` in `screens/table.rs` drives the run (`guided_*` helpers); each style draws the coach line where its evaluation goes. Dev overrides: `TAFUL_GUIDED=<id>` opens a hand, `TAFUL_GUIDED_LESSON=<id>` as if from that lesson, `TAFUL_GUIDED_AT=<n>[w]` moves it `n` pauses on (then a wrong click with `w`); `TAFUL_LESSON=<id>` opens a lesson.
- **Who wins:** the coach lines say who takes the pot, so `shipped_guided_hands_end_as_the_coach_says` (in `taful-content`) pins hero's net and whether the hand reached a showdown for every shipped hand. A new hand adds a row there.

## Lesson page (#155)

`screens/lesson_head.rs` holds what the four styles share on the lesson and level-test pages: the heading (back link, level and position with one pip per lesson, title, the Reading → Quiz → Guided hand strip or the test's progress bar) and the next-step card after the quiz. Each style places the heading through its `lesson_head_in_body` hook: Classic and Salão in the page body, Cockpit in its top bar plus a bare strip, Baralho on the felt above the sheet (`baralho::chrome::sheet_page`). The lesson's own leading H1 is not drawn, since the heading carries the title.

What comes next is decided in `taful-app` (`lessons::after_lesson`, `AfterLesson`): the next open lesson of the level, then the level test when the level is read and the test not passed. Enter takes the primary step (`Shell::lesson_primary`). `LessonCard::guided_pending` marks a lesson whose quiz is passed and guided hand unplayed; the lessons list draws it as half done with a "play the hand" button in every style.

## Lesson pictures (D26)

A fenced block whose info string is `cards` or `seats` is drawn as a picture instead of shown as code (`crates/taful-content/src/picture.rs`, drawn by `apps/desktop/src/picture.rs` in every style):

- `cards`: one row per line, an optional caption before a colon, `??` for a face-down card, `|` for a wider gap, `~` before a card to dim it (not part of the hand shown). A card shows at most once per row.
- `seats`: a table seen from above, `key: value` lines: `players` (2–9, default 6), `you` (drawn at the bottom, else the button is), `mark` (highlighted), `out` (faded), `order` (numbered 1, 2, 3…) and `blinds: yes` (the blinds' chips).

Only captions are translated: `content-check` fails when a picture does not parse or when locales draw different cards or seats.

## Solver spots in lessons (D33)

A fenced block whose info string is `spot` puts one decision of the postflop library in the text (`crates/taful-content/src/spot.rs`, which documents every key):

````text
```spot
config: btn-bb-srp
flop: Kd 7c 2h
turn: 4s
line: BB:x,BTN:b180,BB:c / BB:x
hero: BTN As Kc
opponent: nit
note: Shown after the answer. Everything from here to the end of the block.
```
````

- **`config`** is one of the library's five configurations: `btn-bb-srp`, `co-bb-srp`, `sb-bb-srp` (single-raised), `btn-sb-3bp`, `co-btn-3bp` (3-bet pots). **`line`** is the postflop action before the decision, streets separated by `/`, amounts in chips as elsewhere (100 = 1 bb; a bet or raise is the street's total, `a` is all-in); empty or left out, the decision is the first one on the flop. **`hero`** is who acts next, with their hand. **`opponent`** (optional) is a bot profile. The **`note`** comes last, is the only translated part, is plain text (no bold, links or code; glossary terms are linked on their own) and takes calculation placeholders; never type solver frequencies in it.
- **In the app:** `Trainers::lesson_spot` walks the library to the decision (a river is solved, in the background) and returns an ordinary postflop question, graded and explained like at the table. `App::answer_lesson_spot` stores the first answer ever given to a spot of a lesson as a spot-mode decision (table `lesson_spots`); redoing it is only graded. Editing anything but the note makes it a new spot. It never decides whether the lesson is done; without the library, the flop or the profile, a line says so in its place.
- **How it is drawn:** the `lesson_spot` hook. `Shell::lesson_spot_shared` puts the style's table and panel side by side, or the panel under the table (always in Baralho), where the grade takes the buttons' place. Cockpit draws its own panels (`cockpit/lesson_spot.rs`), wider than the text's column. After an answer the page scrolls, once, as far as it takes to show the grade (`reveal_by`).
- **`content-check`** plays the hand on the rules engine (configuration, profile, cards, turns, legal sizes) and needs no library.
- **`lesson-spots`** checks what only the library knows. Run it on every spot you write, in release mode (a debug build solves rivers coarsely):

  ```sh
  cargo run --release -p taful-lesson-spots -- <library folder> [content folder] [--only <lesson id,…>]
  # the full library, on the author's PC:
  cargo run --release -p taful-lesson-spots -- D:\taful-library-out-v6
  ```

  The library folder is the one with `manifest.json`. For each spot it prints every action with the hand's and the range's frequencies, its EV and its grade (against a profile, also the reference EV), or `DOES NOT RESOLVE` and why: a flop not solved, a size outside the tree (with the sizes it has), a line too rare for the library, a hand that never gets there. It exits non-zero if any spot does not resolve. CI does not run it over the lessons: the full library is not there.
- **Drafts:** `TAFUL_LESSON_FILE=<path.md>` with `TAFUL_SCREEN=lesson` shows a lesson file that is not in the catalog (screenshots, writing); answers given there are not stored. `TAFUL_LIBRARY_DIR=crates/taful-app/tests/fixtures/postflop-profiles` has `btn-sb-3bp` on two flops.

## Level question (D25)

On a first run (no `lessons.start_level` stored, no row in `lesson_progress`, no level test passed) the app asks "Qual é o seu nível no poker?" before the screen's tour: `App::level_question_due`, drawn by `apps/desktop/src/level_question.rs` over every style. A data dir with lesson progress from before is never asked; that call stores the level its progress opens instead. Picking a level stores it with `App::set_start_level`; "Pular" (or Escape) stores the first level (`App::skip_level_question`); 1–6 pick from the keyboard. The same card opens from the lessons screen's gear and Settings › Estudo ("Mudar"), with "Cancelar" and the current level tagged. The layout is shared; each style dresses it through its `level_look` hook (panel, type, row colors, level marks). `TAFUL_LEVEL_QUESTION=0` never asks (CI screenshots), `=1` always does (screenshots of the card).

## Keyboard and focus (D38, D40)

`apps/desktop/src/focus.rs` documents the rules; in short:

- A control's click goes through `Press::press`, never GPUI's `on_click` (a test checks): that makes it a tab stop that Enter and Space press. A backdrop that only closes something uses `Press::backdrop`. An element with keys of its own (the range grid, a panel of the layout editor, a text field) owns a focus handle and uses `Press::stop`.
- The mouse never moves the focus to a control, so a screen's keys keep working after a click and the ring only shows for someone who uses Tab.
- The ring is painted once, over everything. Its colors are the style's `focus_ring` hook: a line and a halo, one of which shows on any surface, never red.
- A menu's or a dialog's controls are built inside `focus::layer(MENU | DIALOG, …)`: Tab stays in them while they are open. Up and Down move inside a menu.
- A pane that scrolls needs `.track_scroll(&focus::pane("id"))` (or the shell's own scroll handle), so a focused control in it is scrolled into view.
- Keys on the table are the same in every style (`screens/table_keys.rs`): `F` fold, `C` check or call, `R` the bet or raise (`1`, `2`, `3`… with several sizes), `A` all-in, `Space` or `Enter` the main button (next deal, skip the replay, go on), `←` `→` a step in the hand, `Backspace` replay again. Reviews of spots take the same letters and `Space` for the next one. A spot inside a lesson takes the letters too (`Shell::lesson_spot_key`): they answer one open spot, the one Tab is on or else the one most in view, and only with its cards and all its buttons on screen. Any other spot shows its keys faint. While a quiz question waits for a typed number the digits are the quiz's. A button shows its key (`TableScreen::keyed`); one too small for it has it in a tooltip (`widgets::key_tip`).
- In the paint grid the arrows move the cell cursor and `Space` paints. While the layout is edited the arrows move the focused panel by a cell, and with `Shift` resize it.

### Contrast

Text that says something has at least 4.5:1 (3:1 from 18.66 px bold or 24 px). `Theme::text_pairs` checks the standard tokens and `StyleTokens::text_pairs` (`crates/taful-app/src/style.rs`) each style's own colors: list a new text color there with the surfaces it is drawn on. Do not fade text with `opacity` or `alpha`, nor put an accent wash behind small colored text (a selected row uses `surface_raised`): no test sees it. Disabled controls are exempt, and so is a key that does nothing at the moment (a lesson spot out of view): the button beside it still reads.

## Visual styles (D19)

The desktop app draws itself through the active visual style (`ui.style`): Salão (the default, D21), Cockpit, Baralho or Classic.

- One module per style: `apps/desktop/src/<id>/mod.rs`. `classic` is the reference set of hooks, listed at the top of `apps/desktop/src/style.rs`. Another style starts as `pub use crate::classic::*;` and replaces a hook by defining an item with the same name. Shared code calls `by_style!(ui.style, hook(args))` and never names a style.
- Hooks: constants (`READY`, `ASSETS`, `FONTS`, `FONT_FAMILY`, `WINDOW`, `FELT_SCALE`, `FELT_WIDTH`, `PANEL_WIDTH`), state (`ShellState`, `TableState`), views (`frame`, `key`, `close_menu`, `story_step`, `focus_ring`, `key_cap`, `home`, `lessons`, `table`, `story`, `level_look`), the felt (`felt_table`, `felt_card`, `explanation`, `felt_panel`) and the widgets the top of `widgets.rs` dispatches (`button`, `button_keyed`, `chip`, `card`, `title`, `muted`, `answer_box`, `progress`, `eyebrow`, `figure`, `segmented`, `segment`, `empty_state`, `subhead`, `toggle`). The lesson text renderer (`document`) is shared by every style.
- Colors: `content/styles/<id>.json` holds `{"theme": <theme tokens>, "extra": {"name": "#rrggbb[aa]"}}`. In that style `ui.theme` is the file's theme and `ui.extra.get("name")` gives an extra color. `theme::alpha(color, a)` makes a translucent variant. No color literal outside `src/theme.rs`, as before. CI builds the desktop app in release mode, where a misspelled extra name draws nothing instead of panicking: give the style a test that checks every name it uses with `ui.extra.contains(name)`.
- Files: fonts and art live in `apps/desktop/assets/<id>/` and are listed in the style's `ASSETS` (served to `img()` and `svg()`, paths start with `<id>/`) and `FONTS` (added to the text system at startup).
- Strings only one style shows go in `i18n/<locale>/<id>.ftl`.
- `READY = true` offers the style in Settings › Appearance.
- `TAFUL_STYLE=<id>` overrides the saved style and `TAFUL_WINDOW=1600x900` sets the window size (screenshots at a mockup's size).

Writing a style's module, mind how the hooks resolve:

- An item defined in the style's `mod.rs` replaces Classic's hook of the same name. A hook kept in a submodule is re-exported by name (`pub use self::views::home;`): a second glob (`pub use self::views::*;`) is ambiguous with Classic's.
- Do not import the shared dispatchers by their bare names at the root of the style's module (`use crate::widgets::{button, card};`, `use crate::felt::card;`): the import hides the hook of the same name. Call them by path (`crate::widgets::button(..)`) or import them inside a submodule.
- A hook must not call the shared function of the same name: `crate::widgets::card` dispatches back to the hook and never returns. Build on Classic's with `crate::classic::card`.
- `key` runs before the answer box and the theme editor: a style that binds plain characters checks `shell.screen` first.
- `Shell::content()` and `Shell::header()` are Classic's content pane and title (the reading column assumes Classic's `NAV_WIDTH`). A style with another navigation draws its own in `frame` from `Shell::screen_body()`.
- Element ids and extra color names use underscores: a `lower-case-with-dashes` string literal must be a Fluent id (lint).
- A style's `table` arranges the screen itself and takes its pieces from `TableScreen`: `question_parts`/`hand_parts` (the felt, the action buttons and the side panel, drawn through the felt hooks), `mode_segments`, `kind_chips`, `postflop_chips` and `opponent_chips` (the controls, as widgets of the style), `story_columns` (the hand's story as data, for the `story` hook) and `repeat_spot` (the answered spot again; the second answer is graded and not stored). `render_classic` is the grid of panels: the layout edit mode and layouts other than the built-in default need it.
- `FELT_SCALE` sizes a felt that is not in a layout cell (reviews, hand review): `felt::natural_scale(ui)`.

### Small windows (D21)

The window is at least `MIN_WINDOW` (940 × 600, `main.rs`), and every style has to hold every screen from there up. At the size a style was drawn for, nothing may move: compare screenshots with `main` before and after a change.

- The window has no system title bar (D22): `caption.rs` draws the app's own strip on top. Read the room a style has from `caption::viewport(window)`; `window.viewport_size()` is only for layers in window coordinates (the tour, a full-window scrim).
- GPUI has no scale transform and wraps text only in a box with a definite width. A style adapts by computing sizes from the window (`caption::viewport(window)`), not by letting flex shrink things: give wrapped text a width, give a row that may not fit `flex_wrap()` or a second arrangement, and `one_line()` what may be cut (below).
- One line with an ellipsis is `text_fit::OneLine::one_line()`. GPUI's `truncate()` measures the text once, at its full length, and in a narrower box cuts it in the middle of a letter without an ellipsis (a test refuses it). `text_fit::width` says how wide a text is before layout.
- Baralho scales its whole canvas, but not its text under `TEXT_FLOOR` (11 px): `typo::Ty` and the scaled theme go through `text_px`. A box that holds text takes its width from `hold(width, text size)`, which is the mockup's width at the mockup's size, and `squeeze()` moves room from one box to another as the window shrinks. Shared code that derives a size smaller than the theme's smallest passes it through `Ui::small`.
- A table drawn smaller than its design keeps its text at 11 px or more: sizes go through `text_fit::floored(size, k)` (and `floor_scale` for what scales with a text, like a small card's rank). The floor only acts under `AS_DESIGNED` (0.88), because at 1600 × 900 the styles already draw some tables a little under scale 1 and nothing may move there. What holds floored text grows with it and is placed again: Classic's seats, Salão's seat pills (`salao::felt::spot`), Cockpit's pods (`grown_pod`, `side_drops`). A table with more than six seats has no room for that in Classic and Cockpit (and in Salão when its seats carry tabs): it is built inside `text_fit::crowded` and stays a miniature. The range grid's hand names follow `ranges::name_size`, and a grid whose cells would fall under `named_min` scrolls instead of shrinking.
- The live entry's card picker asks the style for the card it draws at a scale (`card_w(s)`), so a style whose cards stop shrinking (Baralho's, at the text floor) still gets a picker that fits its panel.
- A growing spacer (`flex_1`) in a padded column as tall as its content adds the padding to the height a second time: use `justify_between`. A box with a negative margin (`Raised::wrap`, so every Baralho button) is left out of that height: wrap it in one with a height.
- A style's frame sets `Shell::room_w` (the width the screen's body gets) before it asks for the body. Shared screens size their cards with it (`Shell::card_width()`), and a felt that stands alone is drawn with `felt::room_scale(ui, room_w, gap)`. It needs the style's `FELT_WIDTH` (the table's width at scale 1; zero for a style that fits its table to the window itself, like Baralho) and `PANEL_WIDTH` (the explanation's): the table shrinks to keep the explanation beside it down to 70% of its size, and below that takes the row alone while the explanation wraps under it.
- A block whose height depends on wrapping (the table's controls) measures itself with `screens::table::measure_height` and is laid out from that on the next frame.
- Breakpoints are constants next to the layout they switch, named for what changes. A screen's own (`STATS_STACK_W`, `TWO_COLUMNS_W`, Cockpit's `WIDE_ROOM`) compare against the room the screen has; a frame's (`SMALL_VW`, `SHORT_VH`, `NAV_SHORT`, Cockpit's `WIDE_PANE`) and the Salão table's `TITLE_VH` compare against the window or the pane.
- Check a change at 940 × 600, 1100 × 700, 1280 × 720 and 1600 × 900 (`TAFUL_WINDOW` and `TAFUL_SCREEN`, above).

### Cockpit

- `apps/desktop/src/cockpit/`: `frame.rs` (icon rail, status bar), `home.rs` (dashboard), `lessons.rs`, and the table in four files: `table.rs` (pickers, action bar, keys, the scene the panels draw from), `felt.rs` (the stage, at the design's coordinates and scaled as a whole), `line.rs` (hand line), `eval.rs` (evaluation and range) and `arrange.rs` (where the panels go on an edited layout). `kit.rs` holds the shared pieces and `pal.rs` every color.
- Its numbers come from two `taful-app` services: `dashboard` (home: decisions by day, leaks, preflop deviation, review forecast) and `insight` (table: hero's range at a decision, the reference mix per hand class, equity against the last aggressor's range, pot odds). `insight.rs` documents each definition.
- The table shows nothing of the strategy before the answer: the range matrix is only in or out of range, and the frequencies, EVs and equity appear once the decision is graded.
- After an answer the felt shows hero's action played; `‹` on the hand line steps back to the table the decision was made on, then through the replay.
- Keys on the table: see § Keyboard and focus. Cockpit's own `key` hook only takes the dashboard's and the lessons' shortcuts; `story_step` makes ← → follow `‹` and `›` (one step more than the replay after an answer).
- The bundled fonts have no suit symbols: draw a suit with `kit::suit_icon`.
- "Editar layout" arranges Cockpit's own four panels (D32): table, hand line, evaluation and range, on the layout's grid stretched over the pane (`arrange.rs`: cells are not square, panels keep the design's gaps, and each panel has a smallest size in pixels). A layout that places them like `content/layouts/cockpit.json` is drawn by the design's constants instead (evaluation and range in one box), so check the default screen pixel for pixel against `main` after touching `table.rs` or `eval.rs`. The evaluation and the range take a scale (`eval::evaluation_scale`, `eval::range_scale`); every size in `eval.rs` is multiplied by it.
- Screenshots of an arrangement: `TAFUL_LAYOUT_EDIT=1` opens the edit mode; a saved copy in the data folder (`layout.cockpit` setting) shows the arranged screen.
- Under a 1280 px window (`frame::WIDE_PANE`) the screens restack: the home goes to two numbers a row, then the tracks (with the next step, D27) and the shortcuts, then full-width panels, the lessons wrap their columns, and the table stacks the table, the hand line and the evaluation and scrolls down. The pickers above the table wrap at any width (a table with a picker per seat needs two rows even at 1600 px), and the panels start under whatever height they take. From 1280 px up a short window shrinks the table panel (down to `TABLE_MIN_H`) before the screen scrolls.
- The status bar has no button to replay a screen's tour (the mockup has none): tours are reset in Settings.
- The color lint matches substrings: `anchored()` reads as `red()`, so `table.rs` imports it under another name.

## Adding a string

1. Add the key to `i18n/en-US/<file>.ftl` and `i18n/pt-BR/<file>.ftl`.
2. A new `.ftl` file also goes in `taful_app::i18n::SOURCES`.
3. Use it from the UI with `ui.i18n.tr("key")` or `tr_args`.
4. Use the names in `CONTEXT.md`; a new term gets a row there.

`crates/taful-app/tests/copy.rs` also checks that:

- something shows the key: it is named in the code whole, or by a template (`theme-{key}`) whose gap holds a value the code or the content names;
- no text uses a word of the people who build the app (list in the test) or a name `CONTEXT.md` rules out;
- a count has its singular, written `[1]`. `[one]` also takes 0 in Portuguese, so it is not allowed;
- no text shows a raw error (`{ $error }`). Say what happened and what to do, and send the error to the log with `log_error!`.
