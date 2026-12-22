+++
id = "full-ring"
version = 1
title = "Full ring: mesas de nove"
prerequisites = ["opening-ranges", "multiway-pots"]
tags = ["preflop", "formats"]
glossary = ["full-ring", "position", "rfi", "dominated", "multiway", "implied-odds"]
unlock = { quiz = "full-ring-quiz" }
minutes = 7
+++

# Full ring: mesas de nove

Uma mesa [full ring](term:full-ring) tem nove jogadores (às vezes dez, ou oito). É o formato mais comum ao vivo. As regras são as mesmas do 6-max; o que muda é quanta gente ainda pode ter uma mão boa.

## Três lugares a mais, todos no começo

```seats
players: 9
mark: UTG UTG1 UTG2
order: UTG UTG1 UTG2 LJ HJ CO BTN SB BB
blinds: yes
```

Os lugares novos, UTG1 e UTG2, vêm logo depois do UTG, e o LJ (lojack) vem antes do HJ. Do HJ em diante nada muda.

Repare no LJ: quando os três primeiros foldam, sobram seis jogadores, e ele está na situação do UTG de uma mesa 6-max. **Daí em diante, a mesa de nove vira uma 6-max,** e o que você treinou no Taful vale quase inteiro.

## Mais gente atrás de você

A chance de que pelo menos um dos jogadores atrás de você tenha QQ ou melhor, ou AK, é de cerca de:

- **8 jogadores atrás** (UTG na mesa de nove): {{ calc: someone_has(range="QQ+,AKs,AKo", players=8) | pct(0) }};
- **5 jogadores atrás** (UTG no 6-max): {{ calc: someone_has(range="QQ+,AKs,AKo", players=5) | pct(0) }};
- **2 jogadores atrás** (botão): {{ calc: someone_has(range="QQ+,AKs,AKo", players=2) | pct(0) }}.

Por isso os três primeiros lugares abrem um [range](term:rfi) mais fechado que qualquer posição do 6-max. As primeiras mãos a sair são as que jogam mal contra um range forte: broadways offsuit, como KJo, ases offsuit médios, como A9o, e os menores pares.

## Respeite o raise do começo

Quem abre no UTG de uma mesa de nove tem um range forte, e isso muda a sua resposta:

- **Fuja das mãos [dominadas](term:dominated).** KJo contra AK tem {{ calc: equity_vs_hand(hero="KhJc", villain="AsKd", board="") | pct(0) }} de equity, e o range dele está cheio de AK, AJ, KQ e pares altos.
- **Dê 3-bet com menos blefes.** Ele folda menos.
- **Pares pequenos pedem posição ou preço.** No botão ou no big blind, com 100 bb, ainda dá para pagar buscando a trinca: um range forte paga mais quando você acerta. São as [odds implícitas](term:implied-odds). Nos lugares do meio, com muita gente atrás, folde os menores.

## Os blinds custam menos

A cada volta você paga 1,5 bb em blinds. Dividido pelas mãos da volta:

- **Nove jogadores:** {{ calc: div(a=1.5, b=9) | bb(2) }} por mão;
- **Seis jogadores:** {{ calc: div(a=1.5, b=6) | bb(2) }} por mão.

Esperar é mais barato. Foldar muito no começo da mesa não é medo, é a estratégia certa. Mas não leve a paciência para o CO e o botão: ali o jogo é o mesmo do 6-max, e quem continua fechado deixa os blinds de graça.

## Depois do flop

Quando mais gente paga antes do flop, os potes [multiway](term:multiway) aparecem mais. Vale o que você já viu: menos c-bet, menos blefe, e valor com mãos mais fortes. Mesmo contra um só adversário, pense de onde ele abriu: o range de UTG numa mesa de nove tem mais overpairs que o de um 6-max.

## No Taful

A mesa do Taful é 6-max. Para treinar o que serve no full ring, jogue todas as posições: o UTG do Taful faz o papel do LJ, e do HJ ao big blind são as mesmas. Para os três primeiros lugares, use o chart do UTG como limite: abra menos do que ele.
