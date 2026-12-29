# Table screen (spec §10, §15.1): preflop spot mode and full hands (M3).

table-subtitle = Preflop, cash 6-max 100bb. Every decision is graded by EV loss against the reference charts.
table-mode-spot = Spot mode
table-mode-hand = Full hand
table-mode-postflop = Postflop
table-spot-kind-rfi = Raise first in
table-spot-kind-vs-open = Vs open
table-spot-kind-squeeze = Squeeze
table-spot-kind-vs-3bet = Vs 3-bet
table-spot-kind-vs-4bet = Vs 4-bet
table-spot-kind-vs-allin = Vs all-in
table-spot-kind-bvb = Blind vs blind
table-pot = Pot { $amount } bb
table-stack = { $amount } bb
table-spot-prompt = Your move. Pick an action below.
table-no-spot = No spot available.
table-chart-error = The preflop charts could not be opened. Close and reopen { -product }; if it keeps failing, install the newest version.

## Actions (hero buttons show exactly the sizes in the tree, D4)

table-action-fold = Fold
table-action-check = Check
table-action-call = Call { $amount }
table-action-raise = Raise to { $amount }
table-action-bet = Bet { $amount }
table-action-allin = All-in { $amount }
table-log-call = Call
table-log-allin = All-in

## Grading (spec §8)

table-grade-best = Best
table-grade-correct = Correct
table-grade-inaccuracy = Inaccuracy
table-grade-mistake = Mistake
table-grade-blunder = Blunder
table-ev-loss = EV loss: { $amount } bb
table-decision-context = { $position } with { $hand }
table-col-action = Action
table-col-hand-freq = Your hand
table-col-ev = EV (bb)
table-col-range-freq = Range
table-next-spot = Next spot

## Full hand

table-decisions = Your decisions
table-new-hand = New hand
table-hand-over-settled = Hand over. Your result: { $amount } bb.
table-hand-over-only-fold = At this point folding is the only play the strategy has, so you folded without a question. Your result: { $amount } bb.
table-hand-over-flop = Preflop is done. To play postflop, pick the postflop library folder in Settings › Data.
table-hand-over-left = The hand stops here: this sequence of actions is not in the solution. What you played so far is graded. Go on to the next hand.
table-hand-ev-loss = EV lost this hand: { $amount } bb

## Postflop spot mode (M4, spec §7)

table-subtitle-postflop = Postflop, cash 6-max 100bb. Flop and turn decisions graded against the postflop library.
table-postflop-any = All spots
table-postflop-btn-bb-srp = BTN vs BB
table-postflop-co-bb-srp = CO vs BB
table-postflop-sb-bb-srp = SB vs BB
table-postflop-btn-sb-3bp = BTN vs SB 3-bet
table-postflop-co-btn-3bp = CO vs BTN 3-bet
table-postflop-missing = The postflop library is not in { $dir }. Pick its folder in Settings › Data.
table-postflop-error = The postflop library could not be read. Check its folder in Settings › Data.
table-busy-dealing = Dealing…
table-busy-acting = The other players are acting…

## Layout edit mode (#22)

layout-edit-start = Edit layout
layout-edit-title = Editing the layout
layout-edit-hint = Drag a panel by its header; it snaps to the grid when you let go (hold Alt to place it freely). Drag the corner to resize.
layout-edit-keys = Arrows move the panel; Shift with an arrow resizes it. Tab goes to the next one.
layout-edit-save = Save as a copy
layout-edit-cancel = Cancel
layout-edit-refused-overlap = It can't go there: it would cover the { $panel } panel.
layout-edit-refused-grid = It can't go there: panels stay inside the grid.
layout-edit-refused-empty = A panel can't be empty.
layout-edit-refused-small = The { $panel } panel is too small: make it larger before saving.
layout-edit-refused-invalid = That change would break the layout.
layout-edit-save-failed = Could not save the layout. Your changes are still here. Check that the disk has free space and try again.
layout-panel-controls = Controls
layout-panel-table = Table
layout-panel-actions = Actions
layout-panel-explanation = Explanation
layout-panel-line = Hand line
layout-panel-evaluation = Evaluation
layout-panel-range = Range

## Opponent profiles (spec §9). Names and one-line descriptions.
table-opponent = Opponent
leak-vs-profile = vs { $profile }
bot-profile-reference = Reference (GTO)
bot-profile-reference-about = Plays the reference strategy.
bot-profile-nit = Nit
bot-profile-nit-about = Plays few hands and folds too much to aggression.
bot-profile-calling-station = Calling station
bot-profile-calling-station-about = Calls too much and rarely raises.
bot-profile-maniac = Maniac
bot-profile-maniac-about = Plays too many hands and raises far too often.
bot-profile-tag = TAG
bot-profile-tag-about = Tight-aggressive regular, close to the reference.
table-col-ev-profile = EV vs bot
table-col-ev-gto = GTO EV
table-vs-profile = Graded against { $profile }: EV against this bot.
table-exploit-line = Exploitative line: { $action }
table-gto-line = GTO line: { $action }
table-ev-gap = EV gap: { $amount } bb
table-off-range = The reference never gets here with this hand: its frequency means nothing, and the grade uses EV loss alone.
table-vs-profile-prompt = Opponent: { $profile }. { $about } Graded by EV against this bot.
table-profile-fallback = The installed postflop library does not have { $profile } yet, so this spot is against the reference.
table-hand-vs-profile = Every bot plays { $profile }. { $about } Graded by EV against these bots.
table-hand-profile-fallback = The installed postflop library does not have { $profile } yet, so after the flop you play against the reference.
table-hand-next-table = The next hand is against { $profile }.

## Mixed tables (#29): one profile per bot seat.
bot-table = Table ({ $seats })
table-vs-table = Graded against { $table }: EV against these bots.
table-vs-table-prompt = Opponents: { $table }. Graded by EV against these bots.
table-seats-same = Same for all
table-seats-each = Per seat
table-seat-left = #{ $n }
table-seats-from-left = From your left:
table-hand-vs-mixed = Mixed table: each bot plays its own profile. Preflop is graded against the opponents still in the hand, postflop against the remaining bot.
table-hand-next-mixed = The next hand is at the mixed table.

table-row-mode = Mode
table-row-spot = Spot

## How the hand got here (#53)

table-story-title = How the hand got here
table-story-you = { $position } (you)
table-replay-auto = Auto replay
table-replay-playing = Replaying the hand…
table-replay-skip = Skip replay
table-replay-again = Replay the action
table-tl-open = Open { $amount }
table-tl-nbet = { $n }-bet { $amount }
table-replay-earlier = You are looking at an earlier moment of the hand.
table-replay-back = Back to your turn
table-tl-pot = pot { $amount }
table-replay-panel = The table is replaying how the hand got to your turn. Click a line of the history to see that moment.

## Guided hands (D26)
table-mode-guided = Guided hand
table-subtitle-guided = A scripted hand: read each line and click the move it asks for. Nothing here is graded.
table-guided-title = Guided hand · { $name }
table-guided-step = step { $n } of { $of }
table-guided-continue = Continue
table-guided-wrong = Not { $action } this time
table-guided-playing = The other players are acting…
table-guided-done = Hand finished. Play it again whenever you like.
table-guided-again = Play again
table-guided-back = Back to the lesson
