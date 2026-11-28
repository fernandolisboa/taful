# Full hands, hand review, drills and leaks, pt-BR (M5, spec §10.2, §13, §15.1).

## Table screen

table-mode-drill = Drill
table-subtitle-hand = Mãos completas contra bots (a referência ou o perfil escolhido), cash 6-max 100bb: preflop pelos charts, flop e turn pela biblioteca resolvida, river resolvido na hora.
table-subtitle-drill = Treinando um vazamento: { $bucket }
table-hand-over-unsolved = Esta linha de preflop ainda não tem flop resolvido, então a mão termina aqui: { $line }
table-hand-over-range = Sua mão saiu dos ranges resolvidos antes nesta linha, então a mão termina aqui: { $line }
table-hand-over-bot-range = { $profile } tem uma mão que a biblioteca resolvida não cobre (joga mais solto que a referência), então a mão termina aqui: { $line }
table-river-solved = River resolvido neste computador para esta mão.
table-review-hand = Revisar a mão
table-postflop-preflop = Preflop

## Streets, node types and board families

street-preflop = Preflop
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

home-leak-stats = { $mistakes } erros em { $decisions } decisões, { $loss } bb perdidos
home-leak-drill = Treinar isso

## Review session

review-from-spot = Spot de um erro anterior: { $spot }

## Hand review

hand-review-empty = Jogue mãos completas na mesa ou importe as suas do PokerStars e do GG: cada uma aparece aqui com a nota de cada decisão e o replay passo a passo.
hand-review-play = Jogar uma mão
hand-review-first = ⏮
hand-review-prev = ◀
hand-review-next = ▶
hand-review-last = ⏭
hand-review-step = Passo { $step } de { $total }
hand-review-summary = { $hand } · resultado { $net } bb · EV perdido { $loss } bb
hand-review-no-decisions = Você não teve decisão nesta mão.
hand-review-recent = Mãos recentes
hand-review-table = Mesa: { $profile } em todos os assentos dos bots
hand-review-mixed = Mesa mista: o perfil de cada bot aparece no assento dele.
hand-review-imported = Importada do { $site }. As cartas dos outros jogadores só aparecem se eles mostraram.
hand-review-mapped = Na mão você jogou { $real }; a nota usa o tamanho mais próximo que a biblioteca tem ({ $tree }).

hand-review-empty-title = Nenhuma mão ainda

## Importar mãos (D31)

hand-import-button = Importar mãos (PokerStars, GG)
hand-import-running = Importando…
hand-import-hint = Escolha arquivos de histórico de mãos do PokerStars ou do GG (cash, No Limit Hold'em): cada decisão que a biblioteca cobre ganha nota, e os erros vão para as suas revisões.
hand-import-report = { $imported } mãos importadas · { $skipped } já estavam aqui, puladas · { $failed } não importadas
hand-import-graded = { $graded } decisões com nota, { $mistakes } delas erros (agora nas suas revisões).
hand-import-failed = Mão { $id } do { $site }: { $why }
hand-import-more = …e mais { $n } não importadas.
hand-import-unreadable = Não deu para ler { $file }: { $error }
hand-import-error = A importação não começou: { $error }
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
import-why-malformed = texto que o importador não conseguiu seguir ({ $detail })
import-ungraded-table-size = Sem nota daqui em diante: a mesa não tinha 6 jogadores, e a biblioteca é de 6-max.
import-ungraded-stacks = Sem nota daqui em diante: as fichas estavam longe de 100 bb, e a biblioteca é de 100 bb.
import-ungraded-off-tree = Sem nota daqui em diante: um tamanho de aposta ou linha que a biblioteca não tem (um limp, por exemplo).
import-ungraded-unsolved = Sem nota daqui em diante: essa linha de preflop ainda não tem flop resolvido.
import-ungraded-unsolved-flop = Sem nota daqui em diante: esse flop (ou turn) ainda não foi resolvido.
import-ungraded-no-library = Sem nota daqui em diante: a biblioteca de pós-flop não está instalada.
import-ungraded-not-in-range = Sem nota daqui em diante: sua mão saiu dos ranges resolvidos.
