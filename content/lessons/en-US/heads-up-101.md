+++
id = "heads-up-101"
version = 1
title = "Heads-up: one on one"
prerequisites = ["blind-defense", "small-blind-play"]
tags = ["preflop", "formats"]
glossary = ["heads-up", "button", "big-blind", "mdf", "showdown-value", "position"]
unlock = { quiz = "heads-up-101-quiz" }
minutes = 8
+++

# Heads-up: one on one

[Heads-up](term:heads-up) is the game with only two players at the table. It is not the same as a pot that ended up with two players at a six-handed table: there, the ranges already went through the filter of everyone who folded. Heads-up, nobody folded before you, and the blinds come every hand.

## Who is who

```seats
players: 2
you: BTN
blinds: yes
```

The **button posts the small blind**. Before the flop the button acts first; from the flop on, last. The big blind is the opposite.

This flips something you learned in 6-max. There, the small blind plays out of [position](term:position) against the big blind. Here, the small blind is the [button](term:button) and has position on every street after the flop.

## Waiting is expensive

The blinds are 1.5 bb every two hands: {{ calc: div(a=1.5, b=2) | bb(2) }} per hand. Folding everything loses {{ calc: mul(a=0.75, b=100) | bb(0) }} every 100 hands. At a six-handed table, the same waiting costs {{ calc: div(a=1.5, b=6) | bb(2) }} per hand.

## On the button: open most hands

You have position and only one opponent to get through. A raise to 2.5 bb risks 2 bb more to win the 1.5 bb in the middle. If the big blind folds more than {{ calc: alpha(pot=1.5, bet=2) | pct(0) }} of the time, the raise already profits with any two cards, before the flop even comes. And you still win a share of the pots where they call.

That is why the button plays most hands, far more than the 6-max button. What leaves the range is the worst of it: low, disconnected, offsuit cards.

## In the big blind: defend a lot

The same math from the other side: against that raise, the [big blind](term:big-blind) has to continue with about {{ calc: mdf(pot=1.5, bet=2) | pct(0) }} of hands just to stop the button from profiting on the spot. In practice they defend even more, because the price is good: calling 1.5 bb needs {{ calc: pot_odds(pot=2, bet=1.5) | pct(0) }} equity.

3-bet with more hands than in 6-max too. The button's range is wide, and much of it cannot stand a 3-bet.

## Hands are worth more

A hand without a pair makes at least a pair on the flop only {{ calc: flop_hit(outs=6) | pct(0) }} of the time. With two wide ranges both players miss a lot, and the bar drops:

- **Top pair** is a strong hand, almost always good for more than one street of value.
- **Second pair and low pairs** win many showdowns and call many bets.
- **Ace-high** has [showdown value](term:showdown-value): it is often the best hand.

Players who bring from 6-max the habit of waiting for a good hand to call get run over. So do players who never stop bluffing: against a wide range that defends well, the third bet with nothing is expensive.

## A single opponent

Heads-up you play every hand against the same person, and they against you. Tendencies show up fast, and adjusting is worth more than in any other format:

- **They fold too much in the big blind?** Open even more.
- **They call everything?** Drop the bluffs and bet weaker hands for value.
- **They raise all the time?** Call more with medium hands and let them bluff.

And remember they are asking the same questions about you.

## In Taful

The table does not play heads-up yet. Small blind against big blind is similar in how wide the ranges are, but there the small blind is out of position: do not copy its chart for the heads-up button.
