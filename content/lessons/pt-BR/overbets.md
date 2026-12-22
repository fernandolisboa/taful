+++
id = "overbets"
version = 1
title = "Overbets"
prerequisites = ["polarized-linear-ranges", "mdf-101"]
tags = ["postflop", "strategy"]
glossary = ["overbet", "capped", "nut-advantage", "polarized", "mdf", "bluff-catcher"]
unlock = { quiz = "overbets-quiz" }
minutes = 9
+++

# Overbets

Um [overbet](term:overbet) é uma aposta maior que o pote. É a forma mais extrema de um range [polarizado](term:polarized), e uma das que mais assustam quem nunca treinou contra ela.

## Por que apostar mais que o pote

Suponha que você tem o nuts e que o adversário defende exatamente a [frequência mínima](term:mdf). O que as fichas pagas rendem, em média, é o tamanho da aposta vezes a frequência com que ele paga:

- meio pote: {{ calc: alpha(pot=2, bet=1) | pct(0) }} do pote;
- pote: {{ calc: alpha(pot=1, bet=1) | pct(0) }} do pote;
- 125% do pote: {{ calc: alpha(pot=4, bet=5) | pct(0) }} do pote;
- o dobro do pote: {{ calc: alpha(pot=1, bet=2) | pct(0) }} do pote.

Ele paga menos vezes, mas cada call vale mais, e a conta sobe com o tamanho. Então por que não apostar sempre o máximo? Porque isso só vale para as mãos que continuam na frente quando ele paga. Quando a sua mão perde de parte do que paga, o tamanho passa a trabalhar contra você.

## Quando o overbet aparece

As condições costumam vir juntas:

- **Você tem o topo do range e ele não.** O range dele é [limitado](term:capped), e você tem a [vantagem de nuts](term:nut-advantage).
- **A carta nova não mudou nada.** Um turn que não completa projetos e não ajuda quem pagou mantém o range dele limitado.
- **Ele tem muitos bluff-catchers.** Muita mão de um par, que ganha dos seus blefes e perde do seu valor.

O spot clássico: você apostou pequeno no flop, ele só pagou, e o turn é uma carta que não muda nada.

## Quando não usar

- **A carta favorece quem pagou.** Se o turn completa os projetos dele ou dá trincas ao range dele, o topo não é mais só seu.
- **A sua mão é boa, mas não tanto.** Top pair com kicker fraco ganha de muita coisa que paga um terço do pote e de pouca coisa que paga um overbet.
- **O adversário não folda.** Contra quem paga demais, continue com o overbet de valor e corte os blefes.

@@SPOT@@

## Do outro lado

Contra 125% do pote você precisa ganhar {{ calc: pot_odds(pot=4, bet=5) | pct(0) }} das vezes para pagar no river, e a frequência mínima de defesa cai para {{ calc: mdf(pot=4, bet=5) | pct(0) }} do range. Dá para foldar mais da metade sem ser explorado.

O erro comum é foldar tudo que não é monstro. Contra um range polarizado, top pair e segundo par podem valer quase o mesmo: os dois são [bluff-catchers](term:bluff-catcher). Escolha pelos blockers, o assunto da próxima lição, e não só pela força da mão.

## No Taful

Na biblioteca, o overbet de 125% do pote existe nos potes de 3-bet, no turn e no river. Nos potes de raise simples, a única aposta acima do pote é o all-in.
