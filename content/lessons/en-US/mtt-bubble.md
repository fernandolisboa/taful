+++
id = "mtt-bubble"
version = 1
title = "The bubble of a big tournament"
prerequisites = ["icm-pressure"]
tags = ["tournament", "formats"]
glossary = ["bubble", "min-cash", "icm", "bubble-factor", "cover", "hand-for-hand", "equity", "pot-odds", "sit-and-go"]
unlock = { quiz = "mtt-bubble-quiz" }
minutes = 9
+++

# The bubble of a big tournament

The [bubble](term:bubble) of a [Sit & Go](term:sit-and-go) has four players at one table. The bubble of a big tournament has several tables, stacks of every size and a first prize that is (almost always) far away. The rule is the same, but the game is another.

## The example

Sixteen players are left at two tables and 15 get paid. The last prize paid, the [min-cash](term:min-cash), is {{ calc: icm(stacks="0 1 1 1 1 1 1 1 1 1 1 1 1 1 1", payouts="27 18 12.5 9 7 5.5 4.3 3.3 2.6 2.2 1.9 1.8 1.7 1.6 1.6", player=1) | pct(1) }} of the total; first prize is 27%. The stacks, in big blinds:

- **the biggest:** 100, 75, 60 and 50;
- **the middle:** 45, 40, 40, 35, 35, 30, 30, 25 and 25;
- **the short ones:** 20, 15 and 8.

Sixteen players is the most the exact [ICM](term:icm) math reaches here. In a tournament with hundreds of people still alive, first place is further away and ICM usually weighs less on big and medium stacks. The direction is the same.

## Who cares about the min-cash

- **The 8 bb stack** is worth {{ calc: icm(stacks="100 75 60 50 45 40 40 35 35 30 30 25 25 20 15 8", payouts="27 18 12.5 9 7 5.5 4.3 3.3 2.6 2.2 1.9 1.8 1.7 1.6 1.6", player=16) | pct(1) }} of the prizes. The min-cash alone is about three quarters of that number, and it is not guaranteed yet: this stack is the most likely to miss it.
- **The 40 bb stack** is worth {{ calc: icm(stacks="100 75 60 50 45 40 40 35 35 30 30 25 25 20 15 8", payouts="27 18 12.5 9 7 5.5 4.3 3.3 2.6 2.2 1.9 1.8 1.7 1.6 1.6", player=6) | pct(1) }}. The min-cash is only a quarter of it.
- **The 100 bb stack** is worth {{ calc: icm(stacks="100 75 60 50 45 40 40 35 35 30 30 25 25 20 15 8", payouts="27 18 12.5 9 7 5.5 4.3 3.3 2.6 2.2 1.9 1.8 1.7 1.6 1.6", player=1) | pct(1) }}.

The short stack plays to get paid. The others play to go deep, and the bubble is a chance to collect chips for that. A 60 bb stack that folds through the whole bubble "to make sure" trades what the stack is worth for something that was already almost certain.

## The bubble in bubble factors

- **40 bb against 100 bb:** {{ calc: bubble_factor(stacks="100 75 60 50 45 40 40 35 35 30 30 25 25 20 15 8", payouts="27 18 12.5 9 7 5.5 4.3 3.3 2.6 2.2 1.9 1.8 1.7 1.6 1.6", player=6, villain=1) }}. Once the bubble bursts (the 8 bb stack goes out), {{ calc: bubble_factor(stacks="100 75 60 50 45 40 40 35 35 30 30 25 25 20 15", payouts="27 18 12.5 9 7 5.5 4.3 3.3 2.6 2.2 1.9 1.8 1.7 1.6 1.6", player=6, villain=1) }}.
- **75 bb against 100 bb:** {{ calc: bubble_factor(stacks="100 75 60 50 45 40 40 35 35 30 30 25 25 20 15 8", payouts="27 18 12.5 9 7 5.5 4.3 3.3 2.6 2.2 1.9 1.8 1.7 1.6 1.6", player=2, villain=1) }}. Afterwards, {{ calc: bubble_factor(stacks="100 75 60 50 45 40 40 35 35 30 30 25 25 20 15", payouts="27 18 12.5 9 7 5.5 4.3 3.3 2.6 2.2 1.9 1.8 1.7 1.6 1.6", player=2, villain=1) }}.
- **20 bb against 100 bb:** {{ calc: bubble_factor(stacks="100 75 60 50 45 40 40 35 35 30 30 25 25 20 15 8", payouts="27 18 12.5 9 7 5.5 4.3 3.3 2.6 2.2 1.9 1.8 1.7 1.6 1.6", player=14, villain=1) }}. Afterwards, {{ calc: bubble_factor(stacks="100 75 60 50 45 40 40 35 35 30 30 25 25 20 15", payouts="27 18 12.5 9 7 5.5 4.3 3.3 2.6 2.2 1.9 1.8 1.7 1.6 1.6", player=14, villain=1) }}.
- **100 bb against 8 bb:** {{ calc: bubble_factor(stacks="100 75 60 50 45 40 40 35 35 30 30 25 25 20 15 8", payouts="27 18 12.5 9 7 5.5 4.3 3.3 2.6 2.2 1.9 1.8 1.7 1.6 1.6", player=1, villain=16) }}.

Two messages. The [bubble factor](term:bubble-factor) drops in a single hand, the one that bursts the bubble, and it drops more for those with fewer chips. The second-biggest stack's drops least and stays high, because what weighs on them is the big prizes, not the small one.

## The same call, one hand later

You have 20 bb in the big blind, with an ante. The leader, in the small blind, puts you all-in. In chips, the [pot odds](term:pot-odds) ask for {{ calc: pot_odds(pot=3, bet=18) | pct(0) }}.

- **On the bubble:** {{ calc: icm_call(fold="102 75 60 50 45 40 40 35 35 30 30 25 25 18 15 8", win="81 75 60 50 45 40 40 35 35 30 30 25 25 39 15 8", lose="120 75 60 50 45 40 40 35 35 30 30 25 25 0 15 8", payouts="27 18 12.5 9 7 5.5 4.3 3.3 2.6 2.2 1.9 1.8 1.7 1.6 1.6", player=14) | pct(0) }} [equity](term:equity).
- **Once it has burst:** {{ calc: icm_call(fold="102 75 60 50 45 40 40 35 35 30 30 25 25 18 15", win="81 75 60 50 45 40 40 35 35 30 30 25 25 39 15", lose="120 75 60 50 45 40 40 35 35 30 30 25 25 0 15", payouts="27 18 12.5 9 7 5.5 4.3 3.3 2.6 2.2 1.9 1.8 1.7 1.6 1.6", player=14) | pct(0) }}.

Assume they push {{ calc: someone_has(range="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", players=1) | pct(0) }} of hands. Against that range:

- **99** has {{ calc: equity_vs_range(hero="9s9h", villain="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", board="") | pct(0) }} and **AQo** {{ calc: equity_vs_range(hero="AsQc", villain="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", board="") | pct(0) }}: a call in both cases, narrowly on the bubble.
- **AJo** has {{ calc: equity_vs_range(hero="AsJc", villain="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", board="") | pct(0) }}, **77** has {{ calc: equity_vs_range(hero="7s7h", villain="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", board="") | pct(0) }} and **A9o** {{ calc: equity_vs_range(hero="As9c", villain="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", board="") | pct(0) }}: a fold on the bubble, a call one hand later.

You did not get braver. The price changed.

## Each stack on the bubble

**The big one.** This is your best moment of the tournament. Open a lot of pots, above all against the medium stacks you [cover](term:cover), with sizes that threaten their whole stack on the bets to come. Avoid only the other big stack: against them you have a lot to lose too.

**The medium one.** Call little and choose well whom to attack. You can still pressure the stacks smaller than yours. Against the big one, fold good hands without guilt.

**The short one.** The two most common mistakes live here:

- **Calling out of impatience.** With 8 bb in the big blind, facing the leader's all-in, chips ask for {{ calc: pot_odds(pot=3, bet=6) | pct(0) }} and ICM for {{ calc: icm_call(fold="102 75 60 50 45 40 40 35 35 30 30 25 25 20 15 6", win="93 75 60 50 45 40 40 35 35 30 30 25 25 20 15 15", lose="108 75 60 50 45 40 40 35 35 30 30 25 25 20 15 0", payouts="27 18 12.5 9 7 5.5 4.3 3.3 2.6 2.2 1.9 1.8 1.7 1.6 1.6", player=16) | pct(0) }}.
- **Folding everything.** If someone is shorter and pays the blinds before you, waiting can be right. If you are the shortest, someone else may still bust first, but each round of blinds takes away the chips that make others fold. Push a reasonable hand while you still scare someone.

**Against the short stack, the big one calls almost by chips.** If the 8 bb stack pushes from the small blind into the leader's big blind, the call needs {{ calc: pot_odds(pot=3, bet=7) | pct(0) }} in chips and {{ calc: icm_call(fold="98 75 60 50 45 40 40 35 35 30 30 25 25 20 15 10", win="108 75 60 50 45 40 40 35 35 30 30 25 25 20 15 0", lose="91 75 60 50 45 40 40 35 35 30 30 25 25 20 15 17", payouts="27 18 12.5 9 7 5.5 4.3 3.3 2.6 2.2 1.9 1.8 1.7 1.6 1.6", player=1) | pct(0) }} by ICM.

## Watch the other tables

Your bubble may burst at a table you cannot see.

- **Count the short stacks in the tournament,** not only at your table. Two 3 bb stacks elsewhere change what your fold is worth.
- **Know who pays the blinds first.** A 5 bb stack that just paid them lasts longer than a 7 bb stack about to.
- **[Hand-for-hand](term:hand-for-hand).** Near the bubble, the director has every table play one hand at a time, together. That way nobody gains by playing slowly.

## After it bursts

Many players who were frozen loosen up all at once, and the short stacks go all-in with almost anything. Adjust right away: steal less from the short stacks, call their all-ins with more hands, and go back to stealing when the table calms down.

And the next jumps? Right after the bubble, prizes usually climb slowly over many places. ICM weighs less there than on the bubble, and grows again near the final table. That is the next lesson.

## In Taful

The table does not play tournaments yet. When you play one, take notes on your next bubble: who opened the most pots, who froze, and what you folded out of fear rather than math.
