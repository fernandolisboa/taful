+++
id = "four-bet-postflop"
version = 1
title = "4-bet pots after the flop"
prerequisites = ["four-bet-pots", "three-bet-pots", "geometric-sizing"]
tags = ["preflop", "postflop"]
glossary = ["four-bet", "five-bet", "capped", "spr", "geometric-sizing", "nut-advantage", "fold-equity"]
unlock = { quiz = "four-bet-postflop-quiz" }
minutes = 10
+++

# 4-bet pots after the flop

You already know that a [4-bet](term:four-bet) pot has a low SPR and that an overpair usually plays for the stack. The hard questions are still open: what each player can still have, why the bet is so small, and what to do when you missed.

The hand of this lesson: the button opens, the big blind 3-bets to 9.5 bb, the button 4-bets to 21 bb and the big blind calls. There are 42.5 bb in the pot and 79 bb behind.

## Why the 5-bet is all-in

At 100 bb, whoever wants to raise again goes all-in. A smaller [5-bet](term:five-bet) looks cheaper, but it is not:

- **You can no longer fold.** If the big blind raises to 45 bb and the button goes all-in, 55 bb more buys a final pot of 200.5 bb. The big blind needs only {{ calc: pot_odds(pot=90.5, bet=55) | pct(0) }} equity. Against AA, KK, QQ and AK, even 76s has {{ calc: equity_vs_range(hero="7s6s", villain="AA,KK,QQ,AK", board="") | pct(0) }}. The smaller raise was already an all-in, just announced in advance.
- **The minimum raise is a gift.** Against a 5-bet to 32.5 bb, the button calls 11.5 bb into a pot that already has 54 bb: that needs {{ calc: pot_odds(pot=42.5, bet=11.5) | pct(0) }}, and the button has position too.
- **All-in sees all five cards.** AK often misses the flop and has to give up. By going all-in it realizes all of its equity, and it also wins the pot when the opponent folds: that [fold equity](term:fold-equity) is a good part of the profit.

On the other side, the math is tight. To call 79 bb, the button needs {{ calc: pot_odds(pot=42.5, bet=79) | pct(0) }}. If the big blind goes all-in only with AA, KK and AK, an offsuit AK has {{ calc: equity_vs_range(hero="AsKd", villain="AA,KK,AK", board="") | pct(0) }}, and QQ has {{ calc: equity_vs_range(hero="QsQd", villain="AA,KK,AK", board="") | pct(0) }}. QQ is almost break-even. Calling with AK has an EV of {{ calc: call_ev(equity=0.371, pot=42.5, bet=79) | bb(1) }}: folding is better. In Taful's chart the big blind's all-in is exactly that range, and the button calls with QQ, suited AK and part of TT, and folds offsuit AK. If the player also goes all-in with bluffs, AK calls again.

With deeper stacks the math changes, and the smaller 5-bet comes back. That belongs to the next lesson.

## Who gets to the flop with what

Look at Taful's chart for this sequence. It separates the two ranges clearly:

- **The big blind who calls** has no AA or KK, and almost never AK: those hands went all-in. They have QQ, JJ, TT, medium and low pairs, AQ and suited hands such as AJs and KQs. The range is [capped](term:capped).
- **The button** has AA, KK, QQ, JJ, TT, AK and a few bluffs, such as KJs and KTs.

Why does the big blind call with a pair of fives? The price: it is 11.5 bb more, and they need {{ calc: pot_odds(pot=19.5, bet=11.5) | pct(0) }}. The gain over folding is small, and it disappears if the 4-bet is a little bigger.

## Three kinds of flop

- **With an ace or a king:** it belongs to the button. AA and KK are theirs alone, and so is AK, almost always. QQ on a K-7-2 flop has {{ calc: equity_vs_range(hero="QsQd", villain="AA,KK,QQ,JJ,TT:0.9,AKs,AKo:0.8,KJs:0.5,KTs:0.3", board="Kc7d2h") | pct(0) }} against their range.
- **Queen or jack high:** more even. On a queen-high flop the big blind has AQ and KQ, plus the lower sets. The button still has AA and KK.
- **Low, like 9-7-4:** the best overpairs, AA and KK, are the button's alone, but the sets all belong to the big blind. The [nut advantage](term:nut-advantage) is no longer the button's, and their AK still has nothing: {{ calc: equity_vs_range(hero="AsKd", villain="QQ,JJ,TT,99,88,77,66,55,44:0.6,AQs,AJs,ATs,A9s,KQs,KJs:0.67,AQo", board="9c7d4h") | pct(0) }} against the caller's range.

The percentages use what the chart does before the flop, without counting future bets.

## Why bet so little

With an [SPR](term:spr) of {{ calc: spr(stack=79, pot=42.5) | ratio }}, the [geometric size](term:geometric-sizing) for three streets is {{ calc: geometric_bet(pot=42.5, stack=79, streets=3) | pct(0) }} of the pot. Three bets of a third of the pot already put the whole stack in. Nobody needs a big bet to get there.

And the small bet does the job. The caller's range has many hands just waiting for a reason to fold, such as AJ on a king-high flop, and many hands that are behind and still call a quarter of the pot, such as JJ on the same flop. Half the pot already leaves a stack smaller than the pot for the turn, and it scares off exactly those hands.

On low flops, the button does not have to bet everything. AK in position can check and see the turn for free.

## The turn decides

The button bet 10.5 bb on the flop and got called: 63.5 bb in the pot and {{ calc: add(a=79, b=-10.5) | bb(1) }} behind. There are two plans:

1. **Two bets:** {{ calc: geometric_bet(pot=63.5, stack=68.5, streets=2) | pct(0) }} of the pot on the turn and the same on the river. This is the plan for AA and KK on a dry board, where worse hands call twice.
2. **All-in now:** {{ calc: geometric_bet(pot=63.5, stack=68.5, streets=1) | pct(0) }} of the pot. Better when the board has draws, or with a draw of your own that gains a lot from a fold.

What almost never works is betting half the stack and folding to the all-in. If you bet 34 bb and face an all-in, 34.5 bb more buys a final pot of 200.5 bb: you need {{ calc: pot_odds(pot=131.5, bet=34.5) | pct(0) }}. Before betting the turn, decide whether the hand goes all the way.

## When you are the caller

- **Do not fold too much on the flop.** Against a quarter of the pot you need {{ calc: pot_odds(pot=4, bet=1) | pct(0) }} equity. TT and JJ on a king-high flop continue once. The second bet is the one that deserves respect.
- **Think about the turn range, not the 4-bet range.** JJ on 9-7-4-2 has {{ calc: equity_vs_range(hero="JsJd", villain="AA,KK,QQ,JJ,TT:0.9,AKs,AKo:0.8,KJs:0.5,KTs:0.3", board="9c7d4h2s") | pct(0) }} against everything the button had before the flop. If they go all-in on the turn only with AA, KK and QQ, it is {{ calc: equity_vs_range(hero="JsJd", villain="AA,KK,QQ", board="9c7d4h2s") | pct(0) }}. If AK comes along, {{ calc: equity_vs_range(hero="JsJd", villain="AA,KK,QQ,AK", board="9c7d4h2s") | pct(0) }}, and calling a pot-sized all-in needs {{ calc: pot_odds(pot=1, bet=1) | pct(0) }}. The whole decision is whether they keep betting with AK.
- **A set is in no hurry.** With an SPR under 2, the money goes in by itself. On a dry flop, just call and let them bet again.

## In Taful

The table trains the 4-bet and the response to it before the flop. The library has no 4-bet pots after the flop yet: that is why this lesson has no hand to play. The ideas here come from the chart's ranges and from the SPR math.
