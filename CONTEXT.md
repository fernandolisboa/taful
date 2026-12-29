# Taful

A desktop No-Limit Hold'em coach: the user plays, gets each decision graded, reviews mistakes and drills leaks.

One name per concept, in both languages, in the interface, the lessons and the code. The tables below are read by a test (`crates/taful-app/tests/copy.rs`): a word in a "Not" column, or its plural in "s", cannot appear in `i18n/`, the lessons or the quizzes (the few exceptions for lessons are in the test). Leave the cell empty when nothing is banned. Every poker term has its definition in `i18n/<locale>/glossary.ftl`.

## Poker terms

| Concept | pt-BR | en-US | Not (pt-BR) | Not (en-US) |
| --- | --- | --- | --- | --- |
| Betting before the flop | pré-flop | preflop | preflop, pre-flop | pre-flop |
| Betting from the flop on | pós-flop | postflop | postflop, pos-flop | post-flop |
| Player on the other side | adversário | opponent | oponente, vilão, vilões | villain |
| First raise before the flop | open (noun), abrir (verb) | open | abertura | |
| Shared cards | mesa | board | board | |
| Flop with three suits | rainbow | rainbow | arco-íris | |
| Unfinished straight or flush | projeto | draw | draw | |
| Repeated way of losing EV | leak | leak | vazamento | |

**Actions.** The six actions are named in English in both languages wherever they label a button, a log line or a chart: Fold, Check, Call, Bet, Raise, All-in. Running pt-BR text may use the verbs *foldar*, *pagar*, *apostar* and *aumentar*; for the noun, it uses the English name ("um raise", "contra 3-bet").

**Lessons.** Beginner lessons introduce the terms with both names ("Pagar (call)"), and English lessons may say "villain" in an example with hero and villain. The interface does not.

## Product terms

| Concept | pt-BR | en-US | Not (pt-BR) | Not (en-US) |
| --- | --- | --- | --- | --- |
| Solved postflop spots on the user's disk | biblioteca pós-flop | postflop library | biblioteca do solver, biblioteca resolvida, biblioteca de estratégia, biblioteca de pós-flop | solver library, solved library, strategy library |
| Preflop strategy tables | chart de pré-flop | preflop chart | | |
| Strategy decisions are graded against | referência | reference | | |
| What a decision gets | nota (Melhor, Correta, Imprecisão, Erro, Erro grave) | grade (Best, Correct, Inaccuracy, Mistake, Blunder) | | |
| EV one decision gives up | perda de EV | EV loss | | |
| EV given up in total (a hand, a session, a leak) | EV perdido | EV lost | | |
| One decision to practice | spot | spot | | |
| Items that come back over time, and their screen | revisões | reviews | fila de revisão | review queue, review session |
| Short exercise, and their screen | treino | drill | drill | trainer |
| Target time of a mental-math exercise | tempo-alvo, alvo | target time, target | meta | |
| Bot behavior | perfil | profile | | |
