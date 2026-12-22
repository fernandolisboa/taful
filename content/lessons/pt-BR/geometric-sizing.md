+++
id = "geometric-sizing"
version = 1
title = "Tamanho geométrico"
prerequisites = ["planning-three-streets", "three-bet-pots", "overbets"]
tags = ["postflop", "math"]
glossary = ["geometric-sizing", "spr", "polarized", "bluff-catcher", "range-advantage"]
unlock = { quiz = "geometric-sizing-quiz" }
minutes = 9
+++

# Tamanho geométrico

Você tem a melhor mão e quer o stack inteiro no pote até o river. Que tamanho apostar em cada rodada? O [tamanho geométrico](term:geometric-sizing) responde: a mesma fração do pote em todas as rodadas que faltam, escolhida para a última aposta ser exatamente o que sobrou.

## A conta

Cada aposta paga multiplica o pote: uma aposta de meio pote dobra o pote, uma do tamanho do pote triplica. Então o que decide a fração é só o [SPR](term:spr) e quantas rodadas faltam:

- **Pote de raise simples** (5,5 bb no pote, 97,5 bb atrás), três rodadas: {{ calc: geometric_bet(pot=5.5, stack=97.5, streets=3) | pct(0) }} do pote em cada uma.
- **Pote de 3-bet** (20 bb no pote, 90,5 bb atrás), três rodadas: {{ calc: geometric_bet(pot=20, stack=90.5, streets=3) | pct(0) }}.
- **O mesmo pote de 3-bet** depois de check, check no flop, com duas rodadas: {{ calc: geometric_bet(pot=20, stack=90.5, streets=2) | pct(0) }}.

É por isso que num pote de raise simples um par raramente joga pelo stack: seriam três apostas maiores que o pote. E é por isso que uma rodada de check custa tanto a quem tem uma mão enorme.

Na mesa ninguém calcula raiz cúbica. Guarde duas referências para duas rodadas: com SPR {{ calc: spr(stack=15, pot=10) | ratio }}, meio pote e meio pote; com SPR {{ calc: spr(stack=40, pot=10) | ratio }}, pote e pote.

## Por que frações iguais

Pense num range [polarizado](term:polarized) contra um range de [bluff-catchers](term:bluff-catcher). Quem paga defende menos quanto maior é a aposta. Se você aposta muito pouco no começo, sobra uma aposta gigante no river, e ela é paga poucas vezes. Se começa grande demais, perde os calls cedo. Dividir o crescimento por igual é o jeito de o pote chegar inteiro ao river mais vezes.

## A conta refeita a cada rodada

O pote de 3-bet de novo: 20 bb no pote, 90,5 bb atrás.

1. No flop você aposta meio pote e é pago. O pote vai a {{ calc: mul(a=20, b=2) | bb(0) }} e sobram {{ calc: add(a=90.5, b=-10) | bb(1) }}. Para duas rodadas: {{ calc: geometric_bet(pot=40, stack=80.5, streets=2) | pct(0) }} do pote.
2. Se em vez disso você apostou um quarto do pote, o pote é menor, {{ calc: mul(a=20, b=1.5) | bb(0) }}, e sobram {{ calc: add(a=90.5, b=-5) | bb(1) }}. Agora são {{ calc: geometric_bet(pot=30, stack=85.5, streets=2) | pct(0) }} em cada rodada.

Começar pequeno não impede o all-in no river: só pede apostas maiores depois. Num pote de 3-bet, um quarto do pote no flop e três quartos no turn ainda deixam um river normal.

Veja nas cartas. Você é o small blind com reis em Q-7-2. Apostou um quarto do pote, foi pago, e o turn é um quatro. São 30 bb no pote e 85,5 bb atrás: a conta do item 2.

```spot
config: btn-sb-3bp
flop: Qc 7d 2h
turn: 4s
line: SB:b500,BTN:c /
hero: SB Kh Kd
note: Os dois tamanhos grandes servem: 75% do pote fica perto do geométrico, e 125% cresce ainda mais depressa. Top pairs do botão, como KQ e QJ, pagam os dois. A aposta de um terço deixaria mais que o tamanho do pote para o river.
```

Você apostou 75% do pote e foi pago. O river é um nove. São 75 bb no pote e {{ calc: add(a=85.5, b=-22.5) | bb(0) }} atrás.

```spot
config: btn-sb-3bp
flop: Qc 7d 2h
turn: 4s
river: 9h
line: SB:b500,BTN:c / SB:b2250,BTN:c /
hero: SB Kh Kd
note: O plano chegou ao fim: o all-in agora é menor que o pote, um tamanho que as damas do botão ainda precisam pagar com frequência. Se o turn tivesse sido check, esta aposta seria quase três vezes o pote, ou o stack não entraria.
```

## Quando não usar

- **A sua mão não quer o stack inteiro.** O tamanho geométrico é das mãos que ficam felizes com três calls e dos blefes que vão com elas. Um top pair médio quer uma ou duas apostas menores.
- **O seu range não é polarizado ainda.** No flop, com [vantagem de range](term:range-advantage) em quase todas as mãos, a aposta pequena com o range inteiro costuma render mais. O crescimento fica para o turn e o river.
- **A carta mudou a mesa.** Se o turn completou os projetos, o plano de três rodadas acabou. Refaça a conta com a mão que você tem agora.
- **O adversário paga demais ou de menos.** Contra quem paga qualquer valor, aposte o maior que ele paga. O geométrico é o ponto de partida contra quem defende bem.

## Como usar na mesa

Antes de apostar, faça três perguntas: quanto sobra atrás, quantas rodadas faltam, e se esta mão quer tudo no meio. Se quer, compare o tamanho que você pensou com o geométrico. Se o seu é bem menor, veja que aposta sobra para o river: maior que o pote? Então cresça agora.
