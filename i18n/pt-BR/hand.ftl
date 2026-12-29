# Full hands, hand review, drills and leaks, pt-BR (M5, spec §10.2, §13, §15.1).

## Table screen

table-mode-drill = Treino
table-subtitle-hand = Mãos completas contra bots (a referência ou o perfil escolhido), cash 6-max 100bb: pré-flop pelos charts, flop e turn pela biblioteca pós-flop, river resolvido na hora.
table-subtitle-drill = Treinando um leak: { $bucket }
table-hand-over-unsolved = A mão para aqui: o app ainda não tem a solução do flop para esta sequência de ações. O que você jogou até agora já tem nota. Siga para a próxima mão.
table-hand-over-range = A mão para aqui: pelas ações anteriores, a solução não chega a este ponto com as suas cartas. O que você jogou até agora já tem nota. Siga para a próxima mão.
table-hand-over-bot-range = A mão para aqui: { $profile } chegou aqui com cartas que a biblioteca não cobre. O que você jogou até agora já tem nota. Siga para a próxima mão.
table-river-solved = River resolvido neste computador para esta mão.
table-review-hand = Revisar a mão
table-postflop-preflop = Pré-flop

## Streets, node types and board families

street-preflop = Pré-flop
street-flop = Flop
street-turn = Turn
street-river = River
node-type-rfi = abrir o pote
node-type-vs-open = contra open
node-type-squeeze = squeeze
node-type-vs-3bet = contra 3-bet
node-type-vs-4bet = contra 4-bet
node-type-vs-allin = contra all-in
node-type-bvb = blind contra blind
node-type-unopened = check ou bet
node-type-vs-bet = contra bet
node-type-vs-raise = contra raise
texture-high-A = ás alto
texture-high-K = rei alto
texture-high-Q = dama alta
texture-high-JT = valete ou dez alto
texture-high-9- = nove alto ou menor
texture-suits-r = rainbow
texture-suits-2t = dois naipes
texture-suits-m = monotone
texture-paired-u = sem par
texture-paired-p = pareado
texture-connected-0 = desconectado
texture-connected-1 = conectado
texture-connected-2 = muito conectado

## Home: leaks

home-leak-stats = { $mistakes ->
    [1] 1 erro
   *[other] { $mistakes } erros
} em { $decisions ->
    [1] 1 decisão
   *[other] { $decisions } decisões
}, { $loss } bb perdidos
home-leak-drill = Treinar isso

## Hand review

hand-review-empty = Jogue mãos completas na mesa ou importe as suas do PokerStars e do GG: cada uma aparece aqui com a nota de cada decisão e o replay passo a passo.
hand-review-play = Jogar uma mão
hand-review-first = ⏮
hand-review-prev = Anterior
hand-review-next = Próximo
hand-review-last = ⏭
hand-review-step = Passo { $step } de { $total }
hand-review-no-decisions = Você não teve decisão nesta mão.
hand-review-unfinished = Você saiu desta mão antes do fim; as decisões que já tinham nota ficaram guardadas.
hand-review-mixed = Mesa mista: o perfil de cada bot aparece no assento dele.
hand-review-imported = Importada do { $site }. As cartas dos outros jogadores só aparecem se eles mostraram.
hand-review-mapped = Na mão você jogou { $real }; a nota usa o tamanho mais próximo que a biblioteca tem ({ $tree }).

hand-review-empty-title = Nenhuma mão ainda

## Importar mãos (D31)

hand-import-button = Importar mãos (PokerStars, GG)
hand-import-running = Importando…
hand-import-hint = Escolha arquivos de histórico de mãos do PokerStars ou do GG (cash, No Limit Hold'em): cada decisão que os charts e a biblioteca pós-flop cobrem ganha nota, e os erros vão para as suas revisões.
hand-import-report = { $imported ->
    [1] 1 mão importada
   *[other] { $imported } mãos importadas
} · { $skipped ->
    [1] 1 já estava aqui, pulada
   *[other] { $skipped } já estavam aqui, puladas
} · { $failed ->
    [1] 1 não importada
   *[other] { $failed } não importadas
}
hand-import-graded = { $graded ->
    [0] Nenhuma decisão com nota
    [1] 1 decisão com nota
   *[other] { $graded } decisões com nota
}{ $mistakes ->
    [0] , nenhum erro.
    [1] , 1 erro (agora nas suas revisões).
   *[other] , { $mistakes } erros (agora nas suas revisões).
}
hand-import-failed = Mão { $id } do { $site }: { $why }
hand-import-more = { $n ->
    [1] …e mais 1 não importada.
   *[other] …e mais { $n } não importadas.
}
hand-import-unreadable = Não foi possível ler { $file }. Veja se o arquivo ainda está lá e se outro programa não o está usando.
hand-import-error = A importação falhou, e nenhuma mão foi guardada. Veja se há espaço livre no disco e tente de novo.
import-site-pokerstars = PokerStars
import-site-gg = GG
import-why-game = outro jogo ({ $detail })
import-why-tournament = torneio (por enquanto só cash)
import-why-ante = mesa com ante
import-why-straddle = mesa com straddle
import-why-blinds = blinds fora do normal (blind morto ou faltando)
import-why-extra-money = dinheiro extra no pote (Cash Drop)
import-why-no-hero = suas cartas não estão na mão
import-why-players = menos de 2 ou mais de 9 jogadores
import-why-malformed = o texto está incompleto ou num formato que o app não conhece
import-ungraded-table-size = Sem nota daqui em diante: a mesa não tinha 6 jogadores, e as soluções são para 6-max.
import-ungraded-stacks = Sem nota daqui em diante: as fichas estavam longe de 100 bb, e as soluções são para 100 bb.
import-ungraded-off-tree = Sem nota daqui em diante: um tamanho de aposta ou linha que as soluções não têm (um limp, por exemplo).
import-ungraded-unsolved = Sem nota daqui em diante: essa linha de pré-flop ainda não tem flop resolvido.
import-ungraded-unsolved-flop = Sem nota daqui em diante: esse flop (ou turn) ainda não foi resolvido.
import-ungraded-no-library = Sem nota daqui em diante: a biblioteca pós-flop não está instalada. Escolha a pasta dela em Configurações › Dados.
import-ungraded-not-in-range = Sem nota daqui em diante: sua mão saiu dos ranges resolvidos.

## Live hand logger (D31, #107)

import-site-live = Ao vivo
hand-review-logged = Registrada por você numa mesa ao vivo. As cartas dos outros jogadores só aparecem se você anotou.
live-open = Registrar mão ao vivo
live-save-failed = A mão não foi salva. Ela continua aqui: veja se há espaço livre no disco e tente de novo.
live-saved = Mão registrada: { $graded ->
    [0] nenhuma decisão com nota
    [1] 1 decisão com nota
   *[other] { $graded } decisões com nota
}{ $mistakes ->
    [0] , nenhum erro.
    [1] , 1 erro (agora nas suas revisões).
   *[other] , { $mistakes } erros (agora nas suas revisões).
}
live-title = Registrar mão ao vivo
live-intro = Monte a mesa como estava, depois clique cada ação na ordem em que aconteceu e escolha as cartas da mesa quando elas saírem. Valores em dinheiro da mesa, como você contou as fichas.
live-players = Jogadores na mão
live-hero = Sua posição
live-blinds = Blinds
live-sb = SB
live-bb = BB
live-stacks = Fichas de cada um no começo da mão
live-seat-hero = { $position } (você)
live-in-bb = = { $bb } bb
live-hero-cards = Suas cartas
live-start = Começar
live-cancel = Cancelar
live-undo = Desfazer
live-to-act = Vez do { $position }
live-to-act-hero = Sua vez ({ $position })
live-call = Call { $amount }
live-bet = Bet
live-raise = Raise para
live-allin = All-in { $amount }
live-bet-range = Valor total na rua: mínimo { $min } ({ $min_bb } bb), máximo { $max } ({ $max_bb } bb).
live-pick-flop = Quais cartas saíram no flop?
live-pick-turn = Qual carta saiu no turn?
live-pick-river = Qual carta saiu no river?
live-pick-hint = { $n ->
    [1] Falta 1 carta.
   *[other] Faltam { $n } cartas.
}
live-over = Mão terminada
live-showdown = Se viu as cartas de quem foi até o fim, clique no jogador e escolha as duas (opcional).
live-result = Seu resultado: { $net } bb
live-result-unknown = Sem as cartas de quem foi até o fim, o resultado fica em branco; as notas das suas decisões valem do mesmo jeito.
live-save = Salvar e dar nota
live-saving = Dando nota…
live-error-players = Escolha de 2 a 9 jogadores e uma posição que exista nessa mesa.
live-error-blinds = Confira os blinds: os dois maiores que zero, e o SB não maior que o BB.
live-error-stack = Confira as fichas do { $position }.
live-error-card-taken = Essa carta já está na mão.
live-error-card-count = Escolha o número certo de cartas para essa rua.
live-error-engine = Essa ação não vale aqui.
live-error-below-minimum = Abaixo do mínimo para um bet ou raise nessa hora.
live-error-hero-cards = Escolha as suas duas cartas.
live-error-amount = Digite o valor total da aposta, por exemplo 15 ou 7,50.

# The hand list (#153).
hand-list-tally = { $hands ->
    [1] 1 mão guardada
   *[other] { $hands } mãos guardadas
} · { $mistakes } com erro · { $loss } bb de EV perdido
hand-filter-all = Todas
hand-filter-mistakes = Com erros
hand-filter-source = Origem
hand-filter-source-all = Todas
hand-filter-source-app = No app
hand-filter-source-imported = Importadas
hand-filter-source-live = Ao vivo
hand-filter-position = Posição
hand-sort = Ordenar
hand-sort-recent = Mais recentes
hand-sort-ev-loss = EV perdido
hand-col-hand = Mão
hand-col-position = Posição
hand-col-board = Mesa
hand-col-reach = Até onde foi
hand-col-source = Origem
hand-col-net = Resultado
hand-col-ev-loss = EV perdido
hand-col-worst = Pior nota
hand-col-decisions = Decisões
hand-col-when = Quando
hand-no-flop = sem flop
hand-no-grade = Sem nota
hand-list-none = Nenhuma mão com esses filtros.
hand-list-range = { $first }–{ $last } de { $total } · valores em bb
hand-list-keys = ↑ ↓ escolhem · Enter abre
hand-list-prev = ‹ Anterior
hand-list-next = Próxima ›
hand-list-page = Página { $page } de { $pages }
hand-table-real = Mesa real
hand-table-mixed = Mesa mista
hand-table-reference = Referência
hand-ending-showdown = { $street } · showdown
hand-ending-hero-folded = { $street } · você foldou
hand-ending-others-folded = { $street } · todos foldaram
hand-ending-unfinished = { $street } · saiu antes do fim
hand-ending-left-library = { $street } · fora da biblioteca
hand-list-tally-short = { $hands ->
    [1] 1 mão
   *[other] { $hands } mãos
} · { $mistakes } com erro
hand-import-short = Importar mãos
hand-filter-source-any = Qualquer origem
hand-filter-position-any = Qualquer posição

# The open hand (#153).
hand-open-count = Mão
hand-open-of = de { $total }
hand-open-back = Todas as mãos
hand-open-table = Mesa
hand-open-hero = { $position } com { $hand }
hand-open-keys = ↑ ↓ pulam de uma decisão para outra · ← → andam um passo · PgUp PgDn trocam de mão
hand-open-keys-short = ↑ ↓ pulam
hand-open-before = Avance até a sua primeira decisão para ver a nota dela.
hand-open-stage-decision = { $street } · decisão { $n } de { $total }
