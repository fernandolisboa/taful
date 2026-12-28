+++
id = "node-locking"
version = 1
title = "Node locking: fixing the opponent"
prerequisites = ["mixed-frequencies", "gto-vs-exploit"]
tags = ["strategy"]
glossary = ["node-locking", "best-response", "exploit", "solver", "gto", "alpha"]
unlock = { quiz = "node-locking-quiz" }
minutes = 9
+++

# Node locking: fixing the opponent

The solver assumes both players get everything right. Your opponent does not. [Node locking](term:node-locking) is how you ask the right question: **"if they play like this, what do I do?"**

## The idea

A *node* is a decision point: "big blind, on the turn, after a pot-sized bet". In an ordinary solve, both sides adjust at every point. With node locking, you:

1. pick a point and **write by hand** what the opponent does there, for example "folds more than they should";
2. lock that strategy so the solver does not correct it;
3. let the rest be calculated again.

What comes out is your best play against that mistake. Comparing it with the original equilibrium shows how big the [exploit](term:exploit) is and what changes in your range.

## Taful's bots are locked strategies

Taful has no screen for locking nodes. But it ships the finished result for four players: nit, TAG, calling station and maniac. Each one is the reference strategy with fixed deviations, locked **at every point** where they act. Against a profile, the EV of each action is that of your [best response](term:best-response): what it earns if you play perfectly against those mistakes from there on.

So there are two different things on screen. The **frequencies** are the reference's, which knows nothing of their mistakes (on the river, it is recalculated with the hands the profile brought there). The **EVs** and the grade are against the profile. When the two disagree, the distance between them is the exploit.

## Lock the nit

You are the button on K-8-3-5 with queen-ten: no pair and no strong draw. You bet small on the flop, the big blind called and checked the turn. The reference almost always checks here. The opponent is the nit.

```spot
config: btn-bb-srp
flop: Kc 8d 3h
turn: 5s
line: BB:x,BTN:b182,BB:c / BB:x
hero: BTN Qd Tc
opponent: nit
note: The nit folds every pair of eights and almost every king-nine to a pot-sized bet. A hand the reference would check becomes a very profitable bluff. They fold almost as much to the smaller bet; the bigger one earns more because of the river. The hands that called, such as KJ and KT, fold a lot to another big bet, and by then the pot is bigger.
```

Now swap the lock. Same hand, same board, and the opponent is the calling station.

```spot
config: btn-bb-srp
flop: Kc 8d 3h
turn: 5s
line: BB:x,BTN:b182,BB:c / BB:x
hero: BTN Qd Tc
opponent: calling-station
note: The same bluff now throws away all the value of the hand. The station calls with almost any pair, threes included. Checking keeps the chance to hit a queen or a ten for free, and when that happens they pay you.
```

If you mix up the two players, the exploit that won the most becomes an expensive mistake. **The answer is only as good as the read.**

## How wrong can the read be

Before trusting a lock, ask how far off it can be. You bluff 10 bb into a 10 bb pot, with no chance to win when called. The break-even point is {{ calc: alpha(pot=10, bet=10) | pct(0) }} folds. Suppose your read was 60%:

- **if it really is 60%:** {{ calc: bluff_ev(folds=0.6, pot=10, bet=10) | bb(0) }};
- **if it is 50%:** {{ calc: bluff_ev(folds=0.5, pot=10, bet=10) | bb(0) }};
- **if it is 40%:** {{ calc: bluff_ev(folds=0.4, pot=10, bet=10) | bb(0) }}.

There is room to be a little wrong. If your exploit only wins when the read is exact, it is not a good exploit.

## What the best response leaves out

- **It is extreme.** Since it fears no answer, the math says "always" and "never". That leaves you as exploitable as they are. Against real people, move toward the response, not all the way to it.
- **It exploits the model, not only the player.** On the flop and the turn, the station bot pays little attention to size and calls even huge all-ins. That is why the app sometimes tells you to bet everything on the turn. On the river it already gets scared by an all-in of many times the pot, as a person who calls too much usually does. Take the direction, "bet bigger for value", not the exact size.
- **Locking one point changes the others.** Someone who folds too much on the flop reaches the turn with a stronger range. If the flop is their only mistake, bluffing again later can be wrong. Taful's nit makes the mistake on every street, which is why keeping up the pressure works.
- **The opponent changes.** The lock is a snapshot. If they start calling, redo it.

## In practice

You do not need a program to use the idea. Facing an opponent: **what is the mistake, at which point does it happen, and which action of mine charges for it?** If you cannot answer all three, play the baseline.
