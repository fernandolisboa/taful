+++
id = "finding-leaks"
version = 1
title = "Finding leaks in your hands"
prerequisites = ["study-loop", "reading-the-solver", "variance-downswings"]
tags = ["strategy"]
glossary = ["leak", "ev", "exploit", "variance"]
unlock = { quiz = "finding-leaks-quiz" }
minutes = 8
+++

# Finding leaks in your hands

The pots you remember are the big ones and the unfair ones. [Leaks](term:leak) live in the others: small, repeated decisions that never caught your attention. To find them, you need your real hands and a grade for each one.

## Import your hands

1. On the site where you play, export or locate the hand history files. Taful reads PokerStars and GG.
2. In **Hand review**, use "Import hands (PokerStars, GG)" and pick the files.
3. Read the summary: how many hands came in, how many were already there and how many were not imported, with the reason.

No Limit Hold'em cash game hands come in. Tournaments, tables with an ante or a straddle and other games stay out. Hands played live can be recorded by hand on the same screen.

## What gets a grade

The library covers 6-player tables at 100 bb. Grading stops at the point where your hand leaves what it covers:

- the table did not have 6 players, or the stacks were far from 100 bb;
- someone limped, or used a bet size or a line the library does not have;
- more than two players saw the flop;
- that flop has not been solved yet.

The hand stays in the list, and the review says where grading stopped and why. **"No grade" does not mean "right".** It means nobody checked.

The graded ones count: mistakes go to your Reviews, and the decisions enter the leak count.

## Read the leak list

Home shows your biggest leaks. Each one is a group of similar spots: configuration, street, type of decision, board texture and opponent. A group only enters the list after 10 decisions with at least 2 mistakes. They are ordered by total [EV](term:ev) lost, not by the size of the worst mistake. That is on purpose:

- **0.3 bb lost in each of 40 decisions:** {{ calc: mul(a=0.3, b=40) | bb(0) }};
- **4 bb lost in each of 2 huge mistakes:** {{ calc: mul(a=4, b=2) | bb(0) }}.

The first one never hurt, and it costs more. The second one you probably would not repeat anyway.

## Leak or accident?

Before studying an item on the list, look in Hand review for a few hands of that kind and ask three questions:

1. **Does it repeat?** A mistake in one decision is an accident. Mistakes spread over the group are a leak.
2. **What is the wrong idea?** "I lose EV on the river" does not help. "I call big bets with any pair" does. Complete the sentence: *I do X when I should do Y, because I thought Z*.
3. **Was it on purpose?** The grade of imported hands compares you with the reference, which does not know your opponent. Folding top pair against a nit can show up as a mistake and be the right play. It only counts if you had the read **before** acting.

## The limits of the count

- **It looks at the last 500 graded decisions.** That way a leak you fixed leaves the list. But imported hands join the same queue as your practice, and even a preflop fold counts. One long session can already take up much of it, and a huge import takes up all of it.
- **So import one session at a time,** read the list right after and write down the biggest leak with the date. Hand review also lists only the 30 most recent hands.
- **It only sees what has a grade.** If you play many pots with three or more people, your biggest leak may be right there. Those you review by hand.
- **Few hands mislead.** Today's list is a suspicion. The leak that keeps coming back in your notes for two or three weeks is a diagnosis.

## From leak to practice

1. Pick **one** leak.
2. Write the wrong idea in one sentence.
3. Reread the lesson on the subject.
4. Use "Drill this" to play spots from that group. In the Cockpit style, the button is called "Drill".
5. The following week, import new hands and see whether it dropped on the list.

Only then move on to the next.
