# Review session (spec §13) and home screen.

review-due = { $count ->
    [0] Nothing due right now.
    [1] 1 item due.
   *[other] { $count } items due.
}
review-start = Review now
review-queue-spot_template = Table spots
review-queue-range_hand = Hands from the range drill
review-queue-lesson_quiz = Quiz questions
review-queue-calc_exercise = Mental math problems
review-queue-texture_drill = Flops from the texture drill
review-next-at = Next review: { $when }
review-empty = All caught up.
review-from-lesson = From the lesson “{ $lesson }”
review-continue = Continue
review-session-done = { $count ->
    [1] 1 review done this session.
   *[other] { $count } reviews done this session.
}

home-due-title = Reviews
home-lesson-test = You finished the open lessons. Take the { $level } test in Lessons to open the next level.
home-lesson-none = Every lesson is done. New ones arrive with app updates.
home-calc-title = Mental math
home-calc-recent = { $total ->
    [1] { $correct } of 1 right in your last answer
   *[other] { $correct } of { $total } right in your last answers
}
home-calc-start = Train
home-progress = { $done } of { $total } lessons done
home-leaks-title = Top leaks
home-leaks-body = No leaks yet. A kind of spot shows up here after 10 graded decisions with at least 2 mistakes.
review-dealing = Dealing a spot…

home-calc-short = Drill pot odds, outs and equity against the clock.
home-due-short = waiting for you now

review-empty-body = Spots you miss at the table, wrong quiz answers and slow mental math land here on their own.

review-go-calc = Practice mental math

# The Home's next step (D27): reviews, then the lesson, then the table.
next-step-label = Next step
next-step-review = Reviews
next-step-table = Table
next-step-review-title = { $count ->
    [1] 1 review for today
   *[other] { $count } reviews for today
}
next-step-review-body = About { $minutes } min. What you missed comes back before you forget it.
next-step-review-line = About { $minutes } min
next-step-lesson-place = Lesson { $n } of { $total }
next-step-lesson-minutes = { $minutes } min of reading and a quiz
next-step-lesson-go = Start lesson
next-step-lesson-continue = Continue lesson
next-step-table-title = Practice at the table
next-step-table-after = Practice what you saw in “{ $lesson }”: { $practice }.
next-step-table-plain = Practice { $practice }.
next-step-table-test = Whenever you like, the { $level } test opens the next level.
next-step-table-go = Go to the table
next-step-practice-hand = full hands against the bots
next-step-practice-postflop = decisions after the flop
next-step-practice-rfi = opening the pot when everyone folds to you
next-step-practice-vs-open = answering a raise before the flop
next-step-practice-squeeze = acting after a raise and a call
next-step-practice-vs-3bet = answering a 3-bet
next-step-practice-vs-4bet = answering a 4-bet
next-step-practice-vs-allin = answering an all-in before the flop
next-step-practice-bvb = playing small blind against big blind

# The Reviews screen (#152): the session strip, the side panel and the buttons.
review-count-label = Review
review-count-of = of { $total }
review-kind-spot = Spot
review-kind-range = Range
review-kind-quiz = Quiz
review-kind-calc = Math
review-kind-texture = Texture
review-opponent = Opponent
review-against = Against { $profile }
review-tally = { $done } done · { $queue } in the queue
review-next = Next review
review-skip = I don't know
review-your-turn = Your turn
review-turn-spot = Pick an action under the table.
review-turn-choice = Pick an answer.
review-turn-type = Type the answer and press Enter.
review-turn-texture = Mark what holds for this flop.
review-now = your turn
review-why = Why it is in the queue
review-why-spot = You missed this spot at the table.
review-why-range = You missed this hand in the range drill.
review-why-quiz = You missed this question in the lesson's quiz.
review-why-calc = This calculation came out wrong or slow last time.
review-why-texture = You missed this flop in the texture drill.
review-situation = Situation
review-lesson = Lesson
review-exercise = Exercise
review-since = In the queue since
review-since-value = { $day } · review no. { $n }
review-until-here = So far
review-back = Back in the queue
review-back-in = { $days ->
    [0] today
    [1] in 1 day
   *[other] in { $days } days
}
review-you-marked = You picked { $answer }
review-you-typed = You answered { $answer }
review-right-answer = Right answer: { $answer }
review-explanation = Explanation
review-timer = { $secs } s · target { $target } s
review-how-graded = How it is graded
review-how-graded-body = The answer and the time both count. Right within the target time leaves the queue for more days.
review-target = Target time
review-target-value = { $secs } s
review-quiz-eyebrow = Quiz · from the lesson “{ $lesson }”
review-calc-eyebrow = Mental math · { $kind }
review-answer-yours-right = your answer · right
review-answer-yours = your answer
review-answer-right = right answer
review-table-turn = { $street } · your turn in the { $position }
review-table-answered = { $street } · you answered
review-or-click = or click the action
review-evaluation = Evaluation
review-hand-line = Hand line
review-ev-loss = EV loss
review-you = you
review-back-short = back { $when }
