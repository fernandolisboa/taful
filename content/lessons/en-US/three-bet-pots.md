+++
id = "three-bet-pots"
version = 1
title = "3-bet pots after the flop"
prerequisites = ["polarized-linear-ranges", "facing-a-3bet", "spr-101"]
tags = ["postflop", "strategy"]
glossary = ["three-bet", "spr", "range-advantage", "nut-advantage", "c-bet", "capped"]
unlock = { quiz = "three-bet-pots-quiz" }
minutes = 9
+++

# 3-bet pots after the flop

A [3-bet](term:three-bet) pot is not a normal pot with more chips. The ranges are narrower, there is less stack behind for each chip in the pot, and the same mistake costs a lot more.

## What changes in the math

The button opens, the small blind 3-bets to 9.5 bb and the button calls: 20 bb in the pot and 90.5 bb behind. The [SPR](term:spr) is {{ calc: spr(stack=90.5, pot=20) | ratio }}. In a single-raised pot, button against big blind, it is {{ calc: spr(stack=97.5, pot=5.5) | ratio }}.

In practice:

- **Three normal bets put the stack in.** Top pair with a good kicker, which rarely wants to play for stacks in a single-raised pot, often does here.
- **Draws have less to win later.** Little stack is left behind for implied odds. Calling with a small pair just to hit a set loses value: it needs to win without the set too.
- **A small bet already weighs.** A quarter of the pot is {{ calc: div(a=20, b=4) | bb(0) }}, almost the whole pot of a single raise.

## Who has what

The 3-bettor has the big pairs and AK. The caller has almost no JJ or better, because those pairs would have 4-bet: their range is [capped](term:capped) at the top, but full of medium and small pairs, broadways and aces.

That decides the flops:

- **High (ace, king or queen):** the flop belongs to the 3-bettor, who has the [range advantage](term:range-advantage) and the best pairs.
- **Low and connected (8-6-5, 9-8-7):** the overpairs are still the 3-bettor's, but the sets are split and the caller has far more hands with a straight or one card away from it. The [nut advantage](term:nut-advantage) shrinks or changes hands.

## On a high flop: small, with almost everything

Ahead with almost every hand, the quarter-pot bet does the job: the caller folds what missed completely, and the rest pays a low price with worse hands. Your specific hand matters less than it seems.

You are the small blind with tens on an ace-high flop.

```spot
config: btn-sb-3bp
flop: Ac 6d 3h
hero: SB Tc Td
note: Tens lose to every ace, and the small bet is still good. The button folds two high cards with no pair, such as offsuit KQ and KJ, which still had a chance to pass you. And they call with smaller pairs. The check costs almost nothing either. The mistake is the pot-size bet: then mostly aces call.
```

## On a low, connected flop: mind the turn

Not every low flop is the same. On 8-6-5 the caller has almost no made straights yet and many high cards that fold or call while behind: the small [c-bet](term:c-bet) is still good. On 9-8-7 they already have JT in the range, and checking becomes the most common play.

The expensive mistake comes later: betting on by habit. On 8-6-5, the player who called the flop bet is left with pairs, sets and draws, and some turn cards help almost only them.

You are the small blind with queens on 8-6-5. You bet small, were called, and the turn is a seven.

```spot
config: btn-sb-3bp
flop: 8c 6d 5h
turn: 7s
line: SB:b500,BTN:c /
hero: SB Qh Qd
note: Now any nine or four makes a straight, and the button has far more of those cards than you do. Your overpair has less to gain from a bet: worse hands fold or are one card from passing you, and straights never fold. The bigger the bet, the costlier the mistake. Here almost the whole range checks, even as the 3-bettor. Compare it with a high turn, such as a king, where the small blind goes back to betting a lot.
```

## When you are the caller

- **Do not over-fold to the small bet.** Against a quarter of the pot, the minimum defense frequency is {{ calc: mdf(pot=4, bet=1) | pct(0) }}. Pairs, draws and even two high cards with a backdoor draw continue. Use that number as a reference, not a target: on an ace-high flop, where the 3-bettor is ahead, even the solver folds more than that.
- **Use your position.** If the 3-bettor checks the turn, bet your good hands and some bluffs, and see the river for free with the medium ones. Do not bet on autopilot: a good player keeps strong hands in that check.
- **Decide early with top pair.** With an SPR near {{ calc: spr(stack=90, pot=20) | ratio }}, folding top pair with a good kicker to every big bet is folding too much.

## The other side of position

When the 3-bet comes from the button against the cutoff, the stronger range also acts last. It can check back its medium hands and see the next card for free, and on an ace-high flop it does so a lot. Out of position, as the small blind, a check does not guarantee a free card. So you need to keep strong hands in it: that is the subject of "Protecting the checking range".
