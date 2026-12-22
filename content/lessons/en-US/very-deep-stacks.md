+++
id = "very-deep-stacks"
version = 1
title = "200 bb or more: playing for the stack"
prerequisites = ["deep-stacks", "four-bet-postflop"]
tags = ["preflop", "postflop", "formats"]
glossary = ["deep-stack", "spr", "five-bet", "geometric-sizing", "nut-advantage", "cooler", "bluff-catcher", "blocker"]
unlock = { quiz = "very-deep-stacks-quiz" }
minutes = 11
+++

# 200 bb or more: playing for the stack

In the [deep stacks](term:deep-stack) lesson you saw which hands go up and which go down. The question here is different: at 200 bb, **what has to happen for the whole stack to go in, and which hand do you want to hold when it does?**

## Every raise is one step

The [SPR](term:spr) on the flop sums up how much play is left. At 200 bb, one example of each pot, with the big blind out of position against the button:

- **single raise** to 2.5 bb: {{ calc: spr(stack=197.5, pot=5.5) | ratio }};
- **3-bet** to 12 bb: {{ calc: spr(stack=188, pot=24.5) | ratio }};
- **4-bet** to 27 bb: {{ calc: spr(stack=173, pot=54.5) | ratio }};
- **5-bet** to 62 bb: {{ calc: spr(stack=138, pot=124.5) | ratio }}.

Compare with what you already know from 100 bb: {{ calc: spr(stack=90.5, pot=19.5) | ratio }} in a 3-bet pot and {{ calc: spr(stack=79, pot=42.5) | ratio }} in a 4-bet pot. A deep 4-bet pot sits between the two. So the habit of "called 4-bet, overpair plays for the stack" no longer holds: a pair of queens that was a simple decision becomes a hard one over three streets.

## The 5-bet that is not all-in

In the previous lesson, the smaller 5-bet made no sense. At 200 bb it is back, because all-in has become too expensive for what it wins. There are 39.5 bb in the middle: the 12 bb of your 3-bet, the 4-bet to 27 bb and the small blind.

- **All-in:** risks 188 bb more. Leaving equity aside, it needs {{ calc: alpha(pot=39.5, bet=188) | pct(0) }} folds.
- **5-bet to 62 bb:** risks 50 bb more. It needs {{ calc: alpha(pot=39.5, bet=50) | pct(0) }}.

And now you can fold. If the opponent goes all-in, you need {{ calc: pot_odds(pot=124.5, bet=138) | pct(0) }}. A5s, a good bluff because it is a [blocker](term:blocker) to AA and AK, has {{ calc: equity_vs_range(hero="As5s", villain="AA,KK", board="") | pct(0) }} against AA and KK: it bets, gets raised and lets go.

The same math is a warning about strong hands. Against a 200 bb all-in made only with AA and KK, QQ has {{ calc: equity_vs_range(hero="QsQd", villain="AA,KK", board="") | pct(0) }}, and an offsuit AK {{ calc: equity_vs_range(hero="AsKd", villain="AA,KK", board="") | pct(0) }}. Even KK depends on the read: {{ calc: equity_vs_range(hero="KsKd", villain="AA,KK", board="") | pct(0) }} against that range, {{ calc: equity_vs_range(hero="KsKd", villain="AA,KK,QQ,AK", board="") | pct(0) }} if QQ and AK are in it too.

## The money goes in with a raise

In a single-raised pot, the [geometric size](term:geometric-sizing) to play 200 bb over three streets is {{ calc: geometric_bet(pot=5.5, stack=197.5, streets=3) | pct(0) }} of the pot on each one. Almost nobody bets like that, and almost nobody calls.

With a raise on the flop, everything changes. The button bets 4 bb, the big blind raises to 14 bb and gets called: 33.5 bb in the pot and 183.5 bb behind, an SPR of {{ calc: spr(stack=183.5, pot=33.5) | ratio }}. That is still two bets of {{ calc: geometric_bet(pot=33.5, stack=183.5, streets=2) | pct(0) }} of the pot, but now it is possible.

Two rules follow:

- **With the huge hand, raise early.** Just calling the flop with a set and waiting for the river leaves a pot too small for the stack behind.
- **Facing a raise, ask what comes next.** The flop raise costs 10 bb. What it announces is the two bets after it.

## One pair against the whole stack

The flop is J-8-5 with three suits, and you have AA. Someone wants to play for the stack. Against a range with draws and worse pairs, such as KK, QQ, AJs, KJs, T9s, 97s and 76s next to the sets and J8s, you have {{ calc: equity_vs_range(hero="AsAd", villain="JJ,88,55,J8s,KK,QQ,AJs,KJs,T9s,97s,76s", board="Jc8d5h") | pct(0) }}. Against the sets, J8s and a single draw, T9s, {{ calc: equity_vs_range(hero="AsAd", villain="JJ,88,55,J8s,T9s", board="Jc8d5h") | pct(0) }}.

The first range belongs to someone with 40 bb. The second looks much more like someone putting in 200 bb. Your hand is the same. The stack picked the range.

That does not mean folding overpairs to the first raise. It means treating them as expensive [bluff-catchers](term:bluff-catcher): call in position, prefer a pot that grows slowly, and do not be the one who makes the last raise.

## Whoever has the nuts is in charge

More equity on average lets you bet often, at any depth. Betting big takes the [nut advantage](term:nut-advantage), and at 200 bb it counts for even more: only the player who can hold the best possible hand can threaten the whole stack. Before an overbet, ask two questions:

1. **What is the nuts on this board, and who has more of it?** On a low, connected flop, it is often the player who just called before the flop.
2. **Does my hand beat what calls this bet?** A medium flush beats almost everything that calls half the pot. Against someone who calls twice the pot, it often loses.

On the other side, a big bluff needs a card that takes the nuts away from the opponent. The ace of the suit on a board with three cards of that suit is the classic example: they cannot have the best flush, and you can pretend you do.

## Coolers happen

Sometimes both hands are huge and the stack goes in no matter what. That is a [cooler](term:cooler): set against a bigger set, flush against a bigger flush. At 200 bb it costs twice as much. The way to suffer less is not to fold sets. It is to enter fewer pots with hands that make the second-best hand: low flushes, the low end of a straight, weak two pairs.

Keep the two apart when you review a hand. Set against a bigger set is a cooler. One pair against a set for 200 bb is almost always a mistake.

## Before you sit down

- **Check who covers you.** Only the stacks of players who are also deep matter, and so does their seat. The best spot is having position on someone with a lot of chips who plays too many hands.
- **If 200 bb scares you, play 100.** A player who is uncomfortable folds what they should call. Buying in for less or leaving the table is a good decision, not cowardice.

## In Taful

The table, the charts and the library play 100 bb. The 3-bet, 4-bet and 5-bet sizes in this lesson are examples to do the math with, not a solver recommendation.
