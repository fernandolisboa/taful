+++
id = "node-locking"
version = 1
title = "Node locking: travar o adversário"
prerequisites = ["mixed-frequencies", "gto-vs-exploit"]
tags = ["strategy"]
glossary = ["node-locking", "best-response", "exploit", "solver", "gto", "alpha"]
unlock = { quiz = "node-locking-quiz" }
minutes = 9
+++

# Node locking: travar o adversário

O solver supõe que os dois jogadores acertam tudo. O seu adversário não acerta. O [node locking](term:node-locking) é o jeito de fazer a pergunta certa: **"se ele joga assim, o que eu faço?"**

## A ideia

Um *node* é um ponto de decisão: "big blind, no turn, depois de uma aposta do tamanho do pote". Num solver comum, os dois lados se ajustam em todos os pontos. No node locking, você:

1. escolhe um ponto e **escreve à mão** o que o adversário faz ali, por exemplo "folda mais do que deveria";
2. trava essa estratégia, para o solver não corrigir;
3. deixa o resto ser calculado de novo.

O que sai é a sua melhor jogada contra aquele erro. Comparar com o equilíbrio original mostra o tamanho do [exploit](term:exploit) e o que muda no seu range.

## Os bots do Taful são estratégias travadas

O Taful não tem uma tela para travar pontos. Mas ele já traz o resultado pronto para quatro jogadores: nit, TAG, calling station e maníaco. Cada um é a estratégia de referência com desvios fixos, travada **em todos os pontos** em que ele age. Contra um perfil, o EV de cada ação é o da sua [melhor resposta](term:best-response): quanto ela rende se dali em diante você jogar perfeitamente contra aqueles erros.

Na tela, então, há duas coisas diferentes. As **frequências** são as da referência, que não sabe dos erros dele (no river, ela é recalculada com as mãos que o perfil trouxe até ali). Os **EVs** e a nota são contra o perfil. Quando os dois discordam, a distância entre eles é o exploit.

## Trave o nit

Você é o botão em K-8-3-5, com dama e dez: nem par, nem projeto forte. Você apostou pequeno no flop, o big blind pagou e deu check no turn. A referência quase sempre dá check aqui. O adversário é o nit.

```spot
config: btn-bb-srp
flop: Kc 8d 3h
turn: 5s
line: BB:x,BTN:b182,BB:c / BB:x
hero: BTN Qd Tc
opponent: nit
note: O nit folda todos os pares de oito e quase todo rei com nove quando a aposta é do tamanho do pote. Uma mão que a referência deixaria no check vira um blefe muito lucrativo. Contra a aposta menor ele folda quase o mesmo tanto; a maior ganha mais por causa do river. Quem pagou, como KJ e KT, folda muito contra outra aposta grande, e aí o pote já é maior.
```

Agora troque a trava. Mesma mão, mesma mesa, e o adversário é a calling station.

```spot
config: btn-bb-srp
flop: Kc 8d 3h
turn: 5s
line: BB:x,BTN:b182,BB:c / BB:x
hero: BTN Qd Tc
opponent: calling-station
note: O mesmo blefe agora joga fora todo o valor da mão. A station paga com quase qualquer par, inclusive o de três. Dar check guarda a chance de acertar uma dama ou um dez de graça, e quando isso acontece ela paga você.
```

Se você confundir os dois jogadores, o exploit que mais ganhava vira um erro caro. **A resposta é tão boa quanto a leitura.**

## Quanto a leitura pode errar

Antes de confiar numa trava, pergunte até onde ela pode estar errada. Você blefa 10 bb num pote de 10 bb, sem chance de ganhar se for pago. O ponto de empate é {{ calc: alpha(pot=10, bet=10) | pct(0) }} de folds. Suponha que você leu 60%:

- **se for mesmo 60%:** {{ calc: bluff_ev(folds=0.6, pot=10, bet=10) | bb(0) }};
- **se for 50%:** {{ calc: bluff_ev(folds=0.5, pot=10, bet=10) | bb(0) }};
- **se for 40%:** {{ calc: bluff_ev(folds=0.4, pot=10, bet=10) | bb(0) }}.

Há margem para errar um pouco. Se o seu exploit só ganha quando a leitura é exata, ele não é um bom exploit.

## O que a melhor resposta não conta

- **Ela é extrema.** Por não temer resposta, a conta manda "sempre" e "nunca". Isso deixa você tão explorável quanto ele. Contra gente de verdade, ande na direção da resposta, não até o fim dela.
- **Ela explora o modelo, não só o jogador.** No flop e no turn, o bot da station olha pouco para o tamanho e paga até all-ins enormes. Por isso o app às vezes manda apostar tudo no turn. No river ele já se assusta com um all-in de muitas vezes o pote, como costuma acontecer com quem paga demais. Leve a direção, "aposte maior por valor", e não o tamanho exato.
- **Travar um ponto muda os outros.** Quem folda demais no flop chega ao turn com um range mais forte. Se ele só erra no flop, continuar blefando depois pode ser errado. O nit do Taful erra em todas as rodadas, e por isso insistir contra ele funciona.
- **O adversário muda.** A trava é uma foto. Se ele começa a pagar, refaça.

## Na prática

Você não precisa de um programa para usar a ideia. Diante de um adversário: **qual é o erro, em que ponto ele acontece, e qual ação minha cobra por ele?** Se você não consegue responder às três, jogue a base.
