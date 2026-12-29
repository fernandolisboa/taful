# Treino de cálculo mental (spec §11).

calc-intro = Responda rápido: certo dentro do tempo-alvo vale Bom, dentro da metade vale Fácil. Respostas erradas ou lentas vão para a sua fila de revisão.
calc-mixed = Misto
calc-kind-outs = Outs
calc-kind-rule_of_2_and_4 = Regra do 2 e do 4
calc-kind-pot_odds = Pot odds
calc-kind-mdf = MDF
calc-kind-alpha = Alpha
calc-kind-spr = SPR
calc-kind-equity_vs_range = Equity contra range

calc-prompt-outs = Você tem { $hero } contra { $villain } em { $board }. Quantos outs você tem?
calc-prompt-rule_of_2_and_4 = { $outs } outs, { $cards ->
    [one] uma carta
   *[other] duas cartas
} por vir. Chance de acertar, em %?
calc-prompt-pot_odds = Pote { $pot } bb, o adversário aposta { $bet } bb. Equity necessária para pagar, em %?
calc-prompt-mdf = O adversário aposta { $pct }% do pote. Frequência mínima de defesa, em %?
calc-prompt-alpha = Você blefa { $pct }% do pote. Folds necessários para empatar, em %?
calc-prompt-spr = Stack efetivo { $stack } bb, pote { $pot } bb. SPR?
calc-prompt-equity_vs_range = Você tem { $hero } em { $board }. Range do adversário: { $range }. Sua equity, em %?

calc-shortcut-outs = Atalho: conte pelo tipo de projeto (flush 9, sequência aberta 8, gutshot 4, overcards 3 cada) e tire as cartas que pareiam a mesa.
calc-shortcut-rule_of_2_and_4 = Atalho: outs × 2 com uma carta por vir, outs × 4 com duas (menos um por out acima de 8).
calc-shortcut-pot_odds = Fórmula: aposta / (pote + 2 × aposta).
calc-shortcut-mdf = Fórmula: pote / (pote + aposta).
calc-shortcut-alpha = Fórmula: aposta / (pote + aposta).
calc-shortcut-spr = Fórmula: stack / pote.
calc-shortcut-equity_vs_range = Atalho: faixas por mão feita (mão forte ~85%, top pair ~65%, par fraco ~45%, projetos pela regra do 2 e do 4).

calc-start = Começar
calc-submit = Responder
calc-skip = Pular
calc-next = Próximo exercício
calc-type = Digite um número e aperte Enter. Esc pula.
calc-elapsed = { $secs } s (alvo { $target } s)
calc-result-right = Certo
calc-result-wrong = Errado
calc-result-skipped = Pulado
calc-your-answer = Sua resposta: { $value }
calc-exact = Exato: { $value }
calc-shortcut-value = O atalho dá: { $value }
calc-tolerance =
    { $unit ->
        [percent] Aceito dentro de ± { $value } p.p.
       *[other] Aceito dentro de ± { $value }
    }
calc-rating = Avaliado como { $rating }
calc-queued = Esta habilidade está na sua fila de revisão.
calc-stats = { $correct } de { $attempts } certas · média { $secs } s

rating-again = De novo
rating-hard = Difícil
rating-good = Bom
rating-easy = Fácil

## Exercise picker cards (#57)

calc-desc-mixed = Um pouco de tudo, sorteado a cada rodada.
calc-desc-outs = Quantas cartas melhoram a sua mão.
calc-desc-rule_of_2_and_4 = Outs viram equity aproximada.
calc-desc-pot_odds = Quanto de equity você precisa para pagar.
calc-desc-mdf = Com que frequência defender contra uma aposta.
calc-desc-alpha = Quantos folds um blefe precisa.
calc-desc-spr = Stack efetivo dividido pelo pote.
calc-desc-equity_vs_range = Sua equity contra um range no board.
calc-how-title = Escolha um exercício e comece

## Treinos (D29): um cartão por treino.

drills-soon = Em breve
drills-start = Treinar
drills-calc-tag = Contra o relógio
drills-calc-title = Cálculo mental
drills-calc-body = Pot odds, outs e equity contra o relógio.
drills-calc-example = pagar 50 num pote de 150?
drills-calc-pace = Média de { $secs } s, { $accuracy }% de acerto
drills-calc-none = Nenhuma resposta ainda
drills-ranges-tag = Dois modos
drills-ranges-title = Ranges de preflop
drills-ranges-body = Pinte o range de um spot ou responda mão a mão.
drills-ranges-share = { $position } abre { $pct }% das mãos
drills-ranges-modes = Pintar a grade · Mão a mão
drills-textures-tag = Flops do solver
drills-textures-title = Texturas de flop
drills-textures-body = Leia o flop, depois chute o que o solver faz.
drills-textures-example = Seco · arco-íris · vantagem do BTN
drills-textures-flops = { $count ->
    [one] { $count } flop
   *[other] { $count } flops
}
drills-textures-no-library = Precisa da biblioteca do solver
calc-back = ← Voltar aos treinos

## Range trainer, paint the grid (D29, #103).

ranges-back = ← Voltar aos treinos
ranges-spot-open = { $position } · abre { $size } bb · { $stack } bb
ranges-spot-vs = { $position } contra abertura do { $opener } ({ $size } bb) · { $stack } bb
ranges-prompt-open = Marque as mãos que você abre.
ranges-prompt-play = Pinte o que é raise e o que é call.
ranges-brush-raise = Raise (R)
ranges-brush-call = Call (C)
ranges-share-raise = raise com { $pct }
ranges-share-call = call com { $pct }
ranges-situation = Situação
ranges-situation-any = Aleatória
ranges-situation-open = Abrir o pote
ranges-situation-vs = Contra abertura
ranges-position = Sua posição
ranges-position-any = Aleatória
ranges-opener = Quem abriu
ranges-opener-any = Aleatório
ranges-yours = Seu range
ranges-painted = das mãos marcadas
ranges-hint = Clique numa mão para marcar ou desmarcar, ou arraste para pintar várias. Mistas valem as duas respostas.
ranges-hint-play = Escolha raise ou call e clique ou arraste na grade. Clicar de novo apaga. Em branco é fold.
ranges-grade = Corrigir
ranges-clear = Limpar
ranges-other = Outro spot
ranges-retry = Tentar de novo
ranges-result = Resultado
ranges-score = dos combos certos
ranges-played-open = você abriu
ranges-played-raise = você deu raise
ranges-played-call = você deu call
ranges-wrong-open = abriu, mas é fold
ranges-wrong-play = jogou, mas é fold
ranges-wrong-raise = deu raise, mas é call
ranges-wrong-call = deu call, mas é raise
ranges-missed-open = faltou abrir
ranges-missed-raise = faltou dar raise
ranges-missed-call = faltou dar call
ranges-mixed-open = mista: abrir ou não, os dois valem
ranges-mixed-raise-call = mista: raise ou call
ranges-mixed-raise-fold = mista: raise ou fold
ranges-mixed-call-fold = mista: call ou fold
ranges-chart-open = abre
ranges-chart-raise = raise
ranges-chart-call = call
ranges-reviews = { $count ->
    [one] 1 mão errada virou revisão.
   *[other] { $count } mãos erradas viraram revisão.
}
ranges-perfect = Tudo certo. Nenhuma revisão nova.
ranges-grade-failed = Não deu para salvar a correção. Tente de novo.
ranges-unavailable = Não deu para abrir o chart de preflop.
## Range trainer, hand by hand (D29, #104).

ranges-mode-paint = Pintar a grade
ranges-mode-hands = Mão a mão
ranges-hand-prompt = Qual a sua jogada com esta mão?
ranges-hand-failed = Não deu para dar a próxima mão. Tente recomeçar.
ranges-session = Sessão
ranges-session-right = { $right } de { $count } certas até agora
ranges-timer = Tempo por mão
ranges-timer-off = Sem relógio
ranges-timer-secs = { $secs } s
ranges-hands-hint = Responda pelos botões ou pelas teclas ao lado de cada um. Se o tempo acabar, a mão conta como erro.
ranges-restart = Recomeçar
ranges-again = Nova sessão
ranges-hands-grid = O chart do spot. Com × e contorno: as mãos que você errou.
ranges-hands-score = { $right } de { $count } mãos certas
ranges-hands-ev = Perda média de EV: { $amount } bb por mão
ranges-hands-timeouts = { $count ->
    [one] 1 mão sem resposta a tempo.
   *[other] { $count } mãos sem resposta a tempo.
}
ranges-hands-more = e mais { $count }
ranges-line-right = { $hand }: { $action } · { $grade }
ranges-line-miss = { $hand }: { $action } · { $grade } · melhor { $best } (−{ $loss } bb)
ranges-line-timeout = { $hand }: tempo esgotado · melhor { $best }

## Texture drills (D30)
textures-intro = Seco ou molhado: molhado é ter dois ou mais pontos somando naipes (dois naipes 1, monotone 2) e conexão (conectado 1, muito conectado 2), menos 1 se o flop for pareado. Vantagem: quem tem 8 pontos de equity a mais; perto disso, quem tem 5 pontos a mais de mãos muito fortes (as 10% melhores neste flop).
textures-no-library = Precisa da biblioteca do solver
textures-no-library-body = Este treino usa os flops resolvidos da biblioteca pós-flop, que ainda não está neste computador. Escolha a pasta dela em Configurações.
textures-deal-failed = Não deu para dar um flop agora. Tente outro spot.
textures-session = { $done ->
    [one] { $done } flop nesta sessão, { $clean } sem erro
   *[other] { $done } flops nesta sessão, { $clean } sem erro
}
textures-who = { $aggressor } fez a última aposta antes do flop; { $defender } pagou.
textures-step-read = 1. Leia o flop
textures-step-solver = 2. Chute o solver
textures-q-wet = Seco ou molhado?
textures-q-paired = Tem par na mesa?
textures-q-suits = Naipes
textures-q-connected = Conexão
textures-q-advantage = Quem tem a vantagem de range?
textures-dry = Seco
textures-wet = Molhado
textures-unpaired = Sem par
textures-paired = Pareado
textures-rainbow = Arco-íris
textures-two-tone = Dois naipes
textures-monotone = Monotone
textures-disconnected = Desconectado
textures-connected = Conectado
textures-very-connected = Muito conectado
textures-even = Equilibrado
textures-check = Conferir
textures-mark-right = Certo
textures-mark-wrong = Era: { $answer }
textures-advantage-right = Vantagem certa.
textures-advantage-wrong = Vantagem errada.
textures-advantage-numbers = { $aggressor }: { $aeq }% de equity, { $astrong }% de mãos muito fortes. { $defender }: { $deq }% e { $dstrong }%.
textures-q-bucket = Com que frequência o { $aggressor } aposta?
textures-q-bucket-after-check = Depois do check do { $defender }, com que frequência o { $aggressor } aposta?
textures-q-size = Tamanho mais usado
textures-bucket-rarely = Menos de 25%
textures-bucket-sometimes = 25 a 50%
textures-bucket-often = 50 a 75%
textures-bucket-mostly = 75% ou mais
textures-bucket-truth = { $pct }%
textures-size-pct = { $pct }% do pote
textures-size-allin = All-in
textures-size-not-graded = Aposta pouco, o tamanho não conta
textures-why-title = Por quê
textures-why-ahead = Quem está na frente aposta muito: com a vantagem de range, o { $aggressor } pode apostar com boa parte das mãos.
textures-why-even = Ranges parelhos: o { $aggressor } não pode apostar tudo, então mistura apostas e checks.
textures-why-behind = Este flop favorece o { $defender }: o { $aggressor } dá mais check e aposta menos.
textures-why-dry = Flop seco: as mãos do { $defender } quase não melhoram nas próximas cartas, então apostas pequenas bastam.
textures-why-wet = Flop molhado: as mãos mudam muito nas próximas cartas, então apostas maiores protegem e cobram dos projetos.
textures-why-exception = Neste flop o solver foge dessa regra geral: compare os números acima com o que ela previa.
textures-strategy = O solver aposta { $pct }% das vezes com o { $aggressor }.
textures-strategy-sizes = Por tamanho: { $sizes }.
textures-size-share = { $size }: { $pct }% das mãos
textures-all-right = Tudo certo.
textures-queued = Vai para as revisões ({ $rating }).
textures-next = Outro flop
