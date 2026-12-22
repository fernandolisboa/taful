+++
id = "deep-stacks"
version = 1
title = "Stacks fundos"
prerequisites = ["spr-101", "implied-odds-101"]
tags = ["postflop", "formats"]
glossary = ["deep-stack", "effective-stack", "spr", "implied-odds", "reverse-implied-odds", "overbet"]
unlock = { quiz = "deep-stacks-quiz" }
minutes = 8
+++

# Stacks fundos

Quase tudo o que você treinou até aqui supõe 100 bb. Com [stacks fundos](term:deep-stack), de 150 bb para cima, as cartas são as mesmas e o jogo é outro: sobra muito mais dinheiro para as últimas rodadas, e errar nelas custa mais.

## Fundo é o stack efetivo

Se você tem 250 bb e o adversário tem 100 bb, a mão se joga com {{ calc: min(a=250, b=100) | bb(0) }}. Só conta o [stack efetivo](term:effective-stack). Antes de mudar qualquer coisa, olhe o stack de quem está na mão com você.

Veja o que acontece com o [SPR](term:spr) quando o botão abre para 2,5 bb e o big blind paga:

- **100 bb:** {{ calc: spr(stack=97.5, pot=5.5) | ratio }};
- **150 bb:** {{ calc: spr(stack=147.5, pot=5.5) | ratio }};
- **200 bb:** {{ calc: spr(stack=197.5, pot=5.5) | ratio }}.

## Três apostas não bastam

Nesse mesmo pote, três apostas do tamanho do pote, todas pagas, colocam {{ calc: mul(a=5.5, b=13) | bb(1) }} de cada jogador. Com 100 bb, sobram {{ calc: add(a=97.5, b=-71.5) | bb(0) }}: a maior parte do stack já foi. Com 200 bb, sobram {{ calc: add(a=197.5, b=-71.5) | bb(0) }}.

Para jogar 200 bb inteiros, alguém precisa dar raise ou fazer [overbets](term:overbet). Por isso um pote que chega ao all-in com stacks fundos costuma ter mãos bem mais fortes que o mesmo all-in com 100 bb.

## As mãos que ganham valor

Sobem as mãos que podem fazer o nuts, ou algo perto dele, sem que o adversário perceba: pares pequenos, conectores suited e ases suited. O motivo são as [odds implícitas](term:implied-odds).

Um exemplo: você abre 55 no botão, o big blind dá 3-bet para 9,5 bb e você pensa em pagar mais 7 bb. O flop traz um cinco em {{ calc: flop_hit(outs=2) | pct(1) }} das vezes. Se você só ganhasse com a trinca e não houvesse mais apostas, o call teria EV de {{ calc: call_ev(equity=0.1176, pot=5.5, bet=7) | bb(1) }}. Para empatar, cada trinca precisa render, em média, mais {{ calc: div(a=4.71, b=0.1176) | bb(0) }} depois do flop.

- **Com 100 bb**, sobram 90,5 bb. Você precisa de {{ calc: div(a=40, b=90.5) | pct(0) }} de tudo o que resta, em média, toda vez que acertar. Só com a trinca, é difícil.
- **Com 200 bb**, sobram 190,5 bb, e bastam {{ calc: div(a=40, b=190.5) | pct(0) }}.

A conta é simplificada: às vezes a trinca perde, e às vezes o par ganha sem ela. É por isso que o call continua bom com 100 bb. Com 200 bb, ele depende bem menos dessa ajuda.

## As mãos que perdem valor

Caem as mãos que fazem um par bom e param aí, como AJo e KQo. Elas ganham potes pequenos e perdem os grandes: são as [odds implícitas reversas](term:reverse-implied-odds).

A mesma coisa vale para as mãos fortes que não são o nuts:

```cards
Você: Qh Jh
Mesa: 9h 4h 2c Ks 3h
```

Você tem flush. Ainda assim, qualquer ás ou rei de copas acompanhado de outra carta de copas ganha de você. É uma mão para apostar por valor, não para jogar 200 bb depois de um raise grande no river.

## Posição e tamanhos

- **A posição vale mais.** São mais fichas para decidir nas últimas rodadas, e quem age por último decide melhor. Seja mais seletivo fora de posição.
- **O 3-bet fica maior,** principalmente fora de posição. Quem paga ganha odds implícitas melhores, e um 3-bet pequeno as entrega de graça.
- **O all-in antes do flop fica mais raro.** AK e QQ, que muitas vezes vão all-in com 100 bb, não querem colocar 200 bb contra um range que pode ser só AA e KK.

## No Taful

A mesa, os charts e a biblioteca jogam com 100 bb. Leve daqui as ideias, e não as frequências: numa mesa funda, a resposta do Taful para 100 bb é só um ponto de partida.
