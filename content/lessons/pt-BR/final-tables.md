+++
id = "final-tables"
version = 1
title = "Mesas finais"
prerequisites = ["mtt-bubble"]
tags = ["tournament", "formats"]
glossary = ["final-table", "pay-jump", "icm", "bubble-factor", "cover", "equity", "pot-odds", "chip-chop"]
unlock = { quiz = "final-tables-quiz" }
minutes = 10
+++

# Mesas finais

Na [mesa final](term:final-table) está a maior parte do dinheiro do torneio. É também onde se paga mais caro por jogar como se as fichas fossem dinheiro.

## Os prêmios sobem aos saltos

Nove jogadores. O dinheiro que resta se divide assim: 30%, 20%, 14%, 10%, 8%, 6,5%, 5%, 3,7% e 2,8%. A diferença entre uma colocação e a seguinte é um [salto de prêmio](term:pay-jump):

- **de nono para oitavo:** {{ calc: div(a=0.9, b=100) | pct(1) }} do total;
- **de terceiro para segundo:** {{ calc: div(a=6, b=100) | pct(1) }};
- **de segundo para primeiro:** {{ calc: div(a=10, b=100) | pct(1) }}.

Os saltos crescem. Subir uma posição no começo da mesa final é bom; estar vivo e com fichas quando restam três é muito melhor. Quem só quer "subir mais um degrau" acaba com 5 bb na hora em que os degraus ficam altos.

## O mapa da mesa

Os stacks, em big blinds: 90, 70, 55, 45, 40, 35, 30, 25 e 5. Alguns [bubble factors](term:bubble-factor):

- **70 contra 90:** {{ calc: bubble_factor(stacks="90 70 55 45 40 35 30 25 5", payouts="30 20 14 10 8 6.5 5 3.7 2.8", player=2, villain=1) }}. O segundo colocado contra o líder, de novo o mais caro.
- **90 contra 70:** {{ calc: bubble_factor(stacks="90 70 55 45 40 35 30 25 5", payouts="30 20 14 10 8 6.5 5 3.7 2.8", player=1, villain=2) }}. O líder também sofre: é o adversário que mais o machuca.
- **45 contra 90:** {{ calc: bubble_factor(stacks="90 70 55 45 40 35 30 25 5", payouts="30 20 14 10 8 6.5 5 3.7 2.8", player=4, villain=1) }}.
- **45 contra 40:** {{ calc: bubble_factor(stacks="90 70 55 45 40 35 30 25 5", payouts="30 20 14 10 8 6.5 5 3.7 2.8", player=4, villain=5) }}. Mesmo [cobrindo](term:cover) por pouco, um all-in entre stacks médios custa caro para os dois.
- **25 contra 90:** {{ calc: bubble_factor(stacks="90 70 55 45 40 35 30 25 5", payouts="30 20 14 10 8 6.5 5 3.7 2.8", player=8, villain=1) }}.
- **5 contra 90:** {{ calc: bubble_factor(stacks="90 70 55 45 40 35 30 25 5", payouts="30 20 14 10 8 6.5 5 3.7 2.8", player=9, villain=1) }}.

Compare com a bolha: o [ICM](term:icm) pesa tanto aqui quanto lá, e agora ele dura a mesa inteira, não uma mão.

## O stack de 5 bb muda a sua mão

Enquanto o de 5 bb está vivo, há alguém para sair antes de você. O fator do stack de 45 contra o líder é {{ calc: bubble_factor(stacks="90 70 55 45 40 35 30 25 5", payouts="30 20 14 10 8 6.5 5 3.7 2.8", player=4, villain=1) }}. Se o de 5 bb sai e o líder fica com as fichas dele, cai para {{ calc: bubble_factor(stacks="95 70 55 45 40 35 30 25", payouts="30 20 14 10 8 6.5 5 3.7 2.8", player=4, villain=1) }}.

Por isso, com um stack muito curto na mesa:

- **os médios** evitam potes grandes entre si. Dois stacks médios que se eliminam dão dinheiro a todos os outros;
- **o líder** ataca sem parar. Todos querem esperar o curto sair, e ele cobra por essa espera;
- **o curto** sabe que todos querem que ele saia. Vai ser pago, então precisa de uma mão que aguente o call.

## Depois do flop

O ICM não vale só para all-ins antes do flop. Você tem 45 bb, o líder tem 90, e cada um pôs 10 no pote. No river há 20 bb no meio, e o líder aposta os seus 35 bb restantes.

- **Em fichas,** o call pede {{ calc: pot_odds(pot=20, bet=35) | pct(0) }} de [equity](term:equity): são as [pot odds](term:pot-odds) de sempre.
- **Em ICM,** pede {{ calc: icm_call(fold="100 70 55 35 40 35 30 25 5", win="45 70 55 90 40 35 30 25 5", lose="135 70 55 0 40 35 30 25 5", payouts="30 20 14 10 8 6.5 5 3.7 2.8", player=4) | pct(0) }}.
- **Se você aposta all-in e é o líder quem decide,** ele precisa de {{ calc: icm_call(fold="80 70 55 55 40 35 30 25 5", win="135 70 55 0 40 35 30 25 5", lose="45 70 55 90 40 35 30 25 5", payouts="30 20 14 10 8 6.5 5 3.7 2.8", player=1) | pct(0) }}.

Com um bluff-catcher, a diferença é enorme. No cash game bastaria que ele blefasse duas vezes em cinco; aqui ele teria que blefar mais da metade das vezes. Disso saem alguns hábitos:

- **Coberto, mantenha os potes pequenos.** Dê mais checks com mãos médias e pense no river antes de pagar o flop.
- **Cobrindo, aposte de um jeito que ameace o stack inteiro.** Nem precisa ser grande: uma aposta pequena no flop já avisa que vêm mais duas.
- **Aposte menos por valor fino** contra quem o cobre, porque um raise deixa você numa decisão muito cara.

## Onde você senta

O líder à sua esquerda age depois de você em quase toda mão e pode responder all-in a cada raise seu. À sua direita, ele age antes, e você escolhe com o que entrar. Você não escolhe o lugar, mas deve mudar o plano: com ele à esquerda, abra menos mãos e prefira as que aguentam um all-in.

## O acordo

Quando restam poucos, é comum propor dividir o dinheiro ali mesmo. Há duas contas usuais:

- **por ICM:** cada um recebe o que o stack vale;
- **por fichas ([chip chop](term:chip-chop)):** cada um recebe o menor prêmio, e o resto é dividido na proporção das fichas.

Restam três, os prêmios são 50%, 30% e 20%, e os stacks são de 80, 12 e 8 bb:

- **80 bb:** {{ calc: icm(stacks="80 12 8", payouts="50 30 20", player=1) | pct(1) }} por ICM, {{ calc: chip_chop(stacks="80 12 8", payouts="50 30 20", player=1) | pct(1) }} por fichas;
- **12 bb:** {{ calc: icm(stacks="80 12 8", payouts="50 30 20", player=2) | pct(1) }} por ICM, {{ calc: chip_chop(stacks="80 12 8", payouts="50 30 20", player=2) | pct(1) }} por fichas;
- **8 bb:** {{ calc: icm(stacks="80 12 8", payouts="50 30 20", player=3) | pct(1) }} por ICM, {{ calc: chip_chop(stacks="80 12 8", payouts="50 30 20", player=3) | pct(1) }} por fichas.

Olhe o líder na conta por fichas: ele receberia **mais do que o primeiro prêmio** sem ter ganhado o torneio. O chip chop favorece quem tem mais fichas, e a diferença sai dos outros. Se você é um dos menores, peça a conta por ICM.

A conta por ICM trata todos como iguais. Se você joga bem melhor que os outros e os stacks são fundos, pode pedir mais, ou recusar. Se os blinds já comem os stacks, a vantagem é pequena, e um acordo justo tira muita variância. Leia as regras do torneio antes: nem todo lugar permite acordo.

## Resumo

- Conte os stacks antes de cada mão: quem cobre quem, e quem está para sair.
- Médio contra médio é o confronto que nenhum dos dois quer. Médio contra líder é o que o líder quer.
- Jogue para os últimos três prêmios, não só para o próximo degrau. A exceção é quando alguém bem menor está para sair: aí esperar vale a pena.

## No Taful

A mesa ainda não joga mesas finais. As contas daqui usam o ICM, que não vê posição, habilidade nem os próximos blinds: use a direção delas.
