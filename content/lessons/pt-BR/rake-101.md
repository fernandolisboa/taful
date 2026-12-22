+++
id = "rake-101"
version = 1
title = "Quanto o rake muda as decisões"
prerequisites = ["pot-odds-101", "blind-defense", "bluff-catching"]
tags = ["math", "formats"]
glossary = ["rake", "pot-odds", "ev", "bluff-catcher", "three-bet"]
unlock = { quiz = "rake-101-quiz" }
minutes = 7
+++

# Quanto o rake muda as decisões

O [rake](term:rake) é a parte do pote que a casa retira. Ele sai do bolso de quem ganha a mão, e por isso muda as contas: você disputa um pote e recebe um pouco menos.

## Como ele é cobrado

A forma mais comum no cash game é uma porcentagem do pote com um teto. Nesta lição o exemplo é 5% com teto de 3 bb. A casa ficaria com:

- **pote de 20 bb:** {{ calc: rake(pot=20, rate=0.05, cap=3) | bb(1) }};
- **pote de 60 bb:** {{ calc: rake(pot=60, rate=0.05, cap=3) | bb(1) }};
- **pote de 200 bb:** {{ calc: rake(pot=200, rate=0.05, cap=3) | bb(1) }}.

O pote grande bate no teto e quase não sente. Quem sofre são os potes pequenos e médios, que são a maioria.

Muitas salas também seguem a regra "no flop, no drop": se a mão acaba antes do flop, não há rake. Confira as regras da sala em que você joga, porque a taxa, o teto e essa regra variam.

## O preço do call sobe

No river o pote tem 10 bb e o adversário aposta 5 bb. Sem rake, você precisa de {{ calc: pot_odds(pot=10, bet=5) | pct(1) }} de equity. Com o rake do exemplo, {{ calc: pot_odds_raked(pot=10, bet=5, rate=0.05, cap=3) | pct(1) }}.

Parece pouco, mas um [bluff-catcher](term:bluff-catcher) costuma ganhar justamente perto do preço. O call que empatava passa a perder.

Antes do flop acontece o mesmo. O botão abre para 2,5 bb, o small blind folda e o big blind pensa em pagar 1,5 bb: a equity necessária vai de {{ calc: pot_odds(pot=2.5, bet=1.5) | pct(1) }} para {{ calc: pot_odds_raked(pot=2.5, bet=1.5, rate=0.05, cap=3) | pct(1) }}, sem contar a posição.

## O que mudar

- **Pague menos com mãos marginais.** A defesa mais fraca do big blind e os calls por pouco são os primeiros a sair.
- **Prefira 3-bet ou fold a call.** Onde vale "no flop, no drop", ganhar o pote antes do flop não paga rake. O call vai para o flop, e aí paga. Isso pesa mais no small blind.
- **Abra um pouco mais fechado** quando os seus opens recebem muitos calls. As mãos do fim do range ganhavam pouco, e o rake leva esse pouco.
- **Não mexa nas mãos fortes.** Um valor claro continua sendo valor claro, e com o pote no teto o rake quase desaparece da conta.

O rake não é motivo para jogar com medo. Ele corta as decisões que valiam quase zero, e só elas.

## O seu limite importa

O teto é em dinheiro, então o tamanho dele em big blinds depende do limite. Um teto de $3 seria:

- **em $0,05/$0,10:** {{ calc: div(a=3, b=0.1) | bb(0) }}. Na prática ele nunca é atingido, e você paga a porcentagem cheia;
- **em $1/$2:** {{ calc: div(a=3, b=2) | bb(1) }}. Um pote de 30 bb já chega nele.

Por isso o rake costuma pesar mais, em big blinds, nos limites baixos. Faça a conta com os números da sua sala antes de escolher onde jogar, e conte o rakeback, se houver.

Em torneios a taxa é paga na inscrição. Ela diminui o seu lucro no fim do mês, mas não muda nenhuma decisão dentro da mão.

## No Taful

**A estratégia de referência do Taful foi resolvida sem rake.** Os charts, a biblioteca e as notas supõem que o pote inteiro vai para quem ganha. Se você joga com rake, leia assim: quando o Taful mostra um call com [EV](term:ev) muito perto de zero, foldar na sua sala costuma ser melhor. Quando a diferença é grande, a resposta é a mesma.
