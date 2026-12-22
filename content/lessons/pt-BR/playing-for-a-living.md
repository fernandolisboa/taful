+++
id = "playing-for-a-living"
version = 1
title = "Viver de poker: bankroll e escolha de jogos"
prerequisites = ["variance-downswings", "rake-101", "mental-game"]
tags = ["mental-game", "math"]
glossary = ["bankroll", "buy-in", "risk-of-ruin", "win-rate", "standard-deviation", "variance", "downswing", "rake"]
unlock = { quiz = "playing-for-a-living-quiz" }
minutes = 12
+++

# Viver de poker: bankroll e escolha de jogos

**Nada aqui garante resultado.** Muita gente tenta viver de poker e não consegue, e quem ganhou até ontem pode deixar de ganhar: os jogos mudam, os adversários melhoram, a [variância](term:variance) demora anos para se acertar. Esta lição mostra as contas para você decidir com os olhos abertos. Ela não é um conselho para largar o emprego.

## O jogador do exemplo

Vamos usar os mesmos números de exemplo da lição de variância: 5 bb/100, com [desvio padrão](term:standard-deviation) de 90 bb/100. Ele joga $1/$2, 40 mil mãos por mês. Um [buy-in](term:buy-in) são 100 bb, ou $200.

O ganho esperado é de {{ calc: mul(a=5, b=400) | bb(0) }} por mês, ou ${{ calc: mul(a=2000, b=2) | int }}. A oscilação de um mês é de {{ calc: swing(sd=90, hands=40000) | bb(0) }}, quase do mesmo tamanho. Mesmo ganhando bem, ele fecha {{ calc: loss_chance(winrate=5, sd=90, hands=40000) | pct(0) }} dos meses no prejuízo.

## O salário sai do win rate

Agora ele paga as contas com o poker: $2.400 por mês, ou {{ calc: div(a=2400, b=2) | bb(0) }}. Dividindo por 40 mil mãos, são {{ calc: div(a=1200, b=400) | bb(0) }} a cada 100. Do win rate de 5, sobram {{ calc: add(a=5, b=-3) | bb(0) }} para o [bankroll](term:bankroll) crescer.

Para o bankroll, é como se ele ganhasse só 2 bb/100, com a mesma oscilação de antes:

- **o mês não paga as contas** {{ calc: loss_chance(winrate=2, sd=90, hands=40000) | pct(0) }} das vezes;
- **o ano inteiro não paga as contas** {{ calc: loss_chance(winrate=2, sd=90, hands=480000) | pct(0) }} das vezes.

## Risco de ruína

O [risco de ruína](term:risk-of-ruin) é a chance de o bankroll acabar um dia, se você nunca mudar de limite. Com 40 buy-ins, que são {{ calc: mul(a=40, b=100) | bb(0) }}:

- **sem tirar dinheiro:** {{ calc: downswing_chance(winrate=5, sd=90, depth=4000) | pct(0) }};
- **tirando $2.400 por mês:** {{ calc: downswing_chance(winrate=2, sd=90, depth=4000) | pct(0) }}.

É o mesmo jogador, com o mesmo jogo. O que mudou foi o aluguel.

Fazendo a conta inversa: que bankroll mantém esse risco em 5%?

- **sem tirar dinheiro:** {{ calc: bankroll_needed(winrate=5, sd=90, risk=0.05) | bb(0) }}, ou {{ calc: bankroll_needed(winrate=0.05, sd=0.9, risk=0.05) | int }} buy-ins;
- **tirando:** {{ calc: bankroll_needed(winrate=2, sd=90, risk=0.05) | bb(0) }}, ou {{ calc: bankroll_needed(winrate=0.02, sd=0.9, risk=0.05) | int }} buy-ins.

Por isso o conselho de 30 a 50 buy-ins, bom para quem tem outra renda, é pouco para quem vive disso.

## A conta é otimista

- **Você não conhece o seu win rate.** Depois de 100 mil mãos, a oscilação é de {{ calc: swing(sd=0.09, hands=100000) | bb(1) }} para cada 100 mãos. Quem vê 5 bb/100 no gráfico pode muito bem ganhar pouco mais de 2, e então não paga as contas de 3.
- **Se o win rate só cobre as contas, a ruína é certa.** Com sobra zero, o risco é de {{ calc: downswing_chance(winrate=0, sd=90, depth=4000) | pct(0) }}: é só questão de tempo.
- **O jogo piora sob pressão.** Quem precisa ganhar este mês joga com medo, e a conta supõe que você joga sempre igual.
- **Há custos fora da mesa:** impostos, plano de saúde, previdência, férias em que você não joga. Confira as regras de onde você mora e ponha tudo na despesa.

Do outro lado, há uma coisa que ela não conta a seu favor: descer de limite. É uma boa defesa, com uma condição que você vai ver adiante.

## Separe o dinheiro em dois

1. **A reserva de vida.** Seis meses de despesas é um ponto de partida comum. No exemplo, ${{ calc: mul(a=2400, b=6) | int }}. Ela não vai para a mesa, nunca.
2. **O bankroll.** Só serve para jogar.

Com a reserva separada, um mês ruim não obriga você a tirar do bankroll no pior momento, nem a jogar mais alto para compensar.

Pague a si mesmo um valor fixo, abaixo do que você espera ganhar. Nos meses bons, a sobra fica no bankroll; ela é o que paga os ruins.

## Subir e descer

Escreva as duas regras antes de precisar delas:

- **Descer:** "com menos de 50 buy-ins do meu limite, desço." Sem exceção e sem esperar a próxima sessão. Descer de $1/$2 para $0,50/$1 transforma 50 buy-ins em {{ calc: mul(a=50, b=2) | int }}. **Mas as contas não descem com você:** em $0,50/$1, os $2.400 são {{ calc: div(a=2400, b=400) | bb(0) }} a cada 100 mãos, mais do que os 5 do exemplo. Enquanto estiver embaixo, tire menos do bankroll: viva da reserva ou de outra renda.
- **Subir:** "com 70 buy-ins do limite de cima, tento com 5 deles. Se perder os 5, volto." Uma tentativa assim custa pouco e não vira orgulho ferido.

Os números são exemplos. O que não pode faltar é o número.

## Escolher o jogo

O seu win rate não é uma qualidade sua. É a diferença entre você e **aquela** mesa. Veja o mesmo jogador em dois limites, a cada 100 mãos. As contas dele continuam custando ${{ calc: mul(a=3, b=2) | int }} a cada 100 mãos, e o bankroll é o que segura o risco de ruína em 5%:

- **$1/$2, ganhando 5 bb/100:** ${{ calc: mul(a=5, b=2) | int }}, sobram ${{ calc: add(a=10, b=-6) | int }}, e o bankroll precisa ser de ${{ calc: bankroll_needed(winrate=4, sd=180, risk=0.05) | int }};
- **$2/$4, contra adversários melhores, ganhando 2 bb/100:** ${{ calc: mul(a=2, b=4) | int }}, sobram ${{ calc: add(a=8, b=-6) | int }}, e o bankroll precisa ser de ${{ calc: bankroll_needed(winrate=2, sd=360, risk=0.05) | int }}.

Ao subir, ele ganha menos e precisa de um bankroll {{ calc: div(a=97060, b=12133) | int }} vezes maior. **O melhor jogo é o que rende mais por hora com um risco que você aguenta,** e muitas vezes não é o mais alto.

Como escolher:

- **Procure quem joga por diversão.** Muitos limps, potes grandes com várias pessoas, showdowns estranhos.
- **Sente-se à esquerda dele,** para agir depois. Ter um jogador agressivo à sua direita também ajuda: você vê o raise antes de decidir.
- **Pergunte quem está perdendo dinheiro nesta mesa.** Se a resposta demora, pode ser você. Saia.
- **Saia quando o motivo sair.** Se o jogador fraco foi embora e sobraram cinco regulares, a mesa é outra.
- **Conte o [rake](term:rake).** Compare as salas pela taxa, pelo teto e pelo que devolvem. Numa vantagem pequena, isso decide se você ganha.

Escolher a mesa vale mais do que quase qualquer ajuste fino no river, e não exige jogar melhor.

## Antes de tentar

Tudo isto deveria ser verdade ao mesmo tempo:

- você tem **registro** de um win rate positivo por muitas mãos, já descontado o rake;
- ele continua pagando as contas se for **bem menor** do que parece;
- a reserva de vida e o bankroll estão completos e **separados**;
- você já passou por um [downswing](term:downswing) grande sem estragar o seu jogo;
- existe um plano de volta, com data: "se em 12 meses eu não tiver X, procuro emprego".

Se falta algum, jogue em meio período. Você aprende o mesmo, com o aluguel pago.

E nunca jogue com dinheiro das contas, emprestado ou para recuperar uma perda. Se isso já acontece, pare e procure ajuda: grupos como os Jogadores Anônimos existem para isso.
