+++
id = "hard-rivers"
version = 1
title = "Hard rivers"
prerequisites = ["blockers", "river-value", "mixed-frequencies"]
tags = ["postflop", "strategy"]
glossary = ["thin-value", "blocker", "bluff-catcher", "overbet", "showdown-value", "polarized", "mdf"]
unlock = { quiz = "hard-rivers-quiz" }
minutes = 12
+++

# Hard rivers

Most rivers solve themselves: the hand is strong and bets, or it is weak and gives up. The hard ones are the others, where the strength of the hand does not give the answer and one card matters more than the pair you made. This lesson plays four of them, all on the same board.

The button opened and the big blind called. The button bet a third of the pot on the flop and the full pot on the turn, and got called both times. The river is a three:

```cards
Board: Qc 8d 2h 5s 3c
```

There are 27.42 bb in the pot and 86.54 bb behind. Before you play, build the ranges:

- **The big blind** already called a big bet. What is left is queens, eights, two pairs, some pairs of fives and twos, and a few straight draws.
- **The button** bet the pot on the turn with a [polarized](term:polarized) range: AA, KK, good queens, sets, two pairs and bluffs such as JT, K6, A6 and A4.
- **The three completes straights:** A4 and 64 now beat a set. Remember the four. It decides two of these four hands.

## Thin value: count who calls

For a [thin value bet](term:thin-value) to profit, it has to win more than half the times it gets called. And it needs a little to spare, because sometimes it gets raised and you fold a hand that would have won by checking.

The method is to count. List the hands that call this size and split them into worse and better. If the worse ones only show up for a smaller bet, bet smaller.

You are the button with queen-ten.

```spot
config: btn-bb-srp
flop: Qc 8d 2h
turn: 5s
river: 3c
line: BB:x,BTN:b182,BB:c / BB:x,BTN:b914,BB:c / BB:x
hero: BTN Qd Tc
note: Against half the pot, the worse queens call: Q9, Q7, Q6 and Q4. So do some of the eights. Against the full pot, almost none of the eights but A8 still call, the weakest queens start to fold and the profit of the bet disappears. One step down, with Q9, there are fewer worse queens left to call and checking becomes best. If you bet and the big blind goes all-in, QT folds most of the time.
```

This is value as thin as it gets: one step of kicker separates betting from checking. One mistake here is small next to the pot. Always erring to the same side, checking every hand that is not huge, costs a lot over a year.

## The big bluff needs the right card

All-in here is an [overbet](term:overbet) of more than three times the pot. A bluff of that size needs {{ calc: alpha(pot=27.42, bet=86.54) | pct(0) }} folds. Having nothing is not enough. The hand has to take away from the big blind the few hands that call.

You are the button with king-four. The turn bet was already a bluff, the river did not help, and the hand beats almost nothing at showdown.

```spot
config: btn-bb-srp
flop: Qc 8d 2h
turn: 5s
river: 3c
line: BB:x,BTN:b182,BB:c / BB:x,BTN:b914,BB:c / BB:x
hero: BTN Kh 4h
note: The four is the card. It takes A4 and 64 away from the big blind, the straights that always call, and also Q4 and 84, which often call because of that same four. Compare with K7: it has no pair either, but it blocks none of this, and it almost never goes all-in. A5, on the other hand, checks: the pair of fives wins some showdowns and does not want to become a bluff.
```

Notice the order of the questions. First: does the hand have [showdown value](term:showdown-value)? If so, it is usually not a bluff. Only then: does it block the hands that call?

## Calling the all-in: the pair barely matters

Now switch seats. You are the big blind and the button goes all-in. The price asks for {{ calc: pot_odds(pot=27.42, bet=86.54) | pct(0) }} wins. By the [minimum defense frequency](term:mdf) alone you would defend {{ calc: mdf(pot=27.42, bet=86.54) | pct(0) }} of your range: not much. The question is which hands.

Start with top pair.

```spot
config: btn-bb-srp
flop: Qc 8d 2h
turn: 5s
river: 3c
line: BB:x,BTN:b182,BB:c / BB:x,BTN:b914,BB:c / BB:x,BTN:a
hero: BB Qh 6d
note: The button does not go all-in with just a queen: with AQ, KQ and QJ they bet less. The value in this all-in is straights, sets and two pairs, and all of it beats your top pair. You only beat the bluffs, and your six removes one of the main ones: A6. The pair is good, but the cards are the wrong ones.
```

Now a hand that looks worse.

```spot
config: btn-bb-srp
flop: Qc 8d 2h
turn: 5s
river: 3c
line: BB:x,BTN:b182,BB:c / BB:x,BTN:b914,BB:c / BB:x,BTN:a
hero: BB 8c 4c
note: The pair of eights loses to the same value the queen lost to and beats the same bluffs. The difference is in the two cards: the four removes A4, the straight the button has here, and the eight removes Q8. With less value on the other side, the call makes money. The four also removes a bluff, K4, but it removes more value than bluffs. The reference still folds part of the time, so folding does not count as a mistake.
```

Q6 folds and 84 calls. This is not a rule about pairs: most of the other eights fold, and other queens sometimes call. The two cards decide. That only happens because the bet is huge and the range is polarized. Then both hands are [bluff-catchers](term:bluff-catcher), and the strength of the pair almost stops counting.

## How much time to spend on this

- **Normal size, normal reading.** Against half the pot, almost every queen calls. Blockers come in when the bet is big.
- **First the range, then the card.** The four only matters because A4 and 64 reach this river. On another board it is just a four.
- **The right card changes sides.** In the blockers lesson, the ace was the bad card to call with, because it removed bluffs. Do not memorize "good ace, bad ace". Do the count again.
- **Against someone who does not bluff, none of this matters.** If a player never goes all-in without a huge hand, fold the 84 too. People who study blockers tend to forget this part, and it is worth more than all the rest.

## How to train

After each session, pick one river where you were unsure and write three lists: the opponent's value, the opponent's bluffs, and what your two cards remove from each. It takes two minutes. With time, you start doing it during the hand.
