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
ranges-prompt-play = Marque as mãos que você joga (paga ou aumenta).
ranges-yours = Seu range
ranges-painted = das mãos marcadas
ranges-hint = Clique numa mão para marcar ou desmarcar, ou arraste para pintar várias. Mistas valem as duas respostas.
ranges-grade = Corrigir
ranges-clear = Limpar
ranges-other = Outro spot
ranges-retry = Tentar de novo
ranges-result = Resultado
ranges-score = dos combos certos (mistas valem as duas)
ranges-played-open = você abriu
ranges-played-play = você jogou
ranges-wrong-open = abriu, mas é fold
ranges-wrong-play = jogou, mas é fold
ranges-missed-open = faltou abrir
ranges-missed-play = faltou jogar
ranges-mixed-open = mista: o solver às vezes abre
ranges-mixed-play = mista: o solver às vezes joga
ranges-reviews = { $count ->
    [one] 1 mão errada virou revisão.
   *[other] { $count } mãos erradas viraram revisão.
}
ranges-perfect = Tudo certo. Nenhuma revisão nova.
ranges-grade-failed = Não deu para salvar a correção. Tente de novo.
ranges-unavailable = Não deu para abrir o chart de preflop.
