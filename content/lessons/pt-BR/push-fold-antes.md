+++
id = "push-fold-antes"
version = 1
title = "Push/fold e o ante"
prerequisites = ["short-stacks", "fold-equity-101", "icm-101"]
tags = ["tournament", "preflop", "formats"]
glossary = ["push-fold", "ante", "all-in", "fold-equity", "blocker", "pot-odds", "icm"]
unlock = { quiz = "push-fold-antes-quiz" }
minutes = 9
+++

# Push/fold e o ante

Nos torneios os blinds sobem e o seu stack, medido em big blinds, encolhe. Com cerca de 10 bb ou menos, muitas mãos têm só duas opções antes do flop: ir [all-in](term:all-in) ou foldar. É o jogo de [push/fold](term:push-fold) (push é empurrar todas as fichas).

## Por que não abrir normal

Com 10 bb, um raise para 2,5 bb já usa um quarto do stack. Se alguém vai all-in por cima, você precisa pagar com quase tudo, ou jogar fora essas fichas. O all-in direto resolve os dois problemas: usa toda a sua [fold equity](term:fold-equity) e não deixa ninguém tirar você da mão.

## O ante muda o prêmio

O [ante](term:ante) é uma aposta obrigatória além dos blinds. Hoje é comum o big blind pagar um ante de 1 bb pela mesa toda. O meio passa de 1,5 bb para 2,5 bb antes de qualquer decisão.

Você tem 10 bb no small blind e todos foldaram. O all-in arrisca os 9,5 bb que restam. Se você nunca ganhasse quando é pago, o big blind precisaria foldar:

- **sem ante:** {{ calc: alpha(pot=1.5, bet=9.5) | pct(0) }} das vezes;
- **com ante:** {{ calc: alpha(pot=2.5, bet=9.5) | pct(0) }}.

O ante também cobra de quem espera. Numa mesa de nove, cada volta custa {{ calc: add(a=1.5, b=1) | bb(1) }}: um quarto de um stack de 10 bb.

## A conta de um push

```seats
players: 9
mark: SB BB
out: UTG UTG1 UTG2 LJ HJ CO BTN
blinds: yes
```

Você está no small blind com 10 bb, há ante, e o big blind tem mais fichas que você. Para calcular, é preciso **supor** com que mãos o big blind paga. Suponha que ele pague com {{ calc: someone_has(range="22+,A2s+,A2o+,K8s+,K9o+,QTs+,QJo,JTs", players=1) | pct(0) }} das mãos: todos os pares, todos os ases, os reis bons e as melhores broadways. O all-in, comparado com o fold, rende:

- **K8o:** {{ calc: push_ev(hero="Kh8c", calls="22+,A2s+,A2o+,K8s+,K9o+,QTs+,QJo,JTs", pot=2.5, risk=9.5, call=9) | bb(1) }};
- **T5o:** {{ calc: push_ev(hero="Th5c", calls="22+,A2s+,A2o+,K8s+,K9o+,QTs+,QJo,JTs", pot=2.5, risk=9.5, call=9) | bb(1) }};
- **72o:** {{ calc: push_ev(hero="7h2c", calls="22+,A2s+,A2o+,K8s+,K9o+,QTs+,QJo,JTs", pot=2.5, risk=9.5, call=9) | bb(1) }}.

Até a pior mão do baralho lucra, porque ele folda quase três vezes em quatro. O lucro vem dos folds, não das cartas.

Agora suponha que ele perceba, inclua quase todos os reis e mais mãos conectadas, e pague com {{ calc: someone_has(range="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", players=1) | pct(0) }} das mãos:

- **K8o:** {{ calc: push_ev(hero="Kh8c", calls="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", pot=2.5, risk=9.5, call=9) | bb(1) }};
- **T5o:** {{ calc: push_ev(hero="Th5c", calls="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", pot=2.5, risk=9.5, call=9) | bb(1) }};
- **72o:** {{ calc: push_ev(hero="7h2c", calls="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", pot=2.5, risk=9.5, call=9) | bb(1) }}.

T5o e 72o perdem boa parte do lucro. K8o não perde, porque agora ele também paga com reis piores e mãos mais baixas, que K8o vence.

E contra esse mesmo big blind, sem o ante:

- **K8o:** {{ calc: push_ev(hero="Kh8c", calls="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", pot=1.5, risk=9.5, call=9) | bb(1) }};
- **T5o:** {{ calc: push_ev(hero="Th5c", calls="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", pot=1.5, risk=9.5, call=9) | bb(1) }};
- **72o:** {{ calc: push_ev(hero="7h2c", calls="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", pot=1.5, risk=9.5, call=9) | bb(1) }}.

**O mesmo push é bom ou ruim conforme quem paga e quanto há no meio.** Estes números valem para as mãos que supusemos, e não são uma tabela do que empurrar. Eles também comparam o all-in só com o fold: com algumas mãos, completar o small blind ou abrir pequeno pode render ainda mais.

## Que mãos empurrar primeiro

- **Ases.** Mesmo pequeno, o ás é um [blocker](term:blocker): tira combos das mãos que pagam. E A2o ainda tem {{ calc: equity_vs_range(hero="As2c", villain="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", board="") | pct(0) }} de equity contra o segundo range acima.
- **Pares.** São os que melhor aguentam ser pagos por duas cartas altas.
- **Cartas altas e mãos suited conectadas.** Contra o primeiro range acima, 98s tem {{ calc: equity_vs_range(hero="9h8h", villain="22+,A2s+,A2o+,K8s+,K9o+,QTs+,QJo,JTs", board="") | pct(0) }}, mais que os {{ calc: equity_vs_range(hero="Kh8c", villain="22+,A2s+,A2o+,K8s+,K9o+,QTs+,QJo,JTs", board="") | pct(0) }} de K8o.

## Quanta gente falta falar

Suponha que cada adversário pague só com {{ calc: someone_has(range="66+,A7s+,A9o+,KJs+,KQo", players=1) | pct(0) }} das mãos. A chance de pelo menos um deles ter uma dessas mãos é de cerca de:

- **1 jogador atrás** (small blind): {{ calc: someone_has(range="66+,A7s+,A9o+,KJs+,KQo", players=1) | pct(0) }};
- **2 jogadores atrás** (botão): {{ calc: someone_has(range="66+,A7s+,A9o+,KJs+,KQo", players=2) | pct(0) }};
- **8 jogadores atrás** (UTG numa mesa de nove): {{ calc: someone_has(range="66+,A7s+,A9o+,KJs+,KQo", players=8) | pct(0) }}.

Por isso, no começo da mesa o push pede uma mão que aguente ser paga. No botão e no small blind, dá para empurrar muito mais.

## Do outro lado: pagar

Pagar não tem fold equity: só conta a equity contra o range dele. No big blind, com ante, contra o all-in do small blind, as [pot odds](term:pot-odds) dependem do stack dele:

- **10 bb:** {{ calc: pot_odds(pot=3, bet=9) | pct(0) }};
- **5 bb:** {{ calc: pot_odds(pot=3, bet=4) | pct(0) }}.

K5o tem {{ calc: equity_vs_range(hero="Kh5c", villain="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", board="") | pct(0) }} contra quem empurra {{ calc: someone_has(range="22+,A2s+,A2o+,K2s+,K4o+,Q6s+,Q9o+,J8s+,JTo,T8s+,98s", players=1) | pct(0) }} das mãos, e {{ calc: equity_vs_range(hero="Kh5c", villain="66+,A7s+,A9o+,KJs+,KQo", board="") | pct(0) }} contra quem empurra {{ calc: someone_has(range="66+,A7s+,A9o+,KJs+,KQo", players=1) | pct(0) }}. Com 5 bb, é call contra o primeiro e fold contra o segundo. Com 10 bb, é fold contra os dois. Antes de pagar, pergunte com o que ele empurra.

## Não espere demais

Com 4 bb no small blind, o seu all-in já não assusta: o big blind paga mais 3 bb e precisa de só {{ calc: pot_odds(pot=3, bet=3) | pct(0) }}. Ele pode pagar com quase tudo. Empurre enquanto o seu stack ainda faz alguém foldar.

## E o ICM?

As contas desta lição são em fichas. Perto dos prêmios, o [ICM](term:icm) encarece o call mais do que o push. A próxima lição mostra o preço do call.

## No Taful

O Taful ainda não tem tabelas de push/fold nem mesa de torneio. Use esta lição para aprender a conta.
