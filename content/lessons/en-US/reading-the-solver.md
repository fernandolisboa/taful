+++
id = "reading-the-solver"
version = 1
title = "Reading the solver"
prerequisites = ["gto-vs-exploit", "study-loop", "planning-three-streets"]
tags = ["strategy"]
glossary = ["solver", "mixed-strategy", "gto", "ev", "range", "rake", "exploit"]
unlock = { quiz = "reading-the-solver-quiz" }
minutes = 10
+++

# Reading the solver

Taful's grades come from a [solver](term:solver). Reading what it shows is worth more than memorizing what it does: the table never repeats the exact spot you studied.

## What it calculates

The solver plays two strategies against each other and adjusts both, over and over, until neither gains almost anything by changing alone. The result is an approximation of the [equilibrium](term:gto), not an opinion. But it is the equilibrium of a simplified game, and you need to know which one:

- **6-max, 100 bb**, with two players after the flop.
- **Fixed preflop ranges**, the ones in Taful's charts. If your opponent calls with twice as many hands, the right answer changes.
- **Few bet sizes.** The solver picks the best of the ones it was given, not the best possible.
- **No [rake](term:rake).** Taful's library was solved without the house fee. At a table with rake, every pot you win comes in smaller, so the calls that break even here lose a little there. When a tight spot is close between calling and folding, rake pushes toward the fold.

## The order to read in

1. **The range first.** The **Range** column says what the whole [range](term:range) does: does it bet a lot or a little? Big or small? This is the part you take to other flops.
2. **Your hand next.** The **Your hand** column says where it fits in that plan.
3. **The EV of each action.** The gap between the EVs says what a mistake costs. Many decisions that look hard cost almost nothing.
4. **The why.** Which worse hands call? Which better hands fold? If you cannot answer, you have not learned the spot yet.

## Positive EV does not mean a good play

In spots after the flop, the [EV](term:ev) on screen is counted from this decision on, and a fold is worth zero. What is already in the pot counts as a prize. So a hand can show a high EV on every action, even the worst one. Never read an EV alone: compare it with the best action's.

The small blind, in a 3-bet pot, bet small on A-6-3 and was called. The turn is a nine. Answer, then look down the whole EV column.

```spot
config: btn-sb-3bp
flop: Ac 6d 3h
turn: 9s
line: SB:b500,BTN:c /
hero: SB As Jh
note: Every action shows a positive EV, even the all-in. That only says your hand is good and there is already a big pot. The all-in is still the worst choice, because it throws away several big blinds compared with the check. That gap is what the grade measures.
```

## When it mixes

The solver often splits the same hand between two actions. That is a [mixed strategy](term:mixed-strategy), and it exists only because the two are worth almost the same. If one were clearly better, it would use only that one.

The small blind with aces on Q-7-2, first to act on the flop.

```spot
config: btn-sb-3bp
flop: Qc 7d 2h
hero: SB As Ah
note: Look at the EVs of the first two bets: almost the same. The small one is called by more hands, the half-pot one wins more from each, and the two effects cancel out. What the range says is more useful: here the small blind bets with almost everything, and almost never the full pot.
```

In a spot like this, neither one is a mistake against the reference, and the exact frequency is not what you need to memorize. Pick a simple rule and spend your attention on the spots where the EV really drops.

## Common reading mistakes

- **Copying one hand without looking at the range.** "The solver bets this pair" may be true only because the rest of the range makes the check work.
- **Taking a rare line seriously.** After an action almost nobody takes, the strategy has little calculation behind it. Distrust conclusions drawn from there.
- **Treating the frequency as a grade.** A rare action can cost almost nothing, and Taful's grade also looks at the EV.
- **Expecting the opponent to play this way.** The equilibrium is the base. Against a clear mistake, the [exploit](term:exploit) wins more.

## How to study a spot

Decide before you look, and say why. Then compare. Then change **one thing only**: another hand on the same flop, another turn, another size. What changed in the answer is the lesson. Ten spots studied this way are worth more than a hundred memorized answers.
