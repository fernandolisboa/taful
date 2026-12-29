# Skill tree, lesson reader and quiz strings.

## Catalog (D23): level and theme titles, checked by content-check

level-primeiros-passos = First steps
level-primeiros-passos-about = I have never played
level-fundamentos = Fundamentals
level-fundamentos-about = I know the rules
level-iniciante = Beginner
level-iniciante-about = I play for fun
level-intermediario = Intermediate
level-intermediario-about = I play and study
level-avancado = Advanced
level-avancado-about = I study and I win
level-pro = Pro
level-pro-about = I want the top level

theme-basics = The basics
theme-math = Math
theme-preflop = Preflop
theme-postflop = Postflop
theme-reading = Reading the game
theme-formats = Other formats
theme-mind = Mind and bankroll

## "View by" switch on the lessons screen

tree-view-by = View by
tree-view-journey = Journey
tree-view-themes = Themes
tree-view-glossary = Glossary
tree-soon = Coming soon

## Glossary tab (D28)

tree-glossary-search = Search a term or a definition
tree-glossary-count = { $count ->
    [1] 1 term
   *[other] { $count } terms
}
tree-glossary-count-filtered = { $shown } of { $total } terms
tree-glossary-empty = No term with “{ $query }”.
tree-glossary-clear = Clear
tree-glossary-taught-in = Taught in

## Skill tree

tree-state-done = Done
tree-state-locked = Locked
tree-minutes = { $minutes } min
tree-best = Best { $score }

## Lesson reader

lesson-none = Pick a lesson in the lessons list to start reading.
lesson-open-tree = Open the lessons
lesson-locked-note = This lesson is still locked: finish its prerequisites first. You can read it, but the quiz waits.
lesson-glossary = Terms in this lesson
lesson-take-quiz = Take the quiz
lesson-retake-quiz = Take the quiz again
lesson-picture-you = You
lesson-render-error = This lesson could not be opened. Try another one; if it keeps failing, install the newest version of { -product }.

## Quiz

quiz-title = Quiz
quiz-progress = Question { $n } of { $total }
quiz-type-answer = Type your answer and press Enter
quiz-check = Check
quiz-next = Next
quiz-finish = See result
quiz-correct = Correct
quiz-wrong = Not quite. Answer: { $answer }
quiz-failed = { $score }. You need { $pass } to pass; the missed questions went to your reviews.
quiz-unlocked = Unlocked: { $lessons }

tree-track-progress = { $done } of { $total }
tree-start = Start
tree-half-count = +{ $count } half done
tree-half = guided hand still to play
tree-half-play = Play the hand
tree-lessons = { $count ->
    [1] 1 lesson
   *[other] { $count } lessons
}
tree-track-locked = { $count ->
    [1] 1 lesson
   *[other] { $count } lessons
} · locked for now. Click to preview.

## Study mode (D24): the gear on the lessons screen and Settings › Study

study-mode-title = Study mode
study-mode-gear = Study mode
study-mode-prova = Test
study-mode-prova-line = Your level is open; a short test opens the next.
study-mode-prova-about = Every lesson of the level you are in is open, in any order. When you feel ready, take the level test to open the next level. You can take it early to skip a level you already know.
study-mode-guiado = Guided
study-mode-guiado-line = One lesson at a time, in Journey order.
study-mode-guiado-about = The next lesson opens when you pass the quiz of the one before. Good if you are starting out and would rather not choose. The level test still lets you skip a level.
study-mode-livre = Free
study-mode-livre-line = Everything open; the recommended lesson is marked.
study-mode-livre-about = Nothing is locked. The recommended next lesson stays highlighted, and a lesson that builds on others you have not done opens with a short note. Level tests show you where you stand.
study-mode-note = Switching modes keeps everything: finished lessons and passed tests stay.

## Level tests (D24)

tree-test = Level test
tree-test-take = Take the test
tree-test-retake = Take it again
tree-test-passed = Test passed
tree-test-meta = { $questions } questions · { $pass } to pass
tree-opens-with = Opens with the { $level } test
tree-next-test = You finished the open lessons. The { $level } test opens the next level.
level-test-title = { $level } test
level-test-intro = { $questions } questions from this level's lessons. Get { $need } right to pass. Passing opens the next level; it does not mark lessons as done, and wrong answers do not go to your reviews.
level-test-intro-last = { $questions } questions from this level's lessons. Get { $need } right to pass. This is the last level: passing does not mark lessons as done, and wrong answers do not go to your reviews.
level-test-start = Start the test
level-test-save-failed = The test result was not saved. Check that the disk has free space and choose “See result” again.
level-test-error = The test could not continue. Try again in a moment.
level-test-passed = Passed with { $score }.
level-test-opened = Open now: { $levels }.
level-test-failed = { $score }. You need { $pass } to pass. Try again whenever you like: the questions change every time.
lesson-locked-test = This lesson is in a level that is still closed. It opens when you pass the { $level } test. You can read it, but the quiz waits.
lesson-locked-step = In Guided mode lessons open one at a time. You can read this one, but the quiz waits.
lesson-locked-step-next = In Guided mode lessons open one at a time; the next one is { $lesson }. You can read this one, but the quiz waits.
lesson-missing = This lesson builds on { $lessons }. You can read it anyway.


## Guided hand (D26)
lesson-guided-title = Guided hand: { $name }
lesson-guided-body = Play a hand on the real table, step by step. The lesson is done once you pass the quiz and finish the hand.
lesson-guided-play = Play the guided hand
lesson-guided-again = Play the guided hand again
lesson-guided-finished = Hand finished.

## Level question (D25): first run, the gear and Settings › Study

level-question-welcome = Welcome to { -product }
level-question-change = Your level
level-question-title = What is your poker level?
level-question-lead = The Journey starts at the level you pick, and every level up to it opens. Nothing is marked done, and there is no test.
level-question-note = Skip starts at { $level }. You can change it later from the gear on the Lessons screen.
level-question-change-note = Finished lessons and passed tests stay.
level-question-skip = Skip
level-question-cancel = Cancel
level-question-current = Current
study-level-title = Your level
study-level-line = The Journey starts at { $level }.
study-level-change = Change

## Solver spot inside a lesson (D33)

lesson-spot-title = Your turn: { $spot }
lesson-spot-loading = Setting up the spot…
lesson-spot-loading-river = Solving the river…
lesson-spot-prompt = Your move. Pick an action.
lesson-spot-redo = Redo the spot
lesson-spot-recorded = This first answer counts as a table decision. Redoing the spot does not.
lesson-spot-not-recorded = Just practice: the first answer is the one that counts.
lesson-spot-note = Lesson note
lesson-spot-unavailable = A solver spot goes here
lesson-spot-no-library = It uses the postflop library, which is not on this computer. Pick its folder in Settings › Data. The lesson works without it.
lesson-spot-unreadable = The postflop library could not be read. Check its folder in Settings › Data. The lesson works without it.
lesson-spot-no-flop = The installed library does not have this flop yet. The lesson works without it.
lesson-spot-no-profile = The installed library has no data for this spot's profile. The lesson works without it.
lesson-spot-not-in-library = The installed library does not have this situation. The lesson works without it.

## Lesson page heading and next step (#155)

lesson-back = ← Lessons
lesson-back-arrow = ←
lesson-place = { $level } · Lesson { $n } of { $total }
lesson-place-short = { $level } · { $n } of { $total }
lesson-place-test = { $level } · Level test
lesson-place-test-short = { $level } · level test
lesson-step-read = Reading
lesson-step-read-note = the lesson's text
lesson-step-minutes = { $minutes } min
lesson-step-quiz = Quiz
lesson-step-quiz-passed = passed with { $score }
lesson-step-quiz-best = best so far: { $score }
lesson-step-quiz-todo = still to take
lesson-step-guided = Guided hand
lesson-step-guided-todo = still to play
lesson-step-done = done
lesson-step-play = Play now
lesson-quiz-done = Quiz: passed with { $score }
lesson-quiz-done-plain = Quiz: passed
lesson-quiz-done-count = { $right } of { $total } questions right. { $pass } passes.
lesson-quiz-again = Take the quiz again
lesson-next-guided-eyebrow = One step left to finish
lesson-next-guided-body = Play a hand at the real table, step by step. It finishes the lesson.
lesson-next-lesson-eyebrow = Lesson done · next in this level
lesson-next-lesson-eyebrow-other = Lesson done · next lesson
lesson-next-lesson-body = { $level } · lesson { $n } of { $total } · { $minutes } min
lesson-next-lesson-body-plain = { $level } · lesson { $n } of { $total }
lesson-next-open = Open the next lesson
lesson-next-link = Next lesson →
lesson-next-back = Back to lessons
lesson-next-test-eyebrow = Level complete · { $total } of { $total } lessons
lesson-next-test-body = { $questions } questions drawn from the level's lessons. Get { $need } right to open { $opens }.
lesson-next-test-body-plain = { $questions } questions drawn from the level's lessons. Get { $need } right to pass.
lesson-next-test-start = Take the test
lesson-next-done-eyebrow = Lesson done
lesson-next-done-title = All caught up here
lesson-next-done-body = No other lesson is open right now. Go back to the lessons to revisit one or change level.
key-enter = Enter
