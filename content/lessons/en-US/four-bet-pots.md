+++
id = "four-bet-pots"
version = 1
title = "4-bets and low-SPR pots"
prerequisites = ["facing-a-3bet", "spr-101"]
tags = ["preflop", "postflop"]
glossary = ["four-bet", "five-bet", "spr", "blocker"]
unlock = { quiz = "four-bet-pots-quiz" }
minutes = 6
+++

# 4-bets and low-SPR pots

At 100 bb a [4-bet](term:four-bet) commits a big part of the stack. Plan the whole hand before you make it.

## The numbers

The big blind 3-bets to 9.5 bb, the button 4-bets to 21 bb and the big blind calls. The pot is about 42.5 bb with 79 bb behind: an [SPR](term:spr) of {{ calc: spr(stack=79, pot=42.5) | ratio }}. With an SPR under 2, top pair is usually happy to get all the money in on the flop.

Compare a single-raised pot (SPR {{ calc: spr(stack=97.5, pot=5.5) | ratio }}) or a called 3-bet out of position (about {{ calc: spr(stack=90.5, pot=19.5) | ratio }}).

## Facing a 4-bet

Against a 4-bet you can fold, call, or move all-in (a [5-bet](term:five-bet)). Stay in the same hand: you 3-bet from the big blind and the button made it 21 bb. This is what Taful's chart does:

- **All-in, about 16% of the time:** AA, KK and almost always AK.
- **Call, about 52%:** QQ, JJ, TT, most of the lower pairs, AQ and suited hands such as AJs, ATs and KQs. The price is good: 11.5 bb more, which needs {{ calc: pot_odds(pot=19.5, bet=11.5) | pct(0) }} equity.
- **Fold, about 32%:** the rest, such as AJo, KQo and JTs. A 3-bet bluff that gets 4-bet usually folds.

Why does QQ only call? Because of who calls an all-in: AA, KK, QQ, suited AK and a few TT. Against those hands QQ has {{ calc: equity_vs_range(hero="QsQd", villain="AA,KK,QQ,TT:0.4,AKs", board="") | pct(0) }}, and the all-in makes most of the hands QQ beats, such as JJ, fold. AK is different: it is a [blocker](term:blocker) to AA and KK, and it often misses the flop, so it gains more from seeing all five cards.

## The seat changes the answer

That range is for the blinds against the button. In other seats the answer changes:

- **Against a 4-bet from UTG:** the range you face is tighter, so from the big blind even KK and AK just call, and JJ mostly folds.
- **On the button against the cutoff:** when the chart 3-bets A5s, which is not every time, it almost always answers the 4-bet with an all-in. That is a bluff with an ace blocker.
- **Blind against blind:** ranges are wide, and QQ goes all-in too, along with some A5s.

## 4-bet bluffs

4-bet bluffs need blockers more than playability. From the button against the big blind, the chart uses some KJs and KTs: the king blocks KK and AK. A5s blocks AA and AK, but there it earns more by calling the 3-bet in position. From UTG, against a 3-bet from the blinds, A5s does become a 4-bet bluff.

Keep them few; most players do not 3-bet enough to make many 4-bet bluffs profitable.

## After the flop

With an SPR below 2, the main question on the flop is simple: is this hand good enough to stack off? Overpairs and top pair with a good kicker usually are. Small c-bets are common, because one bet and a shove already put the stacks in.
