+++
id = "live-play"
version = 1
title = "Live play"
prerequisites = ["full-ring", "deep-stacks", "population-tendencies", "finding-leaks"]
tags = ["strategy", "formats"]
glossary = ["limp", "straddle", "tell", "population-tendency", "multiway", "spr", "effective-stack", "win-rate"]
unlock = { quiz = "live-play-quiz" }
minutes = 11
+++

# Live play

The rules are the same, and almost everything you trained still holds. What changes is the pace, the kind of pot and the information: live you see few hands, but you see the people.

## Few hands per hour

Assume a table that plays 30 hands per hour. A 5-hour session has {{ calc: mul(a=30, b=5) | int }} hands. For a player who wins 10 bb/100 with a standard deviation of 90 bb/100, example numbers:

- **one session:** expected win of {{ calc: mul(a=10, b=1.5) | bb(0) }}, swing of {{ calc: swing(sd=90, hands=150) | bb(0) }}. They leave behind {{ calc: loss_chance(winrate=10, sd=90, hands=150) | pct(0) }} of the time;
- **100 sessions:** {{ calc: mul(a=10, b=150) | bb(0) }}, swing of {{ calc: swing(sd=90, hands=15000) | bb(0) }}. Still behind {{ calc: loss_chance(winrate=10, sd=90, hands=15000) | pct(0) }} of the time.

Two consequences. It will take you years to know your [win rate](term:win-rate): at 20 hours per week, 100 thousand hands take {{ calc: div(a=100000, b=600) | int }} weeks. And you will fold for a long time in a row. **Boredom costs more than bad luck in live poker:** someone who enters with K7o "just to play a hand" pays for it every orbit.

## Limps and crowded pots

What follows is what players usually observe at low-stakes live tables. It is a [tendency](term:population-tendency), not a measurement, and your table may be different:

- many players [limp](term:limp) in, which means just calling the big blind;
- raises are bigger and get more calls;
- big bets and raises on the turn and river are almost always a strong hand.

**Raise bigger over limps.** A rule of thumb is your normal raise plus 1 bb for each limper, and a little more out of position. If the normal raise at your table is 5 bb, over three limpers it is {{ calc: add(a=5, b=3) | bb(0) }}. If the table calls all the same, go even bigger with your strong hands: the right size is the biggest one that worse hands still call.

**Look at the [SPR](term:spr) before the flop.** With 100 bb:

- **raise to 2.5 bb, only the big blind calls:** pot of 5.5 bb, SPR of {{ calc: spr(stack=97.5, pot=5.5) | ratio }};
- **raise to 8 bb over three limpers, all three call and the blinds fold:** pot of {{ calc: add(a=32, b=1.5) | bb(1) }}, SPR of {{ calc: spr(stack=92, pot=33.5) | ratio }}.

In the second pot, one or two bets already put the whole stack at stake. Top pair with a good kicker usually wants that against players who call too much. Small suited connectors, which need chips behind to pay off, do not.

**Hardly bluff in [multiway](term:multiway) pots.** Everyone has to fold. If each opponent folds half of the time, a half-pot bet, which needs {{ calc: alpha(pot=10, bet=5) | pct(0) }} folds:

- **against one:** works 50% of the time, and makes money;
- **against three:** works {{ calc: miss_all(chance=0.5, tries=3) | pct(1) }}, and loses money.

## The straddle changes the size of the game

A [straddle](term:straddle) is a voluntary bet made before the cards are dealt, usually 2 bb. In practice it is a third blind, and the game doubles in size. With $200 in $1/$2:

- **without a straddle:** {{ calc: div(a=200, b=2) | int }} big blinds;
- **with a $4 straddle:** {{ calc: div(a=200, b=4) | int }} straddles.

You are now playing a stack half as deep. Measure raises and the [effective stack](term:effective-stack) in straddles, and value high cards more than hands that need a deep stack.

The opposite happens too: many rooms let you sit down with 200 bb or more. Count everyone's chips when you sit down, and update the count as you play.

## Information the screen does not give

A [tell](term:tell) is a behavior that gives away information about the hand. Tells exist, and they are weaker than in the movies. The order of trust is:

1. **How they bet.** Position, size and street are still the best information.
2. **What they have shown.** Every showdown is free: always look, even when you are out of the hand. That is where you learn that someone calls three bets with third pair.
3. **Behavior.** Only after you know how that person normally acts. What matters is the change.

Two habits pay more than reading faces:

- **Look to your left before you act.** Many players already hold their cards to fold, or their chips to raise. If the three players after you are going to fold, you are almost on the button. Confirm it a few times before you trust it.
- **Notice the bet size.** Some players bet big with strong hands and small with medium ones, and never change.

And protect your own information: look at your cards only when it is your turn, always take a similar time, put your chips in the same way.

## Rules that cost money

Every room has its own. Ask the dealer before your first hand. In most of them:

- **Facing a bet, one bigger chip in silence is a call.** If you want to raise, say "raise" first.
- **A raise goes in all at once.** Putting in the call and then reaching for more chips (a string bet) does not count as a raise.
- **What you say on your turn is binding.** "Call" is a call, even if the chips have not left your hand.
- **Act only on your turn,** and keep a chip on your cards so that nobody takes them.
- **At showdown, only let go of your cards once the pot is yours.** Show both and let the dealer read the hand.

Be kind to people who play badly. A player who gives lessons at the table teaches the opponents to play better, or sends them away.

## Write hands down and log them in Taful

You have no automatic history, so a hand you do not write down is lost. Between hands, if the room allows phones, note only the ones that left you unsure, in this order: **stacks, positions, your cards, actions with amounts, board.** Stacks come first because they are what you forget first. An example:

*1/2, 6 dealt in. Me CO 210, BB 190. AhQd. Me 5, BB calls. Flop Qs 8h 3c: check, me 4, calls...*

At home, open **Hand review** ("Hands" in Cockpit) and use "Log a live hand":

1. Pick how many players, your position, the blinds and everyone's chips, in money, as you counted them.
2. Click each action in order and pick the cards as they come.
3. The opponents' cards are optional. If the hand went to showdown and you did not see them, the result stays blank, but the grades count all the same.

**What gets a grade** is the same as for imported hands: six players in the hand, a stack near 100 bb, no limp, at most two players on the flop, a flop that is already solved and bets of a size close to the library's. That last point matters live: an opening raise above about 4 bb is already outside. From the point where the hand leaves this, there are no more grades, but it is still kept for you to review.

You can use more hands with what you saw in the full ring lesson: if the first three seats of a nine-handed table folded, log it with six players, starting at the LJ, who goes in as UTG. Hands with a straddle or an ante cannot be logged faithfully: keep those in your notes.

## Summary

- Patience: few hands, and no obligation to play one.
- Big value against players who call too much, few bluffs against a crowd.
- Count stacks, in big blinds or in straddles.
- Watch the showdowns and the players still to act.
- Write down the doubtful hands and log them the same day.
