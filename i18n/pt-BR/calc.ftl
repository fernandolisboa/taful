# Treino de cálculo mental (spec §11).

calc-intro = Responda rápido: certo dentro do tempo-alvo vale Bom, dentro da metade vale Fácil. Respostas erradas ou lentas vão para as suas revisões.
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
    [1] uma carta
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
calc-queued = { $kind } está nas suas revisões.

rating-again = De novo
rating-hard = Difícil
rating-good = Bom
rating-easy = Fácil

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
drills-ranges-title = Ranges de pré-flop
drills-ranges-body = Pinte o range de um spot ou responda mão a mão.
drills-ranges-share = { $position } abre { $pct }% das mãos
drills-ranges-modes = Pintar a grade · Mão a mão
drills-textures-tag = Flops do solver
drills-textures-title = Texturas de flop
drills-textures-body = Leia o flop, depois chute o que o solver faz.
drills-textures-example = Seco · rainbow · vantagem do BTN
drills-textures-flops = { $count ->
    [1] { $count } flop
   *[other] { $count } flops
}
drills-textures-no-library = Precisa da biblioteca pós-flop
calc-back = ← Voltar aos treinos

## Range trainer, paint the grid (D29, #103).

ranges-back = ← Voltar aos treinos
ranges-spot-open = { $position } · abre { $size } bb · { $stack } bb
ranges-spot-vs = { $position } contra o open do { $opener } ({ $size } bb) · { $stack } bb
ranges-prompt-open = Marque as mãos que você abre.
ranges-prompt-play = Pinte o que é raise e o que é call.
ranges-brush-raise = Raise (R)
ranges-brush-call = Call (C)
ranges-situation = Situação
ranges-situation-any = Aleatória
ranges-situation-open = Abrir o pote
ranges-situation-vs = Contra open
ranges-position = Sua posição
ranges-position-any = Aleatória
ranges-opener = Quem abriu
ranges-opener-any = Aleatório
ranges-yours = Seu range
ranges-painted = das mãos marcadas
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
    [1] 1 mão errada virou revisão.
   *[other] { $count } mãos erradas viraram revisão.
}
ranges-perfect = Tudo certo. Nenhuma revisão nova.
ranges-grade-failed = Não foi possível salvar a correção. Veja se há espaço livre no disco e tente de novo.
ranges-unavailable = Não foi possível abrir o chart de pré-flop. Feche e abra o { -product }; se continuar, instale a versão mais nova.
## Range trainer, hand by hand (D29, #104).

ranges-mode-paint = Pintar a grade
ranges-mode-hands = Mão a mão
ranges-hand-prompt = Qual a sua jogada com esta mão?
ranges-hand-failed = Não foi possível dar a próxima mão. Clique em Recomeçar.
ranges-session = Sessão
ranges-session-right = { $count ->
    [1] { $right } de 1 certa até agora
   *[other] { $right } de { $count } certas até agora
}
ranges-timer = Tempo por mão
ranges-timer-off = Sem relógio
ranges-timer-secs = { $secs } s
ranges-hands-hint = Responda pelos botões ou pelas teclas ao lado de cada um. Se o tempo acabar, a mão conta como erro.
ranges-restart = Recomeçar
ranges-again = Nova sessão
ranges-hands-grid = O chart do spot. Com × e contorno: as mãos que você errou.
ranges-hands-score = { $count ->
    [1] { $right } de 1 mão certa
   *[other] { $right } de { $count } mãos certas
}
ranges-hands-ev = Perda média de EV: { $amount } bb por mão
ranges-hands-timeouts = { $count ->
    [1] 1 mão sem resposta a tempo.
   *[other] { $count } mãos sem resposta a tempo.
}
ranges-hands-more = e mais { $count }
ranges-line-right = { $hand }: { $action } · { $grade }
ranges-line-miss = { $hand }: { $action } · { $grade } · melhor { $best } (−{ $loss } bb)
ranges-line-timeout = { $hand }: tempo esgotado · melhor { $best }

## Texture drills (D30)
textures-intro = Seco ou molhado: molhado é ter dois ou mais pontos somando naipes (dois naipes 1, monotone 2) e conexão (conectado 1, muito conectado 2), menos 1 se o flop for pareado. Vantagem: quem tem 8 pontos de equity a mais; perto disso, quem tem 5 pontos a mais de mãos muito fortes (as 10% melhores neste flop).
textures-no-library = Precisa da biblioteca pós-flop
textures-no-library-body = Este treino usa os flops da biblioteca pós-flop, que não está neste computador. Escolha a pasta dela em Configurações › Dados.
textures-deal-failed = Não foi possível dar um flop agora. Tente outro spot.
textures-who = { $aggressor } fez a última aposta antes do flop; { $defender } pagou.
textures-step-read = Leia o flop
textures-step-solver = Chute o solver
textures-q-wet = Seco ou molhado?
textures-q-paired = Tem par na mesa?
textures-q-suits = Naipes
textures-q-connected = Conexão
textures-q-advantage = Quem tem a vantagem de range?
textures-dry = Seco
textures-wet = Molhado
textures-unpaired = Sem par
textures-paired = Pareado
textures-rainbow = Rainbow
textures-two-tone = Dois naipes
textures-monotone = Monotone
textures-disconnected = Desconectado
textures-connected = Conectado
textures-very-connected = Muito conectado
textures-even = Equilibrado
textures-check = Conferir
textures-mark-right = Certo
textures-mark-wrong = Era: { $answer }
textures-q-bucket = Com que frequência o { $aggressor } aposta?
textures-q-bucket-after-check = Depois do check do { $defender }, com que frequência o { $aggressor } aposta?
textures-q-size = Tamanho mais usado
textures-bucket-rarely = Até 25%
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
textures-all-right = Tudo certo.
textures-queued = Vai para as revisões ({ $rating }).
textures-next = Outro flop

## Answer screen, exercise list and session (#154).

calc-detail-right = Dentro da margem.
calc-detail-skipped = Sem resposta.
calc-detail-off =
    { $side ->
        [below] { $unit ->
            [point] Ficou { $diff } ponto abaixo.
            [percent] Ficou { $diff } pontos abaixo.
           *[other] Ficou { $diff } abaixo.
        }
       *[above] { $unit ->
            [point] Ficou { $diff } ponto acima.
            [percent] Ficou { $diff } pontos acima.
           *[other] Ficou { $diff } acima.
        }
    }
calc-worth = Vale
calc-time = Seu tempo
calc-secs = { $secs } s
calc-time-target = · alvo { $secs } s
calc-tile-given = Sua resposta
calc-tile-exact = Valor exato
calc-tile-shortcut = Pelo atalho
calc-accepted = Aceito de { $from } a { $to }
calc-accepted-exact = Só o valor exato é aceito
calc-pin-you = você { $value }
calc-pin-exact = exato { $value }
calc-work-title = Como chegar
calc-work-pot_odds = aposta ÷ (pote + 2 × aposta) = { $bet } ÷ ({ $pot } + { $twice })
calc-work-mdf = pote ÷ (pote + aposta) = 100 ÷ (100 + { $bet })
calc-work-alpha = aposta ÷ (pote + aposta) = { $bet } ÷ (100 + { $bet })
calc-work-spr = stack ÷ pote = { $stack } ÷ { $pot }
calc-work-rule-one = outs × 2 = { $outs } × 2
calc-work-rule-two = outs × 4 = { $outs } × 4
calc-work-rule-two-many = outs × 4 − (outs − 8) = { $outs } × 4 − { $extra }
calc-list-title = Exercício
calc-list-right = Certas
calc-short-mixed = Um pouco de tudo
calc-short-outs = Cartas que melhoram a mão
calc-short-rule_of_2_and_4 = Outs viram equity
calc-short-pot_odds = Equity para pagar
calc-short-mdf = Quanto defender
calc-short-alpha = Folds que o blefe precisa
calc-short-spr = Stack dividido pelo pote
calc-short-equity_vs_range = Sua mão contra um range
calc-number = exercício { $n }
calc-session = Sessão
calc-session-so-far = até agora
calc-session-of = { $count ->
    [1] de { $count } certa
   *[other] de { $count } certas
}
calc-session-empty = Nenhuma resposta ainda nesta sessão.
calc-session-mean = Tempo médio
calc-session-target = Alvo
calc-session-queued = Nas revisões
calc-yes = sim
calc-no = não
calc-rule-title = Como a nota sai
calc-rule-within = certo em até { $secs } s
calc-rule-slow = certo, mas acima de { $secs } s. Volta nas revisões.
calc-rule-again = errado ou pulado. Volta nas revisões.

## Three cards: reading, solver, rules (#154).

textures-score = { $right } de { $of } certas
textures-locked = Confira a leitura do flop para liberar esta etapa.
textures-q-advantage-short = Vantagem
textures-bars-side = Por que a vantagem é do { $side }
textures-bars-even = Por que está equilibrado
textures-bar-equity = Equity · { $side }
textures-bar-strong = Mãos fortes · { $side }
textures-strategy-title = O que o solver faz
textures-strategy-check = Check
textures-cola = Cola
textures-cola-rules = as regras
textures-cola-wet = Molhado é somar { $points } pontos ou mais
textures-cola-paired = Flop pareado
textures-cola-this = Este flop: { $sum } = { $points }. { $verdict }.
textures-cola-this-none = Este flop: nada soma. Seco.
textures-cola-advantage = Vantagem de range
textures-cola-equity = Equity a mais
textures-cola-strong = ou mãos fortes a mais
textures-cola-points = { $n } pontos
textures-cola-strong-note = Mãos fortes são as { $pct }% melhores neste flop. Menos que isso, é equilibrado.
textures-cola-session = Sessão
textures-cola-done = Flops feitos
textures-cola-clean = Sem nenhum erro

## Paint mode side card (#154).

ranges-brush-name-raise = Raise
ranges-brush-name-call = Call
ranges-how = Como pintar
ranges-key-click = clique
ranges-key-drag = arraste
ranges-how-click = marca ou apaga uma mão
ranges-how-drag = pinta várias de uma vez
ranges-how-raise = pincel de raise
ranges-how-call = pincel de call
ranges-how-blank = Em branco é fold.
ranges-how-mixed = Mãos mistas valem as duas respostas.
ranges-seats-vs = { $opener } abriu { $size } bb, você está no { $position }
ranges-seats-open = Ninguém entrou, você está no { $position }
ranges-before = Este spot antes
ranges-before-none = Primeira vez neste spot.
ranges-before-today = Hoje
ranges-before-yesterday = Ontem
ranges-before-days = { $count ->
    [1] Há 1 dia
   *[other] Há { $count } dias
}
ranges-before-score = { $pct }% dos combos
ranges-before-mistakes = { $count ->
    [0] sem erros
    [1] { $count } mão errada
   *[other] { $count } mãos erradas
}
ranges-before-queued = { $count ->
    [1] { $count } mão deste spot está nas revisões.
   *[other] { $count } mãos deste spot estão nas revisões.
}

## Start card (#175).

calc-about-mixed = Cada pergunta sorteia uma das contas da lista, de outs a equity contra range.
calc-about-outs = Você vê as duas mãos e a mesa. Conte as cartas que colocam você na frente.
calc-about-rule_of_2_and_4 = Você recebe o número de outs e quantas cartas faltam. Estime a sua equity, em %.
calc-about-pot_odds = O adversário aposta. Diga de quanta equity você precisa para pagar, em %.
calc-about-mdf = O adversário aposta. Diga com que frequência você precisa defender para o blefe dele não dar lucro, em %.
calc-about-alpha = Você blefa. Diga com que frequência o adversário precisa dar fold para você empatar, em %.
calc-about-spr = Você recebe o stack efetivo e o pote. Diga quantos potes cabem no stack.
calc-about-equity_vs_range = Você vê a sua mão, a mesa e o range do adversário. Estime a sua equity, em %.
calc-start-example = Exemplo
calc-start-target = Tempo-alvo
calc-start-target-half = Certo em até { $secs } s vale Fácil
calc-start-target-range = { $from } a { $to } s
calc-start-target-varies = Depende da conta sorteada
calc-start-last = Último resultado
calc-start-last-note = { $kind }, em { $secs } s
calc-start-last-none = Nenhuma resposta ainda
calc-start-how = O relógio só começa com a primeira pergunta. Digite um número e aperte Enter; Esc pula.
