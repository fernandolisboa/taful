+++
id = "delayed-cbet-probe"
version = 1
title = "C-bet atrasado e probe"
prerequisites = ["planning-three-streets", "turn-play", "out-of-position"]
tags = ["postflop", "strategy"]
glossary = ["delayed-cbet", "probe", "c-bet", "capped", "showdown-value", "position"]
unlock = { quiz = "delayed-cbet-probe-quiz" }
minutes = 9
+++

# C-bet atrasado e probe

O flop foi check, check. Ninguém mostrou força, e muita gente joga o turn no automático. Mas os dois checks contaram alguma coisa sobre os dois ranges, e o turn é a hora de usar.

## O que cada check diz

- **Quem deu raise e não apostou no flop** costuma ter mãos médias que não querem um pote grande, mãos fracas que desistiram e algumas fortes guardadas de propósito. As mãos que mais queriam fichas em geral já teriam apostado.
- **Quem defendeu e deu check** ainda não disse quase nada: ele dá check para quem deu raise com quase tudo. Só o **segundo** check, no turn, fala alto.

## As duas apostas

- **[C-bet atrasado](term:delayed-cbet):** quem deu raise deu check no flop e aposta no turn, depois de o adversário dar check de novo.
- **[Probe](term:probe):** quem defendeu, fora de [posição](term:position), aposta primeiro no turn porque o adversário não apostou no flop.

Uma ataca dois checks do defensor. A outra ataca um check de quem deveria ter a mão mais forte.

## O c-bet atrasado

Depois de dois checks, o range do defensor perdeu a maior parte das mãos fortes: muitas delas teriam apostado no turn. É um bom momento para:

- **valor que esperou:** um par que no flop era médio demais para três rodadas e agora quer uma ou duas;
- **blefes que ganharam algo:** cartas altas que pegaram um projeto no turn;
- **proteção:** duas cartas altas do adversário ainda têm seis outs contra o seu par.

As mãos com [valor de showdown](term:showdown-value) fraco, que só são pagas por melhores, continuam no check. E o check ainda é a jogada mais comum em muitos turns: o c-bet atrasado escolhe as mãos, não é automático.

Você é o botão com um par de oitos em K-7-5. O big blind deu check, você deu check atrás. O turn é um dois, e ele dá check de novo.

```spot
config: btn-bb-srp
flop: Kc 7d 5d
turn: 2s
line: BB:x,BTN:x / BB:x
hero: BTN 8h 8c
note: Um par que não queria três rodadas no flop agora quer uma. Mãos como QJ e T9 foldam, e cada uma delas tinha seis cartas para passar na frente dos oitos. Pares de sete ainda pagam, e alguns de cinco também. As damas, nesta mesma situação, dão check: poucas cartas passam na frente delas, então não precisam de proteção.
```

## O probe

Quem dá check atrás no flop fica com um range mais [limitado](term:capped), com menos mãos muito fortes. Se o turn ajuda quem defendeu, apostar é melhor do que dar check e esperar: o adversário pode simplesmente dar check de novo e ver o river de graça.

- **Turns bons para o probe:** cartas baixas e médias, e as que pareiam a segunda ou a terceira carta do flop. O defensor tem mais delas.
- **Turns ruins:** ás e rei, na maioria dos flops. Quem deu raise tem mais dessas cartas.
- **Mãos:** dois pares e trincas que esperavam uma aposta que não veio, top pair, e projetos que ganham muito com um fold.

O mesmo flop, do outro lado. Você é o big blind, o botão deu check atrás, e o turn é um sete.

```spot
config: btn-bb-srp
flop: Kc 7d 5d
turn: 7s
line: BB:x,BTN:x /
hero: BB 8h 7h
note: O big blind tem bem mais setes do que o botão, que costuma apostar os dele no flop. Você fez trinca, e o botão fica com reis fracos e pares médios que ainda pagam uma aposta do tamanho do pote. O check arrisca ver o river de graça, porque ele também dá check com boa parte do range. Contra um adversário que joga perfeito, isso custa quase nada, já que às vezes ele aposta por você. Contra quem dá check demais, apostar rende bem mais. Com um ás no lugar do sete, quase o range inteiro do big blind daria check.
```

## E se você der check?

Dar check no turn com algumas mãos boas continua certo. Se você sempre dá probe quando tem algo, o seu check no turn vira convite para o c-bet atrasado do outro lado. As duas apostas se alimentam: cada uma pune o range que esqueceu de guardar mãos boas.

## Na mesa

Contra quem dá c-bet com quase tudo, um check no flop diz muito: ele desistiu com frequência, e o probe rende mais. Contra quem guarda mãos fortes no check como armadilha, aposte por valor e corte os blefes. Repare no que ele mostra no showdown depois de um flop sem aposta.
