+++
id = "final-tables"
version = 1
title = "Final tables"
prerequisites = ["mtt-bubble"]
tags = ["tournament", "formats"]
glossary = ["final-table", "pay-jump", "icm", "bubble-factor", "cover", "equity", "pot-odds", "chip-chop"]
unlock = { quiz = "final-tables-quiz" }
minutes = 10
+++

# Final tables

The [final table](term:final-table) is where most of the tournament's money is. It is also where playing as if chips were money costs the most.

## Prizes climb in jumps

Nine players. The money left splits like this: 30%, 20%, 14%, 10%, 8%, 6.5%, 5%, 3.7% and 2.8%. The difference between one place and the next is a [pay jump](term:pay-jump):

- **ninth to eighth:** {{ calc: div(a=0.9, b=100) | pct(1) }} of the total;
- **third to second:** {{ calc: div(a=6, b=100) | pct(1) }};
- **second to first:** {{ calc: div(a=10, b=100) | pct(1) }}.

The jumps grow. Climbing one place early in the final table is good; being alive with chips when three are left is much better. Players who only want "one more step" end up with 5 bb just when the steps get tall.

## The map of the table

The stacks, in big blinds: 90, 70, 55, 45, 40, 35, 30, 25 and 5. Some [bubble factors](term:bubble-factor):

- **70 against 90:** {{ calc: bubble_factor(stacks="90 70 55 45 40 35 30 25 5", payouts="30 20 14 10 8 6.5 5 3.7 2.8", player=2, villain=1) }}. Second in chips against the leader, the most expensive one again.
- **90 against 70:** {{ calc: bubble_factor(stacks="90 70 55 45 40 35 30 25 5", payouts="30 20 14 10 8 6.5 5 3.7 2.8", player=1, villain=2) }}. The leader suffers too: this is the opponent who can hurt them most.
- **45 against 90:** {{ calc: bubble_factor(stacks="90 70 55 45 40 35 30 25 5", payouts="30 20 14 10 8 6.5 5 3.7 2.8", player=4, villain=1) }}.
- **45 against 40:** {{ calc: bubble_factor(stacks="90 70 55 45 40 35 30 25 5", payouts="30 20 14 10 8 6.5 5 3.7 2.8", player=4, villain=5) }}. Even when one narrowly [covers](term:cover) the other, an all-in between medium stacks is expensive for both.
- **25 against 90:** {{ calc: bubble_factor(stacks="90 70 55 45 40 35 30 25 5", payouts="30 20 14 10 8 6.5 5 3.7 2.8", player=8, villain=1) }}.
- **5 against 90:** {{ calc: bubble_factor(stacks="90 70 55 45 40 35 30 25 5", payouts="30 20 14 10 8 6.5 5 3.7 2.8", player=9, villain=1) }}.

Compare it with the bubble: [ICM](term:icm) weighs as much here as there, and now it lasts the whole table, not one hand.

## The 5 bb stack changes your hand

While the 5 bb stack is alive, there is someone to go out before you. The 45 stack's factor against the leader is {{ calc: bubble_factor(stacks="90 70 55 45 40 35 30 25 5", payouts="30 20 14 10 8 6.5 5 3.7 2.8", player=4, villain=1) }}. If the 5 bb stack busts and the leader gets those chips, it drops to {{ calc: bubble_factor(stacks="95 70 55 45 40 35 30 25", payouts="30 20 14 10 8 6.5 5 3.7 2.8", player=4, villain=1) }}.

So, with a very short stack at the table:

- **the medium stacks** avoid big pots with each other. Two medium stacks knocking each other out hand money to everyone else;
- **the leader** attacks nonstop. Everyone wants to wait for the short stack to bust, and the leader charges for that wait;
- **the short stack** knows everyone wants them out. They will be called, so they need a hand that can stand it.

## After the flop

ICM is not only for all-ins before the flop. You have 45 bb, the leader has 90, and each of you put 10 in the pot. On the river there are 20 bb in the middle, and the leader bets your remaining 35 bb.

- **In chips,** the call asks for {{ calc: pot_odds(pot=20, bet=35) | pct(0) }} [equity](term:equity): the usual [pot odds](term:pot-odds).
- **By ICM,** it asks for {{ calc: icm_call(fold="100 70 55 35 40 35 30 25 5", win="45 70 55 90 40 35 30 25 5", lose="135 70 55 0 40 35 30 25 5", payouts="30 20 14 10 8 6.5 5 3.7 2.8", player=4) | pct(0) }}.
- **If you go all-in and the leader is the one deciding,** they need {{ calc: icm_call(fold="80 70 55 55 40 35 30 25 5", win="135 70 55 0 40 35 30 25 5", lose="45 70 55 90 40 35 30 25 5", payouts="30 20 14 10 8 6.5 5 3.7 2.8", player=1) | pct(0) }}.

With a bluff-catcher the difference is huge. In a cash game it would be enough for them to bluff two times in five; here they would have to bluff more than half of the time. A few habits follow:

- **Covered, keep pots small.** Check more with medium hands, and think about the river before you call the flop.
- **Covering, bet in a way that threatens the whole stack.** It does not even have to be big: a small flop bet already says two more are coming.
- **Bet less for thin value** against players who cover you, because a raise leaves you with a very expensive decision.

## Where you sit

A leader on your left acts after you in almost every hand and can answer each of your raises with an all-in. On your right, they act first, and you choose what to play. You cannot pick your seat, but you should change the plan: with them on your left, open fewer hands and prefer the ones that can stand an all-in.

## The deal

When few players are left, someone often proposes splitting the money right there. There are two usual ways:

- **by ICM:** each player takes what their stack is worth;
- **by chips ([chip chop](term:chip-chop)):** each player takes the smallest prize, and the rest is split in proportion to the chips.

Three are left, the prizes are 50%, 30% and 20%, and the stacks are 80, 12 and 8 bb:

- **80 bb:** {{ calc: icm(stacks="80 12 8", payouts="50 30 20", player=1) | pct(1) }} by ICM, {{ calc: chip_chop(stacks="80 12 8", payouts="50 30 20", player=1) | pct(1) }} by chips;
- **12 bb:** {{ calc: icm(stacks="80 12 8", payouts="50 30 20", player=2) | pct(1) }} by ICM, {{ calc: chip_chop(stacks="80 12 8", payouts="50 30 20", player=2) | pct(1) }} by chips;
- **8 bb:** {{ calc: icm(stacks="80 12 8", payouts="50 30 20", player=3) | pct(1) }} by ICM, {{ calc: chip_chop(stacks="80 12 8", payouts="50 30 20", player=3) | pct(1) }} by chips.

Look at the leader in the split by chips: they would take **more than first prize** without having won the tournament. A chip chop favors whoever has the most chips, and the difference comes from the others. If you are one of the smaller stacks, ask for the ICM numbers.

ICM treats everyone as equal. If you play much better than the others and the stacks are deep, you can ask for more, or decline. If the blinds are already eating the stacks, your edge is small, and a fair deal removes a lot of variance. Read the tournament's rules first: not every place allows deals.

## Summary

- Count the stacks before each hand: who covers whom, and who is about to bust.
- Medium against medium is the clash neither of them wants. Medium against leader is the one the leader wants.
- Play for the last three prizes, not only for the next step. The exception is when someone much smaller is about to bust: then waiting pays.

## In Taful

The table does not play final tables yet. The math here uses ICM, which does not see position, skill or the next blinds: use its direction.
