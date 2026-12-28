+++
id = "four-bet-postflop"
version = 1
title = "Potes de 4-bet depois do flop"
prerequisites = ["four-bet-pots", "three-bet-pots", "geometric-sizing"]
tags = ["preflop", "postflop"]
glossary = ["four-bet", "five-bet", "capped", "spr", "geometric-sizing", "nut-advantage", "fold-equity"]
unlock = { quiz = "four-bet-postflop-quiz" }
minutes = 10
+++

# Potes de 4-bet depois do flop

Você já sabe que um pote de [4-bet](term:four-bet) tem SPR baixo e que um overpair costuma jogar pelo stack. Faltam as perguntas difíceis: o que cada um ainda pode ter, por que a aposta é tão pequena e o que fazer quando você não acertou.

A mão desta lição: o botão abre, o big blind dá 3-bet para 9,5 bb, o botão dá 4-bet para 21 bb e o big blind paga. São 42,5 bb no pote e 79 bb atrás.

## Por que o 5-bet é all-in

Com 100 bb, quem quer aumentar de novo vai all-in. Um [5-bet](term:five-bet) menor parece mais barato, mas não é:

- **Você não consegue mais foldar.** Se o big blind aumenta para 45 bb e o botão vai all-in, faltam 55 bb para um pote final de 200,5 bb. Ele precisa de só {{ calc: pot_odds(pot=90.5, bet=55) | pct(0) }} de equity. Contra AA, KK, QQ e AK, até um 76s tem {{ calc: equity_vs_range(hero="7s6s", villain="AA,KK,QQ,AK", board="") | pct(0) }}. O raise menor já era um all-in, só que avisado.
- **O raise mínimo dá um presente.** Num 5-bet para 32,5 bb, o botão paga 11,5 bb num pote que já tem 54 bb: precisa de {{ calc: pot_odds(pot=42.5, bet=11.5) | pct(0) }}, e ainda tem posição.
- **O all-in vê as cinco cartas.** AK muitas vezes erra o flop e precisa largar a mão. Indo all-in, realiza toda a sua equity e ainda ganha o pote quando o outro folda: essa [fold equity](term:fold-equity) é boa parte do lucro.

Do outro lado, a conta é apertada. Para pagar 79 bb, o botão precisa de {{ calc: pot_odds(pot=42.5, bet=79) | pct(0) }}. Se o big blind vai all-in só com AA, KK e AK, um AK de naipes diferentes tem {{ calc: equity_vs_range(hero="AsKd", villain="AA,KK,AK", board="") | pct(0) }}, e QQ tem {{ calc: equity_vs_range(hero="QsQd", villain="AA,KK,AK", board="") | pct(0) }}. QQ fica quase no zero a zero. O call de AK tem EV de {{ calc: call_ev(equity=0.371, pot=42.5, bet=79) | bb(1) }}: melhor foldar. No chart do Taful, o all-in do big blind é exatamente esse range, e o botão paga com QQ, AK suited e parte de TT, e folda o AK de naipes diferentes. Se a pessoa também vai all-in com blefes, o AK volta a pagar.

Com stacks mais fundos a conta muda, e o 5-bet menor volta a existir. É assunto da próxima lição.

## Quem chega ao flop com o quê

Olhe o chart do Taful para esta sequência. Ele separa os dois ranges com clareza:

- **O big blind que paga** não tem AA nem KK, e quase nunca AK: essas mãos foram all-in. Ele tem QQ, JJ, TT, pares médios e baixos, AQ e mãos suited como AJs e KQs. O range é [limitado](term:capped).
- **O botão** tem AA, KK, QQ, JJ, TT, AK e uns poucos blefes, como KJs e KTs.

Por que o big blind paga com um par de cincos? Pelo preço: são 11,5 bb a mais, e ele precisa de {{ calc: pot_odds(pot=19.5, bet=11.5) | pct(0) }}. A vantagem sobre o fold é pequena, e some se o 4-bet for um pouco maior.

## Três tipos de flop

- **Com ás ou rei:** é do botão. AA e KK são só dele, e AK também, quase sempre. QQ num flop K-7-2 tem {{ calc: equity_vs_range(hero="QsQd", villain="AA,KK,QQ,JJ,TT:0.9,AKs,AKo:0.8,KJs:0.5,KTs:0.3", board="Kc7d2h") | pct(0) }} contra o range dele.
- **Com dama ou valete no topo:** mais equilibrado. Num flop de dama, o big blind tem AQ e KQ, além das trincas menores. O botão ainda tem AA e KK.
- **Baixo, como 9-7-4:** os melhores overpairs, AA e KK, são só do botão, mas as trincas são todas do big blind. A [vantagem de nuts](term:nut-advantage) não é mais do botão, e o AK dele ainda não tem nada: {{ calc: equity_vs_range(hero="AsKd", villain="QQ,JJ,TT,99,88,77,66,55,44:0.6,AQs,AJs,ATs,A9s,KQs,KJs:0.67,AQo", board="9c7d4h") | pct(0) }} contra o range de quem pagou.

As porcentagens usam o que o chart faz antes do flop, sem contar apostas futuras.

## Por que apostar tão pouco

Com [SPR](term:spr) de {{ calc: spr(stack=79, pot=42.5) | ratio }}, o [tamanho geométrico](term:geometric-sizing) para três rodadas é {{ calc: geometric_bet(pot=42.5, stack=79, streets=3) | pct(0) }} do pote. Três apostas de um terço do pote já colocam o stack inteiro. Ninguém precisa de uma aposta grande para chegar lá.

E a aposta pequena faz o serviço. O range de quem pagou tem muita mão que só espera um motivo para foldar, como AJ num flop de rei, e muita mão que perde e ainda paga um quarto do pote, como JJ no mesmo flop. Meio pote já deixa o turn com um stack menor que o pote e espanta justamente essas.

Nos flops baixos, o botão não precisa apostar tudo. AK em posição pode dar check e ver o turn de graça.

## O turn decide

O botão apostou 10,5 bb no flop e foi pago: 63,5 bb no pote e {{ calc: add(a=79, b=-10.5) | bb(1) }} atrás. Há dois planos:

1. **Duas apostas:** {{ calc: geometric_bet(pot=63.5, stack=68.5, streets=2) | pct(0) }} do pote no turn e o mesmo no river. É o plano de AA e KK numa mesa seca, em que mãos piores pagam duas vezes.
2. **All-in agora:** {{ calc: geometric_bet(pot=63.5, stack=68.5, streets=1) | pct(0) }} do pote. Melhor quando a mesa tem projetos, ou com um projeto seu que ganha muito com o fold.

O que quase nunca serve é apostar metade do stack e foldar para o all-in. Se você aposta 34 bb e leva all-in, faltam 34,5 bb para um pote final de 200,5 bb: precisa de {{ calc: pot_odds(pot=131.5, bet=34.5) | pct(0) }}. Antes de apostar no turn, decida se a mão vai até o fim.

## Quando você é quem pagou

- **Não folde demais no flop.** Contra um quarto do pote, você precisa de {{ calc: pot_odds(pot=4, bet=1) | pct(0) }} de equity. TT e JJ num flop de rei continuam uma vez. A segunda aposta é que pede respeito.
- **Pense no range do turn, não no do 4-bet.** JJ em 9-7-4-2 tem {{ calc: equity_vs_range(hero="JsJd", villain="AA,KK,QQ,JJ,TT:0.9,AKs,AKo:0.8,KJs:0.5,KTs:0.3", board="9c7d4h2s") | pct(0) }} contra tudo o que o botão tinha antes do flop. Se ele vai all-in no turn só com AA, KK e QQ, são {{ calc: equity_vs_range(hero="JsJd", villain="AA,KK,QQ", board="9c7d4h2s") | pct(0) }}. Se AK vai junto, {{ calc: equity_vs_range(hero="JsJd", villain="AA,KK,QQ,AK", board="9c7d4h2s") | pct(0) }}, e pagar um all-in do tamanho do pote pede {{ calc: pot_odds(pot=1, bet=1) | pct(0) }}. A decisão inteira está em saber se ele segue apostando com AK.
- **Trinca não tem pressa.** Com SPR abaixo de 2, o dinheiro entra sozinho. Num flop seco, só pague e deixe ele apostar de novo.

## No Taful

A mesa treina o 4-bet e a resposta a ele antes do flop. A biblioteca ainda não tem potes de 4-bet depois do flop: por isso esta lição não tem uma mão para jogar. As ideias aqui vêm dos ranges do chart e das contas de SPR.
