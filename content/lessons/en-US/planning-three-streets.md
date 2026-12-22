+++
id = "planning-three-streets"
version = 1
title = "Planning the three streets"
prerequisites = ["polarized-linear-ranges", "turn-play", "spr-101"]
tags = ["postflop", "strategy"]
glossary = ["barrel", "spr", "semi-bluff", "showdown-value", "value-bet"]
unlock = { quiz = "planning-three-streets-quiz" }
minutes = 10
+++

# Planning the three streets

Players who decide one street at a time reach the river with the wrong pot and the wrong hand. Before you bet the flop, think about the turn and river you want to play.

## The pot grows fast

Every called bet goes into the pot twice. With three called bets starting from a 5.5 bb pot (button against big blind):

- **a third of the pot on each street:** the pot reaches about {{ calc: mul(a=5.5, b=1.667) | bb(0) }} on the turn, {{ calc: mul(a=5.5, b=2.779) | bb(0) }} on the river and {{ calc: mul(a=5.5, b=4.63) | bb(0) }} at the end;
- **75% of the pot on each street:** {{ calc: mul(a=5.5, b=2.5) | bb(0) }}, {{ calc: mul(a=5.5, b=6.25) | bb(0) }} and {{ calc: mul(a=5.5, b=15.625) | bb(0) }}.

The flop size already weighs on how much can go in by the river: start small and you have to grow more later. That is why the plan starts there, with the [SPR](term:spr) in mind.

## How many streets of value?

Ask how many bets your hand can make and still be called by worse:

- **Three:** sets, two pair, an overpair or strong top pair on a dry board. Start building the pot now.
- **Two:** top pair with a medium kicker. Choose which: flop and turn, or flop and river with a check in between.
- **One:** second pair and medium pairs. One small bet or a check, then [showdown value](term:showdown-value).
- **None:** it is a check, or it is a bluff.

The count is about the calls you will get, not how strong the hand looks. Top pair can be worth three streets on a dry board and sometimes only one on a board where everything got there. SPR and size count too: with a low SPR, top pair easily makes three bets; with a high SPR, three big bets ask for more than one pair, and the third street of a strong top pair is usually smaller.

## Pick bluffs by their turns

A good flop bluff is one with good turns to continue on: a [semi-bluff](term:semi-bluff) with a draw, or high cards that can become the best pair. Make the list before you bet:

1. On which cards do I bet again, because I improved or because the card helps my range?
2. On which cards do I give up?
3. If I reach the river with nothing, is this hand a good bluff, or does it block their folds?

If the first list is almost empty, prefer checking this hand and let another one do the bluffing.

## The same hand, street by street

You are the small blind in a 3-bet pot with queen-jack of hearts on K-T-3: an open-ended straight draw and no pair. Before you act, make the list: which turns do you like?

```spot
config: btn-sb-3bp
flop: Kc Td 3h
hero: SB Qh Jh
note: Any ace or nine makes the nuts, so this hand has good turns, and when called it still has equity. It wants to bet. The plan: keep betting on cards that improve you or change nothing, and stop at the river if nothing came.
```

You bet small and were called. The turn is the five of spades: it changes nothing.

```spot
config: btn-sb-3bp
flop: Kc Td 3h
turn: 5s
line: SB:b500,BTN:c /
hero: SB Qh Jh
note: The plan said to bet the cards that change nothing. The draw is still there, the button's pairs below a ten get less comfortable, and a check wins almost nothing at showdown. The overbet is not the best choice here: the button still has many kings that do not fold.
```

You bet three quarters of the pot and were called again. The river is the eight of spades. You have queen-high.

```spot
config: btn-sb-3bp
flop: Kc Td 3h
turn: 5s
river: 8s
line: SB:b500,BTN:c / SB:b2250,BTN:c /
hero: SB Qh Jh
note: Here the plan says stop. The button called twice, and your queen and jack block the hands that would fold now: the draws that missed just like yours. Checking and losing is part of the plan, not a failure of it.
```

## The plan changes, but it exists

Planning is not promising three [barrels](term:barrel). It is knowing in advance what would make you stop. A card that completes the draws, a raise, or a call from someone who rarely calls are reasons to redo the math. "I already put a lot of money in" is not.
