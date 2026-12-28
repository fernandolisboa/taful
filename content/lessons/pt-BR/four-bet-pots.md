+++
id = "four-bet-pots"
version = 1
title = "4-bets e potes de SPR baixo"
prerequisites = ["facing-a-3bet", "spr-101"]
tags = ["preflop", "postflop"]
glossary = ["four-bet", "five-bet", "spr", "blocker"]
unlock = { quiz = "four-bet-pots-quiz" }
minutes = 6
+++

# 4-bets e potes de SPR baixo

Com 100 bb, um [4-bet](term:four-bet) compromete boa parte do stack. Planeje a mão inteira antes de fazê-lo.

## Os números

O big blind dá 3-bet para 9,5 bb, o botão dá 4-bet para 21 bb e o big blind paga. O pote fica em cerca de 42,5 bb com 79 bb atrás: um [SPR](term:spr) de {{ calc: spr(stack=79, pot=42.5) | ratio }}. Com SPR abaixo de 2, top pair normalmente topa colocar todo o dinheiro no flop.

Compare com um pote de raise simples (SPR {{ calc: spr(stack=97.5, pot=5.5) | ratio }}) ou um 3-bet pago fora de posição (cerca de {{ calc: spr(stack=90.5, pot=19.5) | ratio }}).

## Enfrentando um 4-bet

Contra um 4-bet você pode foldar, pagar ou ir all-in (um [5-bet](term:five-bet)). Continue na mesma mão: você deu 3-bet do big blind e o botão aumentou para 21 bb. O chart do Taful faz isto:

- **All-in, cerca de 16% das vezes:** AA, KK e quase sempre AK.
- **Call, cerca de 52%:** QQ, JJ, TT, a maioria dos pares menores, AQ e mãos suited como AJs, ATs e KQs. O preço é bom: são 11,5 bb a mais, o que pede {{ calc: pot_odds(pot=19.5, bet=11.5) | pct(0) }} de equity.
- **Fold, cerca de 32%:** o resto, como AJo, KQo e JTs. Um 3-bet de blefe que leva 4-bet normalmente folda.

Por que QQ só paga? Por causa de quem paga um all-in: AA, KK, QQ, AK suited e uns poucos TT. Contra essas mãos, QQ tem {{ calc: equity_vs_range(hero="QsQd", villain="AA,KK,QQ,TT:0.4,AKs", board="") | pct(0) }}, e o all-in faz foldar a maioria das mãos que QQ vence, como JJ. Com AK é diferente: ele é [blocker](term:blocker) de AA e KK e muitas vezes erra o flop, então ganha mais vendo as cinco cartas.

## A posição muda a resposta

Esse range é o dos blinds contra o botão. Em outras posições, a resposta muda:

- **Contra um 4-bet do UTG:** o range do outro lado é mais fechado, então, no big blind, até KK e AK só pagam, e JJ quase sempre folda.
- **No botão contra o cutoff:** quando o chart dá 3-bet com A5s, o que não é sempre, ele quase sempre responde ao 4-bet com all-in. É um blefe com blocker de ás.
- **Blind contra blind:** os ranges são largos, e QQ também vai all-in, junto com parte de A5s.

## 4-bets de blefe

4-bets de blefe precisam mais de blockers do que de jogabilidade. Do botão contra o big blind, o chart usa parte de KJs e KTs: o rei bloqueia KK e AK. A5s bloqueia AA e AK, mas ali ganha mais pagando o 3-bet em posição. No UTG, contra um 3-bet dos blinds, A5s vira, sim, um 4-bet de blefe.

Use poucos; a maioria dos jogadores não dá 3-bet o bastante para muitos 4-bets de blefe darem lucro.

## Depois do flop

Com SPR abaixo de 2, a principal pergunta no flop é simples: esta mão é boa o bastante para ir all-in? Overpairs e top pair com bom kicker normalmente são. C-bets pequenos são comuns, porque uma aposta e um shove já colocam os stacks.
