+++
id = "variance-downswings"
version = 1
title = "Variance and downswings"
prerequisites = ["bankroll-and-tilt"]
tags = ["mental-game", "math"]
glossary = ["variance", "downswing", "win-rate", "standard-deviation", "ev", "tilt"]
unlock = { quiz = "variance-downswings-quiz" }
minutes = 8
+++

# Variance and downswings

You already know that [variance](term:variance) makes a good player lose in the short run. This lesson puts a size on it: how long the "short run" is, and how deep it goes.

## Two numbers

- **[Win rate](term:win-rate):** how much you win on average per 100 hands, in bb.
- **[Standard deviation](term:standard-deviation):** the typical size of the swing around that average, also per 100 hands.

In this lesson we assume a player who wins 5 bb/100 with a standard deviation of 90 bb/100. These are example numbers. Your own win rate and deviation show up in programs that analyze hand histories.

Notice the proportion: over 100 hands, the typical swing is {{ calc: div(a=90, b=5) | int }} times the average win. In one session, almost everything you see is luck.

## The win grows faster than the swing

With four times as many hands, the expected win is four times as big, but the swing only doubles. For our player:

- **10 thousand hands:** expected win of {{ calc: mul(a=5, b=100) | bb(0) }}, swing of {{ calc: swing(sd=90, hands=10000) | bb(0) }}. Chance of being behind: {{ calc: loss_chance(winrate=5, sd=90, hands=10000) | pct(0) }};
- **50 thousand hands:** {{ calc: mul(a=5, b=500) | bb(0) }}, swing of {{ calc: swing(sd=90, hands=50000) | bb(0) }}. Chance of being behind: {{ calc: loss_chance(winrate=5, sd=90, hands=50000) | pct(0) }};
- **100 thousand hands:** {{ calc: mul(a=5, b=1000) | bb(0) }}, swing of {{ calc: swing(sd=90, hands=100000) | bb(0) }}. Chance of being behind: {{ calc: loss_chance(winrate=5, sd=90, hands=100000) | pct(0) }}.

About two times out of three, the result lands within one swing of the expected win, above or below.

With a win rate of 2 bb/100, the chance of being behind after 100 thousand hands goes up to {{ calc: loss_chance(winrate=2, sd=90, hands=100000) | pct(0) }}. And it works the other way too: someone who **loses** 2 bb/100 still shows a profit after 50 thousand hands {{ calc: loss_chance(winrate=2, sd=90, hands=50000) | pct(0) }} of the time. A pretty graph can be luck as well.

## Downswings

A [downswing](term:downswing) is the drop from your best moment to the bottom. A buy-in here is 100 bb. Take the worst case first, falling below where you started. The chance of that happening at some point in a very long career, by a distance of:

- **10 buy-ins:** {{ calc: downswing_chance(winrate=5, sd=90, depth=1000) | pct(0) }} for someone who wins 5 bb/100, {{ calc: downswing_chance(winrate=2, sd=90, depth=1000) | pct(0) }} for someone who wins 2 bb/100;
- **20 buy-ins:** {{ calc: downswing_chance(winrate=5, sd=90, depth=2000) | pct(0) }} and {{ calc: downswing_chance(winrate=2, sd=90, depth=2000) | pct(0) }};
- **30 buy-ins:** {{ calc: downswing_chance(winrate=5, sd=90, depth=3000) | pct(0) }} and {{ calc: downswing_chance(winrate=2, sd=90, depth=3000) | pct(0) }}.

This is **not** the chance of a downswing. Falling from your record is far more common, because the record climbs with you, and over a long career it will happen. On average, the first 20 buy-in drop comes after {{ calc: downswing_hands(winrate=5, sd=90, depth=2000) | int }} thousand hands for someone who wins 5 bb/100, and after {{ calc: downswing_hands(winrate=2, sd=90, depth=2000) | int }} thousand for someone who wins 2 bb/100.

The percentages in the list also answer another question: how much of the time are you at least that far below your record? Someone who wins 5 bb/100 spends {{ calc: downswing_chance(winrate=5, sd=90, depth=1000) | pct(0) }} of the time 10 buy-ins or more below their best moment. **Being in a downswing is a normal part of winning.**

The smaller the win rate, the deeper and longer the drops. That is why someone who wins a little needs more buy-ins in reserve, not fewer.

## Tournaments are worse

In a tournament most of the money goes to a few places, and you get no prize at all in most of them. Assume you get paid in 15% of tournaments. The chance of a run without a single prize:

- **10 tournaments in a row:** {{ calc: miss_all(chance=0.15, tries=10) | pct(0) }};
- **20 in a row:** {{ calc: miss_all(chance=0.15, tries=20) | pct(0) }}.

These are the chances for a run that starts today. Over hundreds of tournaments it has many chances to start, and one of 20 very likely shows up. And getting paid is usually just the minimum prize: the profit depends on the few final tables. That is why a tournament bankroll is counted in many more buy-ins than a cash game one.

## What to do during the drop

- **Look at the decisions, not the balance.** The [EV](term:ev) lost in each decision does not depend on the card that came. If your play has not gotten worse, carry on.
- **Check whether it has.** Part of the long drops is [tilt](term:tilt), and the numbers above assume that you keep playing the same way.
- **Move down when the bankroll asks for it.** Decide beforehand, calmly, at what point that happens.
- **Do not use variance as an excuse.** Losing over 100 thousand hands is rare for someone who wins well, and not rare at all for someone who wins a little. Either way, it is a good reason to review your game.

## In Taful

The table's grades measure the EV each decision loses against the reference. That does not swing with the cards that come later, and it shows whether you are improving long before the balance does.
