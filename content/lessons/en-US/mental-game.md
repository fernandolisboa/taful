+++
id = "mental-game"
version = 1
title = "High-level mental game"
prerequisites = ["variance-downswings", "study-routine"]
tags = ["mental-game"]
glossary = ["a-game", "tilt", "tilt-profile", "variance", "ev", "win-rate", "leak"]
unlock = { quiz = "mental-game-quiz" }
minutes = 10
+++

# High-level mental game

You already know what [tilt](term:tilt) is and how much [variance](term:variance) swings. At this level the question changes. It is no longer "how well do I play?", but **"how much of the time do I play as well as I know how?"**

The two tools in this lesson, the A-to-C analysis and the tilt profile, were made popular by the coach Jared Tendler in the book *The Mental Game of Poker*.

## Your three games

- **[A-game](term:a-game):** you think about the opponent's range, consider more than one option and notice what changed at the table.
- **B-game:** you play well, on autopilot. You get the common spots right and miss the uncommon ones.
- **C-game:** you make mistakes you already know are mistakes.

That last point is the one that matters. More theory does not fix a C-game mistake, because you already have the theory. You fix it by noticing early, or by stopping.

## What the C-game costs

Assume a player with these example numbers:

- **60% of hands in the A-game,** at 8 bb/100: adds {{ calc: mul(a=0.6, b=8) | bb(1) }} per 100 hands;
- **30% in the B-game,** at 4 bb/100: {{ calc: mul(a=0.3, b=4) | bb(1) }};
- **10% in the C-game,** at -20 bb/100: {{ calc: mul(a=0.1, b=-20) | bb(1) }}.

Their [win rate](term:win-rate) is {{ calc: add(a=6, b=-2) | bb(1) }} per 100 hands. What pays more?

- **Improving the A-game by 1 bb/100,** with months of study: it goes up to {{ calc: add(a=4, b=0.6) | bb(1) }}.
- **Turning the C-game into B-game:** it goes up to {{ calc: add(a=6, b=0.4) | bb(1) }}.

**Raising your worst game usually pays more than improving your best.** And it does not always take better play: if they simply did not play during the C-game hours, the hands left would earn {{ calc: div(a=6, b=0.9) | bb(1) }} per 100. With 10% fewer hands, the total would still be {{ calc: mul(a=0.9, b=6.6667) | bb(0) }}, against the {{ calc: add(a=6, b=-2) | bb(0) }} from before.

## Write your scale

Take a sheet of paper and make three columns: A, B and C. In each one, write down:

- **how you think:** "I compare two options" or "I click before I think";
- **what you feel:** calm, rush, irritation, boredom;
- **the mistakes that show up:** in C, be specific. "I call the river to see it" works. "I play badly" does not.

Taful helps with the last line. After a session that ended badly, open Hand review ("Hands" in Cockpit) and look at the graded mistakes. The ones you recognize at once, without reading the explanation, are C-game. The ones you need to study are knowledge [leaks](term:leak), and their cure is a different one.

## Your tilt profile

Tilt is not one single thing. Your [tilt profile](term:tilt-profile) is the list of what sets you off, the first sign and what you do next. The most common types:

- **Injustice:** "only to me". It comes from bad beats. *Answer:* if they called with the worse hand, that is what you wanted. The profit comes from that call.
- **Chasing losses:** the urge to leave even. *Answer:* the next hand does not know how much you lost. All sessions are a single long one.
- **Your own mistake:** anger at having played badly. *Answer:* mark the hand, study it later. Making mistakes is part of learning.
- **Revenge:** you want to beat **that** player. *Answer:* everyone's money is worth the same.
- **Entitlement:** "I play better than these people". *Answer:* playing better gives you a small edge per hand, not a right.
- **Euphoria:** you won a lot and loosened up. It is tilt too, and the hardest to notice, because it feels good.

For each type that is yours, write one line with four parts: **trigger, first sign, what I do wrong, my phrase.** For example:

*I lose a big pot on the river / my breath gets short and I look at the balance / I open too many hands for the next orbits / "they called badly, that is what I want".*

## Interrupt it early

Emotion rises step by step, and once it is high it is hard to think. That is why the phrase only works at the **first sign**. When you are already calling to see it, it is too late. The sequence:

1. **Notice** the sign you wrote down.
2. **Breathe** deeply once, letting the air out slowly.
3. **Say the phrase.**
4. **Go back to the process:** position, their range, my options. Under your breath, if it helps.

If the sign comes back two or three times in the same session, stop. That is not failure, it is the correct read that the rest of the session would be C-game.

**About the stop-loss:** quitting after losing a few buy-ins does not change the [EV](term:ev) of someone who keeps playing well. Cards have no memory. It helps because almost nobody keeps playing well after losing a few buy-ins. Set yours at the point where **your** game usually drops.

## Before, during and after

- **Before:** did you sleep, did you eat, is your head clear? If not, play less or do not play. Read your scale and your phrases. Pick a single focus for the session.
- **During:** every hour, give your game a letter: A, B or C. It takes two seconds and breaks the autopilot. Hide the balance, if the site allows it.
- **After:** write down the letter that dominated, the trigger that showed up and what you did with it. Two lines are enough.

After a month, these notes show patterns: the hour your game drops, the opponent who gets to you, the number of tables at which everything turns into B. First cut what you can cut with a simple rule, such as not playing after midnight.

## Focus can be trained too

- **Fewer tables.** If you cannot say what the last opponent showed down, there are too many.
- **No other screen.** The phone takes away exactly the part of the A-game that notices changes.
- **Scheduled breaks,** five minutes per hour, before you feel you need them.

## The limit of this lesson

Mental game is not about enduring everything in silence. If poker is taking your sleep, if you play to get away from something else, hide how much you lose or cannot stop when you decide to stop, that is no longer tilt. Stop playing and talk to someone you trust or to a health professional.
