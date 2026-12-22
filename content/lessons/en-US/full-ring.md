+++
id = "full-ring"
version = 1
title = "Full ring: nine-handed tables"
prerequisites = ["opening-ranges", "multiway-pots"]
tags = ["preflop", "formats"]
glossary = ["full-ring", "position", "rfi", "dominated", "multiway", "implied-odds"]
unlock = { quiz = "full-ring-quiz" }
minutes = 7
+++

# Full ring: nine-handed tables

A [full ring](term:full-ring) table has nine players (sometimes ten, or eight). It is the most common format in live poker. The rules are the same as in 6-max; what changes is how many players can still have a good hand.

## Three more seats, all of them early

```seats
players: 9
mark: UTG UTG1 UTG2
order: UTG UTG1 UTG2 LJ HJ CO BTN SB BB
blinds: yes
```

The new seats, UTG1 and UTG2, come right after UTG, and the LJ (lojack) comes before the HJ. From the HJ on, nothing changes.

Look at the LJ: when the first three fold, six players are left, and the LJ is in the same situation as UTG at a 6-max table. **From there on, the nine-handed table becomes a 6-max one,** and what you trained in Taful holds almost entirely.

## More players behind you

The chance that at least one player behind you has QQ or better, or AK, is about:

- **8 players behind** (UTG, nine-handed): {{ calc: someone_has(range="QQ+,AKs,AKo", players=8) | pct(0) }};
- **5 players behind** (UTG in 6-max): {{ calc: someone_has(range="QQ+,AKs,AKo", players=5) | pct(0) }};
- **2 players behind** (button): {{ calc: someone_has(range="QQ+,AKs,AKo", players=2) | pct(0) }}.

That is why the first three seats open a tighter [range](term:rfi) than any 6-max position. The first hands to go are the ones that play badly against a strong range: offsuit broadways like KJo, medium offsuit aces like A9o, and the smallest pairs.

## Respect the early raise

A player who opens UTG at a nine-handed table has a strong range, and that changes your answer:

- **Stay away from [dominated](term:dominated) hands.** KJo against AK has {{ calc: equity_vs_hand(hero="KhJc", villain="AsKd", board="") | pct(0) }} equity, and their range is full of AK, AJ, KQ and high pairs.
- **3-bet with fewer bluffs.** They fold less.
- **Small pairs need position or a price.** On the button or in the big blind, at 100 bb, you can still call to look for a set: a strong range pays more when you hit. Those are [implied odds](term:implied-odds). In the middle seats, with many players behind, fold the smallest ones.

## The blinds cost less

Each orbit you pay 1.5 bb in blinds. Spread over the hands of the orbit:

- **Nine players:** {{ calc: div(a=1.5, b=9) | bb(2) }} per hand;
- **Six players:** {{ calc: div(a=1.5, b=6) | bb(2) }} per hand.

Waiting is cheaper. Folding a lot in early seats is not fear, it is the right strategy. But do not carry that patience to the CO and the button: there the game is the same as in 6-max, and players who stay tight leave the blinds for free.

## After the flop

When more players call before the flop, [multiway](term:multiway) pots show up more often. What you already saw applies: fewer c-bets, fewer bluffs, and value with stronger hands. Even against a single opponent, think about where they opened: a UTG range at a nine-handed table has more overpairs than a 6-max one.

## In Taful

Taful's table is 6-max. To train what carries over to full ring, play every seat: Taful's UTG plays the part of the LJ, and from the HJ to the big blind they are the same. For the first three seats, use the UTG chart as a ceiling: open less than it does.
