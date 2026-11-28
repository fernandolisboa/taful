# Full hands, hand review, drills and leaks (M5, spec §10.2, §13, §15.1).

## Table screen

table-mode-drill = Drill
table-subtitle-hand = Full hands vs bots (the reference or the profile you pick), cash 6-max 100bb: preflop from the charts, flop and turn from the solved library, river solved on the spot.
table-subtitle-drill = Drilling a leak: { $bucket }
table-hand-over-unsolved = This preflop line has no solved flop yet, so the hand ends here: { $line }
table-hand-over-range = Your hand left the solved ranges earlier in this line, so the hand ends here: { $line }
table-hand-over-bot-range = { $profile } holds a hand the solved library does not cover (it plays wider than the reference), so the hand ends here: { $line }
table-river-solved = River solved on this computer for this hand.
table-review-hand = Review hand
table-postflop-preflop = Preflop

## Streets, node types and board families

street-preflop = Preflop
street-flop = Flop
street-turn = Turn
street-river = River
node-type-rfi = raise first in
node-type-vs-open = vs open
node-type-squeeze = squeeze
node-type-vs-3bet = vs 3-bet
node-type-vs-4bet = vs 4-bet
node-type-vs-allin = vs all-in
node-type-bvb = blind vs blind
node-type-unopened = check or bet
node-type-vs-bet = facing a bet
node-type-vs-raise = facing a raise
texture-high-A = ace high
texture-high-K = king high
texture-high-Q = queen high
texture-high-JT = jack or ten high
texture-high-9- = nine high or lower
texture-suits-r = rainbow
texture-suits-2t = two-tone
texture-suits-m = monotone
texture-paired-u = unpaired
texture-paired-p = paired
texture-connected-0 = disconnected
texture-connected-1 = connected
texture-connected-2 = very connected

## Home: leaks

home-leak-stats = { $mistakes } mistakes in { $decisions } decisions, { $loss } bb lost
home-leak-drill = Drill this

## Review session

review-from-spot = Spot from a past mistake: { $spot }

## Hand review

hand-review-empty = Play full hands at the table, or import yours from PokerStars and GG: each one shows up here with a grade for every decision and a step-by-step replay.
hand-review-play = Play a hand
hand-review-first = ⏮
hand-review-prev = ◀
hand-review-next = ▶
hand-review-last = ⏭
hand-review-step = Step { $step } of { $total }
hand-review-summary = { $hand } · result { $net } bb · EV lost { $loss } bb
hand-review-no-decisions = You had no decision in this hand.
hand-review-recent = Recent hands
hand-review-table = Table: { $profile } on every bot seat
hand-review-mixed = Mixed table: each bot's profile is shown on its seat.
hand-review-imported = Imported from { $site }. The other players' cards show only if they showed them.
hand-review-mapped = In the hand you played { $real }; the grade uses the nearest size the library has ({ $tree }).

hand-review-empty-title = No hands yet

## Hand-history import (D31)

hand-import-button = Import hands (PokerStars, GG)
hand-import-running = Importing…
hand-import-hint = Pick hand-history files from PokerStars or GG (cash No Limit Hold'em): every decision the library covers gets a grade, and mistakes go to your reviews.
hand-import-report = { $imported } hands imported · { $skipped } already here, skipped · { $failed } not imported
hand-import-graded = { $graded } decisions graded, { $mistakes } of them mistakes (now in your reviews).
hand-import-failed = { $site } hand { $id }: { $why }
hand-import-more = …and { $n } more not imported.
hand-import-unreadable = Could not read { $file }: { $error }
hand-import-error = The import did not start: { $error }
import-site-pokerstars = PokerStars
import-site-gg = GG
import-why-game = another game ({ $detail })
import-why-tournament = a tournament (cash games only for now)
import-why-ante = a table with antes
import-why-straddle = a table with a straddle
import-why-blinds = unusual blinds (a dead or missing blind)
import-why-extra-money = extra money in the pot (Cash Drop)
import-why-no-hero = your cards are not in the hand
import-why-players = fewer than 2 or more than 9 players
import-why-malformed = text the importer could not follow ({ $detail })
import-ungraded-table-size = No grades from here on: the table did not have 6 players, and the library is for 6-max.
import-ungraded-stacks = No grades from here on: the stacks were far from 100 bb, and the library is for 100 bb.
import-ungraded-off-tree = No grades from here on: a bet size or line the library does not have (a limp, for example).
import-ungraded-unsolved = No grades from here on: this preflop line has no solved flop yet.
import-ungraded-unsolved-flop = No grades from here on: this flop (or turn) is not solved yet.
import-ungraded-no-library = No grades from here on: the postflop library is not installed.
import-ungraded-not-in-range = No grades from here on: your hand left the solved ranges.
