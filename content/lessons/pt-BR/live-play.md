+++
id = "live-play"
version = 1
title = "Jogo ao vivo"
prerequisites = ["full-ring", "deep-stacks", "population-tendencies", "finding-leaks"]
tags = ["strategy", "formats"]
glossary = ["limp", "straddle", "tell", "population-tendency", "multiway", "spr", "effective-stack", "win-rate"]
unlock = { quiz = "live-play-quiz" }
minutes = 11
+++

# Jogo ao vivo

As regras são as mesmas, e quase tudo o que você treinou continua valendo. O que muda é o ritmo, o tipo de pote e a informação: ao vivo você vê poucas mãos, mas vê as pessoas.

## Poucas mãos por hora

Suponha uma mesa que joga 30 mãos por hora. Uma sessão de 5 horas tem {{ calc: mul(a=30, b=5) | int }} mãos. Para um jogador que ganha 10 bb/100 com desvio padrão de 90 bb/100, números de exemplo:

- **uma sessão:** ganho esperado de {{ calc: mul(a=10, b=1.5) | bb(0) }}, oscilação de {{ calc: swing(sd=90, hands=150) | bb(0) }}. Ele sai perdendo {{ calc: loss_chance(winrate=10, sd=90, hands=150) | pct(0) }} das vezes;
- **100 sessões:** {{ calc: mul(a=10, b=150) | bb(0) }}, oscilação de {{ calc: swing(sd=90, hands=15000) | bb(0) }}. Ainda perde {{ calc: loss_chance(winrate=10, sd=90, hands=15000) | pct(0) }} das vezes.

Duas consequências. Você vai demorar anos para conhecer o seu [win rate](term:win-rate): a 20 horas por semana, 100 mil mãos levam {{ calc: div(a=100000, b=600) | int }} semanas. E vai foldar por muito tempo seguido. **O tédio custa mais caro ao vivo do que o azar:** quem entra com K7o "só para jogar uma mão" paga por isso a cada volta.

## Limps e potes com muita gente

O que vem abaixo é o que jogadores costumam observar nas mesas ao vivo de limite baixo. É uma [tendência](term:population-tendency), não uma medida, e a sua mesa pode ser diferente:

- muita gente entra de [limp](term:limp), ou seja, só pagando o big blind;
- os raises são maiores e recebem mais calls;
- apostas grandes e raises no turn e no river são quase sempre mão forte.

**Aumente mais quando há limps.** Uma regra prática é o seu raise normal mais 1 bb para cada limp, e um pouco mais fora de posição. Se o normal na sua mesa é 5 bb, com três limps são {{ calc: add(a=5, b=3) | bb(0) }}. Se a mesa paga do mesmo jeito, aumente mais ainda com as mãos fortes: o tamanho certo é o maior que as mãos piores ainda pagam.

**Olhe o [SPR](term:spr) antes do flop.** Com 100 bb:

- **raise para 2,5 bb, só o big blind paga:** pote de 5,5 bb, SPR de {{ calc: spr(stack=97.5, pot=5.5) | ratio }};
- **raise para 8 bb depois de três limps, os três pagam e os blinds foldam:** pote de {{ calc: add(a=32, b=1.5) | bb(1) }}, SPR de {{ calc: spr(stack=92, pot=33.5) | ratio }}.

No segundo pote, uma ou duas apostas já põem o stack inteiro em jogo. Top pair com bom kicker costuma querer isso contra quem paga demais. Conectores suited pequenos, que precisam de fichas atrás para compensar, não.

**Blefe muito pouco em potes [multiway](term:multiway).** Todos precisam foldar. Se cada adversário folda metade das vezes, uma aposta de meio pote, que precisa de {{ calc: alpha(pot=10, bet=5) | pct(0) }} de folds:

- **contra um:** funciona 50% das vezes, e dá lucro;
- **contra três:** funciona {{ calc: miss_all(chance=0.5, tries=3) | pct(1) }}, e perde dinheiro.

## O straddle muda o tamanho do jogo

O [straddle](term:straddle) é uma aposta voluntária feita antes das cartas, normalmente de 2 bb. Na prática ele é um terceiro blind, e o jogo dobra de tamanho. Com $200 em $1/$2:

- **sem straddle:** {{ calc: div(a=200, b=2) | int }} big blinds;
- **com straddle de $4:** {{ calc: div(a=200, b=4) | int }} straddles.

Você passou a jogar com um stack de metade do tamanho. Meça os raises e o [stack efetivo](term:effective-stack) em straddles, e valorize mais as cartas altas do que as que precisam de stack fundo.

E o contrário também acontece: em muitas salas dá para sentar com 200 bb ou mais. Conte as fichas de todos quando se sentar, e atualize a conta durante o jogo.

## Informação que a tela não dá

Um [tell](term:tell) é um comportamento que entrega informação sobre a mão. Ele existe, e é mais fraco do que nos filmes. A ordem de confiança é:

1. **Como ele apostou.** Posição, tamanho e rodada continuam sendo a melhor informação.
2. **O que ele já mostrou.** Cada showdown é grátis: olhe sempre, mesmo fora da mão. É ali que você descobre que alguém paga três apostas com o terceiro par.
3. **O comportamento.** Só depois de saber como aquela pessoa age normalmente. O que interessa é a mudança.

Dois hábitos rendem mais do que decifrar rostos:

- **Olhe à esquerda antes de agir.** Muita gente já segura as cartas para foldar, ou as fichas para aumentar. Se os três depois de você vão foldar, você está quase no botão. Confirme algumas vezes antes de confiar.
- **Repare no tamanho da aposta.** Há quem aposte grande com mão forte e pequeno com mão média, e nunca mude.

E proteja a sua própria informação: olhe as cartas só na sua vez, demore sempre parecido, ponha as fichas do mesmo jeito.

## Regras que custam dinheiro

Cada sala tem as suas. Pergunte ao dealer antes da primeira mão. Na maioria delas:

- **Diante de uma aposta, uma ficha maior em silêncio é call.** Se quer aumentar, diga "raise" antes.
- **O raise sai de uma vez só.** Pôr o call e depois buscar mais fichas (string bet) não vale como raise.
- **O que você fala na sua vez vale.** "Pago" é call, mesmo que as fichas não tenham saído da sua mão.
- **Aja só na sua vez,** e deixe uma ficha sobre as cartas para que ninguém as recolha.
- **No showdown, só largue as cartas quando o pote já for seu.** Mostre as duas e deixe o dealer ler a mão.

Trate bem quem joga mal. Quem dá aula na mesa ensina os adversários a jogar melhor, ou os manda embora.

## Anote e registre no Taful

Você não tem histórico automático, então a mão que não for anotada está perdida. Entre uma mão e outra, se a sala permite celular, anote só as que deixaram dúvida, nesta ordem: **stacks, posições, suas cartas, ações com valores, mesa.** Os stacks vêm primeiro porque são o que você esquece antes. Um exemplo:

*1/2, 6 na mão. Eu CO 210, BB 190. AhQd. Eu 5, BB paga. Flop Qs 8h 3c: check, eu 4, paga...*

Em casa, abra **Revisão de mãos** (no Cockpit, "Mãos") e use "Registrar mão ao vivo":

1. Escolha quantos jogadores, a sua posição, os blinds e as fichas de cada um, em dinheiro, como você contou.
2. Clique cada ação na ordem e escolha as cartas quando saírem.
3. As cartas dos adversários são opcionais. Se a mão foi ao showdown e você não as viu, o resultado fica em branco, mas as notas valem igual.

**O que recebe nota** é o mesmo das mãos importadas: seis jogadores na mão, stack perto de 100 bb, sem limp, no máximo dois no flop, um flop já resolvido e apostas de tamanho parecido com as da biblioteca. Esse último ponto pesa ao vivo: um raise de abertura acima de uns 4 bb já fica fora. Do ponto em que a mão sai disso em diante, não há mais notas, mas ela continua guardada para você rever.

Dá para aproveitar mais mãos com o que você viu na lição de full ring: se os três primeiros de uma mesa de nove foldaram, registre com seis jogadores, a partir do LJ, que entra como UTG. Mãos com straddle ou ante não têm como ser registradas fielmente: guarde essas nas suas anotações.

## Resumo

- Paciência: poucas mãos, e nenhuma obrigação de jogar uma.
- Valor grande contra quem paga demais, poucos blefes contra muita gente.
- Conte stacks, em big blinds ou em straddles.
- Olhe os showdowns e quem ainda vai agir.
- Anote as mãos duvidosas e registre no mesmo dia.
