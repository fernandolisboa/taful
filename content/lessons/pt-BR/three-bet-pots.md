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

- **Duas ou três apostas normais põem o stack no meio.** Um top pair com bom kicker, que num pote simples quer duas rodadas, aqui muitas vezes joga pelo stack.
- **Projetos têm menos para ganhar depois.** Sobra pouco stack atrás para as odds implícitas. Pagar com um par baixo só para achar trinca perde valor.
- **Uma aposta pequena já pesa.** Um quarto do pote são {{ calc: div(a=20, b=4) | bb(0) }}, quase o pote inteiro de um raise simples.

## Quem tem o quê

Quem deu 3-bet tem os pares grandes e AK. Quem pagou quase não tem JJ ou melhor, porque teria dado 4-bet com esses pares: o range dele é [limitado](term:capped) no topo, mas cheio de pares médios e baixos, broadways e ases.

Isso decide os flops:

- **Altos (ás, rei ou dama):** o flop é de quem deu 3-bet. Ele tem a [vantagem de range](term:range-advantage) e os melhores pares.
- **Baixos e conectados (8-6-5, 7-6-4):** os overpairs ainda são dele, e quem pagou erra muito com duas cartas altas. Mas as sequências e os dois pares são quase todos de quem pagou. A [vantagem de nuts](term:nut-advantage) encolhe, e uma carta do turn pode virar a mesa.

## No flop alto: pequeno e com quase tudo

Com vantagem em quase todas as mãos, a aposta de um quarto do pote faz o serviço: quem pagou folda o que não acertou nada, e o resto paga um preço baixo com mãos piores. A sua mão específica pesa menos do que parece.

Você é o small blind com dezenas num flop de ás.

```spot
config: btn-sb-3bp
flop: Ac 6d 3h
hero: SB Tc Td
note: As dezenas perdem de todo ás, e mesmo assim a aposta pequena é boa. O botão folda duas cartas altas sem par, como KQ e KJ de naipes diferentes, que ainda tinham chance de passar na frente. E paga com pares menores. O check também não custa quase nada. O erro é a aposta do tamanho do pote: aí só os ases pagam.
```

## No flop baixo e conectado: cuidado com o turn

O [c-bet](term:c-bet) pequeno ainda funciona no flop, porque quem pagou tem muitas cartas altas que não acertaram. O erro caro vem depois: seguir apostando no automático. Quem pagou a aposta do flop ficou com pares, projetos e sequências, e certas cartas do turn ajudam quase só a ele.

Você é o small blind com damas em 8-6-5. Apostou pequeno, foi pago, e o turn é um sete.

```spot
config: btn-sb-3bp
flop: 8c 6d 5h
turn: 7s
line: SB:b500,BTN:c /
hero: SB Qh Qd
note: Agora qualquer nove ou quatro faz sequência, e o botão tem muito mais dessas cartas do que você. O seu overpair perdeu quase todos os clientes que tinha: as mãos piores foldam ou estão a uma carta de passar na frente, e as melhores aumentam. Aqui o range inteiro dá check, mesmo sendo quem deu 3-bet. Compare com um turn alto, como um rei, em que o small blind volta a apostar com muita coisa.
```

## Quando você é quem pagou

- **Não folde demais contra a aposta pequena.** Contra um quarto do pote, a frequência mínima de defesa é {{ calc: mdf(pot=4, bet=1) | pct(0) }}. Pares, projetos e até duas cartas altas com um projeto backdoor continuam.
- **Use a posição.** Se quem deu 3-bet dá check no turn, o range dele perdeu parte das mãos fortes. É a sua vez de apostar.
- **Decida cedo com top pair.** Com SPR perto de {{ calc: spr(stack=90, pot=20) | ratio }}, foldar top pair com bom kicker a cada aposta grande é foldar demais.

## Do outro lado da posição

Quando o 3-bet vem do botão contra o cutoff, quem tem o range mais forte também age por último. Ele pode apostar com frequência ainda maior nos flops altos, e dar check atrás com as mãos médias para ver o river barato. Fora de posição, como small blind, você precisa dar mais check e guardar mãos fortes nele: é o assunto de "Protegendo o range de check".
