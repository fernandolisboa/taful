+++
id = "sng-endgame"
version = 1
title = "The SNG endgame and the final heads-up"
prerequisites = ["icm-pressure", "heads-up-101"]
tags = ["tournament", "preflop", "formats"]
glossary = ["sit-and-go", "heads-up", "icm", "bubble-factor", "push-fold", "pot-odds", "equity", "effective-stack", "button"]
unlock = { quiz = "sng-endgame-quiz" }
minutes = 10
+++

# The SNG endgame and the final heads-up

The [Sit & Go](term:sit-and-go) bubble has burst. Three players are left, all of them paid, and the blinds are high. Anyone still playing scared of the bubble gives the tournament away here: from third place to first, the prize more than doubles.

## Three players

The prizes are 50%, 30% and 20%. The stacks, with blinds of 300/600 and no ante:

- **Leader:** 7,000 chips;
- **Second:** 4,500;
- **Short:** 2,000.

The [bubble factors](term:bubble-factor):

- **Leader against second:** {{ calc: bubble_factor(stacks="7000 4500 2000", payouts="50 30 20", player=1, villain=2) }}; **against the short stack:** {{ calc: bubble_factor(stacks="7000 4500 2000", payouts="50 30 20", player=1, villain=3) }}.
- **Second against the leader:** {{ calc: bubble_factor(stacks="7000 4500 2000", payouts="50 30 20", player=2, villain=1) }}; **against the short stack:** {{ calc: bubble_factor(stacks="7000 4500 2000", payouts="50 30 20", player=2, villain=3) }}.
- **Short against the leader:** {{ calc: bubble_factor(stacks="7000 4500 2000", payouts="50 30 20", player=3, villain=1) }}; **against second:** {{ calc: bubble_factor(stacks="7000 4500 2000", payouts="50 30 20", player=3, villain=2) }}.

Only one number is still high: **second against the leader**. They have third prize in hand, but a smaller stack should go out first. The short stack has much less to lose.

## The calls, one by one

Each line is an all-in from the small blind, with the button already out. On the left, what the call needs in chips; on the right, by [ICM](term:icm).

- **Second calls the leader:** {{ calc: pot_odds(pot=1200, bet=3900) | pct(0) }} → {{ calc: icm_call(fold="7600 3900 2000", win="2500 9000 2000", lose="11500 0 2000", payouts="50 30 20", player=2) | pct(0) }}.
- **Short calls the leader:** {{ calc: pot_odds(pot=1200, bet=1400) | pct(0) }} → {{ calc: icm_call(fold="7600 4500 1400", win="5000 4500 4000", lose="9000 4500 0", payouts="50 30 20", player=3) | pct(0) }}.
- **Second calls the short stack:** {{ calc: pot_odds(pot=1200, bet=1400) | pct(0) }} → {{ calc: icm_call(fold="7000 3900 2600", win="7000 6500 0", lose="7000 2500 4000", payouts="50 30 20", player=2) | pct(0) }}.

The plan follows:

- **Leader:** push a lot into second. It is the last place in the tournament where someone has to fold good hands to you.
- **Second:** stay away from the leader without a strong hand, and attack the short stack. Against them you call almost by the [pot odds](term:pot-odds).
- **Short:** play closer to the chips. With a little over 3 bb, push soon: waiting for the other two to clash only works if it happens before the blinds do.

With three players, you pay a blind in two hands out of three. A round costs 1.5 bb in three hands, so folding "until a hand comes" is expensive for everyone.

## The final heads-up

The short stack busts. Both players already have second prize, 30%, and play for 20% more. [Heads-up](term:heads-up), ICM disappears: **the bubble factor is 1, and every chip is worth the same.** Let go of everything you have held back since the bubble.

You have 5,400 chips and the other player has 8,100, still at 300/600. That is 9 bb against 13.5.

- **Your chance of winning,** between equal players, is your share of the chips: {{ calc: icm(stacks="8100 5400", payouts="1", player=2) | pct(0) }}.
- **Your stack is worth** {{ calc: icm(stacks="8100 5400", payouts="50 30 20", player=2) | pct(0) }} of the prizes.
- **The [effective stack](term:effective-stack) is 9 bb for both.** The leader's extra 4.5 bb never go into a pot. They only make sure the leader survives a loss.
- **Doubling up once** takes you to 10,800 chips and {{ calc: icm(stacks="2700 10800", payouts="1", player=2) | pct(0) }}. It works the other way too: a leader who loses one all-in has only 4.5 bb left.

## Who acts when

```seats
players: 2
you: BTN
blinds: yes
```

The [button](term:button) posts the small blind and acts first before the flop. When the third player busts, the button may move in an odd way: the common rule is that nobody pays the big blind twice in a row. Check before you look at your cards.

## Pushing from the button

With 9 bb effective, the game is almost all [push/fold](term:push-fold). You push from the button. Compared with folding, the result depends on how much the big blind calls:

**They call with {{ calc: someone_has(range="22+,A2s+,A2o+,K8s+,K9o+,QTs+,QJo,JTs", players=1) | pct(0) }} of hands (little):**

- A3o: {{ calc: push_ev(hero="Ah3c", calls="22+,A2s+,A2o+,K8s+,K9o+,QTs+,QJo,JTs", pot=1.5, risk=8.5, call=8) | bb(1) }}; J7o: {{ calc: push_ev(hero="Jh7c", calls="22+,A2s+,A2o+,K8s+,K9o+,QTs+,QJo,JTs", pot=1.5, risk=8.5, call=8) | bb(1) }}; T5o: {{ calc: push_ev(hero="Th5c", calls="22+,A2s+,A2o+,K8s+,K9o+,QTs+,QJo,JTs", pot=1.5, risk=8.5, call=8) | bb(1) }}; 72o: {{ calc: push_ev(hero="7h2c", calls="22+,A2s+,A2o+,K8s+,K9o+,QTs+,QJo,JTs", pot=1.5, risk=8.5, call=8) | bb(1) }}.

**With {{ calc: someone_has(range="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", players=1) | pct(0) }}:**

- A3o: {{ calc: push_ev(hero="Ah3c", calls="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", pot=1.5, risk=8.5, call=8) | bb(1) }}; J7o: {{ calc: push_ev(hero="Jh7c", calls="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", pot=1.5, risk=8.5, call=8) | bb(1) }}; T5o: {{ calc: push_ev(hero="Th5c", calls="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", pot=1.5, risk=8.5, call=8) | bb(1) }}; 72o: {{ calc: push_ev(hero="7h2c", calls="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", pot=1.5, risk=8.5, call=8) | bb(1) }}.

**With {{ calc: someone_has(range="22+,A2s+,A2o+,K2s+,K2o+,Q2s+,Q7o+,J5s+,J8o+,T6s+,T8o+,97s+,87s", players=1) | pct(0) }}:**

- A3o: {{ calc: push_ev(hero="Ah3c", calls="22+,A2s+,A2o+,K2s+,K2o+,Q2s+,Q7o+,J5s+,J8o+,T6s+,T8o+,97s+,87s", pot=1.5, risk=8.5, call=8) | bb(1) }}; J7o: {{ calc: push_ev(hero="Jh7c", calls="22+,A2s+,A2o+,K2s+,K2o+,Q2s+,Q7o+,J5s+,J8o+,T6s+,T8o+,97s+,87s", pot=1.5, risk=8.5, call=8) | bb(1) }}; T5o: {{ calc: push_ev(hero="Th5c", calls="22+,A2s+,A2o+,K2s+,K2o+,Q2s+,Q7o+,J5s+,J8o+,T6s+,T8o+,97s+,87s", pot=1.5, risk=8.5, call=8) | bb(1) }}; 72o: {{ calc: push_ev(hero="7h2c", calls="22+,A2s+,A2o+,K2s+,K2o+,Q2s+,Q7o+,J5s+,J8o+,T6s+,T8o+,97s+,87s", pot=1.5, risk=8.5, call=8) | bb(1) }}.

Against someone still playing scared, even 72o makes a profit. Against someone who calls half of their hands, push only the ones that can stand a call. The ace does well against all three, because it is ahead of almost everything without an ace or a pair.

As in the other lessons, these ranges are assumptions, and the math only compares the all-in with folding. With medium hands, completing the small blind or making a minimum raise can be better, above all against someone who does not punish it with an all-in.

## Calling in the big blind

They push 9 bb. You already posted 1 bb and call 8 more: you need {{ calc: pot_odds(pot=2, bet=8) | pct(0) }} [equity](term:equity), and this time ICM adds nothing.

Against someone who pushes {{ calc: someone_has(range="22+,A2s+,A2o+,K2s+,K2o+,Q2s+,Q7o+,J5s+,J8o+,T6s+,T8o+,97s+,87s", players=1) | pct(0) }} of hands:

- **A2o:** {{ calc: equity_vs_range(hero="Ah2c", villain="22+,A2s+,A2o+,K2s+,K2o+,Q2s+,Q7o+,J5s+,J8o+,T6s+,T8o+,97s+,87s", board="") | pct(0) }}. Call.
- **22:** {{ calc: equity_vs_range(hero="2h2c", villain="22+,A2s+,A2o+,K2s+,K2o+,Q2s+,Q7o+,J5s+,J8o+,T6s+,T8o+,97s+,87s", board="") | pct(0) }}. Call.
- **K7o:** {{ calc: equity_vs_range(hero="Kh7c", villain="22+,A2s+,A2o+,K2s+,K2o+,Q2s+,Q7o+,J5s+,J8o+,T6s+,T8o+,97s+,87s", board="") | pct(0) }}. Call.
- **J9o:** {{ calc: equity_vs_range(hero="Jh9c", villain="22+,A2s+,A2o+,K2s+,K2o+,Q2s+,Q7o+,J5s+,J8o+,T6s+,T8o+,97s+,87s", board="") | pct(0) }}. Fold, narrowly.
- **Q5o:** {{ calc: equity_vs_range(hero="Qh5c", villain="22+,A2s+,A2o+,K2s+,K2o+,Q2s+,Q7o+,J5s+,J8o+,T6s+,T8o+,97s+,87s", board="") | pct(0) }}. Fold.

Against someone who only pushes {{ calc: someone_has(range="22+,A2s+,A2o+,K8s+,K9o+,QTs+,QJo,JTs", players=1) | pct(0) }}, K7o drops to {{ calc: equity_vs_range(hero="Kh7c", villain="22+,A2s+,A2o+,K8s+,K9o+,QTs+,QJo,JTs", board="") | pct(0) }} and A2o to {{ calc: equity_vs_range(hero="Ah2c", villain="22+,A2s+,A2o+,K8s+,K9o+,QTs+,QJo,JTs", board="") | pct(0) }}: both become folds. That is how the final heads-up is won. **Find out how much they push and how much they call, and change both of your ranges.**

## Three common mistakes

- **Staying tight.** The habit of the bubble is the biggest gift you can give heads-up.
- **Protecting the lead.** With 9 bb effective, having more chips does not let you wait: the blinds come every hand.
- **Blaming the last hand.** With stacks like these, the better player loses often. Judge your decisions, not the result.

## In Taful

The table does not play SNGs or heads-up yet. Redo the math of this lesson with the stacks of your last heads-up: what did the call need, and which hands do you think they pushed?
