+++
id = "variance-downswings"
version = 1
title = "Variância e downswings"
prerequisites = ["bankroll-and-tilt"]
tags = ["mental-game", "math"]
glossary = ["variance", "downswing", "win-rate", "standard-deviation", "ev", "tilt"]
unlock = { quiz = "variance-downswings-quiz" }
minutes = 8
+++

# Variância e downswings

Você já sabe que a [variância](term:variance) faz um bom jogador perder no curto prazo. Esta lição põe tamanho nisso: quanto dura o "curto prazo", e quão fundo ele vai.

## Dois números

- **[Win rate](term:win-rate):** quanto você ganha em média a cada 100 mãos, em bb.
- **[Desvio padrão](term:standard-deviation):** o tamanho típico da oscilação em torno dessa média, também a cada 100 mãos.

Nesta lição, vamos supor um jogador que ganha 5 bb/100 com desvio padrão de 90 bb/100. São números de exemplo. O seu win rate e o seu desvio aparecem nos programas que analisam o histórico de mãos.

Repare na proporção: em 100 mãos, a oscilação típica é {{ calc: div(a=90, b=5) | int }} vezes maior que o ganho médio. Numa sessão, quase tudo o que você vê é sorte.

## O ganho cresce mais rápido que a oscilação

Com quatro vezes mais mãos, o ganho esperado quadruplica, mas a oscilação só dobra. Para o nosso jogador:

- **10 mil mãos:** ganho esperado de {{ calc: mul(a=5, b=100) | bb(0) }}, oscilação de {{ calc: swing(sd=90, hands=10000) | bb(0) }}. Chance de estar perdendo: {{ calc: loss_chance(winrate=5, sd=90, hands=10000) | pct(0) }};
- **50 mil mãos:** {{ calc: mul(a=5, b=500) | bb(0) }}, oscilação de {{ calc: swing(sd=90, hands=50000) | bb(0) }}. Chance de estar perdendo: {{ calc: loss_chance(winrate=5, sd=90, hands=50000) | pct(0) }};
- **100 mil mãos:** {{ calc: mul(a=5, b=1000) | bb(0) }}, oscilação de {{ calc: swing(sd=90, hands=100000) | bb(0) }}. Chance de estar perdendo: {{ calc: loss_chance(winrate=5, sd=90, hands=100000) | pct(0) }}.

Cerca de duas em cada três vezes, o resultado fica a menos de uma oscilação do esperado, para mais ou para menos.

Com um win rate de 2 bb/100, a chance de estar perdendo depois de 100 mil mãos sobe para {{ calc: loss_chance(winrate=2, sd=90, hands=100000) | pct(0) }}. E vale para o outro lado: quem **perde** 2 bb/100 ainda aparece no lucro depois de 50 mil mãos {{ calc: loss_chance(winrate=2, sd=90, hands=50000) | pct(0) }} das vezes. Um gráfico bonito também pode ser sorte.

## Downswings

Um [downswing](term:downswing) é a queda desde o seu melhor momento até o fundo. Um buy-in aqui é 100 bb. Comece pelo pior caso, cair abaixo de onde você começou. A chance de isso acontecer em algum momento de uma carreira muito longa, numa distância de:

- **10 buy-ins:** {{ calc: downswing_chance(winrate=5, sd=90, depth=1000) | pct(0) }} para quem ganha 5 bb/100, {{ calc: downswing_chance(winrate=2, sd=90, depth=1000) | pct(0) }} para quem ganha 2 bb/100;
- **20 buy-ins:** {{ calc: downswing_chance(winrate=5, sd=90, depth=2000) | pct(0) }} e {{ calc: downswing_chance(winrate=2, sd=90, depth=2000) | pct(0) }};
- **30 buy-ins:** {{ calc: downswing_chance(winrate=5, sd=90, depth=3000) | pct(0) }} e {{ calc: downswing_chance(winrate=2, sd=90, depth=3000) | pct(0) }}.

Essa **não** é a chance de um downswing. Cair a partir do recorde é bem mais comum, porque o recorde sobe com você, e numa carreira longa acaba acontecendo. Em média, a primeira queda de 20 buy-ins chega depois de {{ calc: downswing_hands(winrate=5, sd=90, depth=2000) | int }} mil mãos para quem ganha 5 bb/100, e de {{ calc: downswing_hands(winrate=2, sd=90, depth=2000) | int }} mil para quem ganha 2 bb/100.

As porcentagens da lista também respondem outra pergunta: em que parte do tempo você está pelo menos essa distância abaixo do seu recorde? Quem ganha 5 bb/100 passa {{ calc: downswing_chance(winrate=5, sd=90, depth=1000) | pct(0) }} do tempo 10 buy-ins ou mais abaixo do melhor momento. **Estar em downswing é uma parte normal de ganhar.**

Quanto menor o win rate, maiores e mais longas as quedas. Por isso quem ganha pouco precisa de mais buy-ins de reserva, e não de menos.

## Em torneios é pior

No torneio, a maior parte do dinheiro vai para poucas colocações, e você passa a maioria deles sem prêmio nenhum. Suponha que você receba em 15% dos torneios. A chance de uma sequência sem nenhum prêmio:

- **10 torneios seguidos:** {{ calc: miss_all(chance=0.15, tries=10) | pct(0) }};
- **20 seguidos:** {{ calc: miss_all(chance=0.15, tries=20) | pct(0) }}.

São as chances para uma sequência que começa hoje. Em centenas de torneios há muitas chances de ela começar, e uma de 20 muito provavelmente aparece. E receber costuma ser só o prêmio mínimo: o lucro depende das poucas mesas finais. Por isso o bankroll de torneios se conta em bem mais buy-ins que o de cash game.

## O que fazer durante a queda

- **Olhe as decisões, não o saldo.** O [EV](term:ev) perdido em cada decisão não depende da carta que veio. Se o seu jogo não piorou, siga.
- **Confira se ele piorou.** Parte das quedas longas é [tilt](term:tilt), e os números acima supõem que você continua jogando igual.
- **Desça de limite quando o bankroll pedir.** Decida antes em que ponto isso acontece, com calma.
- **Não use a variância como desculpa.** Perder ao longo de 100 mil mãos é raro para quem ganha bem, e nada raro para quem ganha pouco. Nos dois casos, é um bom motivo para revisar o seu jogo.

## No Taful

As notas da mesa medem o EV que cada decisão perde contra a referência. Isso não oscila com as cartas que viriam depois, e mostra, bem antes do saldo, se você está melhorando.
