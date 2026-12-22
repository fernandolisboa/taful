+++
id = "blockers"
version = 1
title = "Blockers na prática"
prerequisites = ["overbets", "combos-101", "bluff-catching"]
tags = ["postflop", "ranges"]
glossary = ["blocker", "combo", "bluff-catcher", "showdown-value"]
unlock = { quiz = "blockers-quiz" }
minutes = 9
+++

# Blockers na prática

Um [blocker](term:blocker) é uma carta sua que o adversário não pode ter. Ele quase nunca decide a mão sozinho. Decide entre mãos parecidas, e é aí que muita gente escolhe no chute.

## Quanto uma carta tira

Conte com um rei na mesa:

- **KK (trinca):** sobram 3 reis, então são {{ calc: choose(n=3, k=2) | int }} [combos](term:combo). Se você tem um rei, sobra {{ calc: choose(n=2, k=2) | int }}.
- **AK:** 4 ases × 3 reis = {{ calc: mul(a=4, b=3) | int }} combos. Se você tem um ás, {{ calc: mul(a=3, b=3) | int }}. Se você tem um rei, {{ calc: mul(a=4, b=2) | int }}.

Uma carta corta um pedaço grande de uma mão específica, mas um pedaço pequeno de um range largo. Por isso os blockers pesam pouco no flop e muito no river, quando sobraram poucas mãos e a decisão é apertada.

## Blefando: duas perguntas

1. **Eu bloqueio as mãos que pagam?** Bom. Menos calls.
2. **Eu bloqueio as mãos que foldam?** Ruim. Tirei do range dele justamente quem ia desistir.

A segunda é a mais esquecida. Um projeto de flush que não fechou parece o blefe perfeito, mas as duas cartas do naipe tiram do adversário os projetos do mesmo naipe, que iam foldar. Muitas vezes o melhor blefe é uma mão sem par e sem o naipe do projeto.

## Pagando: as mesmas perguntas, ao contrário

Com um [bluff-catcher](term:bluff-catcher), a mão ideal **bloqueia o valor** dele e **não bloqueia os blefes**. Se dois bluff-catchers perdem do mesmo valor e ganham dos mesmos blefes, a diferença de EV entre eles está só nas cartas que eles tiram do outro lado.

## Dois segundos pares, duas decisões

A mesma mesa e a mesma aposta, duas vezes. Você é o botão num pote de 3-bet. O small blind apostou pequeno no flop, deu check no turn e agora aposta 125% do pote no river. Você tem o segundo par, primeiro com um ás e depois com uma dama.

```spot
config: btn-sb-3bp
flop: Kc Td 3h
turn: 7c
river: 2h
line: SB:b500,BTN:c / SB:x,BTN:x / SB:b3750
hero: BTN Ah Ts
note: O ás parece um kicker melhor, mas ajuda muito pouco: quase todas as apostas de valor ganham das duas mãos. O que ele faz é tirar blefes: a maioria dos blefes do small blind neste tamanho são mãos de ás alto, como AJ e A9. Ele também tira AA e AK, mas essas aqui vão all-in na maioria das vezes. O call fica perto do zero a zero.
```

```spot
config: btn-sb-3bp
flop: Kc Td 3h
turn: 7c
river: 2h
line: SB:b500,BTN:c / SB:x,BTN:x / SB:b3750
hero: BTN Qs Ts
note: O kicker é pior e o call é melhor. A dama deixa no range dele todos os blefes de ás alto e tira valor: KQ e QQ. Ela também tira QJ, que é blefe, mas esse vai all-in na maioria das vezes. Compare o EV deste call com o do anterior.
```

## O que não fazer

- **Blefar só porque tem o ás.** O blocker escolhe entre candidatos a blefe. Uma mão com [valor de showdown](term:showdown-value) não era candidata.
- **Usar blocker contra quem não folda.** O blocker tira alguns combos de call. Contra quem paga com tudo, sobram calls demais.
- **Contar blocker de mão que ele não tem.** Bloquear AA não vale nada se ele teria dado 4-bet com AA antes do flop. Primeiro monte o range, depois tire as cartas.
