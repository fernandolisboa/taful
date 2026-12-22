+++
id = "planning-three-streets"
version = 1
title = "Planejando as três rodadas"
prerequisites = ["polarized-linear-ranges", "turn-play", "spr-101"]
tags = ["postflop", "strategy"]
glossary = ["barrel", "spr", "semi-bluff", "showdown-value", "value-bet"]
unlock = { quiz = "planning-three-streets-quiz" }
minutes = 10
+++

# Planejando as três rodadas

Quem decide uma rodada de cada vez chega ao river com o pote errado e a mão errada. Antes de apostar no flop, pense no turn e no river que você quer jogar.

## O pote cresce depressa

Cada aposta paga entra duas vezes no pote. Com três apostas pagas a partir de um pote de 5,5 bb (botão contra big blind):

- **um terço do pote em cada rodada:** o pote vai a cerca de {{ calc: mul(a=5.5, b=1.667) | bb(0) }} no turn, {{ calc: mul(a=5.5, b=2.779) | bb(0) }} no river e {{ calc: mul(a=5.5, b=4.63) | bb(0) }} no fim;
- **75% do pote em cada rodada:** {{ calc: mul(a=5.5, b=2.5) | bb(0) }}, {{ calc: mul(a=5.5, b=6.25) | bb(0) }} e {{ calc: mul(a=5.5, b=15.625) | bb(0) }}.

O tamanho do flop já pesa em quanto dá para colocar até o river: quem começa pequeno precisa crescer mais depois. É por isso que o plano começa ali, com o [SPR](term:spr) na cabeça.

## Quantas rodadas de valor?

Pergunte quantas apostas a sua mão aguenta recebendo call de mãos piores:

- **Três:** trincas, dois pares, overpair ou top pair forte em mesa seca. Comece já a crescer o pote.
- **Duas:** top pair com kicker médio. Escolha quais: flop e turn, ou flop e river com check no meio.
- **Uma:** segundo par e pares médios. Uma aposta pequena ou um check, e depois [valor de showdown](term:showdown-value).
- **Nenhuma:** ou é check, ou é blefe.

A conta é sobre os calls que vêm, não sobre a força da mão no papel. Top pair pode valer três rodadas numa mesa seca e às vezes só uma numa mesa em que tudo completou. O SPR e o tamanho também contam: com SPR baixo, top pair aguenta três rodadas com facilidade; com SPR alto, três apostas grandes pedem mais que um par, e a terceira rodada de um top pair forte costuma ser menor.

## Escolha os blefes pelo turn

Um bom blefe de flop é o que tem turns bons para continuar: um [semiblefe](term:semi-bluff) com projeto, ou cartas altas que podem virar o melhor par. Faça a lista antes de apostar:

1. Em que cartas eu aposto de novo, porque melhorei ou porque a carta ajuda o meu range?
2. Em que cartas eu desisto?
3. Se eu chegar ao river sem nada, esta mão é um bom blefe, ou bloqueia os folds dele?

Se a primeira lista está quase vazia, prefira dar check com essa mão e deixar outra blefar.

## A mesma mão, rodada por rodada

Você é o small blind num pote de 3-bet com dama e valete de copas em K-T-3: um projeto de sequência aberto nas duas pontas e nenhum par. Antes de agir, faça a lista: de que turns você gosta?

```spot
config: btn-sb-3bp
flop: Kc Td 3h
hero: SB Qh Jh
note: Qualquer ás ou nove dá o nuts, então esta mão tem turns bons, e quando é paga ainda tem equity. Ela quer apostar. O plano: continuar nas cartas que melhoram você ou não mudam nada, e parar no river se nada veio.
```

Você apostou pequeno e foi pago. O turn é o cinco de espadas: não muda nada.

```spot
config: btn-sb-3bp
flop: Kc Td 3h
turn: 5s
line: SB:b500,BTN:c /
hero: SB Qh Jh
note: O plano dizia para apostar nas cartas que não mudam nada. O projeto continua lá, os pares do botão abaixo do dez ficam menos confortáveis, e o check quase não ganha nada no showdown. O overbet não é a melhor escolha aqui: o botão ainda tem muitos reis que não foldam.
```

Você apostou 75% do pote e foi pago de novo. O river é o oito de espadas. Você tem dama alta.

```spot
config: btn-sb-3bp
flop: Kc Td 3h
turn: 5s
river: 8s
line: SB:b500,BTN:c / SB:b2250,BTN:c /
hero: SB Qh Jh
note: Aqui o plano manda parar. O botão pagou duas vezes, e a sua dama e o seu valete bloqueiam as mãos que foldariam agora: os projetos que não fecharam, como o seu. Dar check e perder faz parte do plano, não é falha dele.
```

## O plano muda, mas existe

Planejar não é prometer três [barris](term:barrel). É saber de antemão o que faria você parar. Uma carta que completa os projetos, um raise ou um call de quem raramente paga são motivos para refazer a conta. "Já coloquei muito dinheiro" não é.
