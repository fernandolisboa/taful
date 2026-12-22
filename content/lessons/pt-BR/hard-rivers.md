+++
id = "hard-rivers"
version = 1
title = "Rivers difíceis"
prerequisites = ["blockers", "river-value", "mixed-frequencies"]
tags = ["postflop", "strategy"]
glossary = ["thin-value", "blocker", "bluff-catcher", "overbet", "showdown-value", "polarized", "mdf"]
unlock = { quiz = "hard-rivers-quiz" }
minutes = 12
+++

# Rivers difíceis

A maioria dos rivers se resolve sozinha: a mão é forte e aposta, ou é fraca e desiste. Os difíceis são os outros, em que a força da mão não dá a resposta e uma carta pesa mais do que o par que você fez. Esta lição joga quatro deles, todos na mesma mesa.

O botão abriu e o big blind pagou. O botão apostou um terço do pote no flop e o pote inteiro no turn, e foi pago duas vezes. O river é um três:

```cards
Mesa: Qc 8d 2h 5s 3c
```

São 27,42 bb no pote e 86,54 bb atrás. Antes de jogar, monte os ranges:

- **O big blind** já pagou uma aposta grande. Sobraram damas, oitos, dois pares, alguns pares de cinco e de dois e uns poucos projetos de sequência.
- **O botão** apostou o pote no turn com um range [polarizado](term:polarized): AA, KK, damas boas, trincas, dois pares e blefes como JT, K6, A6 e A4.
- **O três fecha sequências:** A4 e 64 agora ganham de trinca. Guarde o quatro. Ele decide duas destas quatro mãos.

## Valor fino: conte quem paga

Para uma [aposta de valor fino](term:thin-value) dar lucro, ela precisa ganhar mais da metade das vezes em que é paga. E precisa sobrar um pouco, porque às vezes ela leva um raise e você folda uma mão que ganharia no check.

O método é contar. Liste as mãos que pagam este tamanho e separe em piores e melhores. Se a lista das piores só existe com uma aposta menor, aposte menor.

Você é o botão com dama-dez.

```spot
config: btn-bb-srp
flop: Qc 8d 2h
turn: 5s
river: 3c
line: BB:x,BTN:b182,BB:c / BB:x,BTN:b914,BB:c / BB:x
hero: BTN Qd Tc
note: Contra meio pote, as damas piores pagam: Q9, Q7, Q6 e Q4. Parte dos oitos também. Contra o pote inteiro, dos oitos quase só A8 ainda paga, as damas mais fracas começam a foldar e o lucro da aposta desaparece. Um degrau abaixo, com Q9, sobram menos damas piores para pagar e o check passa a ser o melhor. Se você apostar e o big blind for all-in, QT folda na maioria das vezes.
```

Esse é o valor mais fino que existe: um degrau de kicker separa apostar de dar check. Um erro aqui custa pouco perto do tamanho do pote. Errar sempre para o mesmo lado, dando check com toda mão que não é enorme, custa muito ao longo de um ano.

## O blefe grande precisa da carta certa

O all-in aqui é um [overbet](term:overbet) de mais de três vezes o pote. Um blefe desse tamanho precisa de {{ calc: alpha(pot=27.42, bet=86.54) | pct(0) }} de folds. Não basta não ter nada. A mão precisa tirar do big blind as poucas que pagam.

Você é o botão com rei-quatro. A aposta no turn já era um blefe, o river não ajudou, e a mão não ganha de quase nada no showdown.

```spot
config: btn-bb-srp
flop: Qc 8d 2h
turn: 5s
river: 3c
line: BB:x,BTN:b182,BB:c / BB:x,BTN:b914,BB:c / BB:x
hero: BTN Kh 4h
note: O quatro é a carta. Ele tira do big blind A4 e 64, as sequências que sempre pagam, e também Q4 e 84, que pagam muitas vezes por causa do próprio quatro. Compare com K7: também não tem par, mas não bloqueia nada disso, e quase nunca vai all-in. Já A5 dá check: o par de cincos ganha alguns showdowns e não quer virar blefe.
```

Repare na ordem das perguntas. Primeiro: a mão tem [valor de showdown](term:showdown-value)? Se tem, normalmente não é blefe. Só depois: ela bloqueia quem paga?

## Pagar o all-in: o par quase não importa

Agora troque de lugar. Você é o big blind e o botão vai all-in. O preço pede {{ calc: pot_odds(pot=27.42, bet=86.54) | pct(0) }} de vitórias. Se você pagasse só pela [frequência mínima de defesa](term:mdf), defenderia {{ calc: mdf(pot=27.42, bet=86.54) | pct(0) }} do range: pouca coisa. A pergunta é quais mãos.

Comece com top pair.

```spot
config: btn-bb-srp
flop: Qc 8d 2h
turn: 5s
river: 3c
line: BB:x,BTN:b182,BB:c / BB:x,BTN:b914,BB:c / BB:x,BTN:a
hero: BB Qh 6d
note: O botão não vai all-in com uma dama só: com AQ, KQ e QJ ele aposta menos. O valor deste all-in são sequências, trincas e dois pares, e todos ganham do seu top pair. Você só ganha dos blefes, e o seu seis tira um dos principais: A6. O par é bom, mas as cartas são as erradas.
```

Agora uma mão que parece pior.

```spot
config: btn-bb-srp
flop: Qc 8d 2h
turn: 5s
river: 3c
line: BB:x,BTN:b182,BB:c / BB:x,BTN:b914,BB:c / BB:x,BTN:a
hero: BB 8c 4c
note: O par de oitos perde do mesmo valor que a dama perdia e ganha dos mesmos blefes. A diferença está nas duas cartas: o quatro tira A4, a sequência que o botão tem aqui, e o oito tira Q8. Com menos valor do outro lado, o call dá lucro. O quatro também tira um blefe, K4, mas tira mais valor do que blefe. A referência ainda folda parte das vezes, por isso o fold não conta como erro.
```

Q6 folda e 84 paga. Não é uma regra sobre pares: a maioria dos outros oitos folda, e outras damas às vezes pagam. Quem decide são as duas cartas. Isso só acontece porque a aposta é enorme e o range, polarizado. Aí as duas mãos são [bluff-catchers](term:bluff-catcher), e a força do par quase deixa de contar.

## Quanto tempo gastar com isso

- **Tamanho normal, leitura normal.** Contra meio pote, quase toda dama paga. Os blockers entram quando a aposta é grande.
- **Primeiro o range, depois a carta.** O quatro só vale porque A4 e 64 chegam a este river. Em outra mesa, ele é só um quatro.
- **A carta certa muda de lado.** Na lição de blockers, o ás era a carta ruim para pagar, porque tirava blefes. Não decore "ás bom, ás ruim". Refaça a conta.
- **Contra quem não blefa, nada disso importa.** Se a pessoa nunca vai all-in sem uma mão enorme, folde o 84 também. Quem estuda blockers costuma esquecer essa parte, e ela vale mais do que todo o resto.

## Como treinar

Depois de cada sessão, separe um river em que você ficou em dúvida e escreva três listas: o valor do outro, os blefes do outro e o que as suas duas cartas tiram de cada uma. Leva dois minutos. Com o tempo, você passa a fazer isso durante a mão.
