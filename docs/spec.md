# Taful — Specification

> **Status:** draft for review, 2026-11-04. Derived from [brief.md](brief.md), [decisions.md](decisions.md) (D1–D13) and [spikes.md](spikes.md) / [spikes/9.1-gpui-table.md](spikes/9.1-gpui-table.md). All three §9 spikes passed, so the stack stands.
>
> **Precedence:** decisions.md > this spec > brief.md. Items marked **(proposed)** are choices this spec makes that were not grilled; they stand unless changed in review. Open items are listed in §19 and need a decision before the milestone that depends on them.

---

## 1. Purpose and scope

Taful is a personal, local-first No-Limit Hold'em coach for Windows desktop. It runs one closed loop:

```
play / simulate → grade (EV loss) → review → detect leak → targeted drill → spaced repetition → play again
```

**Product scope (D1):** all of NLHE: cash HU / 6-max / 9-max, short / 100bb / deep stacks, MTT and SNG at every speed, rake. PLO is out.

**This spec covers in detail:** the architecture for the whole scope, and the **first vertical slice** (cash 6-max 100bb, rake 0) end to end. Later formats and features are specified at the interface level only: the slice must not need rework to add them.

**Non-goals:** real-money play; any assistance during live online play (overlays, table reading, HUD import from a running client); a backend before a second client exists (D9).

### 1.1 First-slice acceptance

The first slice is done when, on Windows, the user can:

1. Work through the ~40-lesson skill tree; each lesson unlocks the next through a quiz or drill.
2. Train every mental-math exercise type with timing and see the exact calculation next to the shortcut.
3. Drill preflop decisions for every 6-max node and postflop decisions for the 5 D2 configurations in spot mode, graded by EV loss.
4. Play full hands vs the reference bot, with every hero decision graded and a hand review afterwards.
5. Have every graded mistake, failed quiz and slow calc answer land in one FSRS queue that schedules reviews.
6. Switch layout presets and themes, and get automatic rotating backups.

---

## 2. Glossary

| Term | Meaning |
|---|---|
| `GameConfig` | Every parameter that changes strategy: table size, stacks, blinds/antes, rake, format, structure (§5.2). |
| Line | The preflop action sequence that leads to a postflop configuration, e.g. `BTN open 2.5, BB call`. |
| Configuration | `GameConfig` + line. Identifies one postflop solve family (e.g. "BTN vs BB SRP, 100bb"). |
| Spot | Configuration + board + postflop action history: one node of a solved tree. |
| Spot template | A spot with the board replaced by a *board family* (§7.4). The unit of spaced repetition. |
| Library | The pre-solved reference data: preflop charts + postflop trees per configuration and flop. |
| Reference strategy | Per-node action frequencies and per-combo action EVs from the library or the river solver. |
| EV loss | `max_a EV(combo, a) − EV(combo, chosen)` at a node, in bb (§8). |
| Exploitability | The solver's distance from equilibrium for a spot, stored per spot (D3). |

---

## 3. System overview

Three pipelines, one shared core:

```
                 ┌──────────────────────── offline (author's PC) ─────────────────────────────────────────┐
 preflop solver ─┤ tools/library-build  ──(links postflop-solver fork, AGPL)──▶  library files (Taful fmt) │──▶ static host / local dir
                 └─────────────────────────────────────────────────────────────────────────────────────────┘
 content/ (Markdown + TOML) ──▶ taful-content (render + checks, run in CI and in app)

 apps/desktop (GPUI) ──▶ taful-app (use cases) ──▶ taful-core   (rules, engine, eval, equity, grading, calc, SRS mapping)
                                              ├─▶ taful-solver (library reader, river solver, best response)
                                              ├─▶ taful-content
                                              └─▶ taful-store  (SQLite, migrations, backups)
```

- The app never links `postflop-solver` (D11).
- Everything below `apps/desktop` is UI-free, so web (WASM) and Android (uniffi) are UI-only work later.

---

## 4. Workspace

```
taful/
├─ crates/
│  ├─ taful-core/       # domain model, rules engine, evaluator trait, equity, grading, calc functions,
│  │                    # FSRS rating mapping, range math, ICM interface. No IO, no UI, WASM-safe.
│  ├─ taful-solver/     # library format (read + write), river solver, best response, SubgameSolver trait.
│  │                    # WASM-safe; no AGPL code.
│  ├─ taful-content/    # lesson/quiz/drill loader, expression language, renderer, content checks.
│  ├─ taful-store/      # SQLite schema, migrations, repositories, backups. Not WASM (web gets its own store).
│  └─ taful-app/        # application services (sessions, review queue, library fetch/cache, settings,
│                       # i18n, theme tokens); the only crate the UI talks to. UI-free, async-runtime-agnostic.
├─ apps/
│  └─ desktop/          # GPUI 0.2.2 (pinned), binary `taful`. Views, layout model, token → GPUI color mapping.
├─ tools/
│  ├─ library-build/    # offline: preflop solve, postflop batch solves, export to Taful format,
│  │                    # river-solver validation. Depends on our postflop-solver fork (AGPL).
│  ├─ content-check/    # CLI wrapper over taful-content checks, used by CI.
│  ├─ lesson-spots/     # offline: looks the lessons' solver spots up in a postflop library folder (D33).
│  └─ arch-check/       # CI: crate dependency direction + no AGPL/GPL in shipped graphs (cargo metadata).
├─ content/
│  ├─ lessons/{en-US,pt-BR}/*.md
│  ├─ quizzes/*.toml
│  ├─ catalog.toml
│  ├─ bots/*.toml       # bot profiles (after first slice)
│  ├─ layouts/*.json
│  └─ themes/*.json
├─ i18n/{en-US,pt-BR}/*.ftl
└─ docs/
```

- **Dependency rule:** `core ← solver ← app ← desktop`, `core ← content ← app`, `store ← app`. `core` depends on nothing in the workspace. Enforced by a CI check on `cargo metadata`.
- `tools/library-build` is a workspace member but is never a dependency of anything shipped. A CI check fails if any shipped crate's dependency graph contains `postflop-solver` (D11).
- The `spikes/` folder stays outside the workspace and is deleted once the slice reaches M4.
- **i18n and theme tokens live in `taful-app`** (amended in M0): both are pure data that every client (desktop, web, Android) needs, so keeping them UI-free avoids redoing them per client. The desktop app only maps tokens to GPUI colors (`apps/desktop/src/theme.rs`).
- **Product name** lives in one constant (`taful_app::PRODUCT_NAME`) plus the `-product` Fluent term (a test keeps them equal); crate names use `taful-` only because renaming crates is cheap (D10).

### 4.1 Key dependencies

| Need | Choice | Notes |
|---|---|---|
| UI | `gpui = "=0.2.2"` | Verified on Windows (spike §9.1). Linux/macOS break on `xattr`; irrelevant for now. |
| Hand evaluator | `rs_poker` 5.x, `default-features = false` | Behind `HandEvaluator` trait (spike §9.3). |
| Spaced repetition | `fsrs` 6.x (`fsrs-rs`) | **BSD-3-Clause** (crates.io, v6.6.2 released 2026-08-29; checked 2026-11-04). Closes brief §8 open item. |
| RNG | `rand_chacha` (`ChaCha8Rng`) | Seedable, portable across platforms and WASM. |
| SQLite | `rusqlite` 0.41 (bundled, `backup`) | Backup API used for snapshots. Migrations use a ~40-line runner on `PRAGMA user_version` (M2): `rusqlite_migration` pins an incompatible `libsqlite3-sys`. |
| Markdown | `pulldown-cmark` 0.13, no default features | Lesson bodies (M2). |
| i18n | Fluent (`fluent-bundle`) | pt-BR first, en-US source. |
| Serialization | `serde` + `toml` / `serde_json` | Content, layouts, themes, configs. |
| Compression | `zstd` | Library files. |
| Postflop solves (offline) | fork of `postflop-solver` with `bincode =2.0.0-rc.3` pin | Fork lives under the author's GitHub account. |

---

## 5. Domain model (`taful-core`)

### 5.1 Cards and ranges

- `Card(u8)` 0..52, `Rank`, `Suit`; `Hand = [Card; 2]` normalized high card first; `Board` = 0, 3, 4 or 5 cards.
- `Combo` index 0..1326 (canonical ordering shared with the library format).
- `Range = [f32; 1326]` weights in [0, 1], plus parsing/printing of standard notation (`AKs, TT+, A5s-A2s, KQo:0.5`) and the 13×13 grid view.
- `HandEvaluator` trait (`rank7(&[Card; 7]) -> HandRank`) with the `rs_poker` implementation. A second implementation (naive best-of-21) exists only in tests for cross-checking.
- Equity: exact enumeration (combo vs combo, range vs range on a known board) and seeded Monte Carlo (preflop range vs range). API returns equity plus, for Monte Carlo, the standard error.

### 5.2 `GameConfig` (D1)

```rust
pub struct GameConfig {
    pub table_size: u8,                 // 2..=9
    pub format: Format,                 // Cash | Mtt(TournamentSpec) | Sng(TournamentSpec)
    pub blinds: Blinds,                 // sb, bb, ante, ante_kind (none | per-player | big-blind ante)
    pub stacks: Stacks,                 // Uniform(bb) | PerSeat(Vec<chips>)
    pub rake: Rake,                     // percent, cap (bb), no_flop_no_drop; default zero
}
pub struct TournamentSpec { pub payouts: Vec<f64>, pub structure: BlindStructure /* speed */, pub players_left: u32 }
```

- All amounts are **integer chips** with `bb = 100 chips` for cash, so 2.5bb opens and 33% bets have exact representations. Displayed in bb.
- `GameConfig::key()` is a stable content hash of the canonical TOML form; it is the first component of every library key.
- No code path matches on `table_size == 6` or `stacks == 100bb`. A property test runs the engine over random valid configs.

### 5.3 Positions, actions, lines

- `Position` derived from `table_size` and button seat (`UTG, UTG1, …, LJ, HJ, CO, BTN, SB, BB`; HU uses `BTN/SB` + `BB`).
- `Action = Fold | Check | Call | Bet(chips) | Raise(to_chips) | AllIn`.
- `Line` = ordered preflop actions; `ActionHistory` = per-street actions. Both have a canonical string form used in keys and logs (e.g. `BTN:r250,SB:f,BB:c`).
- Sizing abstraction: a `BetTree` lists the allowed sizes per street and raise depth (as % pot or raise multiplier + all-in thresholds), mirroring the solver's tree config.

### 5.4 Rules engine

- `GameState` is an immutable value; `apply(state, action) -> Result<GameState, IllegalAction>`; `legal_actions(state, &BetTree) -> Vec<Action>`.
- Implements full NLHE rules: posting, min-raise (incl. incomplete all-in raises not reopening action), all-ins, **side pots for any number of players**, showdown, split pots, odd chip to first seat left of button, rake per `Rake`.
- Deterministic dealing from a `ChaCha8Rng` seeded per hand. The seed is stored with the hand; replaying seed + hero actions reproduces the hand exactly (D4).
- The engine knows nothing about strategy. Spot mode and full-hand mode are both drivers over the same engine (§10).

### 5.5 Equity model (formats)

```rust
pub trait EquityModel { fn to_bb_equiv(&self, stacks_after: &[Chips], hero: Seat) -> f64; }
```

- `ChipEv` (cash; identity in bb).
- `Icm { payouts }` (MTT/SNG; Malmuth–Harville; $EV converted back to bb-equivalents by the current bb in $-per-chip at the hero's stack, D3). Implemented with the tournament modules, interface fixed now.

---

## 6. Reference strategy: preflop

The first slice needs **full 6-max 100bb rake-0 charts for RFI, vs open, vs 3-bet, vs 4-bet, squeeze and blind vs blind (D2)**, with **per-combo action EVs**, because grading is EV-based (D3).

**Decided (D12):** an **own offline preflop solver** in `tools/library-build`:

- CFR (DCFR) over the full 6-max preflop tree with a fixed sizing set (opens 2.5bb, SB open 3bb; 3-bets 3x IP / 3.5–4x OOP; 4-bets ~2.2x; 5-bet all-in).
- Postflop is abstracted: a terminal node's value is `pot × equity × realization(position, pot type, SPR bucket)`.
- Realization factors start from published-style defaults and are then **calibrated from the postflop library**: for each solved configuration, each combo's root EV ÷ (pot × raw equity) averaged over the flop subset. Iterate: charts v0 → postflop solves → calibrate → charts v1. One iteration is expected to be enough; the build tool reports the chart diff.
- Output: frequencies and per-combo EVs per node, in the library format (§7.5). Exploitability is reported per node and stored.
- Nothing is copied from proprietary sources.

**As built (M3):** `tools/library-build preflop <manifest> <out>`; manifest `tools/library-build/manifests/preflop-6max-100bb.toml`.

- **Hands:** the 169 preflop classes. Exact for preflop: by suit symmetry every combo of a class has the same strategy, the same number of compatible combos in any other class and the same mean equity against them. Card removal is exact between two players and treated as independent across three or more.
- **Equity:** a 169×169 all-in equity table by Monte Carlo (3,000 boards per combo pair, seeded, cached in `<out>/cache/`).
- **Tree:** built by driving the rules engine (§5.4) with the manifest's sizes, so every stored action is legal in the app. 3-bet = 3x in position, 3.75x from the blinds, +1x the open per cold caller (squeeze); 4-bet 2.2x; the 4th raise is all-in; sizes rounded to 0.5bb. No limps. Players not yet in the pot may cold-call an open but not a 3-bet; at most 3 players see a flop. 6-max 100bb: 4,615 decision nodes, 5,257 terminals.
- **Terminal value:** `pot × realized share`. Against one opponent with equity `e` the share is `eᵏ·Rᵢ / (eᵏ·Rᵢ + (1−e)ᵏ·Rⱼ)`: `R` is the position factor per pot type (SRP 1.0/0.80, 3-bet 1.0/0.85, 4-bet+ 1.0/0.95, IP/OOP) and `k = 1.3` is an **equity exponent** (amended in M3): weak hands realize less than their equity and strong hands more, which hand-independent factors cannot express (without it BB defended 100% vs the SB). Constant-sum; factors shrink toward 1 below SPR 2; all-in pots use raw equity; multiway = product of pairwise shares, divided by one scalar per terminal (the range-weighted mean share summed over the live players) so expected shares add up to 1. That scalar depends on the current ranges, so 3-way pots are an approximation without DCFR's convergence guarantee; exploitability is measured against the same payoffs. All of it is calibrated from the postflop library later (charts v1).
- **Solve:** vector-form DCFR (α 1.5, β 0, γ 2), 2,000 iterations, ~5 min on 4 vCPU. Exploitability = mean best-response gain per seat against the others' average strategies, as % of the blinds (charts v0: 0.02%). Per node: the actor's best-response gain at that node, % of the pot, used as the grading tolerance (§8).
- **Charts in the repo:** `library/v1/<config key>/preflop.tafl` (~2.2MB). The app embeds it for the first slice; a test fails if the manifest changes without a rebuild.

Push/fold and ICM charts for tournaments are computed separately (Nash push/fold is exact and cheap) when the tournament work starts.

---

## 7. Reference strategy: postflop library

### 7.1 Contents (D2, amended)

| Config | Pot type | Tree | Flops |
|---|---|---|---|
| BTN vs BB | SRP | medium | ~49 |
| CO vs BB | SRP | medium | ~49 |
| SB vs BB | SRP | medium | ~49 |
| BTN vs SB | 3-bet pot | large | ~49 |
| CO vs BTN | 3-bet pot | large | ~49 |

Trees as measured in spike §9.2 (medium: flop 33/75%; turn and river 50/100%/all-in; raise 3x. Large: flop 25/50/100%; turn and river 33/75/125%/all-in; raises 2.5x/4x). Target exploitability ≤ 1.0% pot (D16; the first-slice files built before it used 0.5%). Ranges come from the preflop charts (§6).

### 7.2 Flop subset

- ~49 canonical flops per configuration, chosen by **weighted stratified sampling** over the 1,755 suit-isomorphic flops on texture features (high card, pairedness, suitedness, connectedness). Each subset flop carries a weight = number of real flops it represents, so aggregate statistics stay unbiased.
- The same subset is used for all five configurations so lessons and drills can compare them.
- **As built (M4):** canonical flop = the smallest sorted card triple over the 24 suit relabelings (`taful-core::iso`). Strata = high card (A, K, Q, J–T, 9 or lower) × suits (rainbow, two-tone, monotone) × paired, 25 non-empty strata; each gets ≥ 1 of the 49 and the rest by real-flop weight (largest remainder). Within a stratum a seeded systematic weighted sample over flops sorted by connectedness (straights that use two flop ranks) spreads the picks across textures. The other 1,706 follow by orbit size, ties round-robin over strata (D13). The order is committed as `library/flops.txt` and pinned by a test. Deal weights (`iso::deal_weights`): each stratum gets its real-flop share, split among its solved flops by orbit size, so any prefix deals textures at their real frequency.

### 7.3 Build tool (`tools/library-build`)

- Input: a build manifest (TOML) listing configs, ranges source, tree, flop subset, accuracy target.
- Resumable batch job, one output file per (configuration, flop); a finished file is skipped on rerun. Logs time, memory, iterations, exploitability per solve.
- Per solve, while the full tree is in memory: export the **turn-truncated** strategy and EVs (D11), and per-profile best-response EVs (D8, #27; when the manifest lists `[profiles]`).
- Validation: the own river solver is checked against `postflop-solver` on a fixed set of river spots (EVs and exploitability within tolerance, D11). Runs in the tool's tests, not in app CI. **As built (M4):** two spots (SRP and 3-bet pot ranges from the charts); same root actions, range EVs within 0.5% of the pot (measured: < 0.1%), mean per-hand root EV difference < 1% of the pot. It takes well under a second, so it runs with the tool's normal tests in CI.
- Hardware: ≥ 32GB RAM for SRP dry boards (spike §9.2). Runs on the author's PC (Q4), one solve at a time, at low priority and pausable.
- Measured on that PC (Ryzen 9 9950X3D, 32 threads, 2026-11-04; [spikes.md](spikes.md) §9.4): SRP medium ~4–7 min per flop (Td9d6h: 245s, 8GB peak), 3-bet pot large ~1.5 min per flop (83s, 6GB peak). About 7–9x the 4-vCPU spike machine on 16-bit SRP solves (~4x on the f32 3-bet-pot run); SMT cuts solve time ~17%.
- Budget: the first slice (245 solves) takes ~16 h, one night plus a few hours. Full coverage (5 × 1,755 = 8,775 solves) takes ~430–700 h of solving, about 3–4 weeks running 24/7 or 6–10 weeks of nights and weekends.
- **As built (M4):** `taful-library-build postflop <manifest> <out>` with manifest `tools/library-build/manifests/postflop-6max-100bb.toml` (the five spots of §7.1 as preflop lines in the chart; ranges = each player's chart frequencies along the line). Options for daytime runs: `--only <spots>`, `--threads N`, `--max-mem-gb X` (solves estimated above it are left for a later run), `--limit N`, `--estimate` (memory only). Pause by creating `<out>/PAUSE`; the run lowers its own priority. Solves are flop-major, so a partial run covers every spot on the first flops. Memory estimates for the first 49 flops (16-bit): BTN vs BB SRP 3.9–14.6GB (mean 9.5), CO vs BB 3.1–11.8 (7.7), SB vs BB up to ~15, BTN vs SB 3-bet 1.4–5.5 (3.5), CO vs BTN 3-bet 1.9–7.5 (4.8). `postflop-solver` is a pinned git dependency of the tool only, without its `bincode` feature.

### 7.4 Boards outside the subset

**Decided (D13): deal postflop only from the library.** Whenever a hand reaches a solved configuration, the flop is drawn from the subset flops (with a random suit isomorph, weighted by §7.2 weights), conditioned on the hole cards already dealt. Grading stays exact and there is no mapping error.

- A *board family* (for spot templates, D6) = subset flops in the same texture class. Re-instantiating a template picks another flop from the family.
- Mapping a real random flop to a "nearest" library flop is rejected: hero's actual hand strength changes with the board, so the grade would be wrong in exactly the hands that matter.
- **As built (#51):** the app deals in cycles per configuration: a solved flop not yet dealt in the current cycle comes first, still weighted by real frequency, and a new cycle starts once every solved flop was dealt. A request the cycle cannot meet (a texture drill, dead cards) draws from every solved flop. The cycle is stored (`dealt_flops`, schema v4) so it survives restarts; newly installed flops join the current cycle. A deal depends on the seed and the cycle state. Every deal relabels suits at random (one of the 24 isomorphs).
- Variety grows as the library grows; the subset is a manifest parameter. The goal is all 1,755 canonical flops (100% of real flops), added in order of real-flop weight after the first ~49, ties broken by stratified sampling over texture classes (§7.2) (D13).

### 7.5 Library format (Taful's own, D11)

One file per (configuration, flop), `zstd`-compressed, little-endian:

```
header   magic "TAFL", format_version u16, game_config_key [u8;32], line string, flop [u8;3],
         bet_tree descriptor, ranges at root (2 × [u8;1326] quantized), exploitability_pct f32,
         ev_scale f32 (bb per EV unit), solver id + build manifest hash
nodes    flat array in DFS order; per node:
           player u8, action list (kind u8 + size u16 in chips), child offsets u32,
           strategy: [u8; n_actions × n_live_combos]  (frequencies × 255, renormalized on read)
           ev:       [i16; n_actions × n_live_combos] (× ev_scale), acting player only
chance   turn cards: per turn card, offset of the turn subtree (truncated at river start)
```

- Only combos with non-zero reach are stored (live-combo index per node).
- Nodes whose reach < 0.1% for both players are dropped; reaching one at play time is treated as "left the library" (D4).
- Expected size: 2–4x smaller than the solver's 16-bit turn-truncated files, so roughly 1–2GB for the D2 library. Measured in M4; if it misses, the next lever is dropping turn EVs for non-acting combos.
- Preflop charts use the same container with a single "preflop" pseudo-board (no board cards) and **one row per hand class (169) instead of per combo** (row domain in the header), which loses nothing preflop and keeps every class row.
- **As built (v1, M3):** after `"TAFL"` + version (uncompressed), one zstd frame (pure-Rust `ruzstd`, WASM-safe) holds the header and the nodes. The header also stores the canonical `GameConfig` TOML and a range per seat at the root. Per node: acting position, pot before the decision, the node's exploitability, actions as kind + size **u32** chips (u16 caps out at 655bb) + child (node index, `END` = the round or hand ends, `PRUNED` = dropped for reach), then the live rows, strategy and EVs. Nodes where the actor's range holds < 0.1% of its combos are pruned. The turn chance layer is a v2 extension for M4.
- **As built (v2, M4):** an action that closes the flop points to a chance node (child tag `CHANCE | index`); a trailing chance section lists, per chance node, every live turn card with its branch: a node index, `pruned`, or a **mirror** (`of` card + suit permutation) for turns that a flop symmetry maps onto a smaller card (two-tone, monotone and paired flops), so isomorphic turns are stored once. The turn subtree ends at `END` where the river would be dealt; all-in runouts also end at `END`. Postflop pruning measures how much of the root's combo pairs still reach the node (postflop-solver's normalized weights, both players), so a line both players rarely take is dropped. Combos are stored at a node only if the actor plays its line to the node at least 0.1% of the time (`min_combo_reach`); EVs are bb in postflop-solver's convention (a fold is 0; only differences between actions matter for grading), and each node's exploitability is the solve's exploitability in chips over that node's pot. The writer emits v1 for files without chance nodes, so the preflop chart is unchanged, and the directory layout (`library/v1/…`) is versioned separately from the file format. Postflop files live under `v1/<config key>/<spot id>/<canonical flop>.tafl`.
- **As built (v3, #27):** a trailing profile section per bot profile (D8): the profile id, its canonical TOML, an EV scale, and for every stored node the rows where the profile's bot (or hero facing it) still holds combos, the profile's strategy (u8, as the reference) and the actor's best-response EVs against the profile on the node's own live rows (i16 × scale). At a bot node the strategy is what the bot plays; at a hero node the EVs are hero's best response. The writer emits v3 only for files with profile sections (the preflop chart and reference-only postflop files keep v1/v2); the reader takes v1–v3, and a file without profile sections means "reference only". With the four shipped profiles a file is about 5× the reference-only size (fixture: 197 KB → 1.09 MB, 332 KB → 1.65 MB).
- **As built (v4, #48, D15):** each profile section also stores the profile's own root ranges (position + rows × 255, like the header's), which the app starts a profiled bot from. The writer emits v4 only when a section has root ranges; a v3 section starts from the header's reference ranges.
- `taful-solver` is the only reader and writer. Format changes bump `format_version`; the reader supports the current and previous version.

### 7.6 Delivery and cache (D11)

- `LibrarySource` trait with two implementations: `LocalDir(path)` and `Http(base_url)`. The HTTP layout is static files: `{base}/library/v{format}/{config_key}/{flop}.tafl` plus a `manifest.json` listing every file with size and BLAKE3 hash.
- The desktop cache lives in the OS cache dir (not in the user DB; never backed up or synced, D9). Files are verified against the manifest hash before use. LRU eviction above a configurable cap (default 10GB).
- Prefetch packs = manifest subsets (e.g. "BTN vs BB SRP"), downloadable from settings.
- Offline: cached spots work; an uncached spot ends the hand early with a message (D11).
- **(proposed)** For the first slice the base URL points at a local folder produced by the build tool (single user, single machine). The static host is picked when the web client starts (D9/D10); any static file host works with this layout.
- **As built (M4):** `taful-app::postflop::LibrarySource` with `LocalDir`; the desktop reads `TAFUL_LIBRARY_DIR`, else `<data dir>/library`. Every file is checked against `manifest.json` (size + BLAKE3) before decoding; a small in-memory cache holds decoded files. `Http`, the disk cache with LRU eviction and prefetch packs come with the web client (Q5).

### 7.7 River solver (`taful-solver`, D11)

- Input: board (5 cards), both ranges with reach weights at river start, pot, effective stack, river bet tree, rake.
- Algorithm: DCFR on a single street; hand strengths precomputed once per board with the evaluator and sorted, so terminal showdown values are O(n) per node with prefix sums.
- Stop at exploitability ≤ 0.3% pot or 1,000 iterations; target < 100 ms native (spike: postflop-solver < 0.1 s).
- Output: same node layout as §7.5, in memory.
- `SubgameSolver` trait so a turn solver (rejected for now) can be added later without touching callers.
- River ranges come from propagating root ranges through the stored flop and turn strategies along the actual line.
- **As built (M4):** `taful-solver::river`. The tree follows postflop-solver's sizing rules (pot-relative bets, raise multiples, add/force all-in thresholds, merging) from the river sizes stored in the file header (`postflop::TreeSpec`, TOML). Vector DCFR (α 1.5, β 0.5, γ 3) over each player's live combos; showdowns in O(n) with hands sorted by strength and per-card blocker sums; optional rake. Output: average strategy and per-action EVs per hand at every node. Hooked into full-hand mode in M5.

### 7.8 Best response (D8)

- `taful-solver::best_response(tree, locked_strategy) -> per-combo EVs` for river subtrees (on demand). Flop/turn best-response EVs per profile are precomputed by the build tool (D8 amendment). Partial locks are not supported.
- **As built (M4):** `river::best_response(spot, solution, responder, opp_strategy)`; the solver's exploitability uses the same evaluation. Preflop best responses per profile are built with the chart (§9, #25).
- **As built (#27), flop and turn:** after each solve, while the tree is in memory, the build tool locks the profile's transform of the solved strategy at every bot node (§9) and walks the turn-truncated tree once per profile and side, with hero best-responding; terminal and river values come from `postflop-solver`'s own evaluation, and isomorphic turns are folded back as the solver does. EVs use the solver's convention (a fold is 0). Two tests check it: with a neutral profile and hero playing the reference, the pass reproduces the solver's EVs (max 0.002 chips); against the calling station on a river, it matches `river::best_response_detail` (max 0.001 chips). Cost, measured in the cloud (4 vCPU, `btn-sb-3bp` AcKdQh, large tree): 340 iterations in 1,286 s, best responses 16–18 s per profile (about 5% of the solve for all four, parallel like the solve), peak memory 4.9 GB against a 4.6 GB estimate (no extra tree memory), file 14.7 MB. `river::best_response_detail` gives per-node, per-action EVs for the app's on-demand rivers; `river::profile_strategy` applies the same transform to an in-app river solve.

---

## 8. Grading (D3)

```rust
pub enum Grade { Best, Correct, Inaccuracy, Mistake, Blunder }
pub struct Thresholds { pub version: u32, pub best_min_freq: f32, pub abs_bb: [f64; 3], pub rel_pot_pct: [f64; 3] }
pub fn grade(ev_loss_bb: f64, pot_bb: f64, chosen_freq: f32, tolerance_bb: f64, t: &Thresholds) -> Grade
```

- `ev_loss = max_a EV(combo, a) − EV(combo, chosen)`, from the reference node for hero's exact combo.
- `Best` if `chosen_freq ≥ 0.10` or `ev_loss ≤ tolerance_bb`, where `tolerance_bb = exploitability_pct × pot` of that spot.
- For a hand the reference does not bring to the decision (reach < 0.001), `chosen_freq` is passed as 0: only EV loss counts (D39).
- Otherwise each scale yields a grade and the **worse** one wins. Defaults: abs `[0.1, 0.5, 2.0]` bb, rel `[2, 5, 15]` % of pot before the decision.
- Thresholds load from `config/grading.toml`; changing them never requires a code change. `version` is bumped with any change and stored with each graded decision (the "thresholds version" in §14.2).
- Property tests: monotone in `ev_loss`; never stricter than `tolerance_bb`; `Best` whenever the chosen action has ≥ 10% frequency.
- Every graded decision is persisted with the full context (§14) so a later threshold change can regrade history.
- **Explanation payload:** action frequencies at the node (for hero's combo and for the whole range), EV per action for hero's combo, range-level stats (equity, EV, nut advantage) and, vs profiled bots, the GTO vs exploitative line and their EV gap (D8).

---

## 9. Bots (D8)

- `Bot` trait: `act(state, rng) -> Action`.
- `ReferenceBot`: samples the reference strategy at the node for its actual combo (seeded). First slice.
- `ProfiledBot` (right after): a `Profile` TOML (`content/bots/*.toml`) of deviation parameters, applied as a transform over the reference strategy, then renormalized:

```toml
id = "calling-station"
[preflop]   vpip_mult = 1.8  pfr_mult = 1.3  threebet_mult = 0.4
[postflop]  fold_to_cbet = -0.25  fold_to_raise = -0.20  bluff_value_shift = -0.3  aggression = -0.4
[sizing]    prefer = "small"
```

- Grading vs a profiled bot uses best-response EVs against that profile (§7.8). Profiles are deterministic under a seed.
- **As built (#25, preflop spot mode):**
  - **Profiles:** `content/bots/{nit,calling-station,maniac,tag}.toml`, type `taful_core::profile::Profile`; content checks parse and validate them (multipliers in (0, 10], postflop shifts in −1..=1, id = file name, `bot-profile-<id>` and `-about` messages in both locales). The id `reference` is reserved for the reference bot. Postflop and sizing fields drive the postflop transform (#27, below).
  - **Preflop transform** (`Profile::preflop_strategy`), a pure function of one node: the node's actions, the reference strategy and EVs per class and the reference range at the node. (1) The non-fold share of the range is scaled by `pfr_mult` at an unopened node (no limps in the tree, so opening is the only way in; a station's limps become loose opens) and by `vpip_mult` facing a raise; widening adds the folding part of the next-best hands first (reference EV of the best non-fold action over folding), narrowing drops the worst continuing hands first. (2) Facing a raise, the re-raise share (3-bet, squeeze, 4-bet and up) is scaled by `threebet_mult` within the continuing hands, moving call ↔ raise by reference EV of raising over calling. (3) Rows are renormalized. Only the boundary hand of each shift gets a new mix; the reference's own mixing is kept elsewhere. No RNG: `ProfiledBot` samples it with the hand's seeded RNG, and the build tool and the app compute the same strategy from the same chart data (a test compares them on every node).
  - **Best responses (D12):** the preflop manifest lists the profiles (`[profiles]`, not part of the reference chart's hash, so the reference chart and the postflop ranges built from it do not move). After the solve, the build tool locks each profile at every node of every other seat (chart data for nodes in the chart, the solver's for pruned ones) and runs one best-response pass per seat, which takes about a second per profile. Output: `library/v1/<config key>/preflop-<id>.tafl`, same container and the same nodes as the reference chart, with the profile's strategy as the strategy rows, each actor's best-response EVs against the profile at every other seat as the EV rows, `line = "profile:<id>"` and a hash over the manifest and every profile file. The responder's own reach follows the reference (it only enters the multiway renormalization). About 1.3–1.9 MB per profile, embedded in the app.
  - **Grading against a profile:** EV loss on hero's best-response EVs against the profile; only EV counts (the 10% frequency rule is for the mixing reference, a best response does not mix), with the spot's solver tolerance. The payload keeps the reference frequencies and adds `VsProfile`: reference EVs, the GTO line (the reference's most frequent action for the hand, ties by EV), the exploitative line (best EV against the profile) and their EV gap against the profile.
  - **Spot mode:** opponent picker in the controls panel (reference by default) for preflop and postflop spots. Decisions against a profile are stored, reviewed and counted in leaks under that profile (§13, #26).
- **As built (#27, postflop spot mode):**
  - **Postflop transform** (`Profile::postflop_strategy`), node-local over the reference strategy, combos as rows, strength = the reference EV of the combo at the node: (1) facing a bet `fold_to_cbet`, facing a raise `fold_to_raise` moves the fold share (> 0 folds more; widening folds the weakest continuing combos first; with `fold_by_size`, a negative shift fades out past a pot-sized bet, D34); (2) `aggression` moves checks/calls to bets/raises within the continuing share (> 0 bets more); (3) `bluff_value_shift` keeps the aggressive share and moves it toward the strongest combos (> 0, value-heavier) or the weakest (< 0, bluffier); (4) `sizing.prefer` moves half (`SIZING_SHARE`) of the other bet sizes to the smallest or largest size (all-in excluded); (5) rows renormalized. Each shift moves at most |value| of the mass it acts on. Deterministic, no RNG.
  - **Library:** the postflop manifest lists the profiles (`[profiles]`, as preflop); unlike preflop they are part of the postflop file's hash. Flop and turn store the profile's strategy and hero's best-response EVs (§7.5 v3, §7.8). Pruning (#45) keeps a node when the reference **or any listed profile** reaches it above `prune_reach_pct`: before the export decides, one reach-only pass per profile and side measures the combo pairs that reach each flop and turn node with the bot playing the profile and hero the reference (what the app deals from), as a share of the profile's own mass at the root (since #48 the bot starts from its own range, so the roots differ). So a line a profile takes far more often than the reference (a maniac's raises) is kept with the profile's data. Live rows follow the same reach: the profile's strategy rows use the bot's reach under the profile, the reference and best-response rows the actor's reference reach. Without profiles the output is unchanged; with the four shipped profiles the fixture's files grow about 4–5%.
  - **App:** a postflop spot against a profile fixes hero's side up front, the bot's range along the line follows the profile's stored strategy, and the grade uses hero's best-response EVs from the file (flop, turn) or, on the river, the in-app solve with the profile locked on the bot's nodes and `best_response_detail` for hero. Grading and payload as preflop (`VsProfile`, only EV counts). Reviews and leaks against a profile deal postflop spots against it (§13). A library without the profile's data deals a reference spot with a message (`table-profile-fallback`); a review or leak against the profile waits on such a library.
  - **Simplifications:** the bot's flop range is the profile's own preflop range along the line (D15, #48); with `solve.profile_seed` the solve holds every combo of it, otherwise only the reference's combos; the transform runs on the reference solution, so the bot does not re-optimize. The build's turn EVs assume the profile's transform of the full-tree river strategy, while the app re-solves the river on the reach it has reached (the bot's range already follows the profile) and transforms that, so turn and river grades see slightly different river opponents; the river's GTO line and reference EVs also come from that re-solve. The transform breaks near-ties by row index, so mirrored turns reuse the representative's profile data although boundary combos may not be exactly symmetric. Full-hand mode against profiles is #28 (§10.2).

---

## 10. Simulator (D4)

One `HandDriver` over the engine; the two modes are configurations of it.

### 10.1 Spot mode

- Input: a `SpotTemplate` (config, line, postflop history, board family, hero seat) + seed.
- The driver instantiates a board from the family and hero's combo from hero's range at that node (weighted by reach, so drills see realistic hands, after drawing how hard the question should be, D35), renders the table state, takes one hero decision, grades it, shows the explanation.
- Sources of spots: lesson drills, the review queue, "train this configuration" menus, and drills from mistakes.

### 10.2 Full-hand mode

- Hero picks a seat (or "random"); villains are bots (§9).
- Preflop: every hero decision is graded against the preflop charts.
- If the preflop line reaches a library configuration, the flop is dealt per §7.4 and play continues street by street; turn nodes come from the library, rivers from the river solver.
- Hero's sizing buttons are exactly the sizes in the tree (D4).
- If the line leaves the library (unsolved configuration, multiway pot, pruned node, uncached file offline), the hand ends with a message; the line is logged to `solve_candidates` (§14) for future builds.
- End of hand: review screen with every decision's grade, EV loss and explanation, plus the hand's total EV loss; each decision graded below `Correct` becomes a review item (D6).
- **As built (M5):** `taful-app::hand::FullHand` drives the engine; `taful-app::walk::Walk` follows the library tree with both players' reach in real-card space and, where the library ends at the close of the turn, cuts the river subgame (pot, effective stack, reach, the file's river sizes) and solves it in the app (release: spec §7.7 defaults, ~0.1–0.4 s; debug builds use a coarse solve). The flop is drawn from the configuration's solved flops by real frequency, with a random suit relabeling that avoids every dealt hole card. Turn and river cards come from the engine's seeded deck. Both players' actual hands are pinned with a tiny weight in the river ranges so a hand played off the strategy keeps data. A hand ends with `LeftLibrary` and a reason (`unsolved` line, `no-library`, `off-tree` action/card/pruned node, `not-in-range` hand); `unsolved` and `off-tree` lines are counted in `solve_candidates`. Each hand is stored with a replay (holes, board, history) that rebuilds every table state. Since #148 (D36) the table deals through `FullHand::deal`, which previews deals and picks one worth playing; `FullHand::at_table` still deals any seed as it comes. A hand left before its end is stored as `unfinished` with its graded decisions.
- **As built (#28, one profile for the whole table):** the table screen's opponent picker also sets full-hand mode's table profile (reference by default; a change during a hand applies from the next hand). `FullHand::against` deals the same cards under a seed for every profile; every bot seat plays the profile: preflop it samples `ProfiledBot` (the app's transform of the chart, the strategy the build locked for the best responses), postflop the library's profile strategy for its hand on the flop and turn and the locked river strategy on the river (`Walk::actor_strategy`). Every hero decision is graded on hero's best-response EVs against the profile (preflop from the profile's best-response chart, flop/turn from the file, river from the in-app solve) and filed under the profile (§13, #26). A library without the profile's data plays postflop against the reference (graded and filed so) and says so (`table-hand-profile-fallback`). `hands.bot_ids` holds one entry per seat (`hero`, `reference` or a profile id; older hands hold `["reference"]`); decisions graded against a profile store the `VsProfile` payload in `ev_per_action.vs`. The hand review tags each bot seat with its profile and shows the exploitative explanation. The bot's flop range was the reference range along the line, so a profiled bot holding a hand outside it (about a third of the station's and the maniac's flops on the fixture) ended the hand with `bot-off-range`. Since #48 (D15) the bot starts from the profile's own range, and with a seeded build (the fixture) no station or maniac hand leaves the range; `bot-off-range` remains for files built without a seed. Mixed tables (one profile per seat) are the next step and start by measuring the on-demand preflop best response (D8 amendment).
- **As built (#29, mixed tables):**
  - **Latency, measured first** (`library-build preflop-mixed-bench`, release, the cloud's 4 vCPU, what the app runs): building the app's tree once 0.10 s plus decoding the unpruned chart; one on-demand best response (lock every other seat's profile on all 4,615 nodes, one profiled walk for hero's seat) median **0.157 s**, p90 0.167 s, max 0.205 s over 24 combinations (4 tables × 6 hero seats, including the #29 demo table nit, nit, maniac, TAG, TAG). It runs inside hero's action, already off the UI thread (background executor, M6), at most once per table: well inside a hand step. Without rayon (a single-threaded target) expect roughly ×4.
  - **What ships:** next to `preflop.tafl` the build writes `preflop-full.tafl` (the reference chart with every node of the tree, 4,615 against 2,359, 3.5 MB; header `line = "unpruned"`, the reference manifest hash) and `preflop-equity.bin` (the 169×169 equity table the tree was built on, 114 KB); the app embeds both plus the manifest. The tree, the class tables and the DCFR/best-response walk moved from `tools/library-build` to `taful_solver::preflop_game` so the app builds the same tree (`TableGame`); rayon is behind a `parallel` feature (on in the build tool and the desktop app, off for WASM).
  - **One definition of a locked profile:** the profile's transform of the *published* reference data, the chart's rows where the chart has the node and the unpruned chart's below its pruning, with the best responder's reach on the published rows too (`Decision::reference`). The build locks the shipped best-response charts this way and the app its mixed tables, so a table where every bot plays one profile reproduces that profile's chart to the EV quantization (tested in both crates). Before #29 the build locked pruned nodes on the solver's unquantized data; the shipped profile charts were rebuilt (the reference chart is byte-identical).
  - **Seats:** full-hand mode's picker gets "same for all" (the #28 table profile) and "per seat": one chip per bot seat, counted from hero's left, cycling reference → each profile. `FullHand::at_table(.., bots)` takes the bots clockwise from hero's left (hero's seat is random per hand); the deal under a seed is the same for every table. Each bot samples its own seat's profile preflop; postflop the remaining bot plays its own profile from the library (a reference-only library falls back as in #28).
  - **Grading and the table key:** a preflop decision is graded and filed against the opponents still in the hand at the node, the only seats its best response depends on (folded seats never act again; their card removal cancels out in the per-hand EVs). If they all play one profile (or the reference) the decision is graded on that profile's shipped chart and filed under its id, exactly like a single-profile table. Otherwise the opponent is the **table key** `table:<POS>=<id>,…`: the live opponents in seat order from the button, `reference` for a reference bot (e.g. `table:BTN=maniac,SB=nit,BB=nit,HJ=tag,CO=tag` for UTG's open at the demo table). Its best response comes from `TableGame`: in a hand, one walk for the hand's whole table (the same EVs at the node as the key's own table, and every decision of the hand reads it); in a review or drill, the key's table with the other seats on the reference, computed with the deal (background) so the answer does not wait. Results are cached (32 tables). A mixed table checks that the tree can be built before the hand is dealt. The key names positions, not seats, so a review item rebuilds the same table, and a leak drill against it deals only nodes where exactly those opponents are left. Postflop decisions are against the remaining bot's profile.
  - **Review:** hands store one id per seat (#28). The hand review shows each seat's profile on the felt and says when the table was mixed; explanations name the table (`bot-table`).

### 10.3 Optional live coach (wave 2)

A setting that shows the grade immediately after each decision in full-hand mode instead of at the end.

---

## 11. Mental-math trainer

Exercise types for the first slice, each a generator in `taful-core::calc` (seeded) plus an exact solver:

| Exercise | Prompt | Shortcut shown | Exact answer |
|---|---|---|---|
| Outs | hole cards + board + villain's hand (shown, so the exact count is well defined) | count by draw type, discount for dirty outs (drop draw cards that pair the board) | enumeration of next cards that put hero ahead |
| Rule of 2 and 4 | outs + street | `outs × 2` / `outs × 4` (with the >8-outs correction) | exact hit probability |
| Pot odds | pot, bet | `bet / (pot + 2·bet)` | same, exact |
| MDF | bet size as % pot | `pot / (pot + bet)` | same |
| Alpha | bluff size | `bet / (pot + bet)` | same |
| SPR | stacks + pot | `stack / pot` | same |
| Equity vs range | hand, board, villain range | heuristic bands | exact enumeration |

- Answers are numeric with a tolerance per exercise (e.g. ±2 percentage points for equity).
- Timed: a per-exercise target time from config. Rating: wrong → Again; right but over target → Hard; right within target → Good; right within half the target → Easy.
- Every attempt is stored; calc items share the FSRS queue (D6).

---

## 12. Lessons and content (D5)

### 12.1 Files

```
content/lessons/en-US/pot-odds-101.md
content/lessons/pt-BR/pot-odds-101.md
```

```markdown
+++
id = "pot-odds-101"
version = 3
title = "Pot odds"
prerequisites = ["outs-101"]
tags = ["math", "postflop"]
glossary = ["pot-odds", "equity"]
unlock = { quiz = "pot-odds-101-quiz" }      # or { drill = "<spot-template-id>", min_grade = "correct", count = 5 }
+++

Facing a half-pot bet you need {{ calc: pot_odds(pot=100, bet=50) | pct(1) }} equity to call.
```

- Source in en-US; pt-BR translations are AI-drafted like the source. Both locales share id, version and the exact set of placeholders.
- `content/catalog.toml` (D23) lists the levels (Primeiros passos → Pró) and themes in display order, and every lesson with its level and theme, in Jornada order (level by level). The lessons screen regroups the same lessons by level or by theme ("Ver por"). The first ~40 lessons go up to intermediate cash 6-max 100bb.
- Quizzes are TOML: multiple choice, numeric (with tolerance), range-painting (wave 2) and spot questions (a `SpotTemplate` id). Numeric answers are placeholders too. A quiz has a `pass` share (default 0.8); passing it marks the lesson done and unlocks lessons whose prerequisites are all done.
- Glossary terms are linked inline as `[text](term:<id>)` and must be listed in the lesson's `glossary`; strings are `glossary-<id>` and `glossary-<id>-def`. Level names are `level-<id>` with a one-liner `level-<id>-about`; theme names are `theme-<id>` (D23).
- **As built (M6):** 40 lessons in five tracks: foundations (4), poker math (10), preflop (9), postflop (12), game plan (5). Every lesson unlocks through a quiz (choice and numeric questions, `pass` 0.75); drill unlocks stay available in the format. Preflop lessons quote the embedded reference chart (open, defend and 3-bet frequencies), so a chart rebuild should be followed by a read of those lines. Choice answers are spread over the positions because the app shows choices in file order.
- **As built (#85, D23):** the five tracks became a catalog: Fundamentos 10, Iniciante 14, Intermediário 16; Primeiros passos, Avançado and Pró are empty ("em breve"). Themes: the basics 3, math 10, preflop 9, postflop 13, reading the game 3, mind and bankroll 2 (`content/catalog.toml`). Lock state is still per lesson (prerequisites) until unlock modes (D24) land.

### 12.2 Expression language

- Syntax: `{{ calc: fn(arg=value, …) | formatter(args) }}`, plus `{{ spot: <id>.freq("BTN", "bet33") }}` for reference-strategy citations.
- Only whitelisted pure functions from `taful-core` (calc, equity, combinatorics, chart lookups). M2 list: `pot_odds`, `mdf`, `alpha`, `spr`, `geometric_bet` (#127), `bankroll_needed` (#133), `call_ev`, `hit_probability`, `rule_of_2_and_4`, `outs`, `equity_vs_hand`, `equity_vs_range`, `combos`, `choose`, `cards`, and the arithmetic helpers `add`, `mul`, `div`, `min`. `{{ spot: … }}` is a render error until the postflop library exists (M4). No variables, loops or user code. Parsed with a small hand-written parser; unknown function or bad argument = render error.
- Formatters: `pct(d)`, `bb(d)`, `ratio`, `int`, `cards`. Localized number formatting (pt-BR uses comma decimals).

### 12.3 Checks (CI and app)

`tools/content-check` fails the build when:

1. Any placeholder errors in any locale.
2. A rendered value differs from the pinned snapshot in `content/lessons/.snapshots/<id>.toml` or `content/quizzes/.snapshots/<id>.toml` (drift; a missing or stale snapshot fails too). Snapshots are updated explicitly with `content-check --bless`.
3. Locales disagree on id, version or placeholder set.
4. The catalog has a lesson without a known level or theme, a cycle, a missing prerequisite, a prerequisite in a higher level or later in the Jornada, or a lesson with no unlock.
5. A glossary term is undefined in `i18n/*/glossary.ftl`.
6. A solver spot in a lesson (D33) names an unknown configuration or profile, or its cards or line cannot happen by the rules, or it differs between locales. What only the postflop library knows is checked by `tools/lesson-spots`.

### 12.4 Versioning

- Progress is keyed by `(lesson id, version)`. A text-only edit keeps the version; a change to the quiz/drill bumps it. Review items keep pointing at the version they were created from until their next review, then move to the current one.

---

## 13. Spaced repetition (D6)

- `fsrs` crate, default parameters at start, desired retention 0.9 (setting).
- Grade → rating: best → Easy, correct → Good, inaccuracy → Hard, mistake/blunder → Again. Calc ratings per §11. Quiz: right → Good, wrong → Again.
- **Intervals (M2):** Again is due again in 10 minutes (same session); Hard/Good/Easy use the FSRS interval rounded to whole days, at least 1. A first-ever Again is not counted as a lapse.
- **Calc items** are created on a rating of Hard or worse and reviewed on every later attempt of the same exercise kind and band. **Quiz items** are created on a wrong answer; a right answer only reviews an existing item. A quiz item whose question disappeared from the current quiz version is retired.
- **Item kinds:** `spot_template`, `calc_exercise` (exercise type + parameter band), `lesson_quiz`. One queue, one daily session that mixes kinds.
- **What a spot review asks (D35):** the hand class of the latest mistake in play on the template or a neighbour, whichever is a close choice, else (preflop) the close hand of the line most like it. In play, a right answer reviews an existing item only when it is due and the hand was a close choice.
- **Creation:** a graded decision below `Correct` creates or updates the item for its spot template (dedup by template key: config + line + history + texture class + hero position + opponent profile, #26). Full-hand mode feeds items per decision (D6).
- **Leak detection:** aggregate EV loss per (configuration, street, node type, texture class, opponent profile) over a rolling window; the top leaks are shown on the home screen with a "drill this" action that creates a focused session from that bucket.
- **As built (M5):** (v1, superseded by v2 in #26 below) template key `v1|<config key, 16 hex>|<preflop or configuration id>|<preflop line, or postflop history with streets joined by '/'>|<texture class id or ->|<hero position>` (`taful-app::template`). Node types: the preflop spot kinds, and postflop `unopened` / `vs-bet` / `vs-raise`. A decision below `Correct` creates or updates its template's item; a decision on a template that already has an item reviews it (narrowed by D35). A review deals a fresh spot of the template (same line and history, a new flop of the same family, new hands); river templates solve the river in the app. Leaks: the last 500 decisions with a context, buckets with at least 2 mistakes in at least 10 decisions (`LEAK_MIN_MISTAKES`, `LEAK_MIN_DECISIONS`; #149, one costly mistake is an accident, not a leak), top 3 by total EV loss. Spot-mode answers count for leaks and reviews as well as full hands.
- **As built (#26), opponent profiles:** template key v2 appends the opponent: `v2|…|<hero position>|<reference or profile id>`, so the same mistake against a nit and against the reference are two items. A review deals the template against its own opponent and grades on that opponent's best responses; a decision whose grading opponent differs from its context, or a review answered against another opponent, is refused. Leak buckets gain the opponent as a dimension (`decisions.opponent`); the home screen and the review header name a profile ("vs Nit"; nothing for the reference), and "drill this" deals against it. An item for a profile the build no longer ships is retired (template gone) and its buckets are left out of the leaks. Postflop templates against profiles deal against them since #27. Store migration 0003 rewrote every `v1|` spot-template key (review items, decision template and node keys) as a `|reference` v2 key, set `opponent = 'reference'` on old decisions with a context, and bumped `updated_at` on rewritten rows (D9). Full hands are against the reference until seats carry profiles (#28).
- The full review log is stored; parameter re-optimization runs locally on demand once there are ≥ 1,000 reviews (`fsrs` optimizer).
- **As built (#21):** settings show the review count and an optimize action, unavailable below 1,000 logged reviews. The log becomes FSRS training items per review item (one per review after the first, whole days between reviews, rounded down) and `fsrs::compute_parameters` fits them on the background executor. The fitted parameters are the `srs.parameters` setting (JSON array), so backups carry them; every scheduler is built from retention + parameters, and stored parameters FSRS rejects fall back to the defaults. A review whose logged elapsed days are 0 starts a new history (an item revived after a soft delete starts over). When FSRS finds nothing to fit (it would return its defaults) the optimizer reports it and the defaults stay. A database import drops a fit that is still running. "Reset to defaults" clears the setting (`taful-app::optimizer`).

---

## 14. Persistence (`taful-store`, D9)

### 14.1 Rules

- One SQLite file in the user data dir. WAL mode.
- **Every table:** `id TEXT PRIMARY KEY` (ULID), `created_at`, `updated_at`, `deleted_at` (nullable; soft delete). A schema test fails the build if any table violates this (D9).
- Migrations are forward-only, numbered, embedded in the binary, applied at startup inside a transaction after an automatic pre-migration backup.

### 14.2 Tables (first slice)

| Table | Holds |
|---|---|
| `settings` | key/value JSON (locale, desired retention, backup folder, active layout/theme, library base URL). |
| `lesson_progress` | lesson id, version, state (locked/available/done), best quiz score. |
| `quiz_attempts` | quiz id, version, answers, score, duration. |
| `calc_attempts` | exercise type, parameter band, params (JSON), answer, correct value, duration, rating. |
| `hands` | mode, `GameConfig` key + TOML, seed, hero seat, bot ids, library format version, ended reason, total EV loss. |
| `decisions` | hand id (nullable for spot mode), node key, hero combo, chosen action, EV per action, frequencies, pot, EV loss, grade, thresholds version, context (template key, spot, street, node type, texture, step, opponent). |
| `review_items` | kind, template key / exercise key, FSRS memory state, due, last review. |
| `review_log` | item id, reviewed at, rating, elapsed days, source (decision/attempt id). |
| `layouts` | name, schema version, JSON. Built-ins are not stored; only user copies. |
| `themes` | name, schema version, JSON. |
| `solve_candidates` | config key, line, history, count, last seen. |

### 14.3 Backups

- Every 24 h of app use and on exit (at most once per hour), a snapshot via SQLite's backup API to the user-chosen folder, named `taful-YYYYMMDD-HHMMSS.sqlite`. Keep the last 7 daily + 4 weekly. Manual export/import from settings; import validates the schema version and runs migrations. A same-second snapshot replaces the earlier one; an import first takes a safety snapshot of the current data (M2).
- Secrets (Claude API key, wave 3) live in Windows Credential Manager, never in the DB or backups.

---

## 15. UI (`apps/desktop`)

### 15.1 Screens (first slice)

1. **Home:** due reviews, top leaks, continue lesson, quick actions.
2. **Lessons:** the catalog by level (Jornada, default) or by theme, with lock state (D23).
3. **Lesson reader:** rendered Markdown, glossary tooltips, quiz at the end.
4. **Table:** spot and full-hand modes; action buttons; sizing buttons from the tree; explanation panel.
5. **Hand review:** decision list with grades; replay controls (step through the seed).
6. **Calc trainer:** exercise picker, timed prompt, result with shortcut vs exact.
7. **Review session:** the FSRS queue, mixing kinds.
8. **Settings:** locale, layout preset, theme, backups, library source and prefetch packs, grading thresholds (read-only view).

**As built (polish pass, #56):** the nav groups screens under Learn (Lessons = the skill tree), Practice (Table, Mental math, Reviews) and Analyze (Hand review), with Settings pinned at the bottom; the lesson reader has no nav item of its own (it highlights Lessons and links back to it). Reading screens use a centered column of at most 960 px with a one-line subtitle under the title. Home leads with a "pick up where you left off" card; the tree shows per-track progress, highlights the next lesson and collapses fully locked tracks to one line; the table controls are labeled rows (Mode as a segmented control, Spot, Opponent) with Edit layout on the right.

**As built (guided tour, #58):** the first visit to each screen opens a short tour of coach marks (`apps/desktop/src/tour.rs`): a card beside or under an accent ring around the part it explains, with Next, Skip and Escape. Each screen's main parts paint an invisible anchor that records its laid-out bounds; a step whose anchor is missing falls back to a centered card. Finished or skipped screens are kept in the `tour.seen` setting; the "? Tour" pill next to each screen title replays it, and Settings resets all tours. `TAFUL_TOUR=0` turns tours off (screenshots, CI).

### 15.2 Table rendering

As in spike §9.1: oval rail + felt, seats on an ellipse, avatars, stacks, positions, dealer button, chips, pot, 4-color deck, card backs. Animations: dealing, chips to pot, pot to winner (GPUI animation, 150–300 ms, can be disabled).

**As built (#59):** `apps/desktop/src/motion.rs`. Screens fade in on navigation (180 ms) and each tour step fades in; on the felt, hole and board cards drop into place as they are dealt, a bet slides from the seat toward the pot whenever its amount changes, the pot label fades on every new amount, and at the end of a full hand each winner's take slides from the pot to the seat (260 ms, ease-out). An animation replays when its element id changes (a new card, bet or screen visit), so nothing needs extra state. Setting `ui.animations`: `on` (default), `reduced` (fades only, nothing moves) or `off`, in Settings. Setting `ui.animation_speed` (General tab, below it): `slow` (×1.6), `normal` (default), `fast` (×0.6) or `very_fast` (×0.3) multiplies every animation's duration and the table replay's pauses (#53), so it still paces the replay with animations off.

**Performance (M6):** nothing that can solve a river runs on the UI thread. The table screen deals postflop spots, drills and full hands, and plays every full-hand step (bots, library file loads, the river solve), on GPUI's background executor; the screen shows a busy line and ignores clicks until the result lands, and a result from an older deal is dropped. The review session deals spot templates the same way (`App::next_review_step` → `TemplateDeal::run` off-thread → `App::finish_review_deal`). The types that cross threads are checked `Send` by a test. Preflop spots and grading stay synchronous (table lookups).

### 15.3 Layout model (D7)

```json
{ "schema": 1, "grid": { "cols": 48, "rows": 27 },
  "panels": [ { "id": "explanation", "x": 33, "y": 2, "w": 14, "h": 18, "visible": true },
              { "id": "actions",     "x": 14, "y": 22, "w": 20, "h": 4 } ] }
```

- Positions in grid cells over a resolution-independent grid; the table area scales to fit the remaining space.
- Built-in presets in `content/layouts/`; user copies in `layouts`. Save / load / reset in the first slice.
- Schema is versioned; each version bump ships a migration function (panels added later get default positions).
- **Edit mode (right after the first slice):** drag by header, free follow, dashed landing preview, snap to grid on release, Alt drops without snap, dot grid painted in one canvas pass and shown only in edit mode (behavior approved in spike §9.1).
- **As built (edit mode, #22):** `taful-app::layout_edit::LayoutEditor` checks every move and resize against the load-time rules and refuses a drop with a reason (`Refusal`: overlaps panel X, leaves the grid, empty). Moves snap the top-left corner to whole cells on release; Alt keeps the drop point, rounded to 1/8 cell. Resizes snap to whole cells. Schema 2: panel `x`/`y` are numbers (multiples of 1/8 cell), sizes stay whole cells; schema 1 files read unchanged. `App::edit_layout` starts from the active layout; `App::save_edited_layout` re-parses the draft through `Layout::from_json` (same migration as a saved copy), stores it as a new user copy and makes it active; cancel restores the layout from before editing and stores nothing. Desktop: "Edit layout" chip in the controls panel, an edit bar (hint or refusal, Cancel, Save as a copy) above the grid, a drag header and a corner resize handle on each visible panel, panel content covered while editing (it still scrolls) and starting under the header, the dot grid painted in one canvas pass, and a dashed landing outline (accent, or the mistake grade color when refused). `TAFUL_LAYOUT_EDIT=1` opens edit mode for screenshots. A panel whose content does not fit its cells with the header on top stretches its rows while editing (`RowMap`, #149); the saved layout is still cells, and drags map pixels back through the same rows.
- **As built (Cockpit, #73, D32):** schema 3 adds `set` to a layout: `classic` (the four panels below; the default when the field is absent, so older files read unchanged) or `cockpit` (`table`, `line`, `evaluation`, `range`, all required). Each set has its own presets (`PanelSet::builtins`), saved copies (the `layouts` table, told apart by the stored `set`) and active setting (`layout`, `layout.cockpit`); `App`'s layout calls take the set. `LayoutEditor::set_minimum` gives a panel a smallest size in cells; a resize may go under it while editing, and a draft with such a panel (`LayoutEditor::too_small`) is not saved (`Refusal::TooSmall`).
- **As built (M6):** `taful-app::layout`. Panels: `controls` (mode and spot pickers), `table`, `actions` (hero's buttons, then next spot / new hand / review hand) and `explanation` (grade, EV table, hand log). Only `explanation` may be hidden. Rules checked on load: known and unique ids, inside the 48 × 27 grid, non-empty, visible panels do not overlap. A file missing a panel gets the default preset's position (the migration hook). Presets: `default` (panel on the right), `panel-left`, `wide-panel`. The table screen takes the space the shell leaves, uses the largest square cell that fits (at least 14 px), and scales the felt to its panel (0.7–1.8×). Settings: pick a preset or a saved copy, save a copy of the active layout (`layouts` table), delete a copy, back to default; the choice is the `layout` setting (`builtin:<id>` or `user:<ulid>`), and an unknown or broken choice falls back to the default preset.

### 15.4 Themes (D7)

- A theme is a JSON token file (`content/themes/default.json`): felt, rail, chip colors, accents, text, suit colors (4), card face/back, grade colors, spacing and radii.
- Default: petrol-teal felt, amber/gold accents, cream type, **no red anywhere**; hearts burnt orange, diamonds gold (as in the spike's `theme.rs`). Grade colors also avoid red (blunder = deep amber/violet, chosen in M6 with a contrast check).
- A test scans `apps/desktop/src` and fails on color literals (`rgb(`, `rgba(`, `hsla(`, hex) outside the theme module.
- WCAG AA contrast is checked for text tokens over their backgrounds in the same test.
- In-app theme editor comes right after the first slice, on the same token model.
- **As built (#23):** settings → Appearance → "Duplicate to edit" copies the active theme into a user theme (`themes` table, setting `theme` = `user:<id>`) and opens the editor: every color token (hex entry or hue/saturation/lightness steps) and every spacing, radius and text size, with a table preview. Each edit repaints the whole app; `Theme::warnings` runs live and saving with warnings is allowed. Rename, duplicate and delete; a deleted or broken active theme falls back to `default`.
- **As built (M6):** token schema 2 adds `grade_best`, `grade_correct`, `grade_inaccuracy`, `grade_mistake`, `grade_blunder`; a schema 1 file gets them from the default theme. Default grades: best teal `#46c9a6`, correct green `#9fcd6a`, inaccuracy yellow `#e8cf5a`, mistake amber `#ee8a42`, blunder violet `#b994f2`. Tests: every grade color meets AA (4.5:1) on background, surface and surface_raised, no grade color is red, and any two grade colors are at least 60 apart in RGB. Built-in themes: `default` (petrol), `midnight` (deep blue felt) and `daylight` (light); each passes the same contrast and no-red tests. The choice is the `theme` setting; switching repaints at once.

### 15.5 i18n

- Fluent `.ftl` files per locale; every user-facing string goes through it. pt-BR is the default and the only shipped locale in the first slice; en-US exists for development and as the source.
- A test fails if a key exists in en-US but not in pt-BR.

---

## 16. Later features (interface-level)

| Feature | Wave | Hooks already in the first slice |
|---|---|---|
| Profiled bots | right after | `Bot` trait, best-response EVs in the build tool, profile TOML. |
| Layout editor, theme editor | right after | JSON layout/token models. |
| Range trainer, texture drills | 2 | `Range` grid, texture classes from §7.2. |
| Hand history import (PokerStars, GG) + live logger | 2 | `hands`/`decisions` tables; import maps to engine actions; graded where the line hits the library. |
| Glossary tooltips everywhere | 2 | glossary in Fluent (first slice uses it in lessons). |
| AI coach | 3 | Prompt built from the explanation payload (§8); answers must cite it. Key in Credential Manager. |
| Other formats (HU, 9-max, short/deep, rake) | 3 | `GameConfig` keys in the library; new build manifests. |
| MTT / SNG | 3 | `EquityModel::Icm`, `TournamentSpec`, push/fold generator. |
| Bankroll, variance, risk of ruin | 3 | `taful-core` math module. |
| Mental game, gamification, HUD literacy | 3 | `settings` + new tables under the same schema rules. |
| Web / Android | later | UI-free crates; `LibrarySource::Http`; sync API per D9; host `taful.filx.app` (D10). |

---

## 17. Testing and CI

- **taful-core:** exhaustive 7-card category counts (release mode; `#[ignore]` in debug), cross-check vs naive evaluator, pinned exact equities (AA vs KK 82.64%, etc.), engine property tests (chip conservation, legal-action invariants, side-pot correctness, replay determinism), grading property tests, calc solvers vs brute force.
- **taful-solver:** format round-trip (write → read → identical within quantization error), river solver exploitability bound on fixed spots, golden files for a tiny tree.
- **tools/library-build:** river solver vs `postflop-solver` agreement (not in default CI; run on the build machine).
- **taful-content:** `content-check` over the whole `content/` tree.
- **taful-store:** schema rule test, migration test from every past version, backup/restore round-trip.
- **desktop:** color-literal lint, i18n key parity, layout schema migrations, a smoke run on `windows-latest` with a screenshot artifact (as in the spike workflow).
- **Architecture checks:** crate dependency direction; no AGPL crate in shipped graphs.
- CI: `cargo fmt --check`, `clippy -D warnings`, tests on Windows (desktop) and Linux (non-UI crates).

---

## 18. Milestones (first slice)

| M | Delivers | Depends on |
|---|---|---|
| M0 | Workspace layout, CI (fmt, clippy, tests, architecture checks, Windows build), app shell with i18n + theme tokens. | — |
| M1 | `taful-core`: cards, evaluator, equity, `GameConfig`, engine with side pots, grading, calc generators/solvers. | M0 |
| M2 | `taful-store`, `taful-content`, calc trainer UI, lesson reader, skill tree, FSRS queue, backups. First usable loop (lessons + calc). First ~10 lessons. | M1 |
| M3 | Preflop solver + charts in library format; preflop spot mode and full-hand preflop. | M1 |
| M4 | Library format, build tool, first 245 postflop solves (49 flops × 5 configs), river solver + validation, local `LibrarySource`; postflop spot mode. Coverage then grows toward 1,755 flops in the background (D13). | M3, Q4 |
| M5 | Full-hand mode end to end, hand review/replay, drills from mistakes, leak detection. | M4 |
| M6 | Remaining lessons (to ~40), layout presets, theme polish, grade colors, performance pass. Slice acceptance (§1.1). | M5 |

The calc trainer and lessons (M2) give daily value before the library exists, so the loop is usable while the M4 build runs (~16 h for the first slice, weeks for full coverage).

---

## 19. Open questions

| # | Question | Proposed | Blocks |
|---|---|---|---|
| Q1 | Source of preflop charts with EVs | **Decided (D12):** own offline preflop solver, realization calibrated from the postflop library (§6) | — |
| Q2 | Boards outside the flop subset | **Decided (D13):** deal only solved flops; grow coverage to all 1,755 (§7.4) | — |
| Q3 | Trademark checks for "Taful" (INPI 9/41, USPTO/EUIPO) | **Decided (D10, amended 2026-11-05):** no conflicting live mark; name kept; INPI filing (9, 41) required before the first desktop release | release (INPI filing) |
| Q4 | Machine for the library build (≥ 32GB RAM, many cores) | **Decided:** author's PC (Ryzen 9 9950X3D, 16 cores / 32 threads, 32GB), low priority at night; benchmarked in §7.3 | — |
| Q5 | Static host for the library | Deferred to the web client; local folder for the first slice (§7.6) | web |
