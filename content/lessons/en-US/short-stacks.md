+++
id = "short-stacks"
version = 1
title = "Short stacks"
prerequisites = ["spr-101", "fold-equity-101"]
tags = ["preflop", "formats"]
glossary = ["short-stack", "effective-stack", "spr", "fold-equity", "all-in", "implied-odds"]
unlock = { quiz = "short-stacks-quiz" }
minutes = 8
+++

# Short stacks

With a [short stack](term:short-stack), 40 bb or less, the hand ends sooner. There are fewer streets to think on and less room to fix a mistake, and the big decisions move to before the flop.

## How much is left

The button opens to 2.5 bb and the big blind calls. The [SPR](term:spr) on the flop, by [effective stack](term:effective-stack):

- **100 bb:** {{ calc: spr(stack=97.5, pot=5.5) | ratio }};
- **40 bb:** {{ calc: spr(stack=37.5, pot=5.5) | ratio }};
- **20 bb:** {{ calc: spr(stack=17.5, pot=5.5) | ratio }}.

In a 3-bet pot at 40 bb the number collapses: a 3-bet to 8 bb, called, leaves 32 bb behind a 16.5 bb pot, an SPR of {{ calc: spr(stack=32, pot=16.5) | ratio }}. There, top pair is usually enough to get all-in.

At 40 bb in a single-raised pot, three bets of 75% of the pot ask for {{ calc: mul(a=5.5, b=7.3125) | bb(1) }} from each player: more than the 37.5 bb left. At 20 bb, three half-pot bets ask for {{ calc: mul(a=5.5, b=3.5) | bb(1) }}, and only 17.5 bb are left. You do not need big bets to get all-in.

## Which hands go up and which go down

- **High cards and medium pairs go up.** Making top pair and going all the way with it is a good plan when the SPR is low.
- **Hands that live on [implied odds](term:implied-odds) go down,** like 76s and 54s: when they hit, there is not enough stack to pay for the wait.

Calling with a small pair to look for a set is the best example. The cutoff opens to 2.5 bb, you have 44 on the button and the blinds will fold. The set comes on {{ calc: flop_hit(outs=2) | pct(1) }} of flops, and each one has to earn another {{ calc: div(a=1.736, b=0.1176) | bb(0) }} for the call to break even on sets alone. At 100 bb that is within reach. At 20 bb it would be almost everything the opponent has left, every time.

## All-in as an answer

At around 20 bb, a normal 3-bet already commits the stack. Often the best 3-bet is the [all-in](term:all-in) itself: it uses all of your [fold equity](term:fold-equity) and makes sure you see all five cards.

You are in the big blind with 20 bb. The button opens to 2.5 bb, the small blind folds and you go all-in: you risk 19 bb to win the 4 bb in the middle.

- **If you never won when called,** they would have to fold {{ calc: alpha(pot=4, bet=19) | pct(0) }} of the time.
- **With 40% equity against the hands that call,** the called all-in has an EV of only {{ calc: call_ev(equity=0.4, pot=2.5, bet=19) | bb(1) }}, and {{ calc: alpha(pot=4, bet=2.8) | pct(0) }} folds already break even.

That is why the good hands for this all-in are the ones that still have a chance when called, like pairs and suited aces, and not any two cards.

## Before you open, think about the all-in

You open to 2.5 bb, the small blind folds and the big blind goes all-in. The equity you need to call depends on the effective stack:

- **20 bb:** {{ calc: pot_odds(pot=5.5, bet=17.5) | pct(0) }};
- **10 bb:** {{ calc: pot_odds(pot=5.5, bet=7.5) | pct(0) }}.

At 10 bb the price is so good that opening and folding is almost always throwing chips away. Decide first: if the hand cannot stand calling an all-in, maybe it should fold right away, or be the all-in itself. This is also why many players open smaller with short stacks, close to 2 bb: it costs less when you have to fold.

## The short stack rules both players

If you have 100 bb and the opponent has 25 bb, you both play 25 bb. Against that player use the ideas of this lesson, even if everyone else at the table is deep.

## In Taful

The table and the charts play 100 bb. You cannot train short stacks there yet, and the chart frequencies do not hold at 40 bb.
