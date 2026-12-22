+++
id = "icm-pressure"
version = 1
title = "Pressão de ICM: cobrir e ser coberto"
prerequisites = ["sng-bubble"]
tags = ["tournament", "formats"]
glossary = ["icm", "cover", "bubble-factor", "equity", "pot-odds", "all-in", "fold-equity"]
unlock = { quiz = "icm-pressure-quiz" }
minutes = 10
+++

# Pressão de ICM: cobrir e ser coberto

Você já sabe que o [ICM](term:icm) encarece os all-ins e que o [bubble factor](term:bubble-factor) mede esse preço. Falta a parte que decide torneios: **o preço não é igual para os dois lados.** Quem sabe de que lado está ataca na hora certa e escapa na hora certa.

## Cobrir

Você [cobre](term:cover) um adversário quando tem mais fichas que ele. Num [all-in](term:all-in) entre vocês dois, quem cobre pode perder e continuar no torneio. Quem é coberto joga a vida.

Uma mesa final com cinco jogadores. Os prêmios que restam se dividem em 40%, 25%, 16%, 11% e 8%, e os blinds são 2.000/4.000, com ante de 4.000 pago pelo big blind.

- **A:** 120.000 fichas (30 bb);
- **B:** 80.000 (20 bb);
- **C:** 60.000 (15 bb);
- **D:** 40.000 (10 bb);
- **E:** 20.000 (5 bb).

## Um jogador, vários preços

Veja o bubble factor de C contra cada um:

- **contra A:** {{ calc: bubble_factor(stacks="120000 80000 60000 40000 20000", payouts="40 25 16 11 8", player=3, villain=1) }};
- **contra B:** {{ calc: bubble_factor(stacks="120000 80000 60000 40000 20000", payouts="40 25 16 11 8", player=3, villain=2) }};
- **contra D:** {{ calc: bubble_factor(stacks="120000 80000 60000 40000 20000", payouts="40 25 16 11 8", player=3, villain=4) }};
- **contra E:** {{ calc: bubble_factor(stacks="120000 80000 60000 40000 20000", payouts="40 25 16 11 8", player=3, villain=5) }}.

C não tem "um" bubble factor. Tem um para cada adversário. Contra quem o cobre, perder custa quase o dobro do que ganhar rende. Contra quem ele cobre, a conta fica bem mais perto da do cash game.

Agora o torneio inteiro em quatro números:

- **A contra B:** {{ calc: bubble_factor(stacks="120000 80000 60000 40000 20000", payouts="40 25 16 11 8", player=1, villain=2) }}. **B contra A:** {{ calc: bubble_factor(stacks="120000 80000 60000 40000 20000", payouts="40 25 16 11 8", player=2, villain=1) }}.
- **A contra E:** {{ calc: bubble_factor(stacks="120000 80000 60000 40000 20000", payouts="40 25 16 11 8", player=1, villain=5) }}. **E contra A:** {{ calc: bubble_factor(stacks="120000 80000 60000 40000 20000", payouts="40 25 16 11 8", player=5, villain=1) }}.

O maior de todos é o de **B contra A**. O segundo colocado é quem mais tem a perder: se sai agora, leva o quinto prêmio, quando três stacks menores deveriam sair antes dele. E é tarefa de A cobrar isso dele.

## A mesma aposta, dois calls

```seats
players: 5
mark: SB BB
out: HJ CO BTN
blinds: yes
```

A está no small blind e C no big blind. Todos foldam, e o small blind vai all-in. Quanta [equity](term:equity) o big blind precisa para pagar?

- **A empurra, C decide.** Em fichas, as [pot odds](term:pot-odds) pedem {{ calc: pot_odds(pot=12000, bet=52000) | pct(0) }}. Em ICM, {{ calc: icm_call(fold="128000 80000 52000 40000 20000", win="64000 80000 116000 40000 20000", lose="180000 80000 0 40000 20000", payouts="40 25 16 11 8", player=3) | pct(0) }}.
- **Agora troque os lugares: C empurra, A decide.** Em fichas, {{ calc: pot_odds(pot=12000, bet=56000) | pct(0) }}. Em ICM, {{ calc: icm_call(fold="112000 80000 68000 40000 20000", win="180000 80000 0 40000 20000", lose="56000 80000 124000 40000 20000", payouts="40 25 16 11 8", player=1) | pct(0) }}.

As fichas em jogo são quase as mesmas. Suponha que, nos dois casos, quem empurra faça isso com {{ calc: someone_has(range="22+,A2s+,A2o+,K2s+,K5o+,Q4s+,Q8o+,J6s+,J8o+,T6s+,T8o+,96s+,98o,85s+,75s+,64s+,54s", players=1) | pct(0) }} das mãos. Contra esse range:

- **AJs** tem {{ calc: equity_vs_range(hero="AsJs", villain="22+,A2s+,A2o+,K2s+,K5o+,Q4s+,Q8o+,J6s+,J8o+,T6s+,T8o+,96s+,98o,85s+,75s+,64s+,54s", board="") | pct(0) }}: os dois pagam.
- **ATo** tem {{ calc: equity_vs_range(hero="AsTc", villain="22+,A2s+,A2o+,K2s+,K5o+,Q4s+,Q8o+,J6s+,J8o+,T6s+,T8o+,96s+,98o,85s+,75s+,64s+,54s", board="") | pct(0) }} e **77** tem {{ calc: equity_vs_range(hero="7s7h", villain="22+,A2s+,A2o+,K2s+,K5o+,Q4s+,Q8o+,J6s+,J8o+,T6s+,T8o+,96s+,98o,85s+,75s+,64s+,54s", board="") | pct(0) }}: A paga, C folda.

A mesma mão, contra o mesmo range, é call para um e fold para o outro.

## O outro lado: quem empurra

O fold do adversário é o que paga a pressão. Você empurra J7s no small blind. Com que frequência o big blind precisa foldar para o all-in empatar, em ICM?

- **A empurra contra C.** Suponha que C, com medo de sair, pague só com {{ calc: someone_has(range="88+,ATs+,AJo+,KQs", players=1) | pct(0) }} das mãos (88 ou melhor, os melhores ases e KQs). A precisa de {{ calc: icm_push_folds(hero="Jh7h", calls="88+,ATs+,AJo+,KQs", fold="118000 80000 62000 40000 20000", steal="128000 80000 52000 40000 20000", win="180000 80000 0 40000 20000", lose="64000 80000 116000 40000 20000", payouts="40 25 16 11 8", player=1) | pct(0) }} de folds, e C folda {{ calc: push_folds(hero="Jh7h", calls="88+,ATs+,AJo+,KQs") | pct(0) }} das vezes. Sobra muito.
- **C empurra contra A.** A pode pagar com bem mais mãos: suponha {{ calc: someone_has(range="22+,A2s+,A2o+,K8s+,K9o+,QTs+,QJo,JTs", players=1) | pct(0) }}. C precisa de {{ calc: icm_push_folds(hero="Jh7h", calls="22+,A2s+,A2o+,K8s+,K9o+,QTs+,QJo,JTs", fold="122000 80000 58000 40000 20000", steal="112000 80000 68000 40000 20000", win="56000 80000 124000 40000 20000", lose="180000 80000 0 40000 20000", payouts="40 25 16 11 8", player=3) | pct(0) }} de folds, e A folda {{ calc: push_folds(hero="Jh7h", calls="22+,A2s+,A2o+,K8s+,K9o+,QTs+,QJo,JTs") | pct(0) }} das vezes. Não chega.

O detalhe cruel: em fichas, esse segundo push **ganha** {{ calc: push_ev(hero="Jh7h", calls="22+,A2s+,A2o+,K8s+,K9o+,QTs+,QJo,JTs", pot=2.5, risk=14.5, call=14) | bb(1) }} por vez, comparado com o fold. Em prêmios, ele perde. É o tipo de erro que ninguém percebe, porque funciona na maioria das vezes.

Repare em duas coisas:

- **Quem cobre precisa de menos folds e recebe mais.** As duas vantagens se somam.
- **Os ranges são suposições.** Se C começar a pagar com muito mais mãos, o push de A rende menos. Mas aí C perde dinheiro também, e quem ganha é quem está fora do pote.

## Como usar

**Quando você cobre:**

- Ataque os stacks médios, que têm muito a perder e gente menor atrás deles. Eles precisam foldar quase tudo.
- Não confunda pressão com teimosia. Contra o stack de 5 bb, você quase não tem [fold equity](term:fold-equity): ele vai pagar. Contra ele, empurre mãos que aguentam o call.
- Perder para quem está logo abaixo de você também dói. O fator de A contra B é {{ calc: bubble_factor(stacks="120000 80000 60000 40000 20000", payouts="40 25 16 11 8", player=1, villain=2) }}, não 1.

**Quando você é coberto:**

- Evite potes grandes com quem o cobre. Escolha outro alvo: C contra D paga {{ calc: bubble_factor(stacks="120000 80000 60000 40000 20000", payouts="40 25 16 11 8", player=3, villain=4) }}, C contra A paga {{ calc: bubble_factor(stacks="120000 80000 60000 40000 20000", payouts="40 25 16 11 8", player=3, villain=1) }}.
- Ser o primeiro a apostar vale mais do que pagar. Quem empurra ganha também quando o outro folda; quem paga só ganha no showdown.
- Se quem o cobre está no big blind, abra menos. Se está à sua esquerda, espere ser pressionado a noite toda.

**Quando você é o menor:** o seu fator contra A é {{ calc: bubble_factor(stacks="120000 80000 60000 40000 20000", payouts="40 25 16 11 8", player=5, villain=1) }}, menor que o de todos os que estão no meio. Você tem pouco a perder. É o stack mais livre da mesa depois do líder, e deve usar isso antes que os blinds o consumam.

## Antes de cada mão

Três perguntas:

1. Quem me cobre, e onde está sentado?
2. Quem eu cubro, e quem deles tem algo a perder?
3. Há alguém bem menor que eu prestes a sair? Se há, o meu fold vale mais.

## No Taful

A mesa joga cash game, em que perder o stack custa só o stack. A pressão desta lição não aparece lá. Treine a pergunta "quem cobre quem?" olhando os stacks antes das cartas quando jogar um torneio.
