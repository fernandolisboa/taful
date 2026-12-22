+++
id = "deep-stacks"
version = 1
title = "Deep stacks"
prerequisites = ["spr-101", "implied-odds-101"]
tags = ["postflop", "formats"]
glossary = ["deep-stack", "effective-stack", "spr", "implied-odds", "reverse-implied-odds", "overbet"]
unlock = { quiz = "deep-stacks-quiz" }
minutes = 8
+++

# Deep stacks

Almost everything you have trained so far assumes 100 bb. With [deep stacks](term:deep-stack), 150 bb and up, the cards are the same and the game is not: far more money is left for the last streets, and mistakes there cost more.

## Deep means the effective stack

If you have 250 bb and the opponent has 100 bb, the hand is played with {{ calc: min(a=250, b=100) | bb(0) }}. Only the [effective stack](term:effective-stack) counts. Before you change anything, look at the stack of the player in the hand with you.

Here is what happens to the [SPR](term:spr) when the button opens to 2.5 bb and the big blind calls:

- **100 bb:** {{ calc: spr(stack=97.5, pot=5.5) | ratio }};
- **150 bb:** {{ calc: spr(stack=147.5, pot=5.5) | ratio }};
- **200 bb:** {{ calc: spr(stack=197.5, pot=5.5) | ratio }}.

## Three bets are not enough

In that same pot, three pot-sized bets, all called, put in {{ calc: mul(a=5.5, b=13) | bb(1) }} from each player. With 100 bb, {{ calc: add(a=97.5, b=-71.5) | bb(0) }} are left: most of the stack is already in. With 200 bb, {{ calc: add(a=197.5, b=-71.5) | bb(0) }} are left.

To play for a full 200 bb, someone has to raise or [overbet](term:overbet). That is why a pot that ends all-in with deep stacks usually holds much stronger hands than the same all-in at 100 bb.

## The hands that gain value

The hands that go up are the ones that can make the nuts, or close to it, without the opponent noticing: small pairs, suited connectors and suited aces. The reason is [implied odds](term:implied-odds).

An example: you open 55 on the button, the big blind 3-bets to 9.5 bb and you consider calling 7 bb more. The flop brings a five {{ calc: flop_hit(outs=2) | pct(1) }} of the time. If you only won with the set and there were no more betting, the call would have an EV of {{ calc: call_ev(equity=0.1176, pot=5.5, bet=7) | bb(1) }}. To break even, each set has to earn, on average, another {{ calc: div(a=4.71, b=0.1176) | bb(0) }} after the flop.

- **With 100 bb**, 90.5 bb are left. You need {{ calc: div(a=40, b=90.5) | pct(0) }} of everything that remains, on average, every time you hit. With sets alone, that is hard.
- **With 200 bb**, 190.5 bb are left, and {{ calc: div(a=40, b=190.5) | pct(0) }} is enough.

The math is simplified: sometimes the set loses, and sometimes the pair wins without it. That is why the call is still good at 100 bb. At 200 bb it depends far less on that help.

## The hands that lose value

The hands that go down are the ones that make one good pair and stop there, like AJo and KQo. They win small pots and lose the big ones: these are [reverse implied odds](term:reverse-implied-odds).

The same goes for strong hands that are not the nuts:

```cards
You: Qh Jh
Board: 9h 4h 2c Ks 3h
```

You have a flush. Even so, any ace or king of hearts with another heart beats you. It is a hand to bet for value, not to play for 200 bb after a big river raise.

## Position and sizes

- **Position is worth more.** There are more chips to decide over on the last streets, and whoever acts last decides better. Be more selective out of position.
- **The 3-bet gets bigger,** above all out of position. The caller gets better implied odds, and a small 3-bet hands them over for free.
- **All-in before the flop gets rarer.** AK and QQ, which often go all-in at 100 bb, do not want to put in 200 bb against a range that may be just AA and KK.

## In Taful

The table, the charts and the library all play 100 bb. Take the ideas from here, not the frequencies: at a deep table, Taful's answer for 100 bb is only a starting point.
