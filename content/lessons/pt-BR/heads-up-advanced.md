+++
id = "heads-up-advanced"
version = 1
title = "Heads-up avançado"
prerequisites = ["heads-up-101", "polarized-linear-ranges", "exploiting-profiles"]
tags = ["preflop", "postflop", "formats"]
glossary = ["heads-up", "limp", "float", "probe", "mdf", "thin-value", "bluff-catcher", "exploit", "showdown-value"]
unlock = { quiz = "heads-up-advanced-quiz" }
minutes = 11
+++

# Heads-up avançado

Na primeira lição de [heads-up](term:heads-up) você viu que os ranges são largos e que todas as mãos valem mais. Agora o que separa quem só joga solto de quem joga bem: tamanhos, defesa sem mão, valor fino e o duelo de ajustes. Tudo aqui supõe 100 bb.

## O botão escolhe o preço

O botão joga a maioria das mãos, então o tamanho do raise pesa mais do que no 6-max. Ele decide duas coisas ao mesmo tempo:

- **Raise para 2 bb:** arrisca mais 1,5 bb para ganhar 1,5 bb. Lucra na hora se o big blind folda {{ calc: alpha(pot=1.5, bet=1.5) | pct(0) }}. Mas dá a ele um preço ótimo: precisa de {{ calc: pot_odds(pot=2, bet=1) | pct(0) }} de equity para pagar.
- **Raise para 2,5 bb:** precisa de {{ calc: alpha(pot=1.5, bet=2) | pct(0) }} de folds, e o big blind precisa de {{ calc: pot_odds(pot=2, bet=1.5) | pct(0) }}.

Contra quem defende bem e dá muito 3-bet, o raise menor perde menos quando você folda. Contra quem paga demais e joga mal depois do flop, o maior constrói o pote que você quer.

Existe ainda o [limp](term:limp): completar o small blind. No 6-max, entrar assim do botão é raro. No heads-up ele tem lugar, sobretudo com stacks curtos ou contra quem dá 3-bet sem parar: você vê o flop em posição com mãos que não aguentam um 3-bet. Se usar, misture algumas mãos fortes. Um limp que é sempre fraco vira alvo.

## O 3-bet do big blind

Fora de posição contra um range tão largo, só pagar com tudo entrega o jogo. O 3-bet do big blind tem dois grupos:

- **Valor mais largo do que no 6-max.** Mãos como AJ e TT estão muito à frente do range do botão.
- **Blefes que jogam bem quando pagos.** Mãos suited com um ás ou um rei, e conectadas. Mãos ruins demais para pagar e sem futuro só foldam.

O botão, por sua vez, não pode foldar demais. Ele tem posição e bom preço, e um adversário que rouba com 3-bet toda hora não tem mão toda hora.

## A mesma mão vale outra coisa

Compare a equity de uma mão em K-8-3 com três naipes contra dois ranges de quem aumentou: um apertado, de primeira posição no 6-max, e um largo, com mais da metade das mãos, como o do botão no heads-up.

- **Segundo par (T8s):** {{ calc: equity_vs_range(hero="Ts8s", villain="66+,A8s+,A5s-A4s,KTs+,QTs+,JTs,T9s,AJo+,KQo", board="Kc8d3h") | pct(0) }} contra o apertado, {{ calc: equity_vs_range(hero="Ts8s", villain="22+,A2s+,K2s+,Q2s+,J4s+,T6s+,96s+,85s+,75s+,64s+,53s+,A2o+,K2o+,Q5o+,J7o+,T7o+,97o+,87o", board="Kc8d3h") | pct(0) }} contra o largo.
- **Ás alto (A5o):** {{ calc: equity_vs_range(hero="As5d", villain="66+,A8s+,A5s-A4s,KTs+,QTs+,JTs,T9s,AJo+,KQo", board="Kc8d3h") | pct(0) }} e {{ calc: equity_vs_range(hero="As5d", villain="22+,A2s+,K2s+,Q2s+,J4s+,T6s+,96s+,85s+,75s+,64s+,53s+,A2o+,K2o+,Q5o+,J7o+,T7o+,97o+,87o", board="Kc8d3h") | pct(0) }}.
- **Top pair com kicker fraco (K4o):** {{ calc: equity_vs_range(hero="Ks4d", villain="66+,A8s+,A5s-A4s,KTs+,QTs+,JTs,T9s,AJo+,KQo", board="Kc8d3h") | pct(0) }} e {{ calc: equity_vs_range(hero="Ks4d", villain="22+,A2s+,K2s+,Q2s+,J4s+,T6s+,96s+,85s+,75s+,64s+,53s+,A2o+,K2o+,Q5o+,J7o+,T7o+,97o+,87o", board="Kc8d3h") | pct(0) }}.

Os dois ranges são exemplos montados para a comparação, e não charts. O range com que o big blind paga também é largo, então o mesmo vale para o botão.

A consequência é o [valor fino](term:thin-value). Um top pair com kicker fraco, que no 6-max costuma querer um pote pequeno, aqui muitas vezes aposta três rodadas. E um segundo par aposta por valor em rivers em que, no 6-max, daria check.

## Defender sem par

Contra uma aposta de um terço do pote, a [frequência mínima de defesa](term:mdf) é {{ calc: mdf(pot=3, bet=1) | pct(0) }}. Mas uma mão sem par só acerta o flop {{ calc: flop_hit(outs=6) | pct(0) }} das vezes. Os pares não bastam. Boa parte da defesa vem de mãos sem nada feito:

- **Ás alto e duas cartas altas,** que ainda ganham de blefes e podem melhorar.
- **Projetos fracos,** como um gutshot ou três cartas de um naipe.
- **[Floats](term:float),** quando você é o botão e o big blind aposta: pagar o flop sem mão para tomar o pote se ele desiste no turn.

Fora de posição, a arma parecida é o [probe](term:probe): se o botão dá check atrás no flop, o range dele enfraqueceu, e o big blind pode apostar o turn com muita coisa.

O MDF é uma referência, e não uma meta em todo flop. Num flop em que o botão acertou muito mais, foldar um pouco além dele está certo.

## O range encolhe a cada rodada

Agora veja o que acontece com quem defende exatamente o MDF contra três apostas:

- **três de meio pote:** chega ao showdown com {{ calc: miss_all(chance=0.33333333, tries=3) | pct(0) }} das mãos que viram o flop;
- **três do tamanho do pote:** {{ calc: miss_all(chance=0.5, tries=3) | pct(1) }}.

Muito menos mãos do que isso acertam top pair ou melhor no flop, e parte das que chegam lá até o river teria que pagar antes sem nada. Então quem defende bem paga o river com pares médios e, às vezes, com ás alto. Eles são [bluff-catchers](term:bluff-catcher), e no heads-up você vai usá-los muito mais.

Isso também serve para o ataque. Contra quem folda sempre que não tem par, a aposta no flop dá lucro com quaisquer duas cartas. Mas quem paga tem par: pare ali, a não ser que ele também folde pares nas rodadas seguintes. Contra quem paga até o fim, a terceira aposta sem [valor de showdown](term:showdown-value) queima dinheiro.

## O duelo de ajustes

Num jogo de um contra um, você junta informação depressa, e o outro também. Trate isso como um ciclo:

1. **Observe um ponto de decisão.** Não "ele é agressivo", e sim "ele dá check no turn depois de apostar o flop".
2. **Mude uma coisa só.** Por exemplo, quando você é o botão, apostar o turn sempre que ele dá check. Se mudar cinco, você não sabe qual funcionou.
3. **Espere a resposta.** Se ele começa a guardar mãos fortes no check, o seu [exploit](term:exploit) acabou. Volte à base antes de procurar o próximo.

Cuidado com amostras pequenas. Alguém que folda exatamente metade das vezes folda quatro vezes seguidas em {{ calc: miss_all(chance=0.5, tries=4) | pct(0) }} dos casos. Quatro folds seguidos são uma pista, e não uma prova.

E lembre que mudar por tédio ou por raiva também é mudar. Se você não consegue dizer o que viu, fique na base.

## Escolher e parar

O heads-up não perdoa: não há uma terceira pessoa pior que você na mesa. Se o outro joga melhor, o seu lucro esperado é negativo, e nenhum ajuste muda isso por muito tempo.

- **Entre com um motivo.** Saiba dizer que erro ele comete.
- **Pare com uma regra.** Decida antes quanto pode perder e quanto tempo vai jogar. A pior hora para decidir é no meio de uma sequência ruim.

## No Taful

A mesa ainda não joga heads-up, então não há treino direto para esta lição. O que mais se aproveita é jogar contra o maníaco: ele também chega às últimas rodadas com ranges largos, e obriga você a pagar com mãos médias.
