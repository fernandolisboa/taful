+++
id = "protecting-checks"
version = 1
title = "Protegendo o range de check"
prerequisites = ["delayed-cbet-probe", "three-bet-pots", "check-raise-101"]
tags = ["postflop", "strategy"]
glossary = ["capped", "check-raise", "mdf", "position"]
unlock = { quiz = "protecting-checks-quiz" }
minutes = 9
+++

# Protegendo o range de check

Se você aposta todas as mãos boas, o seu check diz "não tenho nada". Um adversário atento aposta toda vez que ouve isso, e aposta grande.

## O preço de um check fraco

Um range de check sem mãos fortes é um range [limitado](term:capped). Contra ele, o adversário pode apostar grande com as mãos fortes e com blefes sem medo de levar raise.

Contra uma aposta de 75% do pote, a frequência mínima de defesa é {{ calc: mdf(pot=4, bet=3) | pct(0) }}. Um range de check feito só de cartas altas que erraram não tem como defender tanto: não sobram mãos que queiram pagar. Aí qualquer blefe dele dá lucro.

A saída não é pagar com lixo. É ter chegado ao check com mãos boas.

## Que mãos fortes dão check

Nem toda mão forte serve. As melhores para guardar são as que perdem pouco por esperar:

- **As que têm pouco a temer.** Poucas cartas do turn viram a mão contra você. Um par de ases numa mesa seca às vezes pode esperar: nenhuma carta alta passa na frente dele. Um overpair baixo numa mesa cheia de projetos, bem menos.
- **As que bloqueiam os calls.** Com trinca da maior carta, sobram poucos top pairs para pagar. Deixe o adversário blefar ou acertar alguma coisa.
- **As que aguentam uma aposta depois.** O check só protege se a mão continua quando ele aposta: paga ou dá [check-raise](term:check-raise).

As mãos fortes mas vulneráveis continuam apostando.

Você é o small blind num pote de 3-bet em Q-7-2. Apostou pequeno, foi pago, e o turn é um quatro que não muda nada. Você tem trinca de damas.

```spot
config: btn-sb-3bp
flop: Qc 7d 2h
turn: 4s
line: SB:b500,BTN:c /
hero: SB Qs Qh
note: A mão mais forte da mesa, e apostar grande é erro. A aposta pequena vale quase o mesmo que o check, porque pares menores ainda pagam. Com três damas ocupadas, sobra quase nenhum top pair para pagar uma aposta grande. E quase nenhuma carta do river ameaça a trinca. O check deixa o botão blefar ou apostar um par, e protege todas as mãos fracas que dão check junto. KK nesta mesma mesa faz o contrário: aposta grande, porque as damas do botão pagam.
```

## Depois do check, faça a sua parte

Guardar a mão e foldar quando ele aposta é o pior dos dois mundos. O check forte tem dois finais: o **check-raise**, quando a mão quer o pote grande agora, e o **check-call**, quando ela prefere manter os blefes dele vivos.

A mesma mão. Você deu check, e o botão apostou 75% do pote.

```spot
config: btn-sb-3bp
flop: Qc 7d 2h
turn: 4s
line: SB:b500,BTN:c / SB:x,BTN:b2250
hero: SB Qs Qh
note: O call mantém os blefes do botão vivos, e eles podem apostar de novo no river. O raise espanta todos eles e fica com poucos clientes, porque as damas estão com você. AA aqui divide entre o call e o raise: não bloqueia as damas que pagam e tem mais a temer do river.
```

## Fora de posição e em posição

- **Fora de [posição](term:position)** o check é atacado na hora. É onde mais precisa de proteção, e o seu range de check é maior.
- **Em posição**, dar check no flop encerra a rodada. O ataque vem no turn, com o probe. Algumas mãos boas no check atrás fazem esse probe custar caro.

## Quando não precisa

Proteger tem custo: cada mão forte que dá check pode perder uma rodada de valor. Vale a pena quando o adversário ataca o seu check.

- **Contra quem quase nunca aposta depois do seu check,** aposte as suas mãos fortes. Ninguém está cobrando o check fraco.
- **Contra quem aposta toda vez,** guarde mais mãos fortes. Ele coloca as fichas por você.
- **Quando o seu range inteiro está na frente,** o check quase desaparece, e com ele o problema.
