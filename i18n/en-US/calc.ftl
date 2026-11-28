# Mental-math trainer (spec §11).

calc-intro = Answer fast: right within the target time rates Good, within half of it Easy. Wrong or slow answers go to your review queue.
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
    [one] one card
   *[other] two cards
} to come. Chance to hit, in %?
calc-prompt-pot_odds = Pot { $pot } bb, villain bets { $bet } bb. Equity needed to call, in %?
calc-prompt-mdf = Villain bets { $pct }% of the pot. Minimum defense frequency, in %?
calc-prompt-alpha = You bluff { $pct }% of the pot. Folds needed to break even, in %?
calc-prompt-spr = Effective stack { $stack } bb, pot { $pot } bb. SPR?
calc-prompt-equity_vs_range = You hold { $hero } on { $board }. Villain's range: { $range }. Your equity, in %?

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
calc-exact = Exact: { $value }
calc-shortcut-value = Shortcut gives: { $value }
calc-tolerance =
    { $unit ->
        [percent] Accepted within ± { $value } pp
       *[other] Accepted within ± { $value }
    }
calc-rating = Rated { $rating }
calc-queued = This skill is in your review queue.
calc-stats = { $correct } of { $attempts } right · average { $secs } s

rating-again = Again
rating-hard = Hard
rating-good = Good
rating-easy = Easy

## Exercise picker cards (#57)

calc-desc-mixed = A bit of everything, drawn each round.
calc-desc-outs = How many cards improve your hand.
calc-desc-rule_of_2_and_4 = Turn outs into rough equity.
calc-desc-pot_odds = How much equity you need to call.
calc-desc-mdf = How often to defend against a bet.
calc-desc-alpha = How many folds a bluff needs.
calc-desc-spr = Effective stack divided by the pot.
calc-desc-equity_vs_range = Your equity against a range on the board.
calc-how-title = Pick an exercise and start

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
    [one] { $count } flop
   *[other] { $count } flops
}
drills-textures-no-library = Needs the solver library
calc-back = ← Back to drills

## Range trainer, paint the grid (D29, #103).

ranges-back = ← Back to drills
ranges-spot-open = { $position } · opens { $size } bb · { $stack } bb
ranges-spot-vs = { $position } vs { $opener }'s open ({ $size } bb) · { $stack } bb
ranges-prompt-open = Mark the hands you open.
ranges-prompt-play = Mark the hands you play (call or raise).
ranges-yours = Your range
ranges-painted = of hands marked
ranges-hint = Click a hand to mark or unmark it, or drag to paint several. Mixed hands count either way.
ranges-grade = Grade
ranges-clear = Clear
ranges-other = Another spot
ranges-retry = Try again
ranges-result = Result
ranges-score = of combos right (mixed hands count either way)
ranges-played-open = you opened
ranges-played-play = you played
ranges-wrong-open = opened, but it folds
ranges-wrong-play = played, but it folds
ranges-missed-open = missed open
ranges-missed-play = missed play
ranges-mixed-open = mixed: the solver sometimes opens
ranges-mixed-play = mixed: the solver sometimes plays
ranges-reviews = { $count ->
    [one] 1 wrong hand became a review.
   *[other] { $count } wrong hands became reviews.
}
ranges-perfect = All right. No new reviews.
ranges-grade-failed = The grade could not be saved. Try again.
ranges-unavailable = The preflop chart could not be opened.
