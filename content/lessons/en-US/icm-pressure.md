+++
id = "icm-pressure"
version = 1
title = "ICM pressure: covering and being covered"
prerequisites = ["sng-bubble"]
tags = ["tournament", "formats"]
glossary = ["icm", "cover", "bubble-factor", "equity", "pot-odds", "all-in", "fold-equity"]
unlock = { quiz = "icm-pressure-quiz" }
minutes = 10
+++

# ICM pressure: covering and being covered

You already know that [ICM](term:icm) makes all-ins more expensive and that the [bubble factor](term:bubble-factor) measures that price. The missing part is the one that decides tournaments: **the price is not the same for both sides.** Players who know which side they are on attack at the right time and get out at the right time.

## Covering

You [cover](term:cover) an opponent when you have more chips than they do. In an [all-in](term:all-in) between the two of you, the one who covers can lose and stay in the tournament. The one who is covered plays for their life.

A final table with five players. The prizes left split 40%, 25%, 16%, 11% and 8%, and the blinds are 2,000/4,000 with a 4,000 ante paid by the big blind.

- **A:** 120,000 chips (30 bb);
- **B:** 80,000 (20 bb);
- **C:** 60,000 (15 bb);
- **D:** 40,000 (10 bb);
- **E:** 20,000 (5 bb).

## One player, several prices

Look at C's bubble factor against each of them:

- **against A:** {{ calc: bubble_factor(stacks="120000 80000 60000 40000 20000", payouts="40 25 16 11 8", player=3, villain=1) }};
- **against B:** {{ calc: bubble_factor(stacks="120000 80000 60000 40000 20000", payouts="40 25 16 11 8", player=3, villain=2) }};
- **against D:** {{ calc: bubble_factor(stacks="120000 80000 60000 40000 20000", payouts="40 25 16 11 8", player=3, villain=4) }};
- **against E:** {{ calc: bubble_factor(stacks="120000 80000 60000 40000 20000", payouts="40 25 16 11 8", player=3, villain=5) }}.

C does not have "a" bubble factor. They have one per opponent. Against players who cover them, losing costs almost twice what winning earns. Against players they cover, the math is much closer to a cash game's.

Now the whole tournament in four numbers:

- **A against B:** {{ calc: bubble_factor(stacks="120000 80000 60000 40000 20000", payouts="40 25 16 11 8", player=1, villain=2) }}. **B against A:** {{ calc: bubble_factor(stacks="120000 80000 60000 40000 20000", payouts="40 25 16 11 8", player=2, villain=1) }}.
- **A against E:** {{ calc: bubble_factor(stacks="120000 80000 60000 40000 20000", payouts="40 25 16 11 8", player=1, villain=5) }}. **E against A:** {{ calc: bubble_factor(stacks="120000 80000 60000 40000 20000", payouts="40 25 16 11 8", player=5, villain=1) }}.

The highest of all is **B against A**. Second in chips has the most to lose: busting now pays fifth prize, when three smaller stacks should go out first. Making them pay for that is A's job.

## The same bet, two calls

```seats
players: 5
mark: SB BB
out: HJ CO BTN
blinds: yes
```

A is in the small blind and C in the big blind. Everyone folds and the small blind goes all-in. How much [equity](term:equity) does the big blind need to call?

- **A pushes, C decides.** In chips, the [pot odds](term:pot-odds) ask for {{ calc: pot_odds(pot=12000, bet=52000) | pct(0) }}. By ICM, {{ calc: icm_call(fold="128000 80000 52000 40000 20000", win="64000 80000 116000 40000 20000", lose="180000 80000 0 40000 20000", payouts="40 25 16 11 8", player=3) | pct(0) }}.
- **Now swap the seats: C pushes, A decides.** In chips, {{ calc: pot_odds(pot=12000, bet=56000) | pct(0) }}. By ICM, {{ calc: icm_call(fold="112000 80000 68000 40000 20000", win="180000 80000 0 40000 20000", lose="56000 80000 124000 40000 20000", payouts="40 25 16 11 8", player=1) | pct(0) }}.

The chips at stake are almost the same. Assume that in both cases the pusher does it with {{ calc: someone_has(range="22+,A2s+,A2o+,K2s+,K5o+,Q4s+,Q8o+,J6s+,J8o+,T6s+,T8o+,96s+,98o,85s+,75s+,64s+,54s", players=1) | pct(0) }} of hands. Against that range:

- **AJs** has {{ calc: equity_vs_range(hero="AsJs", villain="22+,A2s+,A2o+,K2s+,K5o+,Q4s+,Q8o+,J6s+,J8o+,T6s+,T8o+,96s+,98o,85s+,75s+,64s+,54s", board="") | pct(0) }}: both call.
- **ATo** has {{ calc: equity_vs_range(hero="AsTc", villain="22+,A2s+,A2o+,K2s+,K5o+,Q4s+,Q8o+,J6s+,J8o+,T6s+,T8o+,96s+,98o,85s+,75s+,64s+,54s", board="") | pct(0) }} and **77** has {{ calc: equity_vs_range(hero="7s7h", villain="22+,A2s+,A2o+,K2s+,K5o+,Q4s+,Q8o+,J6s+,J8o+,T6s+,T8o+,96s+,98o,85s+,75s+,64s+,54s", board="") | pct(0) }}: A calls, C folds.

The same hand, against the same range, is a call for one and a fold for the other.

## The other side: the pusher

The opponent's fold is what pays for the pressure. You push J7s from the small blind. How often does the big blind have to fold for the all-in to break even, by ICM?

- **A pushes into C.** Assume C, afraid of busting, calls with only {{ calc: someone_has(range="88+,ATs+,AJo+,KQs", players=1) | pct(0) }} of hands (88 or better, the best aces and KQs). A needs {{ calc: icm_push_folds(hero="Jh7h", calls="88+,ATs+,AJo+,KQs", fold="118000 80000 62000 40000 20000", steal="128000 80000 52000 40000 20000", win="180000 80000 0 40000 20000", lose="64000 80000 116000 40000 20000", payouts="40 25 16 11 8", player=1) | pct(0) }} folds, and C folds {{ calc: push_folds(hero="Jh7h", calls="88+,ATs+,AJo+,KQs") | pct(0) }} of the time. Plenty to spare.
- **C pushes into A.** A can call with many more hands: assume {{ calc: someone_has(range="22+,A2s+,A2o+,K8s+,K9o+,QTs+,QJo,JTs", players=1) | pct(0) }}. C needs {{ calc: icm_push_folds(hero="Jh7h", calls="22+,A2s+,A2o+,K8s+,K9o+,QTs+,QJo,JTs", fold="122000 80000 58000 40000 20000", steal="112000 80000 68000 40000 20000", win="56000 80000 124000 40000 20000", lose="180000 80000 0 40000 20000", payouts="40 25 16 11 8", player=3) | pct(0) }} folds, and A folds {{ calc: push_folds(hero="Jh7h", calls="22+,A2s+,A2o+,K8s+,K9o+,QTs+,QJo,JTs") | pct(0) }} of the time. Not enough.

The cruel detail: in chips, that second push **wins** {{ calc: push_ev(hero="Jh7h", calls="22+,A2s+,A2o+,K8s+,K9o+,QTs+,QJo,JTs", pot=2.5, risk=14.5, call=14) | bb(1) }} each time, compared with folding. In prizes, it loses. It is the kind of mistake nobody notices, because it works most of the time.

Notice two things:

- **The player who covers needs fewer folds and gets more of them.** The two advantages add up.
- **The ranges are assumptions.** If C starts calling with many more hands, A's push earns less. But then C loses money too, and the ones who gain are the players out of the pot.

## How to use it

**When you cover:**

- Attack the medium stacks, who have a lot to lose and smaller stacks behind them. They have to fold almost everything.
- Do not confuse pressure with stubbornness. Against the 5 bb stack you have almost no [fold equity](term:fold-equity): they will call. Against them, push hands that can stand a call.
- Losing to the player right below you hurts too. A's factor against B is {{ calc: bubble_factor(stacks="120000 80000 60000 40000 20000", payouts="40 25 16 11 8", player=1, villain=2) }}, not 1.

**When you are covered:**

- Avoid big pots with whoever covers you. Pick another target: C pays {{ calc: bubble_factor(stacks="120000 80000 60000 40000 20000", payouts="40 25 16 11 8", player=3, villain=4) }} against D and {{ calc: bubble_factor(stacks="120000 80000 60000 40000 20000", payouts="40 25 16 11 8", player=3, villain=1) }} against A.
- Being the first to bet is worth more than calling. The pusher also wins when the other folds; the caller only wins at showdown.
- If the player who covers you is in the big blind, open less. If they sit on your left, expect to be under pressure all night.

**When you are the smallest:** your factor against A is {{ calc: bubble_factor(stacks="120000 80000 60000 40000 20000", payouts="40 25 16 11 8", player=5, villain=1) }}, lower than everyone's in the middle. You have little to lose. After the leader, you are the freest stack at the table, and you should use that before the blinds eat it.

## Before each hand

Three questions:

1. Who covers me, and where do they sit?
2. Whom do I cover, and which of them has something to lose?
3. Is someone much smaller than me about to bust? If so, my fold is worth more.

## In Taful

The table plays cash games, where losing your stack costs only your stack. The pressure in this lesson does not show up there. Practice the question "who covers whom?" by looking at the stacks before your cards when you play a tournament.
