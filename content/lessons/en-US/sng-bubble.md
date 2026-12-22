+++
id = "sng-bubble"
version = 1
title = "The SNG bubble and the bubble factor"
prerequisites = ["icm-101", "push-fold-antes"]
tags = ["tournament", "formats"]
glossary = ["bubble", "bubble-factor", "sit-and-go", "icm", "equity", "pot-odds", "heads-up"]
unlock = { quiz = "sng-bubble-quiz" }
minutes = 9
+++

# The SNG bubble and the bubble factor

Four players are left in a [Sit & Go](term:sit-and-go) (SNG) that pays three: 50%, 30% and 20% of the prizes. This is the [bubble](term:bubble). The next one out gets nothing, and everyone else gets paid.

The stacks, with blinds of 200/400:

- **Leader:** 6,000 chips;
- **Second:** 3,500;
- **Third:** 3,000;
- **Short stack:** 1,000.

## The bubble factor

The [bubble factor](term:bubble-factor) compares, in [ICM](term:icm), what you lose by losing an all-in with what you gain by winning it. If it is 2, each all-in lost costs twice what one won earns. In a cash game it is always 1.

It depends on who faces whom:

- **Leader against second:** {{ calc: bubble_factor(stacks="6000 3500 3000 1000", payouts="50 30 20", player=1, villain=2) }};
- **Second against the leader:** {{ calc: bubble_factor(stacks="6000 3500 3000 1000", payouts="50 30 20", player=2, villain=1) }};
- **Third against the leader:** {{ calc: bubble_factor(stacks="6000 3500 3000 1000", payouts="50 30 20", player=3, villain=1) }};
- **Short stack against the leader:** {{ calc: bubble_factor(stacks="6000 3500 3000 1000", payouts="50 30 20", player=4, villain=1) }};
- **Second against the short stack:** {{ calc: bubble_factor(stacks="6000 3500 3000 1000", payouts="50 30 20", player=2, villain=4) }}.

Read the first two lines again. It is the same confrontation, and it costs one side far more. The leader loses and keeps playing; second place loses and leaves without a prize, with a 1,000 stack still at the table.

## From bubble factor to equity

Leaving the blinds out, the [equity](term:equity) you need is bubble factor / (bubble factor + 1). With a factor of 1, 50%. With 2, {{ calc: div(a=2, b=3) | pct(0) }}. With 3, {{ calc: div(a=3, b=4) | pct(0) }}.

## A call that looks obvious

The leader is in the small blind, you are second and in the big blind. The others fold and the leader goes all-in. You already put in 400 and have to call 3,100 more.

- **In chips,** the [pot odds](term:pot-odds) ask for {{ calc: pot_odds(pot=800, bet=3100) | pct(0) }} equity.
- **In ICM,** the call asks for {{ calc: icm_call(fold="6400 3100 3000 1000", win="2500 7000 3000 1000", lose="9500 0 3000 1000", payouts="50 30 20", player=2) | pct(0) }}.

Assume they push **any hand**. AKs has {{ calc: equity_vs_range(hero="AsKs", villain="22+,A2+,K2+,Q2+,J2+,T2+,92+,82+,72+,62+,52+,42+,32+", board="") | pct(0) }} against any two cards: a fold, by this math. 99 has {{ calc: equity_vs_range(hero="9h9c", villain="22+,A2+,K2+,Q2+,J2+,T2+,92+,82+,72+,62+,52+,42+,32+", board="") | pct(0) }}: a call. A call that would be easy in a cash game throws money away here.

The leader knows this. If you call only with 99 or better, you fold {{ calc: push_folds(hero="7h2c", calls="99+") | pct(0) }} of the time, and their all-in with 72o earns, in chips, {{ calc: push_ev(hero="7h2c", calls="99+", pot=1.5, risk=8.25, call=7.75) | bb(1) }}: almost all of the blinds.

## How to play each stack

- **Leader: attack the medium stacks.** They have the most to lose. Push a lot against them, especially when everyone has folded to you.
- **Medium: do not take on the leader without a very strong hand.** You can still be the aggressor, above all against the other medium stack and the short one. Whoever pushes leaves the expensive decision to the other player.
- **Short: you have no time.** The blinds eat your stack, and your bubble factor is lower than the medium stacks'. With 2.5 bb hardly anyone folds to your all-in: push the first reasonable hand, before the blinds take the rest. It is better to act earlier, while your stack still makes someone fold.
- **Against the short stack the math is almost normal.** Losing 1,000 chips does not knock the others out. Call close to what the pot odds ask for, but remember that doubling up the short stack makes the bubble longer.

And look at the table before each hand. If the short stack is about to pay the big blind, your fold is worth more than ICM shows.

## When the bubble bursts

The short stack busts, leaving 6,500, 4,000 and 3,000. The bubble factor of second against the leader drops to {{ calc: bubble_factor(stacks="6500 4000 3000", payouts="50 30 20", player=2, villain=1) }}. Everyone already has third prize, and calling all-ins gets much cheaper: loosen up.

In the [heads-up](term:heads-up) it is back to {{ calc: bubble_factor(stacks="8000 5500", payouts="50 30 20", player=1, villain=2) | int }}. There, play for chips.

## The extreme case: satellites

In a satellite, the prizes are equal seats in another tournament. Four players with the same stack play for three seats: the bubble factor is {{ calc: bubble_factor(stacks="1000 1000 1000 1000", payouts="1 1 1", player=1, villain=2) | int }}, and an all-in between two of them asks for {{ calc: icm_call(fold="1000 1000 1000 1000", win="2000 0 1000 1000", lose="0 2000 1000 1000", payouts="1 1 1", player=1) | pct(0) }}. Having more chips than you need is worth nothing: there is no bigger prize.

## In Taful

The table does not play SNGs yet. The math here uses ICM, which does not see position or the next blinds: take the direction (who can attack whom), not every decimal.
