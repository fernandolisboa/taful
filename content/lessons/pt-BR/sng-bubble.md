+++
id = "sng-bubble"
version = 1
title = "Bolha do SNG e bubble factor"
prerequisites = ["icm-101", "push-fold-antes"]
tags = ["tournament", "formats"]
glossary = ["bubble", "bubble-factor", "sit-and-go", "icm", "equity", "pot-odds", "heads-up"]
unlock = { quiz = "sng-bubble-quiz" }
minutes = 9
+++

# Bolha do SNG e bubble factor

Restam quatro jogadores num [Sit & Go](term:sit-and-go) (SNG) que paga três: 50%, 30% e 20% dos prêmios. É a [bolha](term:bubble). O próximo a sair não leva nada, e todos os outros recebem.

Os stacks, com blinds de 200/400:

- **Líder:** 6.000 fichas;
- **Segundo:** 3.500;
- **Terceiro:** 3.000;
- **Curto:** 1.000.

## O bubble factor

O [bubble factor](term:bubble-factor) compara, em [ICM](term:icm), o que você perde ao perder um all-in com o que ganha ao vencer. Se ele é 2, cada all-in perdido custa o dobro do que um vencido rende. No cash game ele é sempre 1.

Ele depende de quem enfrenta quem:

- **Líder contra o segundo:** {{ calc: bubble_factor(stacks="6000 3500 3000 1000", payouts="50 30 20", player=1, villain=2) }};
- **Segundo contra o líder:** {{ calc: bubble_factor(stacks="6000 3500 3000 1000", payouts="50 30 20", player=2, villain=1) }};
- **Terceiro contra o líder:** {{ calc: bubble_factor(stacks="6000 3500 3000 1000", payouts="50 30 20", player=3, villain=1) }};
- **Curto contra o líder:** {{ calc: bubble_factor(stacks="6000 3500 3000 1000", payouts="50 30 20", player=4, villain=1) }};
- **Segundo contra o curto:** {{ calc: bubble_factor(stacks="6000 3500 3000 1000", payouts="50 30 20", player=2, villain=4) }}.

Leia de novo as duas primeiras linhas. É o mesmo confronto, e ele custa muito mais para um lado. O líder perde e continua no jogo; o segundo perde e sai sem prêmio, com um stack de 1.000 ainda na mesa.

## Do bubble factor à equity

Sem contar os blinds, a [equity](term:equity) necessária é bubble factor / (bubble factor + 1). Com fator 1, 50%. Com 2, {{ calc: div(a=2, b=3) | pct(0) }}. Com 3, {{ calc: div(a=3, b=4) | pct(0) }}.

## Um call que parece óbvio

O líder está no small blind, você é o segundo e está no big blind. Os outros foldam e o líder vai all-in. Você já pôs 400 e precisa pagar mais 3.100.

- **Em fichas,** as [pot odds](term:pot-odds) pedem {{ calc: pot_odds(pot=800, bet=3100) | pct(0) }} de equity.
- **Em ICM,** o call pede {{ calc: icm_call(fold="6400 3100 3000 1000", win="2500 7000 3000 1000", lose="9500 0 3000 1000", payouts="50 30 20", player=2) | pct(0) }}.

Suponha que ele empurre **qualquer mão**. AKs tem {{ calc: equity_vs_range(hero="AsKs", villain="22+,A2+,K2+,Q2+,J2+,T2+,92+,82+,72+,62+,52+,42+,32+", board="") | pct(0) }} contra duas cartas quaisquer: fold, por esta conta. 99 tem {{ calc: equity_vs_range(hero="9h9c", villain="22+,A2+,K2+,Q2+,J2+,T2+,92+,82+,72+,62+,52+,42+,32+", board="") | pct(0) }}: call. Um call que seria fácil no cash game, aqui, joga dinheiro fora.

O líder sabe disso. Se você paga só com 99 ou melhor, folda {{ calc: push_folds(hero="7h2c", calls="99+") | pct(0) }} das vezes, e o all-in dele com 72o rende, em fichas, {{ calc: push_ev(hero="7h2c", calls="99+", pot=1.5, risk=8.25, call=7.75) | bb(1) }}: quase todos os blinds.

## Como jogar cada stack

- **Líder: ataque os stacks médios.** São eles que mais têm a perder. Empurre muito contra eles, principalmente quando todos foldaram até você.
- **Médio: não enfrente o líder sem uma mão muito forte.** Você ainda pode ser o agressor, sobretudo contra o outro médio e contra o curto. Quem empurra faz o outro tomar a decisão cara.
- **Curto: você não tem tempo.** Os blinds comem o seu stack, e o seu bubble factor é menor que o dos médios. Com 2,5 bb, quase ninguém folda para o seu all-in: empurre a primeira mão razoável, antes que os blinds levem o resto. O melhor é agir mais cedo, enquanto o seu stack ainda faz alguém foldar.
- **Contra o curto, a conta é quase normal.** Perder 1.000 fichas não elimina os outros. Pague perto do que as pot odds pedem, mas lembre que dobrar o curto prolonga a bolha.

E olhe a mesa antes de cada mão. Se o curto vai pagar o big blind em seguida, um fold seu vale mais do que o ICM mostra.

## Quando a bolha estoura

O curto sai, e restam 6.500, 4.000 e 3.000. O bubble factor do segundo contra o líder cai para {{ calc: bubble_factor(stacks="6500 4000 3000", payouts="50 30 20", player=2, villain=1) }}. Todos já têm o terceiro prêmio, e pagar all-ins fica bem mais barato: solte o jogo.

No [heads-up](term:heads-up) ele volta a {{ calc: bubble_factor(stacks="8000 5500", payouts="50 30 20", player=1, villain=2) | int }}. Ali, jogue por fichas.

## O caso extremo: satélites

Num satélite, os prêmios são vagas iguais para outro torneio. Quatro jogadores com o mesmo stack disputam três vagas: o bubble factor é {{ calc: bubble_factor(stacks="1000 1000 1000 1000", payouts="1 1 1", player=1, villain=2) | int }}, e um all-in entre dois deles pede {{ calc: icm_call(fold="1000 1000 1000 1000", win="2000 0 1000 1000", lose="0 2000 1000 1000", payouts="1 1 1", player=1) | pct(0) }}. Ter mais fichas que o necessário não vale nada: não existe prêmio maior.

## No Taful

A mesa ainda não joga SNG. As contas aqui usam o ICM, que não vê a posição nem os próximos blinds: leve a direção (quem pode atacar quem), e não cada casa decimal.
