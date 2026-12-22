+++
id = "three-bet-pots"
version = 1
title = "Potes de 3-bet depois do flop"
prerequisites = ["polarized-linear-ranges", "facing-a-3bet", "spr-101"]
tags = ["postflop", "strategy"]
glossary = ["three-bet", "spr", "range-advantage", "nut-advantage", "c-bet", "capped"]
unlock = { quiz = "three-bet-pots-quiz" }
minutes = 9
+++

# Potes de 3-bet depois do flop

Um pote de [3-bet](term:three-bet) não é um pote normal com mais fichas. Os ranges são mais estreitos, sobra menos stack para cada ficha do pote, e o mesmo erro custa bem mais.

## O que muda na conta

O botão abre, o small blind dá 3-bet para 9,5 bb e o botão paga: 20 bb no pote e 90,5 bb atrás. O [SPR](term:spr) é {{ calc: spr(stack=90.5, pot=20) | ratio }}. Num pote de raise simples, botão contra big blind, ele é {{ calc: spr(stack=97.5, pot=5.5) | ratio }}.

Na prática:

- **Três apostas normais põem o stack no meio.** Um top pair com bom kicker, que num pote simples raramente quer jogar pelo stack, aqui muitas vezes joga.
- **Projetos têm menos para ganhar depois.** Sobra pouco stack atrás para as odds implícitas. Pagar com um par baixo só para achar trinca perde valor: ele precisa ganhar também sem a trinca.
- **Uma aposta pequena já pesa.** Um quarto do pote são {{ calc: div(a=20, b=4) | bb(0) }}, quase o pote inteiro de um raise simples.

## Quem tem o quê

Quem deu 3-bet tem os pares grandes e AK. Quem pagou quase não tem JJ ou melhor, porque teria dado 4-bet com esses pares: o range dele é [limitado](term:capped) no topo, mas cheio de pares médios e baixos, broadways e ases.

Isso decide os flops:

- **Altos (ás, rei ou dama):** o flop é de quem deu 3-bet. Ele tem a [vantagem de range](term:range-advantage) e os melhores pares.
- **Baixos e conectados (8-6-5, 9-8-7):** os overpairs ainda são dele, mas as trincas se dividem e quem pagou tem muito mais mãos com sequência ou a uma carta dela. A [vantagem de nuts](term:nut-advantage) encolhe ou troca de lado.

## No flop alto: pequeno e com quase tudo

Com vantagem em quase todas as mãos, a aposta de um quarto do pote faz o serviço: quem pagou folda o que não acertou nada, e o resto paga um preço baixo com mãos piores. A sua mão específica pesa menos do que parece.

Você é o small blind com dezenas num flop de ás.

```spot
config: btn-sb-3bp
flop: Ac 6d 3h
hero: SB Tc Td
note: As dezenas perdem de todo ás, e mesmo assim a aposta pequena é boa. O botão folda duas cartas altas sem par, como KQ e KJ de naipes diferentes, que ainda tinham chance de passar na frente. E paga com pares menores. O check também não custa quase nada. O erro é a aposta do tamanho do pote: aí quase só os ases pagam.
```

## No flop baixo e conectado: cuidado com o turn

Nem todo flop baixo é igual. Em 8-6-5, quem pagou ainda não tem quase nenhuma sequência pronta e tem muitas cartas altas que foldam ou pagam perdendo: o [c-bet](term:c-bet) pequeno continua bom. Em 9-8-7 ele já tem JT no range, e o check vira a jogada mais comum.

O erro caro vem depois: seguir apostando no automático. Em 8-6-5, quem pagou a aposta do flop ficou com pares, trincas e projetos, e certas cartas do turn ajudam quase só a ele.

Você é o small blind com damas em 8-6-5. Apostou pequeno, foi pago, e o turn é um sete.

```spot
config: btn-sb-3bp
flop: 8c 6d 5h
turn: 7s
line: SB:b500,BTN:c /
hero: SB Qh Qd
note: Agora qualquer nove ou quatro faz sequência, e o botão tem muito mais dessas cartas do que você. O seu overpair tem menos a ganhar com uma aposta: as mãos piores foldam ou estão a uma carta de passar na frente, e as sequências nunca foldam. Quanto maior a aposta, mais caro o erro. Aqui quase o range inteiro dá check, mesmo sendo quem deu 3-bet. Compare com um turn alto, como um rei, em que o small blind volta a apostar com muita coisa.
```

## Quando você é quem pagou

- **Não folde demais contra a aposta pequena.** Contra um quarto do pote, a frequência mínima de defesa é {{ calc: mdf(pot=4, bet=1) | pct(0) }}. Pares, projetos e até duas cartas altas com um projeto backdoor continuam. Use esse número como referência, não como meta: num flop de ás, em que quem deu 3-bet está na frente, até o solver folda mais do que isso.
- **Use a posição.** Se quem deu 3-bet dá check no turn, aposte as mãos boas e alguns blefes, e veja o river de graça com as médias. Não aposte no automático: um bom jogador guarda mãos fortes nesse check.
- **Decida cedo com top pair.** Com SPR perto de {{ calc: spr(stack=90, pot=20) | ratio }}, foldar top pair com bom kicker a cada aposta grande é foldar demais.

## Do outro lado da posição

Quando o 3-bet vem do botão contra o cutoff, quem tem o range mais forte também age por último. Ele pode dar check atrás com as mãos médias e ver a próxima carta de graça, e num flop de ás faz isso bastante. Fora de posição, como small blind, o check não garante carta de graça. Por isso você precisa guardar mãos fortes nele: é o assunto de "Protegendo o range de check".
