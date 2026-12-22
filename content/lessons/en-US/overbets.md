+++
id = "overbets"
version = 1
title = "Overbets"
prerequisites = ["polarized-linear-ranges", "mdf-101"]
tags = ["postflop", "strategy"]
glossary = ["overbet", "capped", "nut-advantage", "polarized", "mdf", "bluff-catcher"]
unlock = { quiz = "overbets-quiz" }
minutes = 9
+++

# Overbets

An [overbet](term:overbet) is a bet bigger than the pot. It is the most extreme form of a [polarized](term:polarized) range, and one of the scariest to face if you have never trained against it.

## Why bet more than the pot

Suppose you hold the nuts and the opponent defends exactly the [minimum frequency](term:mdf). What the called chips earn on average is the size of the bet times how often it is called:

- half pot: {{ calc: alpha(pot=2, bet=1) | pct(0) }} of the pot;
- pot: {{ calc: alpha(pot=1, bet=1) | pct(0) }} of the pot;
- 125% pot: {{ calc: alpha(pot=4, bet=5) | pct(0) }} of the pot;
- twice the pot: {{ calc: alpha(pot=1, bet=2) | pct(0) }} of the pot.

They call less often, but each call is worth more, and the total grows with the size. So why not always bet the maximum? Because this only holds for hands that stay ahead when called. When your hand loses to part of what calls, the size starts working against you.

## When the overbet shows up

The conditions tend to come together:

- **You have the top of the range and they do not.** Their range is [capped](term:capped), and you hold the [nut advantage](term:nut-advantage).
- **The new card changed nothing.** A turn that completes no draws and does not help the caller keeps their range capped.
- **They hold many bluff-catchers.** Lots of one-pair hands that beat your bluffs and lose to your value.

The classic spot: you bet small on the flop, they only called, and the turn is a card that changes nothing.

## When not to

- **The card favors the caller.** If the turn completes their draws or gives their range trips, the top is no longer yours alone.
- **Your hand is good, but not that good.** Top pair with a weak kicker beats much of what calls a third of the pot and little of what calls an overbet.
- **The opponent does not fold.** Against players who call too much, keep the value overbet and cut the bluffs.

## The classic spot, with two hands

You are the small blind in a 3-bet pot on J-7-3 with three suits. You bet small, the button called, and the turn is a five that changes almost nothing. First with queens.

```spot
config: btn-sb-3bp
flop: Jc 7d 3h
turn: 5s
line: SB:b500,BTN:c /
hero: SB Qs Qc
note: The button would have 4-bet its best pairs before the flop, and raised part of its best jacks on the flop. What is left is mostly one pair and high cards. Queens beat every hand with a jack that the button has here, and those hands still call. The bluffs that go along are hands such as KQ, with two cards higher than the board.
```

Now the same situation with tens.

```spot
config: btn-sb-3bp
flop: Jc 7d 3h
turn: 5s
line: SB:b500,BTN:c /
hero: SB Td Tc
note: One rank below the jack and everything changes. The overbet folds out hands that were already behind, like 99 and 88. What calls is a jack or better, or a worse hand that can still improve. Tens gain little from that: they go to the checking range and try to reach showdown in a smaller pot.
```

## On the other side

Facing 125% of the pot you need to win {{ calc: pot_odds(pot=4, bet=5) | pct(0) }} of the time to call on the river, and the minimum defense frequency drops to {{ calc: mdf(pot=4, bet=5) | pct(0) }} of the range. You can fold more than half without being exploited.

The common mistake is folding everything that is not a monster. Against a polarized range, top pair and second pair can be worth almost the same: both are [bluff-catchers](term:bluff-catcher). Choose by blockers, the next lesson's subject, and not only by hand strength.

## In Taful

In the library, the 125% overbet exists in 3-bet pots, on the turn and river. In single-raised pots, the only bet above the pot is all-in.
