+++
id = "very-deep-stacks"
version = 1
title = "200 bb ou mais: jogar pelo stack"
prerequisites = ["deep-stacks", "four-bet-postflop"]
tags = ["preflop", "postflop", "formats"]
glossary = ["deep-stack", "spr", "five-bet", "geometric-sizing", "nut-advantage", "cooler", "bluff-catcher", "blocker"]
unlock = { quiz = "very-deep-stacks-quiz" }
minutes = 11
+++

# 200 bb ou mais: jogar pelo stack

Na lição de [stacks fundos](term:deep-stack) você viu quais mãos sobem e quais descem. Aqui a pergunta é outra: com 200 bb, **o que precisa acontecer para o stack inteiro entrar no pote, e com que mão você quer estar quando isso acontece?**

## Cada raise vale um degrau

O [SPR](term:spr) no flop resume quanto jogo ainda existe. Com 200 bb, um exemplo de cada pote, com o big blind fora de posição contra o botão:

- **raise simples** para 2,5 bb: {{ calc: spr(stack=197.5, pot=5.5) | ratio }};
- **3-bet** para 12 bb: {{ calc: spr(stack=188, pot=24.5) | ratio }};
- **4-bet** para 27 bb: {{ calc: spr(stack=173, pot=54.5) | ratio }};
- **5-bet** para 62 bb: {{ calc: spr(stack=138, pot=124.5) | ratio }}.

Compare com o que você já conhece de 100 bb: {{ calc: spr(stack=90.5, pot=19.5) | ratio }} num pote de 3-bet e {{ calc: spr(stack=79, pot=42.5) | ratio }} num de 4-bet. Um pote de 4-bet fundo fica entre os dois. Então o hábito de "4-bet pago, overpair joga pelo stack" não vale mais aqui: um par de damas que era uma decisão simples vira uma decisão difícil em três rodadas.

## O 5-bet que não é all-in

Na lição anterior, o 5-bet menor não fazia sentido. Com 200 bb ele volta, porque o all-in ficou caro demais para o que ganha. No meio há 39,5 bb: os 12 bb do seu 3-bet, o 4-bet para 27 bb e o small blind.

- **All-in:** arrisca mais 188 bb. Sem contar a equity, precisa de {{ calc: alpha(pot=39.5, bet=188) | pct(0) }} de folds.
- **5-bet para 62 bb:** arrisca mais 50 bb. Precisa de {{ calc: alpha(pot=39.5, bet=50) | pct(0) }}.

E agora dá para foldar. Se o outro vai all-in, você precisa de {{ calc: pot_odds(pot=124.5, bet=138) | pct(0) }}. Um A5s, bom blefe porque é [blocker](term:blocker) de AA e AK, tem {{ calc: equity_vs_range(hero="As5s", villain="AA,KK", board="") | pct(0) }} contra AA e KK: aposta, leva o raise e larga.

A mesma conta avisa sobre as mãos fortes. Contra um all-in de 200 bb feito só com AA e KK, QQ tem {{ calc: equity_vs_range(hero="QsQd", villain="AA,KK", board="") | pct(0) }}, e AK de naipes diferentes, {{ calc: equity_vs_range(hero="AsKd", villain="AA,KK", board="") | pct(0) }}. Até KK depende da leitura: {{ calc: equity_vs_range(hero="KsKd", villain="AA,KK", board="") | pct(0) }} contra esse range, {{ calc: equity_vs_range(hero="KsKd", villain="AA,KK,QQ,AK", board="") | pct(0) }} se QQ e AK também entram.

## O dinheiro entra com raise

Num pote de raise simples, o [tamanho geométrico](term:geometric-sizing) para jogar 200 bb em três rodadas é {{ calc: geometric_bet(pot=5.5, stack=197.5, streets=3) | pct(0) }} do pote em cada uma. Quase ninguém aposta assim, e quase ninguém paga.

Com um raise no flop, tudo muda. O botão aposta 4 bb, o big blind aumenta para 14 bb e é pago: 33,5 bb no pote e 183,5 bb atrás, SPR de {{ calc: spr(stack=183.5, pot=33.5) | ratio }}. Ainda são duas apostas de {{ calc: geometric_bet(pot=33.5, stack=183.5, streets=2) | pct(0) }} do pote, mas agora é possível.

Daí saem duas regras:

- **Com a mão enorme, aumente cedo.** Só pagar no flop com uma trinca, esperando o river, deixa um pote pequeno demais para o stack que sobra.
- **Contra um raise, pergunte pelo que vem depois.** O raise no flop custa 10 bb. O que ele anuncia são as duas apostas seguintes.

## Um par contra o stack inteiro

O flop é J-8-5 com três naipes, e você tem AA. Alguém quer jogar pelo stack. Contra um range que inclui projetos e pares piores, como KK, QQ, AJs, KJs, T9s, 97s e 76s ao lado das trincas e de J8s, você tem {{ calc: equity_vs_range(hero="AsAd", villain="JJ,88,55,J8s,KK,QQ,AJs,KJs,T9s,97s,76s", board="Jc8d5h") | pct(0) }}. Contra as trincas, J8s e só um projeto, T9s, {{ calc: equity_vs_range(hero="AsAd", villain="JJ,88,55,J8s,T9s", board="Jc8d5h") | pct(0) }}.

O primeiro range é o de quem tem 40 bb. O segundo é bem mais parecido com o de quem coloca 200 bb. A sua mão é a mesma. O stack é que escolheu o range.

Isso não quer dizer foldar overpairs no primeiro raise. Quer dizer tratá-los como [bluff-catchers](term:bluff-catcher) caros: pague em posição, prefira que o pote cresça devagar e não seja você quem dá o último raise.

## Quem tem o nuts manda

Ter mais equity na média permite apostar muitas vezes, com qualquer stack. Para apostar grande é preciso a [vantagem de nuts](term:nut-advantage), e com 200 bb ela pesa ainda mais: só quem pode ter a melhor mão possível consegue ameaçar o stack inteiro. Antes de um overbet, faça duas perguntas:

1. **Qual é o nuts nesta mesa, e quem tem mais dele?** Num flop baixo e conectado, muitas vezes é quem só pagou antes do flop.
2. **A minha mão ganha do que paga esta aposta?** Um flush médio ganha de quase tudo que paga meio pote. Contra quem paga duas vezes o pote, muitas vezes ele perde.

Do outro lado, um blefe grande precisa de uma carta que tire o nuts do adversário. O ás do naipe numa mesa com três cartas desse naipe é o exemplo clássico: ele não pode ter o flush máximo, e você pode fingir que tem.

## Coolers acontecem

Às vezes as duas mãos são enormes e o stack entra de qualquer jeito. É um [cooler](term:cooler): trinca contra trinca maior, flush contra flush maior. Com 200 bb, ele custa o dobro. O jeito de sofrer menos não é foldar trincas. É entrar menos com mãos que fazem o segundo melhor jogo: flushes baixos, sequências do lado de baixo, dois pares fracos.

Separe as duas coisas quando revisar a mão. Trinca contra trinca maior é cooler. Um par contra trinca por 200 bb quase sempre é erro.

## Antes de sentar

- **Confira quem cobre você.** Só importa o stack de quem também está fundo, e o lugar dele. O melhor é ter posição sobre quem tem muitas fichas e joga demais.
- **Se 200 bb assustam, jogue 100.** Quem está desconfortável folda o que devia pagar. Comprar menos ou sair da mesa é uma decisão boa, não covardia.

## No Taful

A mesa, os charts e a biblioteca jogam com 100 bb. Os tamanhos de 3-bet, 4-bet e 5-bet desta lição são exemplos para fazer as contas, e não uma recomendação do solver.
