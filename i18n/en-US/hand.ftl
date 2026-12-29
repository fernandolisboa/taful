# Full hands, hand review, drills and leaks (M5, spec §10.2, §13, §15.1).

## Table screen

table-mode-drill = Drill
table-subtitle-hand = Full hands vs bots (the reference or the profile you pick), cash 6-max 100bb: preflop from the charts, flop and turn from the postflop library, river solved on the spot.
table-subtitle-drill = Drilling a leak: { $bucket }
table-hand-over-unsolved = The hand stops here: the app does not have the flop solved for this sequence of actions yet. What you played so far is graded. Go on to the next hand.
table-hand-over-range = The hand stops here: after the earlier actions, the solution never gets to this point with your cards. What you played so far is graded. Go on to the next hand.
table-hand-over-bot-range = The hand stops here: { $profile } got here with cards the library does not cover. What you played so far is graded. Go on to the next hand.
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

home-leak-stats = { $mistakes ->
    [1] 1 mistake
   *[other] { $mistakes } mistakes
} in { $decisions ->
    [1] 1 decision
   *[other] { $decisions } decisions
}, { $loss } bb lost
home-leak-drill = Drill this

## Hand review

hand-review-empty = Play full hands at the table, or import yours from PokerStars and GG: each one shows up here with a grade for every decision and a step-by-step replay.
hand-review-play = Play a hand
hand-review-first = ⏮
hand-review-prev = Previous
hand-review-next = Next
hand-review-last = ⏭
hand-review-step = Step { $step } of { $total }
hand-review-no-decisions = You had no decision in this hand.
hand-review-unfinished = You left this hand before the end; the decisions already graded were kept.
hand-review-mixed = Mixed table: each bot's profile is shown on its seat.
hand-review-imported = Imported from { $site }. The other players' cards show only if they showed them.
hand-review-mapped = In the hand you played { $real }; the grade uses the nearest size the library has ({ $tree }).

hand-review-empty-title = No hands yet

## Hand-history import (D31)

hand-import-button = Import hands (PokerStars, GG)
hand-import-running = Importing…
hand-import-hint = Pick hand-history files from PokerStars or GG (cash No Limit Hold'em): every decision the charts and the postflop library cover gets a grade, and mistakes go to your reviews.
hand-import-report = { $imported ->
    [1] 1 hand imported
   *[other] { $imported } hands imported
} · { $skipped } already here, skipped · { $failed } not imported
hand-import-graded = { $graded ->
    [0] No decisions graded
    [1] 1 decision graded
   *[other] { $graded } decisions graded
}{ $mistakes ->
    [0] , no mistakes.
    [1] , 1 mistake (now in your reviews).
   *[other] , { $mistakes } mistakes (now in your reviews).
}
hand-import-failed = { $site } hand { $id }: { $why }
hand-import-more = …and { $n } more not imported.
hand-import-unreadable = { $file } could not be read. Check that the file is still there and that no other program is using it.
hand-import-error = The import failed, and no hand was stored. Check that the disk has free space and try again.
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
import-why-malformed = the text is incomplete or in a format the app does not know
import-ungraded-table-size = No grades from here on: the table did not have 6 players, and the solutions are for 6-max.
import-ungraded-stacks = No grades from here on: the stacks were far from 100 bb, and the solutions are for 100 bb.
import-ungraded-off-tree = No grades from here on: a bet size or line the solutions do not have (a limp, for example).
import-ungraded-unsolved = No grades from here on: this preflop line has no solved flop yet.
import-ungraded-unsolved-flop = No grades from here on: this flop (or turn) is not solved yet.
import-ungraded-no-library = No grades from here on: the postflop library is not installed. Pick its folder in Settings › Data.
import-ungraded-not-in-range = No grades from here on: your hand left the solved ranges.

## Live hand logger (D31, #107)

import-site-live = Live
hand-review-logged = Logged by you at a live table. Other players' cards show only if you wrote them down.
live-open = Log a live hand
live-save-failed = The hand was not saved. It is still here: check that the disk has free space and try again.
live-saved = Hand logged: { $graded ->
    [0] no decisions graded
    [1] 1 decision graded
   *[other] { $graded } decisions graded
}{ $mistakes ->
    [0] , no mistakes.
    [1] , 1 mistake (now in your reviews).
   *[other] , { $mistakes } mistakes (now in your reviews).
}
live-title = Log a live hand
live-intro = Set the table as it was, then click each action in the order it happened and pick the board cards as they come. Amounts in the table's money, the way you counted the chips.
live-players = Players in the hand
live-hero = Your position
live-blinds = Blinds
live-sb = SB
live-bb = BB
live-stacks = Everyone's chips at the start of the hand
live-seat-hero = { $position } (you)
live-in-bb = = { $bb } bb
live-hero-cards = Your cards
live-start = Start
live-cancel = Cancel
live-undo = Undo
live-to-act = { $position } to act
live-to-act-hero = Your turn ({ $position })
live-call = Call { $amount }
live-bet = Bet
live-raise = Raise to
live-allin = All-in { $amount }
live-bet-range = Street total: at least { $min } ({ $min_bb } bb), at most { $max } ({ $max_bb } bb).
live-pick-flop = Which cards came on the flop?
live-pick-turn = Which card came on the turn?
live-pick-river = Which card came on the river?
live-pick-hint = { $n ->
    [1] 1 card to go.
   *[other] { $n } cards to go.
}
live-over = Hand over
live-showdown = If you saw the cards of who went to the end, click the player and pick both (optional).
live-result = Your result: { $net } bb
live-result-unknown = Without the cards of who went to the end, the result stays blank; your decisions are graded all the same.
live-save = Save and grade
live-saving = Grading…
live-error-players = Pick 2 to 9 players and a position that table has.
live-error-blinds = Check the blinds: both above zero, and the SB no bigger than the BB.
live-error-stack = Check { $position }'s chips.
live-error-card-taken = That card is already in the hand.
live-error-card-count = Pick the right number of cards for this street.
live-error-engine = That action is not allowed here.
live-error-below-minimum = Below the minimum bet or raise at this point.
live-error-hero-cards = Pick your two cards.
live-error-amount = Type the bet's total, for example 15 or 7.50.

# The hand list (#153).
hand-list-tally = { $hands ->
    [1] 1 stored hand
   *[other] { $hands } stored hands
} · { $mistakes } with a mistake · { $loss } bb of EV lost
hand-filter-all = All
hand-filter-mistakes = With mistakes
hand-filter-source = Source
hand-filter-source-all = All
hand-filter-source-app = In the app
hand-filter-source-imported = Imported
hand-filter-source-live = Live
hand-filter-position = Position
hand-sort = Sort
hand-sort-recent = Newest
hand-sort-ev-loss = EV lost
hand-col-hand = Hand
hand-col-position = Position
hand-col-board = Board
hand-col-reach = How far it went
hand-col-source = Source
hand-col-net = Result
hand-col-ev-loss = EV lost
hand-col-worst = Worst grade
hand-col-decisions = Decisions
hand-col-when = When
hand-no-flop = no flop
hand-no-grade = No grade
hand-list-none = No hand matches these filters.
hand-list-range = { $first }–{ $last } of { $total } · values in bb
hand-list-keys = ↑ ↓ choose · Enter opens
hand-list-prev = ‹ Previous
hand-list-next = Next ›
hand-list-page = Page { $page } of { $pages }
hand-table-real = Real table
hand-table-mixed = Mixed table
hand-table-reference = Reference
hand-ending-showdown = { $street } · showdown
hand-ending-hero-folded = { $street } · you folded
hand-ending-others-folded = { $street } · everyone folded
hand-ending-unfinished = { $street } · left before the end
hand-ending-left-library = { $street } · outside the library
hand-list-tally-short = { $hands ->
    [1] 1 hand
   *[other] { $hands } hands
} · { $mistakes } with a mistake
hand-import-short = Import hands
hand-filter-source-any = Any source
hand-filter-position-any = Any position

# The open hand (#153).
hand-open-count = Hand
hand-open-of = of { $total }
hand-open-back = All hands
hand-open-table = Table
hand-open-hero = { $position } with { $hand }
hand-open-keys = ↑ ↓ jump between decisions · ← → move one step · PgUp PgDn change hands
hand-open-keys-short = ↑ ↓ jump
hand-open-before = Step forward to your first decision to see its grade.
hand-open-stage-decision = { $street } · decision { $n } of { $total }
