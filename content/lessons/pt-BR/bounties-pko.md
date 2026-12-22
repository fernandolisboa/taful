+++
id = "bounties-pko"
version = 1
title = "Bounties e PKO"
prerequisites = ["final-tables"]
tags = ["tournament", "formats"]
glossary = ["bounty", "pko", "cover", "pot-odds", "equity", "icm", "fold-equity", "all-in"]
unlock = { quiz = "bounties-pko-quiz" }
minutes = 10
+++

# Bounties e PKO

Num torneio com [bounty](term:bounty), eliminar alguém paga na hora. Isso muda uma conta que você já sabe fazer: a do call.

## Como funciona o PKO

O formato mais comum é o [PKO](term:pko) (progressive knockout). O valor da inscrição se divide em duas partes, muitas vezes iguais: uma vai para os prêmios e a outra vira o bounty na sua cabeça. Quando você elimina alguém:

- **metade do bounty dele** é sua, em dinheiro, na hora;
- **a outra metade** se soma ao seu próprio bounty.

Assim os bounties crescem ao longo do torneio. Quem vence fica também com o próprio.

Só ganha o bounty quem **[cobre](term:cover)** o adversário, mesmo que por uma ficha (com stacks iguais, também vale). Se ele tem mais fichas que você, vencer o all-in não o elimina.

## Quanto vale um bounty em fichas

Para pôr o bounty na conta do call, é preciso transformá-lo em fichas. Um exemplo: inscrição de 20, sendo 10 para os prêmios e 10 de bounty, e 10.000 fichas iniciais.

1. Os 10 que foram para os prêmios compraram 10.000 fichas.
2. Eliminar alguém que ainda não eliminou ninguém paga metade de 10: 5 em dinheiro.
3. Nesse preço, 5 valem **{{ calc: bounty_chips(cash=5, prize=10, stack=10000) | int }} fichas**. Meio stack inicial.

Se o bounty dele já cresceu para 20, você recebe 10, que valem {{ calc: bounty_chips(cash=10, prize=10, stack=10000) | int }} fichas.

**O que esta conta simplifica:**

- **Toda ficha vale o mesmo.** É o preço do começo do torneio. Perto dos prêmios, entra o ICM (mais abaixo).
- **A metade que vai para a sua cabeça vale zero.** Na verdade, ela vale um pouco: você só a recebe se vencer o torneio. Por outro lado, um bounty maior faz os outros pagarem você com mais mãos.
- **Não conta o que as fichas ganhas rendem depois,** ao cobrir mais gente e buscar outros bounties.

O resultado é uma boa régua, não o valor exato.

## O bounty no call

O bounty entra no pote que você ganha:

**equity necessária = o que você paga / (pote final + bounty em fichas)**

Blinds de 500/1.000, com ante de 1.000. O small blind vai all-in com 12.000 fichas. Você está no big blind, cobre, e precisa pagar mais 11.000. As [pot odds](term:pot-odds) pedem:

- **sem bounty:** {{ calc: pot_odds(pot=3000, bet=11000) | pct(0) }} de [equity](term:equity);
- **com um bounty de {{ calc: bounty_chips(cash=5, prize=10, stack=10000) | int }} fichas:** {{ calc: bounty_call(pot=3000, bet=11000, bounty=5000) | pct(0) }};
- **com um de {{ calc: bounty_chips(cash=10, prize=10, stack=10000) | int }}:** {{ calc: bounty_call(pot=3000, bet=11000, bounty=10000) | pct(0) }}.

Suponha que ele empurre {{ calc: someone_has(range="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", players=1) | pct(0) }} das mãos. Contra esse range:

- **K5s** tem {{ calc: equity_vs_range(hero="Ks5s", villain="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", board="") | pct(0) }}: fold sem bounty, call com o menor deles.
- **Q7o** tem {{ calc: equity_vs_range(hero="Qh7c", villain="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", board="") | pct(0) }}: fold com o menor, por pouco, e call com o maior.
- **72o** tem {{ calc: equity_vs_range(hero="7h2c", villain="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", board="") | pct(0) }}: fold sempre. O bounty é um desconto, não um passe livre.

## Stack grande, bounty pequeno

Agora o mesmo all-in, mas com 40.000 fichas. Você ainda cobre e paga mais 39.000:

- **sem bounty:** {{ calc: pot_odds(pot=3000, bet=39000) | pct(0) }};
- **com o de {{ calc: bounty_chips(cash=5, prize=10, stack=10000) | int }}:** {{ calc: bounty_call(pot=3000, bet=39000, bounty=5000) | pct(0) }};
- **com o de {{ calc: bounty_chips(cash=10, prize=10, stack=10000) | int }}:** {{ calc: bounty_call(pot=3000, bet=39000, bounty=10000) | pct(0) }}.

O bounty é o mesmo e agora pesa bem menos. **O que importa é o tamanho do bounty comparado com o pote.** Bounty grande em stack curto: pague com muito mais mãos. Bounty comum em stack fundo: jogue quase como num torneio normal.

## Os outros também sabem fazer a conta

- **Quem cobre você paga mais.** O seu [all-in](term:all-in) tem menos [fold equity](term:fold-equity) do que num torneio comum. Troque os blefes por mãos que aguentam o call: ases, pares e cartas altas.
- **Quando você cobre, pode ir all-in por valor com mais mãos,** porque ser pago pode render o bounty.
- **Potes com três pessoas.** Vários jogadores querem o mesmo bounty. Ele costuma ir para quem ganha o pote em que estão as últimas fichas do eliminado, então pagar "junto" divide a sua chance.
- **Ter fichas vale mais.** Quem cobre a mesa inteira pode ganhar qualquer bounty. O curto não pode ganhar nenhum contra os maiores.

## Bounty e ICM na mesa final

Na mesa final, as duas forças puxam para lados opostos: o [ICM](term:icm) encarece o call, e o bounty o barateia. Volte à mesa de cinco da lição de pressão: A tem 120.000 fichas, C tem 60.000 e E tem 20.000, com blinds de 2.000/4.000.

Suponha que seja outro PKO, com 450 em prêmios, e que o bounty de cada adversário pague 13,50 em dinheiro: {{ calc: div(a=13.5, b=450) | pct(0) }} de todos os prêmios. A está no big blind e o small blind vai all-in.

- **C empurra (15 bb):** o call de A pedia {{ calc: icm_call(fold="112000 80000 68000 40000 20000", win="180000 80000 0 40000 20000", lose="56000 80000 124000 40000 20000", payouts="40 25 16 11 8", player=1) | pct(0) }} só com ICM. Com o bounty, pede {{ calc: icm_bounty_call(fold="112000 80000 68000 40000 20000", win="180000 80000 0 40000 20000", lose="56000 80000 124000 40000 20000", payouts="40 25 16 11 8", player=1, bounty=3) | pct(0) }}.
- **E empurra (5 bb):** pedia {{ calc: icm_call(fold="112000 80000 60000 40000 28000", win="140000 80000 60000 40000 0", lose="96000 80000 60000 40000 44000", payouts="40 25 16 11 8", player=1) | pct(0) }}. Com o bounty, {{ calc: icm_bounty_call(fold="112000 80000 60000 40000 28000", win="140000 80000 60000 40000 0", lose="96000 80000 60000 40000 44000", payouts="40 25 16 11 8", player=1, bounty=3) | pct(0) }}.

Contra E, A paga com qualquer mão que tenha {{ calc: icm_bounty_call(fold="112000 80000 60000 40000 28000", win="140000 80000 60000 40000 0", lose="96000 80000 60000 40000 44000", payouts="40 25 16 11 8", player=1, bounty=3) | pct(0) }} de chance, o que é praticamente qualquer uma. E ele pode perder e continuar bem.

E se for A quem empurra e C quem decide? C não cobre A. **Não há bounty para ele ganhar:** o preço continua em {{ calc: icm_call(fold="128000 80000 52000 40000 20000", win="64000 80000 116000 40000 20000", lose="180000 80000 0 40000 20000", payouts="40 25 16 11 8", player=3) | pct(0) }}. No PKO, a vantagem de quem cobre fica ainda maior.

Esta conta usa o ICM só para os prêmios e ignora os bounties que cada um ainda ganharia depois. Conforme o torneio avança, os bounties que restam tendem a ser maiores: olhe o de cada um antes de um all-in.

## Mystery bounty

Em alguns torneios, o valor do bounty é sorteado na hora da eliminação, em geral só depois de certa fase. A conta do call é a mesma, com a **média** dos envelopes que ainda não saíram. Em geral você recebe o envelope inteiro, e nada vai para a sua cabeça. Se os maiores já foram sorteados, a média caiu, e o seu call deve encolher junto. Antes da fase dos bounties, eliminar alguém não paga nada.

## Passo a passo

1. Eu cubro? Se não, esqueça o bounty.
2. Quanto recebo em dinheiro, e quanto isso vale em fichas?
3. Some ao pote final e divida o call por esse total.
4. Estamos perto dos prêmios grandes? O preço inicial da ficha já não vale. Se o call arrisca a maior parte do seu stack, exija mais equity. Se arrisca pouco, o bounty pode pesar até mais do que a conta em fichas diz.

## No Taful

A mesa ainda não joga torneios. Antes de jogar um PKO, faça a conta do bounty inicial em casa: ela é a mesma no torneio inteiro, e na mesa basta multiplicar.
