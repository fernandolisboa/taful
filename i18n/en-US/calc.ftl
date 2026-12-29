# Mental-math trainer (spec §11).

calc-intro = Answer fast: right within the target time rates Good, within half of it Easy. Wrong or slow answers go to your reviews.
calc-mixed = Mixed
calc-kind-outs = Outs
calc-kind-rule_of_2_and_4 = Rule of 2 and 4
calc-kind-pot_odds = Pot odds
calc-kind-mdf = MDF
calc-kind-alpha = Alpha
calc-kind-spr = SPR
calc-kind-equity_vs_range = Equity vs range

calc-prompt-outs = You hold { $hero } against { $villain } on { $board }. How many outs do you have?
calc-prompt-rule_of_2_and_4 = { $outs } outs, { $cards ->
    [1] one card
   *[other] two cards
} to come. Chance to hit, in %?
calc-prompt-pot_odds = Pot { $pot } bb, your opponent bets { $bet } bb. Equity needed to call, in %?
calc-prompt-mdf = Your opponent bets { $pct }% of the pot. Minimum defense frequency, in %?
calc-prompt-alpha = You bluff { $pct }% of the pot. Folds needed to break even, in %?
calc-prompt-spr = Effective stack { $stack } bb, pot { $pot } bb. SPR?
calc-prompt-equity_vs_range = You hold { $hero } on { $board }. Your opponent's range: { $range }. Your equity, in %?

calc-shortcut-outs = Shortcut: count by draw type (flush 9, open-ender 8, gutshot 4, overcards 3 each), drop cards that pair the board.
calc-shortcut-rule_of_2_and_4 = Shortcut: outs × 2 with one card to come, outs × 4 with two (minus one per out above 8).
calc-shortcut-pot_odds = Formula: bet / (pot + 2 × bet).
calc-shortcut-mdf = Formula: pot / (pot + bet).
calc-shortcut-alpha = Formula: bet / (pot + bet).
calc-shortcut-spr = Formula: stack / pot.
calc-shortcut-equity_vs_range = Shortcut: bands by made hand (strong made hand ~85%, top pair ~65%, weak pair ~45%, draws by the rule of 2 and 4).

calc-start = Start
calc-submit = Answer
calc-skip = Skip
calc-next = Next exercise
calc-type = Type a number and press Enter. Esc skips.
calc-elapsed = { $secs } s (target { $target } s)
calc-result-right = Right
calc-result-wrong = Wrong
calc-result-skipped = Skipped
calc-your-answer = Your answer: { $value }
calc-queued = { $kind } is in your reviews.

rating-again = Again
rating-hard = Hard
rating-good = Good
rating-easy = Easy

## Treinos (D29): one card per trainer.

drills-soon = Coming soon
drills-start = Train
drills-calc-tag = Against the clock
drills-calc-title = Mental math
drills-calc-body = Pot odds, outs and equity against the clock.
drills-calc-example = calling 50 into a pot of 150?
drills-calc-pace = Average { $secs } s, { $accuracy }% right
drills-calc-none = No answers yet
drills-ranges-tag = Two modes
drills-ranges-title = Preflop ranges
drills-ranges-body = Paint a spot's range, or answer hand by hand.
drills-ranges-share = { $position } opens { $pct }% of hands
drills-ranges-modes = Paint the grid · Hand by hand
drills-textures-tag = Solver flops
drills-textures-title = Flop textures
drills-textures-body = Read the flop, then guess what the solver does.
drills-textures-example = Dry · rainbow · BTN's advantage
drills-textures-flops = { $count ->
    [1] { $count } flop
   *[other] { $count } flops
}
drills-textures-no-library = Needs the postflop library
calc-back = ← Back to drills

## Range trainer, paint the grid (D29, #103).

ranges-back = ← Back to drills
ranges-spot-open = { $position } · opens { $size } bb · { $stack } bb
ranges-spot-vs = { $position } vs { $opener }'s open ({ $size } bb) · { $stack } bb
ranges-prompt-open = Mark the hands you open.
ranges-prompt-play = Paint what raises and what calls.
ranges-brush-raise = Raise (R)
ranges-brush-call = Call (C)
ranges-situation = Situation
ranges-situation-any = Random
ranges-situation-open = Open the pot
ranges-situation-vs = Vs open
ranges-position = Your position
ranges-position-any = Random
ranges-opener = Who opened
ranges-opener-any = Random
ranges-yours = Your range
ranges-painted = of hands marked
ranges-grade = Grade
ranges-clear = Clear
ranges-other = Another spot
ranges-retry = Try again
ranges-result = Result
ranges-score = of combos right
ranges-played-open = you opened
ranges-played-raise = you raised
ranges-played-call = you called
ranges-wrong-open = opened, but it folds
ranges-wrong-play = played, but it folds
ranges-wrong-raise = raised, but it calls
ranges-wrong-call = called, but it raises
ranges-missed-open = missed open
ranges-missed-raise = missed raise
ranges-missed-call = missed call
ranges-mixed-open = mixed: opening or not, both count
ranges-mixed-raise-call = mixed: raise or call
ranges-mixed-raise-fold = mixed: raise or fold
ranges-mixed-call-fold = mixed: call or fold
ranges-chart-open = opens
ranges-chart-raise = raise
ranges-chart-call = call
ranges-reviews = { $count ->
    [1] 1 wrong hand became a review.
   *[other] { $count } wrong hands became reviews.
}
ranges-perfect = All right. No new reviews.
ranges-grade-failed = The grade could not be saved. Check that the disk has free space and try again.
ranges-unavailable = The preflop chart could not be opened. Close and reopen { -product }; if it keeps failing, install the newest version.
## Range trainer, hand by hand (D29, #104).

ranges-mode-paint = Paint the grid
ranges-mode-hands = Hand by hand
ranges-hand-prompt = What do you do with this hand?
ranges-hand-failed = The next hand could not be dealt. Click Restart.
ranges-session = Session
ranges-session-right = { $right } of { $count } right so far
ranges-timer = Time per hand
ranges-timer-off = No clock
ranges-timer-secs = { $secs } s
ranges-hands-hint = Answer with the buttons or the key next to each one. If time runs out, the hand counts as a miss.
ranges-restart = Restart
ranges-again = New session
ranges-hands-grid = The spot's chart. Outlined with an ×: the hands you missed.
ranges-hands-score = { $count ->
    [1] { $right } of 1 hand right
   *[other] { $right } of { $count } hands right
}
ranges-hands-ev = Mean EV loss: { $amount } bb per hand
ranges-hands-timeouts = { $count ->
    [1] 1 hand not answered in time.
   *[other] { $count } hands not answered in time.
}
ranges-hands-more = and { $count } more
ranges-line-right = { $hand }: { $action } · { $grade }
ranges-line-miss = { $hand }: { $action } · { $grade } · best { $best } (−{ $loss } bb)
ranges-line-timeout = { $hand }: out of time · best { $best }

## Texture drills (D30)
textures-intro = Dry or wet: wet is two points or more, adding suits (two-tone 1, monotone 2) and connection (connected 1, very connected 2), minus 1 on a paired flop. Advantage: whoever is 8 equity points ahead; when closer, whoever has 5 points more very strong hands (the best 10% on this flop).
textures-no-library = Needs the postflop library
textures-no-library-body = This drill uses the flops of the postflop library, which is not on this computer. Pick its folder in Settings › Data.
textures-deal-failed = Could not deal a flop right now. Try another spot.
textures-who = { $aggressor } made the last bet before the flop; { $defender } called.
textures-step-read = Read the flop
textures-step-solver = Guess the solver
textures-q-wet = Dry or wet?
textures-q-paired = Is the board paired?
textures-q-suits = Suits
textures-q-connected = Connection
textures-q-advantage = Who has the range advantage?
textures-dry = Dry
textures-wet = Wet
textures-unpaired = Unpaired
textures-paired = Paired
textures-rainbow = Rainbow
textures-two-tone = Two-tone
textures-monotone = Monotone
textures-disconnected = Disconnected
textures-connected = Connected
textures-very-connected = Very connected
textures-even = Even
textures-check = Check
textures-mark-right = Right
textures-mark-wrong = It was: { $answer }
textures-q-bucket = How often does { $aggressor } bet?
textures-q-bucket-after-check = After { $defender } checks, how often does { $aggressor } bet?
textures-q-size = Most used size
textures-bucket-rarely = Under 25%
textures-bucket-sometimes = 25 to 50%
textures-bucket-often = 50 to 75%
textures-bucket-mostly = 75% or more
textures-bucket-truth = { $pct }%
textures-size-pct = { $pct }% pot
textures-size-allin = All-in
textures-size-not-graded = Bets rarely, the size does not count
textures-why-title = Why
textures-why-ahead = Whoever is ahead bets a lot: with the range advantage, { $aggressor } can bet with much of the range.
textures-why-even = Close ranges: { $aggressor } cannot bet everything, so it mixes bets and checks.
textures-why-behind = This flop favors { $defender }: { $aggressor } checks more and bets less.
textures-why-dry = Dry flop: { $defender }'s hands hardly improve on later cards, so small bets do.
textures-why-wet = Wet flop: hands change a lot on later cards, so bigger bets protect and charge the draws.
textures-why-exception = On this flop the solver breaks that rule of thumb: compare the numbers above with what it predicted.
textures-all-right = All right.
textures-queued = Goes to your reviews ({ $rating }).
textures-next = Another flop

## Answer screen, exercise list and session (#154).

calc-detail-right = Within the margin.
calc-detail-skipped = No answer.
calc-detail-off =
    { $side ->
        [below] { $unit ->
            [point] { $diff } point too low.
            [percent] { $diff } points too low.
           *[other] { $diff } too low.
        }
       *[above] { $unit ->
            [point] { $diff } point too high.
            [percent] { $diff } points too high.
           *[other] { $diff } too high.
        }
    }
calc-worth = Rated
calc-time = Your time
calc-secs = { $secs } s
calc-time-target = · target { $secs } s
calc-tile-given = Your answer
calc-tile-exact = Exact value
calc-tile-shortcut = By the shortcut
calc-accepted = Accepted from { $from } to { $to }
calc-accepted-exact = Only the exact value is accepted
calc-pin-you = you { $value }
calc-pin-exact = exact { $value }
calc-work-title = How to get there
calc-work-pot_odds = bet ÷ (pot + 2 × bet) = { $bet } ÷ ({ $pot } + { $twice })
calc-work-mdf = pot ÷ (pot + bet) = 100 ÷ (100 + { $bet })
calc-work-alpha = bet ÷ (pot + bet) = { $bet } ÷ (100 + { $bet })
calc-work-spr = stack ÷ pot = { $stack } ÷ { $pot }
calc-work-rule-one = outs × 2 = { $outs } × 2
calc-work-rule-two = outs × 4 = { $outs } × 4
calc-work-rule-two-many = outs × 4 − (outs − 8) = { $outs } × 4 − { $extra }
calc-list-title = Exercise
calc-list-right = Right
calc-short-mixed = A bit of everything
calc-short-outs = Cards that improve the hand
calc-short-rule_of_2_and_4 = Outs become equity
calc-short-pot_odds = Equity to call
calc-short-mdf = How much to defend
calc-short-alpha = Folds the bluff needs
calc-short-spr = Stack divided by the pot
calc-short-equity_vs_range = Your hand against a range
calc-number = exercise { $n }
calc-session = Session
calc-session-so-far = so far
calc-session-of = of { $count } right
calc-session-empty = No answers yet in this session.
calc-session-mean = Mean time
calc-session-target = Target
calc-session-queued = In your reviews
calc-yes = yes
calc-no = no
calc-rule-title = How the rating works
calc-rule-within = right within { $secs } s
calc-rule-slow = right, but over { $secs } s. Comes back in reviews.
calc-rule-again = wrong or skipped. Comes back in reviews.

## Three cards: reading, solver, rules (#154).

textures-score = { $right } of { $of } right
textures-locked = Check the flop reading to unlock this step.
textures-q-advantage-short = Advantage
textures-bars-side = Why the advantage is the { $side }'s
textures-bars-even = Why it is even
textures-bar-equity = Equity · { $side }
textures-bar-strong = Strong hands · { $side }
textures-strategy-title = What the solver does
textures-strategy-check = Check
textures-cola = Cheat sheet
textures-cola-rules = the rules
textures-cola-wet = Wet is { $points } points or more
textures-cola-paired = Paired flop
textures-cola-this = This flop: { $sum } = { $points }. { $verdict }.
textures-cola-this-none = This flop: nothing adds up. Dry.
textures-cola-advantage = Range advantage
textures-cola-equity = More equity
textures-cola-strong = or more strong hands
textures-cola-points = { $n } points
textures-cola-strong-note = Strong hands are the best { $pct }% on this flop. Less than that, it is even.
textures-cola-session = Session
textures-cola-done = Flops done
textures-cola-clean = With no mistake

## Paint mode side card (#154).

ranges-brush-name-raise = Raise
ranges-brush-name-call = Call
ranges-how = How to paint
ranges-key-click = click
ranges-key-drag = drag
ranges-how-click = marks or clears a hand
ranges-how-drag = paints several at once
ranges-how-raise = raise brush
ranges-how-call = call brush
ranges-how-blank = Blank is a fold.
ranges-how-mixed = Mixed hands accept both answers.
ranges-seats-vs = { $opener } opened to { $size } bb, you are in the { $position }
ranges-seats-open = Nobody entered, you are in the { $position }
ranges-before = This spot before
ranges-before-none = First time on this spot.
ranges-before-today = Today
ranges-before-yesterday = Yesterday
ranges-before-days = { $count ->
    [1] 1 day ago
   *[other] { $count } days ago
}
ranges-before-score = { $pct }% of combos
ranges-before-mistakes = { $count ->
    [0] no mistakes
    [1] { $count } wrong hand
   *[other] { $count } wrong hands
}
ranges-before-queued = { $count ->
    [1] { $count } hand of this spot is in reviews.
   *[other] { $count } hands of this spot are in reviews.
}

## Start card (#175).

calc-about-mixed = Each question draws one of the calculations in the list, from outs to equity vs range.
calc-about-outs = You see both hands and the board. Count the cards that put you ahead.
calc-about-rule_of_2_and_4 = You get the number of outs and how many cards are to come. Estimate your equity, in %.
calc-about-pot_odds = Your opponent bets. Say how much equity you need to call, in %.
calc-about-mdf = Your opponent bets. Say how often you must defend so that the bluff makes no profit, in %.
calc-about-alpha = You bluff. Say how often your opponent must fold for you to break even, in %.
calc-about-spr = You get the effective stack and the pot. Say how many pots fit in the stack.
calc-about-equity_vs_range = You see your hand, the board and your opponent's range. Estimate your equity, in %.
calc-start-example = Example
calc-start-target = Target time
calc-start-target-half = Right within { $secs } s rates Easy
calc-start-target-range = { $from } to { $to } s
calc-start-target-varies = Depends on the calculation drawn
calc-start-last = Last result
calc-start-last-note = { $kind }, in { $secs } s
calc-start-last-none = No answers yet
calc-start-how = The clock only starts with the first question. Type a number and press Enter; Esc skips.
