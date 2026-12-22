+++
id = "bounties-pko"
version = 1
title = "Bounties and PKO"
prerequisites = ["final-tables"]
tags = ["tournament", "formats"]
glossary = ["bounty", "pko", "cover", "pot-odds", "equity", "icm", "fold-equity", "all-in"]
unlock = { quiz = "bounties-pko-quiz" }
minutes = 10
+++

# Bounties and PKO

In a tournament with [bounties](term:bounty), knocking someone out pays on the spot. That changes a piece of math you already know: the call.

## How PKO works

The most common format is [PKO](term:pko) (progressive knockout). The buy-in splits in two parts, often equal: one goes to the prizes and the other becomes the bounty on your head. When you knock someone out:

- **half of their bounty** is yours, in cash, right away;
- **the other half** is added to your own bounty.

So bounties grow as the tournament goes on. The winner also keeps their own.

You only win the bounty if you **[cover](term:cover)** the opponent, even by a single chip (equal stacks work too). If they have more chips than you, winning the all-in does not knock them out.

## What a bounty is worth in chips

To put the bounty in the math of a call, you have to turn it into chips. An example: a buy-in of 20, with 10 to the prizes and 10 as a bounty, and a starting stack of 10,000.

1. The 10 that went to the prizes bought 10,000 chips.
2. Knocking out someone who has not knocked anyone out pays half of 10: 5 in cash.
3. At that price, 5 is worth **{{ calc: bounty_chips(cash=5, prize=10, stack=10000) | int }} chips**. Half a starting stack.

If their bounty has already grown to 20, you get 10, worth {{ calc: bounty_chips(cash=10, prize=10, stack=10000) | int }} chips.

**What this math simplifies:**

- **Every chip is worth the same.** It is the price at the start of the tournament. Near the prizes, ICM comes in (further down).
- **The half that goes on your head is worth zero.** In truth it is worth a little: you only collect it if you win the tournament. On the other hand, a bigger bounty makes others call you with more hands.
- **It leaves out what the chips you win earn later,** by covering more players and going after other bounties.

The result is a good ruler, not the exact value.

## The bounty in the call

The bounty joins the pot you win:

**equity needed = what you call / (final pot + bounty in chips)**

Blinds of 500/1,000 with a 1,000 ante. The small blind goes all-in for 12,000 chips. You are in the big blind, you cover them, and you have to call 11,000 more. The [pot odds](term:pot-odds) ask for:

- **without a bounty:** {{ calc: pot_odds(pot=3000, bet=11000) | pct(0) }} [equity](term:equity);
- **with a bounty of {{ calc: bounty_chips(cash=5, prize=10, stack=10000) | int }} chips:** {{ calc: bounty_call(pot=3000, bet=11000, bounty=5000) | pct(0) }};
- **with one of {{ calc: bounty_chips(cash=10, prize=10, stack=10000) | int }}:** {{ calc: bounty_call(pot=3000, bet=11000, bounty=10000) | pct(0) }}.

Assume they push {{ calc: someone_has(range="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", players=1) | pct(0) }} of hands. Against that range:

- **K5s** has {{ calc: equity_vs_range(hero="Ks5s", villain="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", board="") | pct(0) }}: a fold without a bounty, a call with the smaller one.
- **Q7o** has {{ calc: equity_vs_range(hero="Qh7c", villain="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", board="") | pct(0) }}: a fold with the smaller one, narrowly, and a call with the bigger one.
- **72o** has {{ calc: equity_vs_range(hero="7h2c", villain="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", board="") | pct(0) }}: always a fold. The bounty is a discount, not a free pass.

## Big stack, small bounty

Now the same all-in, but for 40,000 chips. You still cover and call 39,000 more:

- **without a bounty:** {{ calc: pot_odds(pot=3000, bet=39000) | pct(0) }};
- **with the one of {{ calc: bounty_chips(cash=5, prize=10, stack=10000) | int }}:** {{ calc: bounty_call(pot=3000, bet=39000, bounty=5000) | pct(0) }};
- **with the one of {{ calc: bounty_chips(cash=10, prize=10, stack=10000) | int }}:** {{ calc: bounty_call(pot=3000, bet=39000, bounty=10000) | pct(0) }}.

The bounty is the same, and now it weighs much less. **What matters is the size of the bounty compared with the pot.** A big bounty on a short stack: call with many more hands. An ordinary bounty on a deep stack: play almost as in a normal tournament.

## The others can do the math too

- **Players who cover you call more.** Your [all-in](term:all-in) has less [fold equity](term:fold-equity) than in a normal tournament. Trade bluffs for hands that can stand a call: aces, pairs and high cards.
- **When you cover, you can go all-in for value with more hands,** because getting called may win you the bounty.
- **Pots with three players.** Several people want the same bounty. It usually goes to whoever wins the pot that holds the busted player's last chips, so calling "along" splits your chance.
- **Having chips is worth more.** Whoever covers the whole table can win any bounty. The short stack cannot win one from anybody bigger.

## Bounties and ICM at the final table

At the final table the two forces pull in opposite directions: [ICM](term:icm) makes the call more expensive, and the bounty makes it cheaper. Go back to the five-player table of the pressure lesson: A has 120,000 chips, C has 60,000 and E has 20,000, with blinds of 2,000/4,000.

Assume it is another PKO, with 450 in prizes, and that each opponent's bounty pays 13.50 in cash: {{ calc: div(a=13.5, b=450) | pct(0) }} of all the prizes. A is in the big blind and the small blind goes all-in.

- **C pushes (15 bb):** A's call needed {{ calc: icm_call(fold="112000 80000 68000 40000 20000", win="180000 80000 0 40000 20000", lose="56000 80000 124000 40000 20000", payouts="40 25 16 11 8", player=1) | pct(0) }} with ICM alone. With the bounty, it needs {{ calc: icm_bounty_call(fold="112000 80000 68000 40000 20000", win="180000 80000 0 40000 20000", lose="56000 80000 124000 40000 20000", payouts="40 25 16 11 8", player=1, bounty=3) | pct(0) }}.
- **E pushes (5 bb):** it needed {{ calc: icm_call(fold="112000 80000 60000 40000 28000", win="140000 80000 60000 40000 0", lose="96000 80000 60000 40000 44000", payouts="40 25 16 11 8", player=1) | pct(0) }}. With the bounty, {{ calc: icm_bounty_call(fold="112000 80000 60000 40000 28000", win="140000 80000 60000 40000 0", lose="96000 80000 60000 40000 44000", payouts="40 25 16 11 8", player=1, bounty=3) | pct(0) }}.

Against E, A calls with any hand that wins {{ calc: icm_bounty_call(fold="112000 80000 60000 40000 28000", win="140000 80000 60000 40000 0", lose="96000 80000 60000 40000 44000", payouts="40 25 16 11 8", player=1, bounty=3) | pct(0) }} of the time, which is practically all of them. And they can lose and still be fine.

What if A pushes and C decides? C does not cover A. **There is no bounty for them to win:** the price is still {{ calc: icm_call(fold="128000 80000 52000 40000 20000", win="64000 80000 116000 40000 20000", lose="180000 80000 0 40000 20000", payouts="40 25 16 11 8", player=3) | pct(0) }}. In a PKO, the advantage of covering is even bigger.

This math uses ICM for the prizes only, and leaves out the bounties each player could still win later. As the tournament goes on, the bounties left tend to be bigger: look at each player's before an all-in.

## Mystery bounty

In some tournaments the value of the bounty is drawn when the player is knocked out, usually only from a certain stage on. The math of the call is the same, with the **average** of the envelopes still in play. You usually get the whole envelope, and nothing goes on your head. If the biggest ones are gone, the average dropped, and your calls should shrink with it. Before the bounty stage, knocking someone out pays nothing.

## Step by step

1. Do I cover them? If not, forget the bounty.
2. How much cash do I get, and what is that worth in chips?
3. Add it to the final pot and divide the call by that total.
4. Are we near the big prizes? The starting price of a chip no longer holds. If the call risks most of your stack, ask for more equity. If it risks little, the bounty can weigh even more than the chip math says.

## In Taful

The table does not play tournaments yet. Before you play a PKO, work out the starting bounty at home: it is the same for the whole tournament, and at the table you only have to multiply.
