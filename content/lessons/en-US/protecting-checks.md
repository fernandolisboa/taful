+++
id = "protecting-checks"
version = 1
title = "Protecting the checking range"
prerequisites = ["delayed-cbet-probe", "three-bet-pots", "check-raise-101"]
tags = ["postflop", "strategy"]
glossary = ["capped", "check-raise", "mdf", "position"]
unlock = { quiz = "protecting-checks-quiz" }
minutes = 9
+++

# Protecting the checking range

If you bet every good hand, your check says "I have nothing". An alert opponent bets every time they hear it, and bets big.

## The price of a weak check

A checking range without strong hands is a [capped](term:capped) range. Against it, the opponent can bet big with strong hands and with bluffs, with no fear of a raise.

Against a bet of 75% of the pot, the minimum defense frequency is {{ calc: mdf(pot=4, bet=3) | pct(0) }}. A checking range made only of high cards that missed cannot defend that much: there are not enough hands that want to call. Then any bluff of theirs makes money.

The way out is not to call with junk. It is to have reached the check with good hands.

## Which strong hands check

Not every strong hand will do. The best ones to hold back lose little by waiting:

- **The ones with little to fear.** Few turn cards turn the hand against you. A pair of aces on a dry board can sometimes wait: no overcard can pass it. A low overpair on a board full of draws, much less.
- **The ones that block the calls.** With a set of the top card, few top pairs are left to call you. Let the opponent bluff or hit something.
- **The ones that can take a bet afterwards.** The check only protects if the hand continues when they bet: it calls or it [check-raises](term:check-raise).

Strong but vulnerable hands keep betting.

You are the small blind in a 3-bet pot on Q-7-2. You bet small, were called, and the turn is a four that changes nothing. You have a set of queens.

```spot
config: btn-sb-3bp
flop: Qc 7d 2h
turn: 4s
line: SB:b500,BTN:c /
hero: SB Qs Qh
note: The strongest hand on the board, and a big bet is a mistake. The small bet is worth almost the same as the check, because smaller pairs still call it. With three queens taken, almost no top pair is left to call a big bet. And almost no river card threatens the set. The check lets the button bluff or bet a pair, and it protects all the weak hands that check along with it. KK on this same board does the opposite: it bets big, because the button's queens call.
```

## After the check, do your part

Holding the hand back and folding when they bet is the worst of both worlds. The strong check has two endings: the **check-raise**, when the hand wants the big pot now, and the **check-call**, when it prefers to keep their bluffs alive.

The same hand. You checked, and the button bet 75% of the pot.

```spot
config: btn-sb-3bp
flop: Qc 7d 2h
turn: 4s
line: SB:b500,BTN:c / SB:x,BTN:b2250
hero: SB Qs Qh
note: Calling keeps the button's bluffs alive, and they may bet again on the river. A raise chases all of them away and is left with few customers, because you hold the queens. AA splits here between calling and raising: it does not block the queens that call, and it has more to fear from the river.
```

## Out of position and in position

- **Out of [position](term:position)** the check is attacked right away. That is where it needs protection most, and where your checking range is bigger.
- **In position**, a flop check ends the street. The attack comes on the turn, with the probe. A few good hands in the check back make that probe expensive.

## When you do not need it

Protection has a cost: every strong hand that checks may lose a street of value. It pays when the opponent attacks your check.

- **Against someone who almost never bets after your check,** bet your strong hands. Nobody is charging for the weak check.
- **Against someone who bets every time,** hold back more strong hands. They put the chips in for you.
- **When your whole range is ahead,** the check almost disappears, and the problem with it.
