+++
id = "heads-up-advanced"
version = 1
title = "Advanced heads-up"
prerequisites = ["heads-up-101", "polarized-linear-ranges", "exploiting-profiles"]
tags = ["preflop", "postflop", "formats"]
glossary = ["heads-up", "limp", "float", "probe", "mdf", "thin-value", "bluff-catcher", "exploit", "showdown-value"]
unlock = { quiz = "heads-up-advanced-quiz" }
minutes = 11
+++

# Advanced heads-up

In the first [heads-up](term:heads-up) lesson you saw that ranges are wide and that every hand is worth more. Now for what separates someone who just plays loose from someone who plays well: sizes, defending without a hand, thin value and the duel of adjustments. Everything here assumes 100 bb.

## The button sets the price

The button plays most hands, so the raise size matters more than in 6-max. It decides two things at once:

- **Raise to 2 bb:** risks 1.5 bb more to win 1.5 bb. It profits right away if the big blind folds {{ calc: alpha(pot=1.5, bet=1.5) | pct(0) }}. But it gives them a great price: they need {{ calc: pot_odds(pot=2, bet=1) | pct(0) }} equity to call.
- **Raise to 2.5 bb:** needs {{ calc: alpha(pot=1.5, bet=2) | pct(0) }} folds, and the big blind needs {{ calc: pot_odds(pot=2, bet=1.5) | pct(0) }}.

Against someone who defends well and 3-bets a lot, the smaller raise loses less when you fold. Against someone who calls too much and plays badly after the flop, the bigger one builds the pot you want.

There is also the [limp](term:limp): completing the small blind. In 6-max, entering that way from the button is rare. Heads-up it has a place, above all with short stacks or against someone who never stops 3-betting: you see the flop in position with hands that cannot stand a 3-bet. If you use it, mix in some strong hands. A limp that is always weak becomes a target.

## The big blind's 3-bet

Out of position against such a wide range, just calling with everything hands over the game. The big blind's 3-bet has two groups:

- **Wider value than in 6-max.** Hands like AJ and TT are far ahead of the button's range.
- **Bluffs that play well when called.** Suited hands with an ace or a king, and connected ones. Hands too bad to call and with no future just fold.

The button, in turn, cannot fold too much. They have position and a good price, and an opponent who steals with a 3-bet all the time does not have a hand all the time.

## The same hand is worth something else

Compare the equity of a hand on K-8-3 with three suits against two ranges that raised: a tight one, from first position in 6-max, and a wide one with more than half of all hands, like the heads-up button's.

- **Second pair (T8s):** {{ calc: equity_vs_range(hero="Ts8s", villain="66+,A8s+,A5s-A4s,KTs+,QTs+,JTs,T9s,AJo+,KQo", board="Kc8d3h") | pct(0) }} against the tight one, {{ calc: equity_vs_range(hero="Ts8s", villain="22+,A2s+,K2s+,Q2s+,J4s+,T6s+,96s+,85s+,75s+,64s+,53s+,A2o+,K2o+,Q5o+,J7o+,T7o+,97o+,87o", board="Kc8d3h") | pct(0) }} against the wide one.
- **Ace-high (A5o):** {{ calc: equity_vs_range(hero="As5d", villain="66+,A8s+,A5s-A4s,KTs+,QTs+,JTs,T9s,AJo+,KQo", board="Kc8d3h") | pct(0) }} and {{ calc: equity_vs_range(hero="As5d", villain="22+,A2s+,K2s+,Q2s+,J4s+,T6s+,96s+,85s+,75s+,64s+,53s+,A2o+,K2o+,Q5o+,J7o+,T7o+,97o+,87o", board="Kc8d3h") | pct(0) }}.
- **Top pair with a weak kicker (K4o):** {{ calc: equity_vs_range(hero="Ks4d", villain="66+,A8s+,A5s-A4s,KTs+,QTs+,JTs,T9s,AJo+,KQo", board="Kc8d3h") | pct(0) }} and {{ calc: equity_vs_range(hero="Ks4d", villain="22+,A2s+,K2s+,Q2s+,J4s+,T6s+,96s+,85s+,75s+,64s+,53s+,A2o+,K2o+,Q5o+,J7o+,T7o+,97o+,87o", board="Kc8d3h") | pct(0) }}.

Both ranges are examples built for the comparison, not charts. The big blind's calling range is wide too, so the same holds for the button.

The consequence is [thin value](term:thin-value). Top pair with a weak kicker, which in 6-max usually wants a small pot, often bets three streets here. And second pair bets for value on rivers where it would check in 6-max.

## Defending without a pair

Against a bet of a third of the pot, the [minimum defense frequency](term:mdf) is {{ calc: mdf(pot=3, bet=1) | pct(0) }}. But an unpaired hand hits the flop only {{ calc: flop_hit(outs=6) | pct(0) }} of the time. Pairs are not enough. A good part of the defense comes from hands with nothing made:

- **Ace-high and two high cards,** which still beat bluffs and can improve.
- **Weak draws,** such as a gutshot or three cards of one suit.
- **[Floats](term:float),** when you are the button and the big blind bets: calling the flop without a hand to take the pot if they give up on the turn.

Out of position, the similar weapon is the [probe](term:probe): if the button checks back the flop, their range got weaker, and the big blind can bet the turn with plenty of hands.

MDF is a reference, not a target on every flop. On a flop the button hit much harder, folding a little beyond it is right.

## The range shrinks every street

Now see what happens to someone who defends exactly the MDF against three bets:

- **three half-pot bets:** they reach showdown with {{ calc: miss_all(chance=0.33333333, tries=3) | pct(0) }} of the hands that saw the flop;
- **three pot-size bets:** {{ calc: miss_all(chance=0.5, tries=3) | pct(1) }}.

Far fewer hands than that flop top pair or better, and some of those that get there by the river would have had to call with nothing first. So a good defender calls the river with medium pairs and sometimes with ace-high. Those are [bluff-catchers](term:bluff-catcher), and heads-up you will use them far more.

It works for the attack too. Against someone who always folds without a pair, the flop bet profits with any two cards. But whoever calls has a pair: stop there, unless they also fold pairs on later streets. Against someone who calls to the end, the third bet without [showdown value](term:showdown-value) burns money.

## The duel of adjustments

One on one, you gather information fast, and so does the opponent. Treat it as a cycle:

1. **Watch one decision point.** Not "they are aggressive", but "they check the turn after betting the flop".
2. **Change one thing.** For example, when you are the button, bet the turn every time they check. Change five and you will not know which one worked.
3. **Wait for the answer.** If they start keeping strong hands in that check, your [exploit](term:exploit) is over. Go back to the baseline before looking for the next one.

Be careful with small samples. Someone who folds exactly half the time folds four times in a row in {{ calc: miss_all(chance=0.5, tries=4) | pct(0) }} of cases. Four folds in a row are a clue, not proof.

And remember that changing out of boredom or anger is also changing. If you cannot say what you saw, stay with the baseline.

## Choosing and stopping

Heads-up is unforgiving: there is no third player at the table who is worse than you. If the opponent plays better, your expected profit is negative, and no adjustment changes that for long.

- **Sit down with a reason.** Be able to name the mistake they make.
- **Stop with a rule.** Decide beforehand how much you can lose and how long you will play. The worst time to decide is in the middle of a bad run.

## In Taful

The table does not play heads-up yet, so there is no direct training for this lesson. What carries over best is playing against the maniac: they also reach the last streets with wide ranges and force you to call with medium hands.
