+++
id = "population-tendencies"
version = 1
title = "Population tendencies"
prerequisites = ["gto-vs-exploit", "bluff-catching", "variance-downswings"]
tags = ["strategy"]
glossary = ["population-tendency", "exploit", "bluff-catcher", "value-bet", "thin-value", "pot-odds"]
unlock = { quiz = "population-tendencies-quiz" }
minutes = 8
+++

# Population tendencies

In most hands you know nothing about your opponent. But they are not just anyone: they are someone from that stake, in that room. A [population tendency](term:population-tendency) is the mistake most of that group makes, and it is a starting point until you have something better.

**Read this lesson as experience, not as a measurement.** What follows is what players and coaches usually observe at low stakes. Taful does not measure it, and your room may be different. That is why the second half is about how to check.

## What usually shows up at low stakes

- **They call too much before the flop.** They get in with too many hands, often just by calling.
- **They bluff too little with big turn and river bets.** A big bet after two streets of calling is usually value.
- **They raise with made hands.** A turn or river raise is strong most of the time, and a check-raise even more so.
- **They 3-bet a strong, short range,** with few bluffs.
- **They do not like letting go of a pair.** They call one or two streets with weak top pair and second pair.
- **They give up when they hit nothing.** Someone who misses the flop often folds to the first bet.

## The adjustment for each

- **Against people who call too much:** bet more for [value](term:value-bet), bigger and with slightly weaker hands ([thin value](term:thin-value)). Cut the bluffs that need a pair to fold.
- **Against big river bets:** fold more [bluff-catchers](term:bluff-catcher).
- **Against late raises:** top pair is no longer a hand that must continue.
- **Against strong 3-bets:** fold more dominated hands and do not 4-bet bluff.
- **Against people who give up on the flop:** a small c-bet works with almost everything. If they called, they hit something: think twice before bluffing the turn.

The last two tendencies seem to contradict each other, but they are about different hands: without a pair they let go, with a pair they stay.

## The river math

The pot is 10 bb, they bet 10 bb, and you have a bluff-catcher. The price asks for {{ calc: pot_odds(pot=10, bet=10) | pct(0) }}. Suppose they have 12 value combos:

- **with 6 bluff combos,** the equilibrium amount, you win {{ calc: div(a=6, b=18) | pct(0) }} of the time and the call breaks even;
- **with 3 bluff combos,** you win {{ calc: div(a=3, b=15) | pct(0) }}, and the call earns {{ calc: call_ev(equity=0.2, pot=10, bet=10) | bb(0) }}.

Half of the bluffs disappear and a break-even call starts losing a lot. That is why "they do not bluff enough here" is one of the most valuable reads there is: it turns many hard decisions into easy folds.

## How many hands are enough

A small sample misleads in both directions. Suppose a player 3-bets 7% of their chances. After 20 chances, the probability that you have seen **none** is {{ calc: miss_all(chance=0.07, tries=20) | pct(0) }}. They look like someone who never 3-bets, and they are a normal player.

- **Frequent actions show up soon.** Entering the pot or not: a few dozen hands already separate someone who plays almost everything from someone who plays almost nothing.
- **Rare actions take a long time.** 3-bets, check-raises and river bluffs need hundreds or thousands of hands.
- **A showdown is worth more than a percentage.** Seeing a player call three bets with third pair says more than any 30-hand number.

## From the general to the specific

1. **With no information, use the tendency in moderation.** Change the decisions that were already close. The clear ones stay the same.
2. **Information about that player comes first.** Someone who has already shown a big river bluff is not the population.
3. **Review the tendency.** Mark the hands it decided and look at what showed up at showdown. If it fails in your room, drop it.
4. **If you move up, start over.** What holds at the bottom usually holds less higher up.

## The most common mistake

It is using "the population is weak" to justify anything. A tendency has to say **who, at which point and what**: "at this stake, whoever raises the river almost always has value". You can test that. "Everyone here is bad", you cannot.
