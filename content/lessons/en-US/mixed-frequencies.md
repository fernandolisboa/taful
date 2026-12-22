+++
id = "mixed-frequencies"
version = 1
title = "Why the solver mixes"
prerequisites = ["reading-the-solver", "bluff-catching", "alpha-101"]
tags = ["strategy", "ranges"]
glossary = ["ev", "mixed-strategy", "indifference", "bluff-catcher", "gto", "exploit", "alpha"]
unlock = { quiz = "mixed-frequencies-quiz" }
minutes = 9
+++

# Why the solver mixes

You already know that a [mixed strategy](term:mixed-strategy) only appears when two actions are worth almost the same. The more useful question is still open: **who makes them worth the same?** The answer is the opponent, and that is what tells you when you can stop mixing.

## Indifference

The pot is 10 bb on the river. You bet 5 bb with a hand that never wins when called. What the bluff earns, compared with giving up, depends only on how often the opponent folds:

- **folds {{ calc: alpha(pot=10, bet=5) | pct(0) }}, the [alpha](term:alpha):** {{ calc: bluff_ev(folds=0.33333333, pot=10, bet=5) | bb(1) }};
- **folds 40%:** {{ calc: bluff_ev(folds=0.4, pot=10, bet=5) | bb(1) }};
- **folds 25%:** {{ calc: bluff_ev(folds=0.25, pot=10, bet=5) | bb(2) }}.

In the first case, bluffing and giving up are worth the same. That is called [indifference](term:indifference). The opponent chose how often to call precisely so that your bluff earns nothing. You do the same to them: you bluff just enough that their call earns nothing either.

The [equilibrium](term:gto) is that lock on both sides. If one player leaves the right amount, the other stops being indifferent, and their mix turns into a single action.

## What the mix protects

Against an opponent in equilibrium, any of the mixed actions will do with that hand: your [EV](term:ev) is almost the same. The frequency is not there to win more now. It is there so that nobody beats you by finding your pattern:

- If you **always** bluff with that hand and the ones like it, they start calling everything.
- If you **never** bluff, they fold every bluff-catcher and your value bets stop getting paid.

That is why a frequency mistake is different from an action mistake. Picking the wrong action costs EV right away. Getting the frequency wrong only costs when someone notices and changes their play because of it.

## The same hand, two opponents

You are the button in a 3-bet pot on K-8-3, with a pair of nines. The small blind bet small on the flop, both checked the turn, and now they bet 75% of the pot on the river. The price asks for {{ calc: pot_odds(pot=30, bet=22.5) | pct(0) }} wins. First against the reference.

```spot
config: btn-sb-3bp
flop: Kc 8d 3h
turn: 5s
river: 2c
line: SB:b500,BTN:c / SB:x,BTN:x / SB:b2250
hero: BTN 9d 9c
note: Calling and folding are worth almost the same, and that is why the hand splits between the two. Their value bets, such as QQ, JJ and TT, beat you; their bluffs, such as AT and A9, lose. They mix the two in the amount that leaves your nines with no profit. Raising is another story: almost no worse hand calls, and it costs a lot.
```

Now the same hand, the same board and the same bet, against the maniac.

```spot
config: btn-sb-3bp
flop: Kc 8d 3h
turn: 5s
river: 2c
line: SB:b500,BTN:c / SB:x,BTN:x / SB:b2250
hero: BTN 9d 9c
opponent: maniac
note: The indifference is gone. The maniac gets here with too many ace-high hands, such as AQ and AJ, and bluffs more than the price allows. The call now wins on average, and there is no reason to fold part of the time. The frequencies on screen change too: on the river, the equilibrium is recalculated with the hands they brought here. What decides are the EVs, which count how they really play. Against the nit the result is the opposite: they almost never bluff here, and the same call becomes a huge mistake.
```

## How to mix at the table

Nobody plays 37% of anything. What works:

1. **Simplify.** If two actions are worth almost the same, pick the one you play better on later streets and always use it. Against someone who is not paying attention, that costs almost nothing.
2. **Mix by card, not by mood.** Against someone who is paying attention, split by suit or by kicker: "I bluff the spade version, I give up with the others". That gives a steady frequency with no draw.
3. **If you want to draw, use something outside you**, such as the second hand of a clock. "Mixing by feel" tends to become "bluffing when I am winning".

## When not to mix

- **When the EVs are different.** That is not a mix, it is a mistake.
- **When you have a read.** A clear tendency in the opponent breaks the indifference. Pick the side that wins and stay there: that is the [exploit](term:exploit).

The next lesson shows how to calculate that side.
