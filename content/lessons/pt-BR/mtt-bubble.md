+++
id = "mtt-bubble"
version = 1
title = "A bolha de um torneio grande"
prerequisites = ["icm-pressure"]
tags = ["tournament", "formats"]
glossary = ["bubble", "min-cash", "icm", "bubble-factor", "cover", "hand-for-hand", "equity", "pot-odds", "sit-and-go"]
unlock = { quiz = "mtt-bubble-quiz" }
minutes = 9
+++

# A bolha de um torneio grande

A [bolha](term:bubble) do [Sit & Go](term:sit-and-go) tem quatro jogadores numa mesa. A de um torneio grande tem várias mesas, stacks de todos os tamanhos e um primeiro prêmio (quase sempre) longe. A regra é a mesma, mas o jogo é outro.

## O exemplo

Restam 16 jogadores em duas mesas e 15 recebem. O último prêmio pago, o [min-cash](term:min-cash), é de {{ calc: icm(stacks="0 1 1 1 1 1 1 1 1 1 1 1 1 1 1", payouts="27 18 12.5 9 7 5.5 4.3 3.3 2.6 2.2 1.9 1.8 1.7 1.6 1.6", player=1) | pct(1) }} do total; o primeiro é de 27%. Os stacks, em big blinds:

- **os maiores:** 100, 75, 60 e 50;
- **o meio:** 45, 40, 40, 35, 35, 30, 30, 25 e 25;
- **os curtos:** 20, 15 e 8.

Dezesseis jogadores é o máximo que a conta exata do [ICM](term:icm) alcança aqui. Num torneio com centenas de pessoas ainda vivas, a primeira posição está mais longe e o peso do ICM costuma ser menor para quem tem stack grande ou médio. A direção é a mesma.

## Para quem o min-cash importa

- **O stack de 8 bb** vale {{ calc: icm(stacks="100 75 60 50 45 40 40 35 35 30 30 25 25 20 15 8", payouts="27 18 12.5 9 7 5.5 4.3 3.3 2.6 2.2 1.9 1.8 1.7 1.6 1.6", player=16) | pct(1) }} dos prêmios. O min-cash sozinho equivale a uns três quartos disso, e ainda não está garantido: é o stack com mais chance de ficar sem ele.
- **O de 40 bb** vale {{ calc: icm(stacks="100 75 60 50 45 40 40 35 35 30 30 25 25 20 15 8", payouts="27 18 12.5 9 7 5.5 4.3 3.3 2.6 2.2 1.9 1.8 1.7 1.6 1.6", player=6) | pct(1) }}. O min-cash é só um quarto disso.
- **O de 100 bb** vale {{ calc: icm(stacks="100 75 60 50 45 40 40 35 35 30 30 25 25 20 15 8", payouts="27 18 12.5 9 7 5.5 4.3 3.3 2.6 2.2 1.9 1.8 1.7 1.6 1.6", player=1) | pct(1) }}.

O curto joga para receber. Os outros jogam para chegar longe, e a bolha é uma chance de juntar fichas para isso. Quem tem 60 bb e passa a bolha inteira foldando "para garantir" troca o que o seu stack vale por algo que já era quase certo.

## A bolha em bubble factors

- **40 bb contra 100 bb:** {{ calc: bubble_factor(stacks="100 75 60 50 45 40 40 35 35 30 30 25 25 20 15 8", payouts="27 18 12.5 9 7 5.5 4.3 3.3 2.6 2.2 1.9 1.8 1.7 1.6 1.6", player=6, villain=1) }}. Com a bolha estourada (sai o de 8 bb), {{ calc: bubble_factor(stacks="100 75 60 50 45 40 40 35 35 30 30 25 25 20 15", payouts="27 18 12.5 9 7 5.5 4.3 3.3 2.6 2.2 1.9 1.8 1.7 1.6 1.6", player=6, villain=1) }}.
- **75 bb contra 100 bb:** {{ calc: bubble_factor(stacks="100 75 60 50 45 40 40 35 35 30 30 25 25 20 15 8", payouts="27 18 12.5 9 7 5.5 4.3 3.3 2.6 2.2 1.9 1.8 1.7 1.6 1.6", player=2, villain=1) }}. Depois, {{ calc: bubble_factor(stacks="100 75 60 50 45 40 40 35 35 30 30 25 25 20 15", payouts="27 18 12.5 9 7 5.5 4.3 3.3 2.6 2.2 1.9 1.8 1.7 1.6 1.6", player=2, villain=1) }}.
- **20 bb contra 100 bb:** {{ calc: bubble_factor(stacks="100 75 60 50 45 40 40 35 35 30 30 25 25 20 15 8", payouts="27 18 12.5 9 7 5.5 4.3 3.3 2.6 2.2 1.9 1.8 1.7 1.6 1.6", player=14, villain=1) }}. Depois, {{ calc: bubble_factor(stacks="100 75 60 50 45 40 40 35 35 30 30 25 25 20 15", payouts="27 18 12.5 9 7 5.5 4.3 3.3 2.6 2.2 1.9 1.8 1.7 1.6 1.6", player=14, villain=1) }}.
- **100 bb contra 8 bb:** {{ calc: bubble_factor(stacks="100 75 60 50 45 40 40 35 35 30 30 25 25 20 15 8", payouts="27 18 12.5 9 7 5.5 4.3 3.3 2.6 2.2 1.9 1.8 1.7 1.6 1.6", player=1, villain=16) }}.

Dois recados. O [bubble factor](term:bubble-factor) cai numa única mão, a que estoura a bolha, e cai mais para quem tem menos fichas. O do segundo maior stack é o que menos cai e continua alto, porque o que pesa para ele são os prêmios grandes, não o pequeno.

## O mesmo call, uma mão depois

Você tem 20 bb no big blind, com ante. O líder, no small blind, põe você all-in. Em fichas, as [pot odds](term:pot-odds) pedem {{ calc: pot_odds(pot=3, bet=18) | pct(0) }}.

- **Na bolha:** {{ calc: icm_call(fold="102 75 60 50 45 40 40 35 35 30 30 25 25 18 15 8", win="81 75 60 50 45 40 40 35 35 30 30 25 25 39 15 8", lose="120 75 60 50 45 40 40 35 35 30 30 25 25 0 15 8", payouts="27 18 12.5 9 7 5.5 4.3 3.3 2.6 2.2 1.9 1.8 1.7 1.6 1.6", player=14) | pct(0) }} de [equity](term:equity).
- **Com a bolha estourada:** {{ calc: icm_call(fold="102 75 60 50 45 40 40 35 35 30 30 25 25 18 15", win="81 75 60 50 45 40 40 35 35 30 30 25 25 39 15", lose="120 75 60 50 45 40 40 35 35 30 30 25 25 0 15", payouts="27 18 12.5 9 7 5.5 4.3 3.3 2.6 2.2 1.9 1.8 1.7 1.6 1.6", player=14) | pct(0) }}.

Suponha que ele empurre {{ calc: someone_has(range="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", players=1) | pct(0) }} das mãos. Contra esse range:

- **99** tem {{ calc: equity_vs_range(hero="9s9h", villain="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", board="") | pct(0) }} e **AQo**, {{ calc: equity_vs_range(hero="AsQc", villain="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", board="") | pct(0) }}: call nas duas situações, por pouco na bolha.
- **AJo** tem {{ calc: equity_vs_range(hero="AsJc", villain="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", board="") | pct(0) }}, **77** tem {{ calc: equity_vs_range(hero="7s7h", villain="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", board="") | pct(0) }} e **A9o**, {{ calc: equity_vs_range(hero="As9c", villain="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", board="") | pct(0) }}: fold na bolha, call uma mão depois.

Você não ficou mais corajoso. O preço mudou.

## Cada stack na bolha

**O grande.** É a melhor hora do torneio para você. Abra muitos potes, sobretudo contra os stacks médios que você [cobre](term:cover), e use tamanhos que ameacem o stack inteiro deles nas próximas apostas. Evite só o outro stack grande: com ele, você também tem muito a perder.

**O médio.** Pague pouco e escolha bem a quem atacar. Você ainda pressiona quem é menor que você. Contra o grande, folde mãos boas sem culpa.

**O curto.** Aqui moram os dois erros mais comuns:

- **Pagar por impaciência.** Com 8 bb no big blind, contra o all-in do líder, as fichas pedem {{ calc: pot_odds(pot=3, bet=6) | pct(0) }} e o ICM, {{ calc: icm_call(fold="102 75 60 50 45 40 40 35 35 30 30 25 25 20 15 6", win="93 75 60 50 45 40 40 35 35 30 30 25 25 20 15 15", lose="108 75 60 50 45 40 40 35 35 30 30 25 25 20 15 0", payouts="27 18 12.5 9 7 5.5 4.3 3.3 2.6 2.2 1.9 1.8 1.7 1.6 1.6", player=16) | pct(0) }}.
- **Foldar tudo.** Se há alguém mais curto, que paga os blinds antes de você, esperar pode ser certo. Se o mais curto é você, alguém ainda pode sair antes, mas cada volta dos blinds leva as fichas que fazem os outros foldarem. Empurre uma mão razoável enquanto ainda assusta alguém.

**Contra o curto, o grande paga quase por fichas.** Se o de 8 bb empurra no small blind e o líder está no big blind, o call precisa de {{ calc: pot_odds(pot=3, bet=7) | pct(0) }} em fichas e {{ calc: icm_call(fold="98 75 60 50 45 40 40 35 35 30 30 25 25 20 15 10", win="108 75 60 50 45 40 40 35 35 30 30 25 25 20 15 0", lose="91 75 60 50 45 40 40 35 35 30 30 25 25 20 15 17", payouts="27 18 12.5 9 7 5.5 4.3 3.3 2.6 2.2 1.9 1.8 1.7 1.6 1.6", player=1) | pct(0) }} em ICM.

## Olhe as outras mesas

A sua bolha pode estourar numa mesa que você não vê.

- **Conte os curtos do torneio,** não só os da sua mesa. Dois stacks de 3 bb em outra mesa mudam o valor do seu fold.
- **Saiba quem paga os blinds primeiro.** O de 5 bb que já passou pelos blinds dura mais que o de 7 bb que está prestes a pagá-los.
- **[Hand-for-hand](term:hand-for-hand).** Perto da bolha, o diretor faz todas as mesas jogarem uma mão por vez, juntas. Assim ninguém ganha nada jogando devagar.

## Depois que estoura

Muita gente que estava travada solta o jogo de uma vez, e os curtos vão all-in com quase qualquer coisa. Ajuste na mesma hora: roube menos dos curtos, pague os all-ins deles com mais mãos e volte a roubar quando a mesa se acalmar.

E os próximos saltos? Logo depois da bolha, os prêmios costumam subir devagar por muitas posições. O ICM pesa menos ali do que na bolha, e volta a crescer perto da mesa final. É a próxima lição.

## No Taful

A mesa ainda não joga torneios. Quando jogar um, anote a sua próxima bolha: quem abriu mais potes, quem travou, e o que você foldou por medo e não por conta.
