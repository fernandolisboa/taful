+++
id = "polarized-linear-ranges"
version = 1
title = "Polarized and linear ranges"
prerequisites = ["bet-sizing", "river-bluffing"]
tags = ["postflop", "strategy"]
glossary = ["polarized", "linear", "capped", "showdown-value", "bluff-catcher", "nut-advantage", "range-advantage"]
unlock = { quiz = "polarized-linear-ranges-quiz" }
minutes = 9
+++

# Polarized and linear ranges

You have seen that a small bet fits a linear range and a big bet fits a polarized one. Now the why, and how to tell which one you have.

## Three shapes

- **[Linear](term:linear):** the best hands from the top down, medium ones included. Many hands win a little when called.
- **[Polarized](term:polarized):** very strong hands and bluffs, with no middle. Medium hands stay in the check.
- **[Capped](term:capped):** a range without the strongest hands, because those would have played differently. A player who only called the flop on a draw-heavy board rarely has a set on the turn: many of them would have raised already.

The shape belongs to the range that takes the action, not to your hand. The question is "which hands do I bet here?", and only then "and this one?".

## Why the shape asks for the size

A medium hand bets to be called by worse and to fold out hands that still have equity. A small bet does both. With a big bet the worse hands fold, the better ones call, and the medium hand only loses what it had going for it: winning at showdown.

The nuts are the opposite: they stay ahead of the hands that call big, so they want the bigger pot. The bluff comes along, because a hand with no [showdown value](term:showdown-value) gives up nothing by not checking, and the big bet gets more folds.

Against a polarized range, almost everything the opponent holds becomes a [bluff-catcher](term:bluff-catcher): it beats the bluffs and loses to the value. That is the most uncomfortable seat in poker, and it is what the big bet wants to create.

## How many bluffs fit

On the river, the share of bluffs that makes a bluff-catcher break even equals its pot odds:

- a third-of-the-pot bet: {{ calc: pot_odds(pot=3, bet=1) | pct(0) }} bluffs;
- a pot-size bet: {{ calc: pot_odds(pot=1, bet=1) | pct(0) }};
- a 125% pot bet: {{ calc: pot_odds(pot=4, bet=5) | pct(0) }}.

The bigger the bet, the more bluffs the range can carry. On the flop and turn even more fit, because the bluffs still have equity and the caller may still face another bet.

## From linear to polarized, street by street

On the flop ranges are wide and many hands have similar equity: that is where small, frequent bets with almost the whole range come from. On each street the caller throws away their worst hands, and the bettor's medium hands lose customers. So the range that keeps betting grows polarized, and the bet grows with it.

## The two shapes in one hand

First the linear side. You are the small blind, you 3-bet, the button called, and you act first on K-T-3 with queens.

```spot
config: btn-sb-3bp
flop: Kc Td 3h
hero: SB Qh Qc
note: Your range is ahead here: AA, KK, TT and AK are far more yours than the button's, who would have 4-bet many of them. So almost the whole range can bet. Queens want the small bet or a check: worse pairs and draws call it. The pot-size bet belongs mostly to strong kings such as AK and KQ, and to bluffs that want folds.
```

Now the polarized side. Same flop, but you are the button. You called a small flop bet, the turn went check, check, and the river pairs the ten. The small blind checks again.

```spot
config: btn-sb-3bp
flop: Kc Td 3h
turn: 2c
river: Ts
line: SB:b500,BTN:c / SB:x,BTN:x / SB:x
hero: BTN 8h 8d
note: This is the middle of the range. A big bet here comes from trips, which the button has plenty of, and from hands that cannot win by checking, like QJ, the draw that missed. With eights, a big bet mostly folds out hands they already beat, and the better hands do not fold. So they take the free showdown.
```

## At the table

1. Does my range have an [advantage](term:range-advantage) with almost every hand, and does the opponent still have many weak ones? Think **small and often**.
2. Do I have more of the strongest hands (the [nut advantage](term:nut-advantage)), and does their range look capped? Think **big and less often**.
3. Is my hand medium? In the big plan it checks. If you catch yourself betting big "to see where I am", the hand is in the wrong part of the range.
