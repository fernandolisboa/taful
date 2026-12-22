+++
id = "rake-101"
version = 1
title = "How much rake changes decisions"
prerequisites = ["pot-odds-101", "blind-defense", "bluff-catching"]
tags = ["math", "formats"]
glossary = ["rake", "pot-odds", "ev", "bluff-catcher", "three-bet"]
unlock = { quiz = "rake-101-quiz" }
minutes = 7
+++

# How much rake changes decisions

[Rake](term:rake) is the share of the pot the house takes. It comes out of the winner's pocket, and that changes the math: you compete for one pot and receive a little less.

## How it is charged

The most common form in cash games is a percentage of the pot with a cap. This lesson uses 5% with a 3 bb cap as its example. The house would take:

- **20 bb pot:** {{ calc: rake(pot=20, rate=0.05, cap=3) | bb(1) }};
- **60 bb pot:** {{ calc: rake(pot=60, rate=0.05, cap=3) | bb(1) }};
- **200 bb pot:** {{ calc: rake(pot=200, rate=0.05, cap=3) | bb(1) }}.

The big pot hits the cap and barely feels it. The ones that suffer are small and medium pots, which are most of them.

Many rooms also follow "no flop, no drop": if the hand ends before the flop, there is no rake. Check the rules of the room you play in, because the rate, the cap and this rule vary.

## The price of a call goes up

On the river the pot is 10 bb and the opponent bets 5 bb. Without rake you need {{ calc: pot_odds(pot=10, bet=5) | pct(1) }} equity. With the example's rake, {{ calc: pot_odds_raked(pot=10, bet=5, rate=0.05, cap=3) | pct(1) }}.

It looks small, but a [bluff-catcher](term:bluff-catcher) usually wins right around the price. The call that broke even now loses.

The same happens before the flop. The button opens to 2.5 bb, the small blind folds and the big blind considers calling 1.5 bb: the equity needed goes from {{ calc: pot_odds(pot=2.5, bet=1.5) | pct(1) }} to {{ calc: pot_odds_raked(pot=2.5, bet=1.5, rate=0.05, cap=3) | pct(1) }}, before counting position.

## What to change

- **Call less with marginal hands.** The weakest big blind defenses and the close calls are the first to go.
- **Prefer 3-bet or fold to calling.** Where "no flop, no drop" applies, winning the pot before the flop pays no rake. A call goes to the flop, and there it does. This weighs most in the small blind.
- **Open a little tighter** when your opens get called a lot. The hands at the bottom of the range were winning little, and rake takes that little.
- **Leave the strong hands alone.** Clear value is still clear value, and once the pot is at the cap the rake almost disappears from the math.

Rake is no reason to play scared. It cuts the decisions that were worth almost zero, and only those.

## Your stakes matter

The cap is in money, so its size in big blinds depends on the stakes. A $3 cap would be:

- **at $0.05/$0.10:** {{ calc: div(a=3, b=0.1) | bb(0) }}. In practice it is never reached, and you pay the full percentage;
- **at $1/$2:** {{ calc: div(a=3, b=2) | bb(1) }}. A 30 bb pot already reaches it.

That is why rake usually weighs more, in big blinds, at low stakes. Do the math with your room's numbers before choosing where to play, and count rakeback if there is any.

In tournaments the fee is paid on entry. It lowers your profit at the end of the month, but it changes no decision inside a hand.

## In Taful

**Taful's reference strategy was solved with no rake.** The charts, the library and the grades assume the whole pot goes to the winner. If you play with rake, read them this way: when Taful shows a call with an [EV](term:ev) very close to zero, folding is usually better in your room. When the difference is large, the answer is the same.
