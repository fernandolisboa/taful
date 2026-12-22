+++
id = "sng-endgame"
version = 1
title = "O fim do SNG e o heads-up final"
prerequisites = ["icm-pressure", "heads-up-101"]
tags = ["tournament", "preflop", "formats"]
glossary = ["sit-and-go", "heads-up", "icm", "bubble-factor", "push-fold", "pot-odds", "equity", "effective-stack", "button"]
unlock = { quiz = "sng-endgame-quiz" }
minutes = 10
+++

# O fim do SNG e o heads-up final

A bolha do [Sit & Go](term:sit-and-go) estourou. Restam três jogadores, todos com prêmio, e blinds altos. Quem ainda joga com medo da bolha entrega o torneio aqui: do terceiro ao primeiro lugar, o prêmio mais que dobra.

## Três jogadores

Os prêmios são de 50%, 30% e 20%. Os stacks, com blinds de 300/600 e sem ante:

- **Líder:** 7.000 fichas;
- **Segundo:** 4.500;
- **Curto:** 2.000.

Os [bubble factors](term:bubble-factor):

- **Líder contra o segundo:** {{ calc: bubble_factor(stacks="7000 4500 2000", payouts="50 30 20", player=1, villain=2) }}; **contra o curto:** {{ calc: bubble_factor(stacks="7000 4500 2000", payouts="50 30 20", player=1, villain=3) }}.
- **Segundo contra o líder:** {{ calc: bubble_factor(stacks="7000 4500 2000", payouts="50 30 20", player=2, villain=1) }}; **contra o curto:** {{ calc: bubble_factor(stacks="7000 4500 2000", payouts="50 30 20", player=2, villain=3) }}.
- **Curto contra o líder:** {{ calc: bubble_factor(stacks="7000 4500 2000", payouts="50 30 20", player=3, villain=1) }}; **contra o segundo:** {{ calc: bubble_factor(stacks="7000 4500 2000", payouts="50 30 20", player=3, villain=2) }}.

Só um número ainda é alto: o do **segundo contra o líder**. Ele tem o terceiro prêmio na mão, mas um stack menor deveria sair antes. O curto tem bem menos a perder.

## Os calls, um por um

Cada linha é um all-in do small blind, com o botão já fora. À esquerda, o que o call pede em fichas; à direita, em [ICM](term:icm).

- **Segundo paga o líder:** {{ calc: pot_odds(pot=1200, bet=3900) | pct(0) }} → {{ calc: icm_call(fold="7600 3900 2000", win="2500 9000 2000", lose="11500 0 2000", payouts="50 30 20", player=2) | pct(0) }}.
- **Curto paga o líder:** {{ calc: pot_odds(pot=1200, bet=1400) | pct(0) }} → {{ calc: icm_call(fold="7600 4500 1400", win="5000 4500 4000", lose="9000 4500 0", payouts="50 30 20", player=3) | pct(0) }}.
- **Segundo paga o curto:** {{ calc: pot_odds(pot=1200, bet=1400) | pct(0) }} → {{ calc: icm_call(fold="7000 3900 2600", win="7000 6500 0", lose="7000 2500 4000", payouts="50 30 20", player=2) | pct(0) }}.

O plano sai daí:

- **Líder:** empurre muito contra o segundo. É o último lugar do torneio em que alguém tem que foldar mãos boas para você.
- **Segundo:** fuja do líder, a não ser com mãos fortes, e ataque o curto. Contra ele você paga quase pelas [pot odds](term:pot-odds).
- **Curto:** jogue mais perto das fichas. Com pouco mais de 3 bb, empurre logo: esperar o confronto entre os outros dois só funciona se ele vier antes dos blinds.

Com três jogadores, os blinds passam por você em duas de cada três mãos. Uma volta custa 1,5 bb em três mãos, então foldar "até vir uma mão" sai caro para todos.

## O heads-up final

O curto sai. Os dois já têm o segundo prêmio, 30%, e jogam por mais 20%. No [heads-up](term:heads-up), o ICM desaparece: **o bubble factor é 1, e cada ficha vale o mesmo.** Solte tudo o que você segurou desde a bolha.

Você tem 5.400 fichas e o outro tem 8.100, ainda com 300/600. São 9 bb contra 13,5.

- **A sua chance de vencer,** entre jogadores iguais, é a sua parte das fichas: {{ calc: icm(stacks="8100 5400", payouts="1", player=2) | pct(0) }}.
- **O seu stack vale** {{ calc: icm(stacks="8100 5400", payouts="50 30 20", player=2) | pct(0) }} dos prêmios.
- **O [stack efetivo](term:effective-stack) é de 9 bb para os dois.** Os 4,5 bb a mais do líder não entram em nenhum pote. Eles só garantem que ele sobrevive se perder.
- **Dobrar uma vez** leva você a 10.800 fichas e {{ calc: icm(stacks="2700 10800", payouts="1", player=2) | pct(0) }}. No outro sentido também: um líder que perde um all-in fica com só 4,5 bb.

## Quem age quando

```seats
players: 2
you: BTN
blinds: yes
```

O [botão](term:button) paga o small blind e age primeiro antes do flop. Quando o terceiro sai, o botão pode mudar de um jeito estranho: a regra comum é que ninguém paga o big blind duas vezes seguidas. Confira antes de olhar as cartas.

## Empurrar no botão

Com 9 bb efetivos, o jogo é quase todo [push/fold](term:push-fold). Você empurra no botão. Comparado com o fold, o resultado depende de quanto o big blind paga:

**Ele paga com {{ calc: someone_has(range="22+,A2s+,A2o+,K8s+,K9o+,QTs+,QJo,JTs", players=1) | pct(0) }} das mãos (pouco):**

- A3o: {{ calc: push_ev(hero="Ah3c", calls="22+,A2s+,A2o+,K8s+,K9o+,QTs+,QJo,JTs", pot=1.5, risk=8.5, call=8) | bb(1) }}; J7o: {{ calc: push_ev(hero="Jh7c", calls="22+,A2s+,A2o+,K8s+,K9o+,QTs+,QJo,JTs", pot=1.5, risk=8.5, call=8) | bb(1) }}; T5o: {{ calc: push_ev(hero="Th5c", calls="22+,A2s+,A2o+,K8s+,K9o+,QTs+,QJo,JTs", pot=1.5, risk=8.5, call=8) | bb(1) }}; 72o: {{ calc: push_ev(hero="7h2c", calls="22+,A2s+,A2o+,K8s+,K9o+,QTs+,QJo,JTs", pot=1.5, risk=8.5, call=8) | bb(1) }}.

**Com {{ calc: someone_has(range="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", players=1) | pct(0) }}:**

- A3o: {{ calc: push_ev(hero="Ah3c", calls="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", pot=1.5, risk=8.5, call=8) | bb(1) }}; J7o: {{ calc: push_ev(hero="Jh7c", calls="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", pot=1.5, risk=8.5, call=8) | bb(1) }}; T5o: {{ calc: push_ev(hero="Th5c", calls="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", pot=1.5, risk=8.5, call=8) | bb(1) }}; 72o: {{ calc: push_ev(hero="7h2c", calls="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", pot=1.5, risk=8.5, call=8) | bb(1) }}.

**Com {{ calc: someone_has(range="22+,A2s+,A2o+,K2s+,K2o+,Q2s+,Q7o+,J5s+,J8o+,T6s+,T8o+,97s+,87s", players=1) | pct(0) }}:**

- A3o: {{ calc: push_ev(hero="Ah3c", calls="22+,A2s+,A2o+,K2s+,K2o+,Q2s+,Q7o+,J5s+,J8o+,T6s+,T8o+,97s+,87s", pot=1.5, risk=8.5, call=8) | bb(1) }}; J7o: {{ calc: push_ev(hero="Jh7c", calls="22+,A2s+,A2o+,K2s+,K2o+,Q2s+,Q7o+,J5s+,J8o+,T6s+,T8o+,97s+,87s", pot=1.5, risk=8.5, call=8) | bb(1) }}; T5o: {{ calc: push_ev(hero="Th5c", calls="22+,A2s+,A2o+,K2s+,K2o+,Q2s+,Q7o+,J5s+,J8o+,T6s+,T8o+,97s+,87s", pot=1.5, risk=8.5, call=8) | bb(1) }}; 72o: {{ calc: push_ev(hero="7h2c", calls="22+,A2s+,A2o+,K2s+,K2o+,Q2s+,Q7o+,J5s+,J8o+,T6s+,T8o+,97s+,87s", pot=1.5, risk=8.5, call=8) | bb(1) }}.

Contra quem ainda joga com medo, até 72o dá lucro. Contra quem paga metade das mãos, só empurre as que aguentam o call. O ás se sai bem contra os três, porque está à frente de quase tudo que não tem ás nem par.

Como nas outras lições, estes ranges são suposições, e a conta só compara o all-in com o fold. Com mãos médias, completar o small blind ou dar um raise mínimo pode ser melhor, sobretudo contra quem não aproveita para ir all-in por cima.

## Pagar no big blind

Ele empurra 9 bb. Você já pôs 1 bb e paga mais 8: precisa de {{ calc: pot_odds(pot=2, bet=8) | pct(0) }} de [equity](term:equity), e desta vez o ICM não acrescenta nada.

Contra alguém que empurra {{ calc: someone_has(range="22+,A2s+,A2o+,K2s+,K2o+,Q2s+,Q7o+,J5s+,J8o+,T6s+,T8o+,97s+,87s", players=1) | pct(0) }} das mãos:

- **A2o:** {{ calc: equity_vs_range(hero="Ah2c", villain="22+,A2s+,A2o+,K2s+,K2o+,Q2s+,Q7o+,J5s+,J8o+,T6s+,T8o+,97s+,87s", board="") | pct(0) }}. Call.
- **22:** {{ calc: equity_vs_range(hero="2h2c", villain="22+,A2s+,A2o+,K2s+,K2o+,Q2s+,Q7o+,J5s+,J8o+,T6s+,T8o+,97s+,87s", board="") | pct(0) }}. Call.
- **K7o:** {{ calc: equity_vs_range(hero="Kh7c", villain="22+,A2s+,A2o+,K2s+,K2o+,Q2s+,Q7o+,J5s+,J8o+,T6s+,T8o+,97s+,87s", board="") | pct(0) }}. Call.
- **J9o:** {{ calc: equity_vs_range(hero="Jh9c", villain="22+,A2s+,A2o+,K2s+,K2o+,Q2s+,Q7o+,J5s+,J8o+,T6s+,T8o+,97s+,87s", board="") | pct(0) }}. Fold, por pouco.
- **Q5o:** {{ calc: equity_vs_range(hero="Qh5c", villain="22+,A2s+,A2o+,K2s+,K2o+,Q2s+,Q7o+,J5s+,J8o+,T6s+,T8o+,97s+,87s", board="") | pct(0) }}. Fold.

Contra alguém que só empurra {{ calc: someone_has(range="22+,A2s+,A2o+,K8s+,K9o+,QTs+,QJo,JTs", players=1) | pct(0) }}, K7o cai para {{ calc: equity_vs_range(hero="Kh7c", villain="22+,A2s+,A2o+,K8s+,K9o+,QTs+,QJo,JTs", board="") | pct(0) }} e A2o para {{ calc: equity_vs_range(hero="Ah2c", villain="22+,A2s+,A2o+,K8s+,K9o+,QTs+,QJo,JTs", board="") | pct(0) }}: os dois viram fold. O heads-up final se ganha assim. **Descubra com quanto ele empurra e com quanto ele paga, e mude os seus dois ranges.**

## Três erros comuns

- **Continuar apertado.** O hábito da bolha é o maior presente que você pode dar no heads-up.
- **Defender a liderança.** Com 9 bb efetivos, ter mais fichas não permite esperar: os blinds passam em toda mão.
- **Culpar a última mão.** Com stacks assim, o melhor jogador perde muitas vezes. Julgue as suas decisões, não o resultado.

## No Taful

A mesa ainda não joga SNG nem heads-up. Refaça as contas desta lição com os stacks do seu último heads-up: quanto o call pedia, e com que mãos você acha que ele empurrava?
