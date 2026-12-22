+++
id = "reading-the-solver"
version = 1
title = "Como ler o solver"
prerequisites = ["gto-vs-exploit", "study-loop", "planning-three-streets"]
tags = ["strategy"]
glossary = ["solver", "mixed-strategy", "gto", "ev", "range", "rake", "exploit"]
unlock = { quiz = "reading-the-solver-quiz" }
minutes = 10
+++

# Como ler o solver

As notas do Taful vêm de um [solver](term:solver). Ler bem o que ele mostra vale mais do que decorar o que ele faz: a mesa nunca repete exatamente o spot que você estudou.

## O que ele calcula

O solver põe duas estratégias para jogar uma contra a outra e ajusta as duas, muitas vezes seguidas, até nenhuma ganhar quase nada mudando sozinha. O resultado é uma aproximação do [equilíbrio](term:gto), não uma opinião. Mas é o equilíbrio de um jogo simplificado, e você precisa saber qual:

- **6-max, 100 bb**, com dois jogadores depois do flop.
- **Ranges de pré-flop fixos**, os dos charts do Taful. Se o seu adversário paga com o dobro das mãos, a resposta certa muda.
- **Poucos tamanhos de aposta.** O solver escolhe o melhor entre os que recebeu, não o melhor possível.
- **Sem [rake](term:rake).** A biblioteca do Taful foi resolvida sem a taxa da casa. Numa mesa com rake, todo pote que você ganha vem menor, então os calls que aqui ficam no zero a zero passam a perder um pouco. Na dúvida entre call e fold num spot apertado, o rake empurra para o fold.

## A ordem da leitura

1. **O range primeiro.** A coluna **Range** diz o que o [range](term:range) inteiro faz: aposta muito ou pouco? Grande ou pequeno? Essa é a parte que você leva para outros flops.
2. **A sua mão depois.** A coluna **Sua mão** diz onde ela entra nesse plano.
3. **O EV de cada ação.** A diferença entre os EVs diz quanto custa errar. Muitas decisões que parecem difíceis custam quase nada.
4. **O porquê.** Que mãos piores pagam? Que mãos melhores foldam? Se você não sabe responder, ainda não aprendeu o spot.

## EV positivo não quer dizer jogada boa

Nos spots depois do flop, o [EV](term:ev) na tela é contado a partir desta decisão, e o fold vale zero. O que já está no pote conta como prêmio. Por isso uma mão pode mostrar EV alto em todas as ações, até na pior delas. Nunca leia um EV sozinho: compare com o da melhor ação.

O small blind, num pote de 3-bet, apostou pequeno em A-6-3 e foi pago. O turn é um nove. Responda, depois olhe a coluna de EV de cima a baixo.

```spot
config: btn-sb-3bp
flop: Ac 6d 3h
turn: 9s
line: SB:b500,BTN:c /
hero: SB As Jh
note: Todas as ações mostram EV positivo, até o all-in. Isso só quer dizer que a sua mão é boa e que já existe um pote grande. O all-in continua sendo a pior escolha, porque joga fora vários big blinds em relação ao check. É essa diferença que a nota mede.
```

## Quando ele mistura

Muitas vezes o solver divide a mesma mão entre duas ações. É uma [estratégia mista](term:mixed-strategy), e ela só existe porque as duas valem quase o mesmo. Se uma fosse claramente melhor, ele usaria só essa.

O small blind com ases em Q-7-2, primeiro a agir no flop.

```spot
config: btn-sb-3bp
flop: Qc 7d 2h
hero: SB As Ah
note: Olhe os EVs das duas primeiras apostas: quase iguais. A pequena é paga por mais mãos, a de meio pote ganha mais de cada uma, e as duas coisas se compensam. O que o range diz é mais útil: aqui o small blind aposta com quase tudo, e quase nunca o pote inteiro.
```

Num spot assim, nenhuma das duas é erro contra a referência, e a frequência exata não é o que você precisa decorar. Escolha uma regra simples e gaste a atenção nos spots em que o EV cai de verdade.

## Erros comuns de leitura

- **Copiar uma mão sem ver o range.** "O solver aposta com este par" pode ser verdade só porque o resto do range faz essa aposta funcionar.
- **Levar a sério uma linha rara.** Depois de uma ação que quase ninguém faz, a estratégia tem pouco cálculo por trás. Desconfie de conclusões tiradas dali.
- **Tratar a frequência como nota.** Uma ação rara pode custar quase nada, e o Taful dá a nota olhando também o EV.
- **Esperar que o adversário jogue assim.** O equilíbrio é a base. Contra um erro claro, o [exploit](term:exploit) ganha mais.

## Como estudar um spot

Decida antes de olhar, e diga o motivo. Depois compare. Então mude **uma coisa só**: outra mão no mesmo flop, outro turn, outro tamanho. O que mudou na resposta é a lição. Dez spots estudados assim valem mais que cem respostas decoradas.
