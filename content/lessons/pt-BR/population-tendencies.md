+++
id = "population-tendencies"
version = 1
title = "Tendências da população"
prerequisites = ["gto-vs-exploit", "bluff-catching", "variance-downswings"]
tags = ["strategy"]
glossary = ["population-tendency", "exploit", "bluff-catcher", "value-bet", "thin-value", "pot-odds"]
unlock = { quiz = "population-tendencies-quiz" }
minutes = 8
+++

# Tendências da população

Na maior parte das mãos você não sabe nada sobre o adversário. Mas ele não é um jogador qualquer: é alguém daquele limite, daquela sala. Uma [tendência da população](term:population-tendency) é o erro que a maioria desse grupo comete, e serve de ponto de partida até você ter coisa melhor.

**Leia esta lição como experiência, não como medida.** O que vem abaixo é o que jogadores e professores costumam observar nos limites baixos. O Taful não mede isso, e a sua sala pode ser diferente. Por isso a segunda metade é sobre como conferir.

## O que costuma aparecer nos limites baixos

- **Pagam demais antes do flop.** Entram com mãos demais, muitas vezes só com call.
- **Blefam pouco nas apostas grandes do turn e do river.** Uma aposta grande depois de duas rodadas de call costuma ser valor.
- **Aumentam com mão feita.** O raise no turn ou no river é forte na maioria das vezes, e o check-raise mais ainda.
- **Dão 3-bet com um range forte e curto,** com poucos blefes.
- **Não gostam de largar um par.** Pagam uma ou duas rodadas com top pair fraco e segundo par.
- **Desistem quando não acertam nada.** Quem erra o flop muitas vezes folda na primeira aposta.

## O ajuste de cada uma

- **Contra quem paga demais:** aposte mais por [valor](term:value-bet), maior e com mãos um pouco mais fracas ([valor fino](term:thin-value)). Corte os blefes que dependem de fold de um par.
- **Contra apostas grandes no river:** folde mais [bluff-catchers](term:bluff-catcher).
- **Contra raises tardios:** top pair deixa de ser uma mão que continua por obrigação.
- **Contra 3-bets fortes:** folde mais as mãos dominadas e não dê 4-bet de blefe.
- **Contra quem desiste no flop:** a c-bet pequena funciona com quase tudo. Se ele pagou, acertou algo: pense duas vezes antes de blefar no turn.

As duas últimas tendências parecem se contradizer, mas são sobre mãos diferentes: sem par ele larga, com par ele fica.

## A conta do river

Pote de 10 bb, ele aposta 10 bb, e você tem um bluff-catcher. O preço pede {{ calc: pot_odds(pot=10, bet=10) | pct(0) }}. Suponha que ele tem 12 combos de valor:

- **com 6 combos de blefe,** a medida do equilíbrio, você ganha {{ calc: div(a=6, b=18) | pct(0) }} das vezes e o call empata;
- **com 3 combos de blefe,** ganha {{ calc: div(a=3, b=15) | pct(0) }}, e o call rende {{ calc: call_ev(equity=0.2, pot=10, bet=10) | bb(0) }}.

Metade dos blefes some e o call que empatava passa a perder caro. É por isso que "ele blefa pouco aqui" é uma das leituras mais valiosas que existem: ela transforma um monte de decisões difíceis em folds fáceis.

## Quantas mãos bastam

Pouca amostra engana nas duas direções. Suponha um jogador que dá 3-bet em 7% das chances. Depois de 20 chances, a probabilidade de você não ter visto **nenhum** é de {{ calc: miss_all(chance=0.07, tries=20) | pct(0) }}. Ele parece nunca dar 3-bet, e é um jogador normal.

- **Ações frequentes aparecem logo.** Entrar no pote ou não: algumas dezenas de mãos já separam quem joga quase tudo de quem joga quase nada.
- **Ações raras demoram muito.** 3-bet, check-raise e blefe no river pedem centenas ou milhares de mãos.
- **O showdown vale mais que a porcentagem.** Ver um jogador pagar três apostas com o terceiro par diz mais do que qualquer número de 30 mãos.

## Do geral para o particular

1. **Sem informação, use a tendência com moderação.** Mude as decisões que já eram apertadas. As claras continuam iguais.
2. **Com informação sobre aquele jogador, ela manda.** Alguém que já mostrou um blefe grande no river não é a população.
3. **Revise a tendência.** Marque as mãos em que ela decidiu e veja o que apareceu no showdown. Se ela falha na sua sala, descarte.
4. **Subiu de limite, recomece.** O que vale embaixo costuma valer menos em cima.

## O erro mais comum

É usar "a população é fraca" para justificar qualquer coisa. Uma tendência precisa dizer **quem, em que ponto e o quê**: "neste limite, quem dá raise no river quase sempre tem valor". Isso você testa. "Todo mundo aqui é ruim", não.
