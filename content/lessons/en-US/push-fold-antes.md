+++
id = "push-fold-antes"
version = 1
title = "Push/fold and the ante"
prerequisites = ["short-stacks", "fold-equity-101", "icm-101"]
tags = ["tournament", "preflop", "formats"]
glossary = ["push-fold", "ante", "all-in", "fold-equity", "blocker", "pot-odds", "icm"]
unlock = { quiz = "push-fold-antes-quiz" }
minutes = 9
+++

# Push/fold and the ante

In tournaments the blinds go up and your stack, measured in big blinds, shrinks. At around 10 bb or less, many hands have only two options before the flop: go [all-in](term:all-in) or fold. This is the [push/fold](term:push-fold) game (to push is to move all your chips in).

## Why not a normal open

At 10 bb, a raise to 2.5 bb already uses a quarter of the stack. If someone moves all-in over it, you have to call with almost everything or throw those chips away. Going all-in right away solves both problems: it uses all of your [fold equity](term:fold-equity) and nobody can push you off the hand.

## The ante changes the prize

The [ante](term:ante) is a forced bet on top of the blinds. Today it is common for the big blind to pay a 1 bb ante for the whole table. The middle goes from 1.5 bb to 2.5 bb before anyone decides anything.

You have 10 bb in the small blind and everyone folded. The all-in risks the 9.5 bb you have left. If you never won when called, the big blind would have to fold:

- **without an ante:** {{ calc: alpha(pot=1.5, bet=9.5) | pct(0) }} of the time;
- **with an ante:** {{ calc: alpha(pot=2.5, bet=9.5) | pct(0) }}.

The ante also charges those who wait. At a nine-player table each round costs {{ calc: add(a=1.5, b=1) | bb(1) }}: a quarter of a 10 bb stack.

## The math of a push

```seats
players: 9
mark: SB BB
out: UTG UTG1 UTG2 LJ HJ CO BTN
blinds: yes
```

You are in the small blind with 10 bb, there is an ante, and the big blind has more chips than you. To do the math you have to **assume** which hands the big blind calls with. Assume they call with {{ calc: someone_has(range="22+,A2s+,A2o+,K8s+,K9o+,QTs+,QJo,JTs", players=1) | pct(0) }} of hands: every pair, every ace, the good kings and the best broadways. Compared with folding, the all-in earns:

- **K8o:** {{ calc: push_ev(hero="Kh8c", calls="22+,A2s+,A2o+,K8s+,K9o+,QTs+,QJo,JTs", pot=2.5, risk=9.5, call=9) | bb(1) }};
- **T5o:** {{ calc: push_ev(hero="Th5c", calls="22+,A2s+,A2o+,K8s+,K9o+,QTs+,QJo,JTs", pot=2.5, risk=9.5, call=9) | bb(1) }};
- **72o:** {{ calc: push_ev(hero="7h2c", calls="22+,A2s+,A2o+,K8s+,K9o+,QTs+,QJo,JTs", pot=2.5, risk=9.5, call=9) | bb(1) }}.

Even the worst hand in the deck makes a profit, because they fold almost three times out of four. The profit comes from the folds, not from the cards.

Now assume they notice, add almost every king and more connected hands, and call with {{ calc: someone_has(range="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", players=1) | pct(0) }} of hands:

- **K8o:** {{ calc: push_ev(hero="Kh8c", calls="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", pot=2.5, risk=9.5, call=9) | bb(1) }};
- **T5o:** {{ calc: push_ev(hero="Th5c", calls="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", pot=2.5, risk=9.5, call=9) | bb(1) }};
- **72o:** {{ calc: push_ev(hero="7h2c", calls="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", pot=2.5, risk=9.5, call=9) | bb(1) }}.

T5o and 72o lose much of their profit. K8o does not, because they now also call with worse kings and lower hands, which K8o beats.

And against that same big blind, without the ante:

- **K8o:** {{ calc: push_ev(hero="Kh8c", calls="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", pot=1.5, risk=9.5, call=9) | bb(1) }};
- **T5o:** {{ calc: push_ev(hero="Th5c", calls="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", pot=1.5, risk=9.5, call=9) | bb(1) }};
- **72o:** {{ calc: push_ev(hero="7h2c", calls="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", pot=1.5, risk=9.5, call=9) | bb(1) }}.

**The same push is good or bad depending on who calls and how much is in the middle.** These numbers hold for the hands we assumed, and they are not a chart of what to push. They also compare the all-in only with folding: with some hands, completing the small blind or opening small may earn even more.

## Which hands to push first

- **Aces.** Even with a small card, the ace is a [blocker](term:blocker): it removes combos from the hands that call. And A2o still has {{ calc: equity_vs_range(hero="As2c", villain="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", board="") | pct(0) }} equity against the second range above.
- **Pairs.** They hold up best when two high cards call.
- **High cards and suited connected hands.** Against the first range above, 98s has {{ calc: equity_vs_range(hero="9h8h", villain="22+,A2s+,A2o+,K8s+,K9o+,QTs+,QJo,JTs", board="") | pct(0) }}, more than the {{ calc: equity_vs_range(hero="Kh8c", villain="22+,A2s+,A2o+,K8s+,K9o+,QTs+,QJo,JTs", board="") | pct(0) }} of K8o.

## How many players are left to act

Assume each opponent calls with only {{ calc: someone_has(range="66+,A7s+,A9o+,KJs+,KQo", players=1) | pct(0) }} of hands. The chance that at least one of them has one of those hands is about:

- **1 player behind** (small blind): {{ calc: someone_has(range="66+,A7s+,A9o+,KJs+,KQo", players=1) | pct(0) }};
- **2 players behind** (button): {{ calc: someone_has(range="66+,A7s+,A9o+,KJs+,KQo", players=2) | pct(0) }};
- **8 players behind** (UTG at a nine-player table): {{ calc: someone_has(range="66+,A7s+,A9o+,KJs+,KQo", players=8) | pct(0) }}.

That is why a push from early position needs a hand that can stand a call. On the button and in the small blind you can push far more.

## On the other side: calling

A call has no fold equity: only your equity against their range counts. In the big blind, with an ante, facing the small blind's all-in, the [pot odds](term:pot-odds) depend on their stack:

- **10 bb:** {{ calc: pot_odds(pot=3, bet=9) | pct(0) }};
- **5 bb:** {{ calc: pot_odds(pot=3, bet=4) | pct(0) }}.

K5o has {{ calc: equity_vs_range(hero="Kh5c", villain="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", board="") | pct(0) }} against someone who pushes {{ calc: someone_has(range="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", players=1) | pct(0) }} of hands, and {{ calc: equity_vs_range(hero="Kh5c", villain="66+,A7s+,A9o+,KJs+,KQo", board="") | pct(0) }} against someone who pushes {{ calc: someone_has(range="66+,A7s+,A9o+,KJs+,KQo", players=1) | pct(0) }}. At 5 bb it is a call against the first and a fold against the second. At 10 bb it is a fold against both. Before you call, ask what they push with.

## Do not wait too long

With 4 bb in the small blind, your all-in no longer scares anyone: the big blind calls 3 bb more and needs only {{ calc: pot_odds(pot=3, bet=3) | pct(0) }}. They can call with almost anything. Push while your stack still makes someone fold.

## What about ICM?

The math in this lesson is in chips. Near the prizes, [ICM](term:icm) raises the price of calling more than the price of pushing. The next lesson shows the price of the call.

## In Taful

Taful has no push/fold charts and no tournament table yet. Use this lesson to learn the math.
