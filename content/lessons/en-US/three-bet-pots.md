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

- **Two or three normal bets put the stack in.** Top pair with a good kicker, which wants two streets in a single-raised pot, often plays for stacks here.
- **Draws have less to win later.** Little stack is left behind for implied odds. Calling with a small pair just to hit a set loses value.
- **A small bet already weighs.** A quarter of the pot is {{ calc: div(a=20, b=4) | bb(0) }}, almost the whole pot of a single raise.

## Who has what

The 3-bettor has the big pairs and AK. The caller has almost no JJ or better, because those pairs would have 4-bet: their range is [capped](term:capped) at the top, but full of medium and small pairs, broadways and aces.

That decides the flops:

- **High (ace, king or queen):** the flop belongs to the 3-bettor, who has the [range advantage](term:range-advantage) and the best pairs.
- **Low and connected (8-6-5, 7-6-4):** the overpairs are still the 3-bettor's, and the caller misses a lot with two high cards. But the straights and the two pairs are almost all the caller's. The [nut advantage](term:nut-advantage) shrinks, and one turn card can flip the board.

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

The small [c-bet](term:c-bet) still works on the flop, because the caller has many high cards that missed. The expensive mistake comes later: betting on by habit. The player who called the flop bet is left with pairs, draws and straights, and some turn cards help almost only them.

You are the small blind with queens on 8-6-5. You bet small, were called, and the turn is a seven.

```spot
config: btn-sb-3bp
flop: 8c 6d 5h
turn: 7s
line: SB:b500,BTN:c /
hero: SB Qh Qd
note: Now any nine or four makes a straight, and the button has far more of those cards than you do. Your overpair lost most of the customers it had: worse hands fold or are one card from passing you, and better ones raise. Here the whole range checks, even as the 3-bettor. Compare it with a high turn, such as a king, where the small blind goes back to betting a lot.
```

## When you are the caller

- **Do not over-fold to the small bet.** Against a quarter of the pot, the minimum defense frequency is {{ calc: mdf(pot=4, bet=1) | pct(0) }}. Pairs, draws and even two high cards with a backdoor draw continue.
- **Use your position.** If the 3-bettor checks the turn, their range lost some of its strong hands. It is your turn to bet.
- **Decide early with top pair.** With an SPR near {{ calc: spr(stack=90, pot=20) | ratio }}, folding top pair with a good kicker to every big bet is folding too much.

## The other side of position

When the 3-bet comes from the button against the cutoff, the stronger range also acts last. It can bet even more often on high flops, and check back its medium hands to see the river cheaply. Out of position, as the small blind, you need to check more and keep strong hands in that check: that is the subject of "Protecting the checking range".
