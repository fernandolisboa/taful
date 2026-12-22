+++
id = "geometric-sizing"
version = 1
title = "Geometric sizing"
prerequisites = ["planning-three-streets", "three-bet-pots", "overbets"]
tags = ["postflop", "math"]
glossary = ["geometric-sizing", "spr", "polarized", "bluff-catcher", "range-advantage"]
unlock = { quiz = "geometric-sizing-quiz" }
minutes = 9
+++

# Geometric sizing

You have the best hand and want the whole stack in the pot by the river. What size do you bet on each street? [Geometric sizing](term:geometric-sizing) answers: the same fraction of the pot on every street that is left, chosen so the last bet is exactly what remains.

## The math

Every called bet multiplies the pot: a half-pot bet doubles it, a pot-size bet triples it. So only the [SPR](term:spr) and the number of streets left decide the fraction:

- **Single-raised pot** (5.5 bb in the pot, 97.5 bb behind), three streets: {{ calc: geometric_bet(pot=5.5, stack=97.5, streets=3) | pct(0) }} of the pot on each.
- **3-bet pot** (20 bb in the pot, 90.5 bb behind), three streets: {{ calc: geometric_bet(pot=20, stack=90.5, streets=3) | pct(0) }}.
- **The same 3-bet pot** after check, check on the flop, two streets: {{ calc: geometric_bet(pot=20, stack=90.5, streets=2) | pct(0) }}.

That is why one pair rarely plays for stacks in a single-raised pot: it would take three bets bigger than the pot. And it is why a street of checks costs a huge hand so much.

Nobody works out cube roots at the table. Keep two reference points for two streets: with an SPR of {{ calc: spr(stack=15, pot=10) | ratio }}, half pot and half pot; with an SPR of {{ calc: spr(stack=40, pot=10) | ratio }}, pot and pot.

## Why equal fractions

Picture a [polarized](term:polarized) range against a range of [bluff-catchers](term:bluff-catcher). The caller defends less the bigger the bet is. Bet too little early and a giant bet is left for the river, one that gets called rarely. Start too big and you lose the calls early. Splitting the growth evenly is how the whole pot reaches the river most often.

## Redo the math on every street

The 3-bet pot again: 20 bb in the pot, 90.5 bb behind.

1. You bet half the pot on the flop and are called. The pot is {{ calc: mul(a=20, b=2) | bb(0) }} with {{ calc: add(a=90.5, b=-10) | bb(1) }} behind. For two streets: {{ calc: geometric_bet(pot=40, stack=80.5, streets=2) | pct(0) }} of the pot.
2. If you bet a quarter of the pot instead, the pot is smaller, {{ calc: mul(a=20, b=1.5) | bb(0) }}, with {{ calc: add(a=90.5, b=-5) | bb(1) }} behind. Now it is {{ calc: geometric_bet(pot=30, stack=85.5, streets=2) | pct(0) }} on each street.

Starting small does not rule out the river all-in: it only asks for bigger bets later. In a 3-bet pot, a quarter of the pot on the flop and three quarters on the turn still leave a normal river.

See it in the cards. You are the small blind with kings on Q-7-2. You bet a quarter of the pot, were called, and the turn is a four. There are 30 bb in the pot and 85.5 bb behind: the math of item 2.

```spot
config: btn-sb-3bp
flop: Qc 7d 2h
turn: 4s
line: SB:b500,BTN:c /
hero: SB Kh Kd
note: Both big sizes work: 75% of the pot is close to geometric, and 125% grows even faster. The button's top pairs, such as KQ and QJ, call both. The third-of-the-pot bet would leave more than a pot-size bet for the river.
```

You bet 75% of the pot and were called. The river is a nine. There are 75 bb in the pot and {{ calc: add(a=85.5, b=-22.5) | bb(0) }} behind.

```spot
config: btn-sb-3bp
flop: Qc 7d 2h
turn: 4s
river: 9h
line: SB:b500,BTN:c / SB:b2250,BTN:c /
hero: SB Kh Kd
note: The plan is complete: the all-in is now smaller than the pot, a size the button's queens still have to call often. Had the turn been checked, this bet would be nearly three times the pot, or the stack would not go in.
```

## When not to use it

- **Your hand does not want the whole stack.** Geometric sizing belongs to hands that are happy with three calls and to the bluffs that go with them. A medium top pair wants one or two smaller bets.
- **Your range is not polarized yet.** On the flop, with a [range advantage](term:range-advantage) in almost every hand, the small bet with the whole range usually earns more. The growth is left for the turn and river.
- **The card changed the board.** If the turn completed the draws, the three-street plan is over. Redo the math with the hand you have now.
- **The opponent calls too much or too little.** Against someone who calls any amount, bet the most they will call. Geometric is the starting point against someone who defends well.

## At the table

Before you bet, ask three questions: how much is behind, how many streets are left, and whether this hand wants it all in. If it does, compare the size you had in mind with the geometric one. If yours is much smaller, look at the bet it leaves for the river: bigger than the pot? Then grow now.
