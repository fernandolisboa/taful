+++
id = "heads-up-101"
version = 1
title = "Heads-up: um contra um"
prerequisites = ["blind-defense", "small-blind-play"]
tags = ["preflop", "formats"]
glossary = ["heads-up", "button", "big-blind", "mdf", "showdown-value", "position"]
unlock = { quiz = "heads-up-101-quiz" }
minutes = 8
+++

# Heads-up: um contra um

[Heads-up](term:heads-up) é o jogo de só dois jogadores na mesa. É diferente de um pote que ficou com dois jogadores numa mesa de seis: ali os ranges já passaram pelo filtro de quem foldou. No heads-up ninguém foldou antes de você, e os blinds chegam em toda mão.

## Quem é quem

```seats
players: 2
you: BTN
blinds: yes
```

O **botão paga o small blind**. Antes do flop ele fala primeiro; do flop em diante, fala por último. O big blind é o contrário.

Isso inverte uma coisa que você aprendeu no 6-max. Lá, o small blind joga fora de [posição](term:position) contra o big blind. Aqui, o small blind é o [botão](term:button) e tem posição em todas as rodadas depois do flop.

## Esperar custa caro

São 1,5 bb de blinds a cada duas mãos: {{ calc: div(a=1.5, b=2) | bb(2) }} por mão. Quem folda tudo perde {{ calc: mul(a=0.75, b=100) | bb(0) }} a cada 100 mãos. Numa mesa de seis, a mesma espera custa {{ calc: div(a=1.5, b=6) | bb(2) }} por mão.

## No botão: abra a maioria das mãos

Você tem posição e só um adversário para passar. Um raise para 2,5 bb arrisca mais 2 bb para ganhar os 1,5 bb do meio. Se o big blind folda mais de {{ calc: alpha(pot=1.5, bet=2) | pct(0) }} das vezes, o raise já dá lucro com quaisquer duas cartas, antes mesmo do flop. E você ainda ganha uma parte dos potes em que ele paga.

Por isso o botão joga a maioria das mãos, bem mais do que o botão do 6-max. O que sai do range são as piores: cartas baixas, desconectadas e de naipes diferentes.

## No big blind: defenda muito

A mesma conta vista do outro lado: contra esse raise, o [big blind](term:big-blind) precisa continuar com cerca de {{ calc: mdf(pot=1.5, bet=2) | pct(0) }} das mãos só para o botão não lucrar na hora. Na prática ele defende ainda mais, porque o preço é bom: paga 1,5 bb e precisa de {{ calc: pot_odds(pot=2, bet=1.5) | pct(0) }} de equity.

Dê 3-bet também com mais mãos do que no 6-max. O range do botão é largo, e muita coisa nele não aguenta um 3-bet.

## As mãos valem mais

Uma mão sem par acerta pelo menos um par no flop em só {{ calc: flop_hit(outs=6) | pct(0) }} das vezes. Com dois ranges largos, os dois erram muito, e a régua desce:

- **Top pair** é uma mão forte, quase sempre boa para mais de uma rodada de valor.
- **Segundo par e pares baixos** ganham muitos showdowns e pagam muitas apostas.
- **Ás alto** tem [valor de showdown](term:showdown-value): muitas vezes é a melhor mão.

Quem traz do 6-max o hábito de esperar uma mão boa para pagar é atropelado. Quem blefa sem parar também: contra um range largo e que defende bem, a terceira aposta sem nada custa caro.

## Um adversário só

No heads-up você joga contra a mesma pessoa em todas as mãos, e ela contra você. As tendências aparecem depressa, e ajustar vale mais do que em qualquer outro formato:

- **Ela folda demais no big blind?** Abra ainda mais.
- **Paga tudo?** Tire os blefes e aposte por valor com mãos mais fracas.
- **Aumenta o tempo todo?** Pague mais com mãos médias e deixe ela blefar.

E lembre que ela faz as mesmas perguntas sobre você.

## No Taful

A mesa ainda não joga heads-up. O treino de small blind contra big blind é parecido no tamanho dos ranges, mas ali o small blind está fora de posição: não copie o chart dele para o botão do heads-up.
