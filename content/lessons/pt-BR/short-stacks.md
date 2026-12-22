+++
id = "short-stacks"
version = 1
title = "Stacks curtos"
prerequisites = ["spr-101", "fold-equity-101"]
tags = ["preflop", "formats"]
glossary = ["short-stack", "effective-stack", "spr", "fold-equity", "all-in", "implied-odds"]
unlock = { quiz = "short-stacks-quiz" }
minutes = 8
+++

# Stacks curtos

Com um [stack curto](term:short-stack), de 40 bb para baixo, a mão acaba mais cedo. Há menos rodadas para pensar e menos espaço para consertar um erro, e as decisões grandes passam para antes do flop.

## Quanto sobra

O botão abre para 2,5 bb e o big blind paga. O [SPR](term:spr) no flop, conforme o [stack efetivo](term:effective-stack):

- **100 bb:** {{ calc: spr(stack=97.5, pot=5.5) | ratio }};
- **40 bb:** {{ calc: spr(stack=37.5, pot=5.5) | ratio }};
- **20 bb:** {{ calc: spr(stack=17.5, pot=5.5) | ratio }}.

Num pote de 3-bet com 40 bb, a conta despenca: um 3-bet para 8 bb, pago, deixa 32 bb num pote de 16,5 bb, um SPR de {{ calc: spr(stack=32, pot=16.5) | ratio }}. Ali, top pair costuma bastar para ir all-in.

Com 40 bb num pote simples, três apostas de 75% do pote pedem {{ calc: mul(a=5.5, b=7.3125) | bb(1) }} de cada jogador: mais do que os 37,5 bb que sobraram. Com 20 bb, três apostas de meio pote pedem {{ calc: mul(a=5.5, b=3.5) | bb(1) }}, e só sobraram 17,5 bb. Não é preciso apostar grande para chegar ao all-in.

## Que mãos sobem e quais caem

- **Sobem as cartas altas e os pares médios.** Fazer top pair e ir até o fim com ele é um bom plano quando o SPR é baixo.
- **Caem as mãos que vivem de [odds implícitas](term:implied-odds),** como 76s e 54s: quando elas acertam, falta stack para pagar a espera.

Pagar com um par pequeno para buscar a trinca é o melhor exemplo. O cutoff abre para 2,5 bb, você tem 44 no botão e os blinds vão foldar. A trinca vem em {{ calc: flop_hit(outs=2) | pct(1) }} dos flops, e cada uma precisa render mais {{ calc: div(a=1.736, b=0.1176) | bb(0) }} para o call empatar só com ela. Com 100 bb isso é viável. Com 20 bb, seria quase tudo o que o adversário ainda tem, todas as vezes.

## O all-in como resposta

Com cerca de 20 bb, um 3-bet normal já compromete o stack. Muitas vezes o melhor 3-bet é o próprio [all-in](term:all-in): ele aproveita toda a sua [fold equity](term:fold-equity) e garante que você veja as cinco cartas.

Você está no big blind com 20 bb. O botão abre para 2,5 bb, o small blind folda e você vai all-in: arrisca 19 bb para ganhar os 4 bb do meio.

- **Se você nunca ganhasse quando é pago,** ele precisaria foldar {{ calc: alpha(pot=4, bet=19) | pct(0) }} das vezes.
- **Com 40% de equity contra as mãos que pagam,** o all-in pago tem EV de só {{ calc: call_ev(equity=0.4, pot=2.5, bet=19) | bb(1) }}, e {{ calc: alpha(pot=4, bet=2.8) | pct(0) }} de folds já empatam.

Por isso as mãos boas para esse all-in são as que ainda têm chance quando são pagas, como pares e ases suited, e não qualquer carta.

## Antes de abrir, pense no all-in

Você abre para 2,5 bb, o small blind folda e o big blind vai all-in. A equity de que você precisa para pagar depende do stack efetivo:

- **20 bb:** {{ calc: pot_odds(pot=5.5, bet=17.5) | pct(0) }};
- **10 bb:** {{ calc: pot_odds(pot=5.5, bet=7.5) | pct(0) }}.

Com 10 bb o preço é tão bom que abrir e foldar quase sempre é jogar fichas fora. Decida antes: se a mão não aguenta pagar um all-in, talvez ela deva foldar logo, ou ser ela mesma o all-in. É também por isso que, com stacks curtos, muitos abrem menor, para perto de 2 bb: custa menos quando é preciso foldar.

## O stack curto manda nos dois

Se você tem 100 bb e o adversário tem 25 bb, vocês dois jogam com 25 bb. Contra ele, use as ideias desta lição, mesmo que os outros jogadores da mesa tenham stacks fundos.

## No Taful

A mesa e os charts jogam com 100 bb. Ainda não dá para treinar stacks curtos ali, e as frequências dos charts não valem para 40 bb.
