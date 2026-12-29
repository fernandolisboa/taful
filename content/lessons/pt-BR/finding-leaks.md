+++
id = "finding-leaks"
version = 1
title = "Achar leaks nas suas mãos"
prerequisites = ["study-loop", "reading-the-solver", "variance-downswings"]
tags = ["strategy"]
glossary = ["leak", "ev", "exploit", "variance"]
unlock = { quiz = "finding-leaks-quiz" }
minutes = 8
+++

# Achar leaks nas suas mãos

Os potes que você lembra são os grandes e os injustos. Os [leaks](term:leak) moram nos outros: decisões pequenas, repetidas, que nunca chamaram a sua atenção. Para achá-los, você precisa das suas mãos de verdade e de uma nota para cada uma.

## Importe as suas mãos

1. No site onde você joga, exporte ou localize os arquivos de histórico de mãos. O Taful lê PokerStars e GG.
2. Em **Revisão de mãos**, use "Importar mãos (PokerStars, GG)" e escolha os arquivos.
3. Leia o resumo: quantas mãos entraram, quantas já estavam lá e quantas não foram importadas, com o motivo.

Entram mãos de cash game de No Limit Hold'em. Torneios, mesas com ante ou straddle e outros jogos ficam de fora. Mãos jogadas ao vivo podem ser registradas à mão na mesma tela.

## O que recebe nota

A biblioteca é de mesas de 6 jogadores com 100 bb. A nota para no ponto em que a sua mão sai do que ela cobre:

- a mesa não tinha 6 jogadores, ou as fichas estavam longe de 100 bb;
- alguém deu limp, ou usou um tamanho de aposta ou uma linha que a biblioteca não tem;
- mais de dois jogadores viram o flop;
- aquele flop ainda não foi resolvido.

A mão continua na lista, e a revisão diz onde a nota parou e por quê. **"Sem nota" não quer dizer "certo".** Quer dizer que ninguém conferiu.

As que têm nota contam: os erros vão para as suas Revisões, e as decisões entram na conta dos leaks.

## Leia a lista de leaks

O Início mostra os seus maiores leaks. Cada um é um grupo de spots parecidos: configuração, rodada, tipo de decisão, textura da mesa e adversário. Um grupo só entra na lista depois de 10 decisões com pelo menos 2 erros. A ordem é pelo [EV](term:ev) total perdido, e não pelo tamanho do pior erro. Isso é de propósito:

- **0,3 bb perdidos em cada uma de 40 decisões:** {{ calc: mul(a=0.3, b=40) | bb(0) }};
- **4 bb perdidos em cada um de 2 erros enormes:** {{ calc: mul(a=4, b=2) | bb(0) }}.

O primeiro nunca doeu, e custa mais. O segundo você provavelmente já não repetiria.

## Leak ou acidente?

Antes de estudar um item da lista, procure em Revisão de mãos algumas mãos daquele tipo e faça três perguntas:

1. **Repete?** Um erro numa decisão é um acidente. Erros espalhados pelo grupo são um leak.
2. **Qual é a ideia errada?** "Perco EV no river" não ajuda. "Pago apostas grandes com qualquer par" ajuda. Complete a frase: *eu faço X quando deveria fazer Y, porque achava que Z*.
3. **Foi de propósito?** A nota das mãos importadas compara você com a referência, que não conhece o seu adversário. Foldar top pair contra um nit pode aparecer como erro e ser a jogada certa. Só vale se você tinha a leitura **antes** de agir.

## Os limites da conta

- **Ela olha as últimas 500 decisões com nota.** Assim um leak que você corrigiu sai da lista. Mas as mãos importadas entram na mesma fila que os seus treinos, e até um fold no preflop conta. Uma sessão longa já pode ocupar boa parte dela, e uma importação enorme ocupa tudo.
- **Por isso, importe uma sessão de cada vez,** leia a lista logo depois e anote o maior leak com a data. A Revisão de mãos também só lista as 30 mãos mais recentes.
- **Ela só enxerga o que tem nota.** Se você joga muitos potes com três ou mais pessoas, o seu maior leak pode estar justamente lá. Esses você revisa à mão.
- **Poucas mãos enganam.** A lista de hoje é uma suspeita. O leak que volta às suas anotações por duas ou três semanas é um diagnóstico.

## Do leak ao treino

1. Escolha **um** leak.
2. Escreva a ideia errada numa frase.
3. Releia a lição do assunto.
4. Use "Treinar isso" para jogar spots daquele grupo. No Cockpit, o botão se chama "Treinar".
5. Na semana seguinte, importe mãos novas e veja se ele caiu na lista.

Só então passe ao próximo.
