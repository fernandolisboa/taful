+++
id = "blockers"
version = 1
title = "Blockers in practice"
prerequisites = ["overbets", "combos-101", "bluff-catching"]
tags = ["postflop", "ranges"]
glossary = ["blocker", "combo", "bluff-catcher", "showdown-value"]
unlock = { quiz = "blockers-quiz" }
minutes = 9
+++

# Blockers in practice

A [blocker](term:blocker) is a card of yours that the opponent cannot hold. It almost never decides a hand on its own. It decides between similar hands, which is where many players just guess.

## How much one card removes

Count with a king on the board:

- **KK (a set):** 3 kings are left, so {{ calc: choose(n=3, k=2) | int }} [combos](term:combo). If you hold a king, {{ calc: choose(n=2, k=2) | int }} is left.
- **AK:** 4 aces × 3 kings = {{ calc: mul(a=4, b=3) | int }} combos. If you hold an ace, {{ calc: mul(a=3, b=3) | int }}. If you hold a king, {{ calc: mul(a=4, b=2) | int }}.

One card cuts a big piece of one specific hand, but a small piece of a wide range. That is why blockers matter little on the flop and a lot on the river, when few hands are left and the decision is close.

## Bluffing: two questions

1. **Do I block the hands that call?** Good. Fewer calls.
2. **Do I block the hands that fold?** Bad. I removed exactly the hands that were giving up.

The second is the one people forget. A missed flush draw looks like the perfect bluff, but its two suited cards take away the opponent's draws in the same suit, which were going to fold. The best bluff is often a hand with no pair and without the suit of the draw.

## Calling: the same questions, reversed

With a [bluff-catcher](term:bluff-catcher), the ideal hand **blocks their value** and **does not block their bluffs**. If two bluff-catchers lose to the same value and beat the same bluffs, the EV difference between them is only in the cards they remove from the other side.

## Two tens, two decisions

Same board and same bet, twice. You are the button in a 3-bet pot. The small blind bet small on the flop, checked the turn, and now bets 125% of the pot on the river. You have second pair, first with an ace and then with a queen.

```spot
config: btn-sb-3bp
flop: Kc Td 3h
turn: 7c
river: 2h
line: SB:b500,BTN:c / SB:x,BTN:x / SB:b3750
hero: BTN Ah Ts
note: The ace looks like a better kicker, but it helps very little: almost all the value bets beat both hands. What it does is remove bluffs: most of the small blind's bluffs at this size are ace-high hands such as AJ and A9. It also removes AA and AK, but those mostly go all-in here. The call ends up close to break-even.
```

```spot
config: btn-sb-3bp
flop: Kc Td 3h
turn: 7c
river: 2h
line: SB:b500,BTN:c / SB:x,BTN:x / SB:b3750
hero: BTN Qs Ts
note: The kicker is worse and the call is better. The queen leaves every ace-high bluff in their range and takes away value: KQ and QQ. It also removes QJ, a bluff, but that one mostly goes all-in. Compare the EV of this call with the previous one.
```

## What not to do

- **Bluffing just because you hold the ace.** The blocker picks among bluff candidates. A hand with [showdown value](term:showdown-value) was not a candidate.
- **Using blockers against someone who does not fold.** A blocker removes a few calling combos. Against someone who calls with everything, too many calls remain.
- **Counting a blocker to a hand they do not have.** Blocking AA is worth nothing if they would have 4-bet AA before the flop. Build the range first, then remove the cards.
