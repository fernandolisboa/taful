+++
id = "mixed-frequencies"
version = 1
title = "Por que o solver mistura"
prerequisites = ["reading-the-solver", "bluff-catching", "alpha-101"]
tags = ["strategy", "ranges"]
glossary = ["ev", "mixed-strategy", "indifference", "bluff-catcher", "gto", "exploit", "alpha"]
unlock = { quiz = "mixed-frequencies-quiz" }
minutes = 9
+++

# Por que o solver mistura

Você já sabe que uma [estratégia mista](term:mixed-strategy) só aparece quando duas ações valem quase o mesmo. Falta a pergunta mais útil: **quem faz elas valerem o mesmo?** A resposta é o adversário, e é isso que diz quando você pode parar de misturar.

## Indiferença

Pote de 10 bb no river. Você aposta 5 bb com uma mão que nunca ganha se for paga. O que o blefe rende, comparado com desistir, depende só de quanto o adversário folda:

- **folda {{ calc: alpha(pot=10, bet=5) | pct(0) }}, o [alpha](term:alpha):** {{ calc: bluff_ev(folds=0.33333333, pot=10, bet=5) | bb(1) }};
- **folda 40%:** {{ calc: bluff_ev(folds=0.4, pot=10, bet=5) | bb(1) }};
- **folda 25%:** {{ calc: bluff_ev(folds=0.25, pot=10, bet=5) | bb(2) }}.

No primeiro caso, blefar e desistir valem o mesmo. Isso se chama [indiferença](term:indifference). O adversário escolheu quanto paga justamente para que o seu blefe não renda nada. Você faz o mesmo com ele: blefa na medida em que o call dele também não rende nada.

O [equilíbrio](term:gto) é essa trava dos dois lados. Se um dos dois sai da medida, o outro deixa de ser indiferente, e a mistura dele vira uma ação só.

## O que a mistura protege

Contra um adversário em equilíbrio, qualquer uma das ações misturadas serve naquela mão: o seu [EV](term:ev) é quase o mesmo. A frequência não existe para ganhar mais agora. Ela existe para que ninguém ganhe de você ao descobrir o seu padrão:

- Se você **sempre** blefa com essa mão e com as parecidas, ele passa a pagar tudo.
- Se você **nunca** blefa, ele folda todos os bluff-catchers e as suas apostas de valor param de ser pagas.

Por isso o erro de frequência é diferente do erro de ação. Escolher a ação errada custa EV na hora. Errar a frequência só custa quando alguém percebe e muda o jogo por causa disso.

## A mesma mão, dois adversários

Você é o botão num pote de 3-bet em K-8-3, com um par de noves. O small blind apostou pequeno no flop, os dois deram check no turn, e agora ele aposta 75% do pote no river. O preço pede {{ calc: pot_odds(pot=30, bet=22.5) | pct(0) }} de vitórias. Primeiro contra a referência.

```spot
config: btn-sb-3bp
flop: Kc 8d 3h
turn: 5s
river: 2c
line: SB:b500,BTN:c / SB:x,BTN:x / SB:b2250
hero: BTN 9d 9c
note: Call e fold valem quase o mesmo, e por isso a mão se divide entre os dois. As apostas de valor dele, como QQ, JJ e TT, ganham de você; os blefes, como AT e A9, perdem. Ele mistura os dois na medida que deixa os seus noves sem lucro. O raise é outra história: nenhuma mão pior paga, e ele custa caro.
```

Agora a mesma mão, a mesma mesa e a mesma aposta, contra o maníaco.

```spot
config: btn-sb-3bp
flop: Kc 8d 3h
turn: 5s
river: 2c
line: SB:b500,BTN:c / SB:x,BTN:x / SB:b2250
hero: BTN 9d 9c
opponent: maniac
note: A indiferença sumiu. O maníaco chega aqui com ases altos demais, como AQ e AJ, e blefa mais do que o preço permite. O call passa a ganhar sempre em média, e não há motivo para foldar parte das vezes. As frequências na tela também mudam: no river, o equilíbrio é recalculado com as mãos que ele trouxe até aqui. Quem decide são os EVs, que contam como ele joga de verdade. Contra o nit, o resultado é o oposto: ele quase não blefa neste ponto, e o mesmo call vira um erro enorme.
```

## Como misturar na mesa

Ninguém joga 37% de alguma coisa. O que funciona:

1. **Simplifique.** Se duas ações valem quase o mesmo, escolha a que você sabe jogar melhor nas rodadas seguintes e use sempre. Contra quem não presta atenção, isso custa quase nada.
2. **Misture por carta, não por humor.** Contra quem presta atenção, separe pelos naipes ou pelo kicker: "blefo com a versão de espadas, desisto com as outras". Dá uma frequência estável, sem sorteio.
3. **Se quiser sortear, use algo de fora**, como o ponteiro dos segundos. "Misturar no feeling" costuma virar "blefar quando estou ganhando".

## Quando não misturar

- **Quando os EVs são diferentes.** Aí não é mistura, é erro.
- **Quando você tem uma leitura.** Uma tendência clara do adversário desfaz a indiferença. Escolha o lado que ganha e fique nele: isso é o [exploit](term:exploit).

A próxima lição mostra como calcular esse lado.
