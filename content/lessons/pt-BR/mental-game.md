+++
id = "mental-game"
version = 1
title = "Jogo mental de alto nível"
prerequisites = ["variance-downswings", "study-routine"]
tags = ["mental-game"]
glossary = ["a-game", "tilt", "tilt-profile", "variance", "ev", "win-rate", "leak"]
unlock = { quiz = "mental-game-quiz" }
minutes = 10
+++

# Jogo mental de alto nível

Você já sabe o que é [tilt](term:tilt) e quanto a [variância](term:variance) balança. Neste nível, a pergunta muda. Não é mais "quão bem eu jogo?", e sim **"quanto do tempo eu jogo tão bem quanto sei?"**

As duas ferramentas desta lição, a análise do A ao C e o perfil de tilt, foram popularizadas pelo treinador Jared Tendler no livro *The Mental Game of Poker*.

## Os seus três jogos

- **[A-game](term:a-game):** você pensa no range do adversário, considera mais de uma opção e percebe o que mudou na mesa.
- **B-game:** você joga bem, no automático. Acerta o comum e deixa passar o incomum.
- **C-game:** você comete erros que já sabe que são erros.

Esse último ponto é o que importa. O erro do C-game não se corrige com mais teoria, porque a teoria você já tem. Ele se corrige percebendo cedo, ou parando.

## Quanto custa o C-game

Suponha um jogador com estes números de exemplo:

- **60% das mãos no A-game,** a 8 bb/100: contribui com {{ calc: mul(a=0.6, b=8) | bb(1) }} a cada 100 mãos;
- **30% no B-game,** a 4 bb/100: {{ calc: mul(a=0.3, b=4) | bb(1) }};
- **10% no C-game,** a -20 bb/100: {{ calc: mul(a=0.1, b=-20) | bb(1) }}.

O [win rate](term:win-rate) dele é de {{ calc: add(a=6, b=-2) | bb(1) }} por 100 mãos. O que rende mais?

- **Melhorar o A-game em 1 bb/100,** com meses de estudo: sobe para {{ calc: add(a=4, b=0.6) | bb(1) }}.
- **Trocar o C-game por B-game:** sobe para {{ calc: add(a=6, b=0.4) | bb(1) }}.

**Levantar o seu pior jogo costuma render mais do que melhorar o seu melhor.** E nem sempre exige jogar melhor: se nas horas de C-game ele simplesmente não jogasse, as mãos que sobram renderiam {{ calc: div(a=6, b=0.9) | bb(1) }} a cada 100. Com 10% menos mãos, o total ainda seria de {{ calc: mul(a=0.9, b=6.6667) | bb(0) }}, contra os {{ calc: add(a=6, b=-2) | bb(0) }} de antes.

## Escreva a sua escala

Pegue uma folha e faça três colunas: A, B e C. Em cada uma, anote:

- **como você pensa:** "comparo duas opções" ou "aperto o botão antes de pensar";
- **o que você sente:** calma, pressa, irritação, tédio;
- **os erros que aparecem:** no C, seja específico. "Pago o river para ver" serve. "Jogo mal" não serve.

O Taful ajuda na última linha. Depois de uma sessão que terminou mal, abra Revisão de mãos (no Cockpit, "Mãos") e veja os erros que receberam nota. Os que você reconhece na hora, sem ler a explicação, são do C-game. Os que você precisa estudar são [leaks](term:leak) de conhecimento, e o remédio deles é outro.

## O seu perfil de tilt

Tilt não é uma coisa só. O seu [perfil de tilt](term:tilt-profile) é a lista do que tira você do sério, do primeiro sinal e do que você faz em seguida. Os tipos mais comuns:

- **Injustiça:** "só comigo". Vem de bad beats. *Resposta:* se ele pagou com a mão pior, era isso que você queria. O lucro vem desse call.
- **Recuperar o prejuízo:** a vontade de sair no zero. *Resposta:* a próxima mão não sabe quanto você perdeu. As sessões são uma só, longa.
- **Erro próprio:** raiva por ter jogado mal. *Resposta:* marque a mão, estude depois. Errar faz parte de estar aprendendo.
- **Vingança:** você quer ganhar **daquele** jogador. *Resposta:* o dinheiro de qualquer um vale igual.
- **Merecimento:** "eu jogo melhor do que esses caras". *Resposta:* jogar melhor dá uma vantagem pequena por mão, não um direito.
- **Euforia:** ganhou muito e afrouxou. É tilt também, e o mais difícil de notar, porque é gostoso.

Para cada tipo que for seu, escreva uma linha com quatro partes: **gatilho, primeiro sinal, o que eu faço de errado, a minha frase.** Por exemplo:

*Perco um pote grande no river / respiro curto e olho o saldo / abro mãos demais nas próximas voltas / "ele pagou mal, é isso que eu quero".*

## Interrompa cedo

A emoção sobe aos poucos, e com ela alta fica difícil pensar. Por isso a frase só funciona no **primeiro sinal**. Quando você já está pagando para ver, ela chegou tarde. A sequência:

1. **Perceba** o sinal que você anotou.
2. **Respire** fundo uma vez, soltando o ar devagar.
3. **Diga a frase.**
4. **Volte ao processo:** posição, range dele, as minhas opções. Em voz baixa, se ajudar.

Se o sinal voltar duas ou três vezes na mesma sessão, pare. Isso não é fracasso, é a leitura correta de que o resto da sessão seria C-game.

**Sobre o limite de perdas:** parar depois de perder alguns buy-ins não muda o [EV](term:ev) de quem continua jogando bem. As cartas não têm memória. Ele serve porque quase ninguém continua jogando bem depois de perder alguns buy-ins. Defina o seu pelo ponto em que o **seu** jogo costuma cair.

## Antes, durante e depois

- **Antes:** dormiu, comeu, está com a cabeça livre? Se não, jogue menos ou não jogue. Leia a sua escala e as suas frases. Escolha um só foco para a sessão.
- **Durante:** a cada hora, dê uma letra ao seu jogo: A, B ou C. Demora dois segundos e interrompe o automático. Esconda o saldo, se o site permitir.
- **Depois:** anote a letra que predominou, o gatilho que apareceu e o que você fez com ele. Duas linhas bastam.

Depois de um mês, essas notas mostram padrões: a hora em que o jogo cai, o adversário que incomoda, o número de mesas em que tudo vira B. Corte primeiro o que der para cortar com uma regra simples, como não jogar depois da meia-noite.

## Foco também se treina

- **Menos mesas.** Se você não sabe dizer o que o último adversário mostrou, são mesas demais.
- **Sem outra tela.** O celular leva embora justamente a parte do A-game que percebe mudanças.
- **Pausas marcadas,** de cinco minutos por hora, antes de sentir que precisa.

## O limite desta lição

Jogo mental não é aguentar tudo calado. Se o poker está tirando o seu sono, se você joga para fugir de outra coisa, esconde quanto perde ou não consegue parar quando decide parar, isso já não é tilt. Pare de jogar e fale com alguém de confiança ou com um profissional de saúde.
