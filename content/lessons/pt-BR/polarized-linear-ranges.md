+++
id = "polarized-linear-ranges"
version = 1
title = "Ranges polarizados e lineares"
prerequisites = ["bet-sizing", "river-bluffing"]
tags = ["postflop", "strategy"]
glossary = ["polarized", "linear", "capped", "showdown-value", "bluff-catcher", "nut-advantage", "range-advantage"]
unlock = { quiz = "polarized-linear-ranges-quiz" }
minutes = 9
+++

# Ranges polarizados e lineares

Você já viu que aposta pequena combina com range linear e aposta grande com range polarizado. Agora o porquê, e como saber qual dos dois você tem.

## Três formas de range

- **[Linear](term:linear):** as melhores mãos de cima para baixo, com as médias junto. Muita mão ganha um pouco quando é paga.
- **[Polarizado](term:polarized):** mãos muito fortes e blefes, sem o meio. As médias ficam no check.
- **[Limitado](term:capped):** um range sem as mãos mais fortes, porque elas teriam jogado de outro jeito. Quem só pagou no flop numa mesa cheia de projetos raramente tem trinca no turn: muitas delas já teriam dado raise.

A forma é do range que faz a ação, não da sua mão. A pergunta é "com que mãos eu aposto aqui?", e só depois "e esta?".

## Por que a forma pede o tamanho

Uma mão média aposta para ser paga por piores e para fazer foldar mãos que ainda têm equity. Uma aposta pequena consegue as duas coisas. Com uma aposta grande, as piores foldam, as melhores pagam, e a mão média só perde o que tinha de bom: ganhar no showdown.

Com o nuts é o contrário: ele continua na frente das mãos que pagam grande, então quer o pote maior. O blefe vai junto, porque uma mão sem [valor de showdown](term:showdown-value) não abre mão de nada ao deixar de dar check, e a aposta grande faz foldar mais.

Contra um range polarizado, quase tudo o que o adversário tem vira [bluff-catcher](term:bluff-catcher): ganha dos blefes, perde do valor. É a situação mais desconfortável do poker, e é o que a aposta grande quer criar.

## Quantos blefes cabem

No river, a parte de blefes que deixa um bluff-catcher no zero a zero é igual às pot odds dele:

- aposta de um terço do pote: {{ calc: pot_odds(pot=3, bet=1) | pct(0) }} de blefes;
- aposta do tamanho do pote: {{ calc: pot_odds(pot=1, bet=1) | pct(0) }};
- aposta de 125% do pote: {{ calc: pot_odds(pot=4, bet=5) | pct(0) }}.

Quanto maior a aposta, mais blefes o range aguenta. No flop e no turn cabem mais ainda, porque os blefes ainda têm equity e quem paga ainda pode enfrentar outra aposta.

## Do linear ao polarizado, rodada a rodada

No flop os ranges são largos e a equity é parecida entre muitas mãos: aí nascem as apostas pequenas e frequentes, com range quase todo. A cada rodada quem paga joga fora as piores mãos, e a mão média de quem aposta perde clientes. Por isso o range que continua apostando vai ficando polarizado, e a aposta vai crescendo.

## As duas formas na mesma mão

Primeiro o lado linear. Você é o small blind, deu 3-bet, o botão pagou, e você age primeiro em K-T-3 com damas.

```spot
config: btn-sb-3bp
flop: Kc Td 3h
hero: SB Qh Qc
note: Aqui o seu range está na frente: AA, KK, TT e AK são muito mais seus do que do botão, que teria dado 4-bet com boa parte deles. Por isso quase o range todo pode apostar. As damas querem a aposta pequena ou o check: pares piores e projetos pagam. A aposta do tamanho do pote é principalmente de reis fortes, como AK e KQ, e de blefes que querem folds.
```

Agora o lado polarizado. O mesmo flop, mas você é o botão. Você pagou uma aposta pequena no flop, o turn foi check, check, e o river pareou o dez. O small blind dá check de novo.

```spot
config: btn-sb-3bp
flop: Kc Td 3h
turn: 2c
river: Ts
line: SB:b500,BTN:c / SB:x,BTN:x / SB:x
hero: BTN 8h 8d
note: Este é o meio do range. A aposta grande aqui vem das trincas de dez, que o botão tem de sobra, e de mãos que não ganham dando check, como QJ, o projeto que não fechou. Com o par de oitos, a aposta grande faz foldar principalmente mãos que ele já ganha, e as mãos melhores não foldam. Então ele fica com o showdown de graça.
```

## Como usar na mesa

1. Meu range tem [vantagem](term:range-advantage) em quase todas as mãos, e o adversário ainda tem muita mão fraca? Pense em **pequeno e frequente**.
2. Eu tenho mais das mãos mais fortes ([vantagem de nuts](term:nut-advantage)), e o range dele parece limitado? Pense em **grande e menos frequente**.
3. A minha mão é média? No plano grande, ela dá check. Se você se pega apostando grande "para ver onde está", a mão está no lugar errado do range.
