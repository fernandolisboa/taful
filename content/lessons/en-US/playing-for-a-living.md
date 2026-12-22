+++
id = "playing-for-a-living"
version = 1
title = "Playing for a living: bankroll and game selection"
prerequisites = ["variance-downswings", "rake-101", "mental-game"]
tags = ["mental-game", "math"]
glossary = ["bankroll", "buy-in", "risk-of-ruin", "win-rate", "standard-deviation", "variance", "downswing", "rake"]
unlock = { quiz = "playing-for-a-living-quiz" }
minutes = 12
+++

# Playing for a living: bankroll and game selection

**Nothing here guarantees a result.** Many people try to live off poker and do not make it, and someone who won until yesterday can stop winning: games change, opponents improve, [variance](term:variance) takes years to even out. This lesson shows the math so that you can decide with open eyes. It is not advice to quit your job.

## The example player

We use the same example numbers as the variance lesson: 5 bb/100, with a [standard deviation](term:standard-deviation) of 90 bb/100. They play $1/$2, 40 thousand hands per month. A [buy-in](term:buy-in) is 100 bb, or $200.

The expected win is {{ calc: mul(a=5, b=400) | bb(0) }} per month, or ${{ calc: mul(a=2000, b=2) | int }}. The swing of one month is {{ calc: swing(sd=90, hands=40000) | bb(0) }}, almost the same size. Even while winning well, they close {{ calc: loss_chance(winrate=5, sd=90, hands=40000) | pct(0) }} of months at a loss.

## The salary comes out of the win rate

Now they pay the bills with poker: $2,400 per month, or {{ calc: div(a=2400, b=2) | bb(0) }}. Spread over 40 thousand hands, that is {{ calc: div(a=1200, b=400) | bb(0) }} per 100. Of the win rate of 5, {{ calc: add(a=5, b=-3) | bb(0) }} are left for the [bankroll](term:bankroll) to grow.

For the bankroll, it is as if they won only 2 bb/100, with the same swing as before:

- **the month does not pay the bills** {{ calc: loss_chance(winrate=2, sd=90, hands=40000) | pct(0) }} of the time;
- **the whole year does not pay the bills** {{ calc: loss_chance(winrate=2, sd=90, hands=480000) | pct(0) }} of the time.

## Risk of ruin

The [risk of ruin](term:risk-of-ruin) is the chance that the bankroll runs out one day, if you never change stakes. With 40 buy-ins, which is {{ calc: mul(a=40, b=100) | bb(0) }}:

- **taking no money out:** {{ calc: downswing_chance(winrate=5, sd=90, depth=4000) | pct(0) }};
- **taking out $2,400 per month:** {{ calc: downswing_chance(winrate=2, sd=90, depth=4000) | pct(0) }}.

It is the same player, with the same game. What changed was the rent.

The other way around: how much bankroll keeps that risk at 5%?

- **taking no money out:** {{ calc: bankroll_needed(winrate=5, sd=90, risk=0.05) | bb(0) }}, or {{ calc: bankroll_needed(winrate=0.05, sd=0.9, risk=0.05) | int }} buy-ins;
- **taking it out:** {{ calc: bankroll_needed(winrate=2, sd=90, risk=0.05) | bb(0) }}, or {{ calc: bankroll_needed(winrate=0.02, sd=0.9, risk=0.05) | int }} buy-ins.

That is why the advice of 30 to 50 buy-ins, good for someone with another income, is too little for someone who lives off it.

## The math is optimistic

- **You do not know your win rate.** After 100 thousand hands, the swing is {{ calc: swing(sd=0.09, hands=100000) | bb(1) }} for every 100 hands. Someone who sees 5 bb/100 on the graph may well win little more than 2, and then does not pay bills of 3.
- **If the win rate only covers the bills, ruin is certain.** With nothing left over, the risk is {{ calc: downswing_chance(winrate=0, sd=90, depth=4000) | pct(0) }}: it is only a matter of time.
- **Your game gets worse under pressure.** Someone who needs to win this month plays scared, and the math assumes you always play the same.
- **There are costs away from the table:** taxes, health insurance, retirement, vacations when you do not play. Check the rules where you live and put everything in the expenses.

On the other side, there is one thing it does not count in your favor: moving down. It is a good defense, with a condition you will see below.

## Two separate piles of money

1. **The living reserve.** Six months of expenses is a common starting point. In the example, ${{ calc: mul(a=2400, b=6) | int }}. It never goes to the table.
2. **The bankroll.** It is only for playing.

With the reserve kept apart, a bad month does not force you to take money out of the bankroll at the worst moment, or to play higher to make up for it.

Pay yourself a fixed amount, below what you expect to win. In good months the surplus stays in the bankroll; it is what pays for the bad ones.

## Moving up and down

Write both rules before you need them:

- **Down:** "with fewer than 50 buy-ins for my stake, I move down." No exceptions, and no waiting for the next session. Moving down from $1/$2 to $0.50/$1 turns 50 buy-ins into {{ calc: mul(a=50, b=2) | int }}. **But the bills do not move down with you:** at $0.50/$1, the $2,400 is {{ calc: div(a=2400, b=400) | bb(0) }} per 100 hands, more than the 5 in the example. While you are down there, take less out of the bankroll: live off the reserve or another income.
- **Up:** "with 70 buy-ins for the stake above, I take a shot with 5 of them. If I lose the 5, I go back." A shot like that costs little and does not turn into wounded pride.

The numbers are examples. What cannot be missing is a number.

## Choosing the game

Your win rate is not a quality of yours. It is the difference between you and **that** table. Look at the same player at two stakes, per 100 hands. Their bills still cost ${{ calc: mul(a=3, b=2) | int }} per 100 hands, and the bankroll is the one that keeps the risk of ruin at 5%:

- **$1/$2, winning 5 bb/100:** ${{ calc: mul(a=5, b=2) | int }}, ${{ calc: add(a=10, b=-6) | int }} left over, and the bankroll has to be ${{ calc: bankroll_needed(winrate=4, sd=180, risk=0.05) | int }};
- **$2/$4, against better opponents, winning 2 bb/100:** ${{ calc: mul(a=2, b=4) | int }}, ${{ calc: add(a=8, b=-6) | int }} left over, and the bankroll has to be ${{ calc: bankroll_needed(winrate=2, sd=360, risk=0.05) | int }}.

By moving up, they win less and need {{ calc: div(a=97060, b=12133) | int }} times the bankroll. **The best game is the one that earns the most per hour at a risk you can take,** and often it is not the highest.

How to choose:

- **Look for people who play for fun.** Many limps, big pots with several players, strange showdowns.
- **Sit to their left,** so that you act after them. Having an aggressive player on your right helps too: you see the raise before you decide.
- **Ask who is losing money at this table.** If the answer takes long, it may be you. Leave.
- **Leave when the reason leaves.** If the weak player is gone and five regulars are left, it is a different table.
- **Count the [rake](term:rake).** Compare rooms by the rate, the cap and what they give back. With a small edge, that decides whether you win.

Choosing the table is worth more than almost any fine adjustment on the river, and it does not take better play.

## Before you try

All of this should be true at the same time:

- you have **records** of a positive win rate over many hands, after rake;
- it still pays the bills if it is **much smaller** than it looks;
- the living reserve and the bankroll are complete and **separate**;
- you have been through a big [downswing](term:downswing) without wrecking your game;
- there is a way back, with a date: "if in 12 months I do not have X, I look for a job".

If one is missing, play part-time. You learn the same, with the rent paid.

And never play with bill money, with borrowed money or to win back a loss. If that is already happening, stop and look for help: groups like Gamblers Anonymous exist for this.
