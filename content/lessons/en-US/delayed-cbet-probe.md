+++
id = "delayed-cbet-probe"
version = 1
title = "Delayed c-bets and probes"
prerequisites = ["planning-three-streets", "turn-play", "out-of-position"]
tags = ["postflop", "strategy"]
glossary = ["delayed-cbet", "probe", "c-bet", "capped", "showdown-value", "position"]
unlock = { quiz = "delayed-cbet-probe-quiz" }
minutes = 9
+++

# Delayed c-bets and probes

The flop went check, check. Nobody showed strength, and many players play the turn on autopilot. But the two checks said something about both ranges, and the turn is the time to use it.

## What each check says

- **The raiser who did not bet the flop** usually has medium hands that do not want a big pot, weak hands that gave up and a few strong ones held back on purpose. The hands that most wanted chips would usually have bet already.
- **The defender who checked** has said almost nothing yet: they check to the raiser with nearly everything. Only the **second** check, on the turn, speaks up.

## The two bets

- **[Delayed c-bet](term:delayed-cbet):** the raiser checked the flop and bets the turn after the opponent checks again.
- **[Probe](term:probe):** the defender, out of [position](term:position), bets first on the turn because the opponent did not bet the flop.

One attacks two checks from the defender. The other attacks one check from the player who should have the stronger hand.

## The delayed c-bet

After two checks, the defender's range has lost most of its strong hands: many of them would have bet the turn. It is a good moment for:

- **value that waited:** a pair that was too medium for three streets on the flop and now wants one or two;
- **bluffs that picked something up:** high cards that found a draw on the turn;
- **protection:** the opponent's two overcards still have six outs against your pair.

Hands with weak [showdown value](term:showdown-value), called only by better, stay in the check. And checking is still the most common play on many turns: the delayed c-bet picks its hands, it is not automatic.

You are the button with a pair of eights on K-7-5. The big blind checked and you checked back. The turn is a two, and they check again.

```spot
config: btn-bb-srp
flop: Kc 7d 5d
turn: 2s
line: BB:x,BTN:x / BB:x
hero: BTN 8h 8c
note: A pair that did not want three streets on the flop now wants one. Hands like QJ and T9 fold, and each of them had six cards to pass the eights. Pairs of sevens still call, and some pairs of fives too. Queens check in this same situation: few cards can pass them, so they do not need protection.
```

## The probe

A player who checks back the flop is left with a more [capped](term:capped) range, with fewer very strong hands. If the turn helps the defender, betting is better than checking and waiting: the opponent can just check again and see the river for free.

- **Good turns to probe:** low and medium cards, and ones that pair the second or third card of the flop. The defender has more of them.
- **Bad turns:** an ace or a king, on most flops. The raiser has more of those cards.
- **Hands:** two pair and sets that were waiting for a bet that never came, top pair, and draws that gain a lot from a fold.

The same flop, from the other side. You are the big blind, the button checked back, and the turn is a seven.

```spot
config: btn-bb-srp
flop: Kc 7d 5d
turn: 7s
line: BB:x,BTN:x /
hero: BB 8h 7h
note: The big blind has far more sevens than the button, who usually bets theirs on the flop. You made trips, and the button is left with weak kings and medium pairs that still call a pot-size bet. A check risks a free river, because the button also checks a large part of their range. Against a perfect opponent that costs almost nothing, since they sometimes bet for you. Against someone who checks too much, betting earns far more. With an ace instead of the seven, almost the whole big blind range would check.
```

## What if you check?

Checking some good hands on the turn is still right. If you always probe when you have something, your turn check becomes an invitation for the other side's delayed c-bet. The two bets feed each other: each punishes the range that forgot to keep good hands back.

## At the table

Against someone who c-bets almost everything, a flop check says a lot: they often gave up, and the probe earns more. Against someone who checks strong hands to set a trap, bet for value and cut the bluffs. Notice what they show down after a flop with no bet.
