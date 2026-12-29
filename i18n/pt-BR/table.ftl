# Tela da mesa (spec §10, §15.1): modo spot e mãos completas no preflop (M3).

table-subtitle = Pré-flop, cash 6-max 100bb. Cada decisão é avaliada pela perda de EV contra os charts de referência.
table-mode-spot = Modo spot
table-mode-hand = Mão completa
table-mode-postflop = Pós-flop
table-spot-kind-rfi = Abrir o pote
table-spot-kind-vs-open = Contra open
table-spot-kind-squeeze = Squeeze
table-spot-kind-vs-3bet = Contra 3-bet
table-spot-kind-vs-4bet = Contra 4-bet
table-spot-kind-vs-allin = Contra all-in
table-spot-kind-bvb = Blind contra blind
table-pot = Pote { $amount } bb
table-stack = { $amount } bb
table-spot-prompt = Sua vez. Escolha uma ação abaixo.
table-no-spot = Nenhum spot disponível.
table-chart-error = Não foi possível abrir os charts de pré-flop. Feche e abra o { -product }; se continuar, instale a versão mais nova.

## Ações (os botões mostram exatamente os tamanhos da árvore, D4)

table-action-fold = Fold
table-action-check = Check
table-action-call = Call { $amount }
table-action-raise = Raise para { $amount }
table-action-bet = Bet { $amount }
table-action-allin = All-in { $amount }
table-log-call = Call
table-log-allin = All-in

## Avaliação (spec §8)

table-grade-best = Melhor
table-grade-correct = Correta
table-grade-inaccuracy = Imprecisão
table-grade-mistake = Erro
table-grade-blunder = Erro grave
table-ev-loss = Perda de EV: { $amount } bb
table-decision-context = { $position } com { $hand }
table-col-action = Ação
table-col-hand-freq = Sua mão
table-col-ev = EV (bb)
table-col-range-freq = Range
table-next-spot = Próximo spot

## Mão completa

table-decisions = Suas decisões
table-new-hand = Nova mão
table-hand-over-settled = Fim da mão. Seu resultado: { $amount } bb.
table-hand-over-only-fold = Neste ponto a única jogada da estratégia é foldar, então você foldou sem pergunta. Seu resultado: { $amount } bb.
table-hand-over-flop = O pré-flop acabou. Para jogar o pós-flop, escolha a pasta da biblioteca pós-flop em Configurações › Dados.
table-hand-over-left = A mão para aqui: esta sequência de ações não está na solução. O que você jogou até agora já tem nota. Siga para a próxima mão.
table-hand-ev-loss = EV perdido nesta mão: { $amount } bb

## Postflop spot mode (M4, spec §7)

table-subtitle-postflop = Pós-flop, cash 6-max 100bb. Decisões no flop e no turn, avaliadas contra a biblioteca pós-flop.
table-postflop-any = Todos os spots
table-postflop-btn-bb-srp = BTN contra BB
table-postflop-co-bb-srp = CO contra BB
table-postflop-sb-bb-srp = SB contra BB
table-postflop-btn-sb-3bp = BTN contra SB, 3-bet
table-postflop-co-btn-3bp = CO contra BTN, 3-bet
table-postflop-missing = A biblioteca pós-flop não está em { $dir }. Escolha a pasta dela em Configurações › Dados.
table-postflop-error = Não foi possível ler a biblioteca pós-flop. Confira a pasta dela em Configurações › Dados.
table-busy-dealing = Distribuindo…
table-busy-acting = Os outros jogadores estão agindo…

## Modo de edição de layout (#22)

layout-edit-start = Editar layout
layout-edit-title = Editando o layout
layout-edit-hint = Arraste um painel pelo cabeçalho; ele se encaixa na grade ao soltar (segure Alt para posicionar livremente). Arraste o canto para redimensionar.
layout-edit-keys = As setas movem o painel; Shift com uma seta muda o tamanho. Tab vai para o próximo.
layout-edit-save = Salvar como cópia
layout-edit-cancel = Cancelar
layout-edit-refused-overlap = Não cabe aí: cobriria o painel { $panel }.
layout-edit-refused-grid = Não cabe aí: os painéis ficam dentro da grade.
layout-edit-refused-empty = Um painel não pode ficar vazio.
layout-edit-refused-small = O painel { $panel } está pequeno demais: aumente-o antes de salvar.
layout-edit-refused-invalid = Essa mudança quebraria o layout.
layout-edit-save-failed = Não foi possível salvar o layout. Suas alterações continuam aqui. Veja se há espaço livre no disco e tente de novo.
layout-panel-controls = Controles
layout-panel-table = Mesa
layout-panel-actions = Ações
layout-panel-explanation = Explicação
layout-panel-line = Linha da mão
layout-panel-evaluation = Avaliação
layout-panel-range = Range

## Opponent profiles (spec §9). Names and one-line descriptions.
table-opponent = Adversário
leak-vs-profile = contra { $profile }
bot-profile-reference = Referência (GTO)
bot-profile-reference-about = Joga a estratégia de referência.
bot-profile-nit = Nit
bot-profile-nit-about = Joga poucas mãos e folda demais contra agressão.
bot-profile-calling-station = Calling station
bot-profile-calling-station-about = Paga demais e quase nunca aumenta.
bot-profile-maniac = Maníaco
bot-profile-maniac-about = Joga mãos demais e aumenta com frequência exagerada.
bot-profile-tag = TAG
bot-profile-tag-about = Regular tight-agressivo, perto da referência.
table-col-ev-profile = EV vs bot
table-col-ev-gto = EV GTO
table-vs-profile = Avaliado contra { $profile }: EV contra este bot.
table-exploit-line = Linha exploitativa: { $action }
table-gto-line = Linha GTO: { $action }
table-ev-gap = Diferença de EV: { $amount } bb
table-off-range = A referência não chega aqui com esta mão: a frequência não vale, a nota usa só a perda de EV.
table-vs-profile-prompt = Adversário: { $profile }. { $about } Avaliado pelo EV contra este bot.
table-profile-fallback = A biblioteca pós-flop instalada ainda não tem { $profile }, então este spot é contra a referência.
table-hand-vs-profile = Todos os bots jogam como { $profile }. { $about } Avaliado pelo EV contra esses bots.
table-hand-profile-fallback = A biblioteca pós-flop instalada ainda não tem { $profile }, então depois do flop você joga contra a referência.
table-hand-next-table = A próxima mão é contra { $profile }.

## Mixed tables (#29): one profile per bot seat.
bot-table = Mesa ({ $seats })
table-vs-table = Avaliado contra { $table }: EV contra esses bots.
table-vs-table-prompt = Adversários: { $table }. Avaliado pelo EV contra esses bots.
table-seats-same = Igual para todos
table-seats-each = Por assento
table-seat-left = { $n }º
table-seats-from-left = À sua esquerda:
table-hand-vs-mixed = Mesa mista: cada bot joga o próprio perfil. O pré-flop é avaliado contra os adversários ainda na mão, o pós-flop contra o bot que sobrou.
table-hand-next-mixed = A próxima mão é na mesa mista.

table-row-mode = Modo
table-row-spot = Situação

## Como a mão chegou aqui (#53)

table-story-title = Como a mão chegou aqui
table-story-you = { $position } (você)
table-replay-auto = Replay automático
table-replay-playing = Repassando a mão…
table-replay-skip = Pular replay
table-replay-again = Rever a ação
table-tl-open = Open { $amount }
table-tl-nbet = { $n }-bet { $amount }
table-replay-earlier = Você está vendo um momento anterior da mão.
table-replay-back = Voltar para a sua vez
table-tl-pot = pote { $amount }
table-replay-panel = A mesa está repassando como a mão chegou até a sua vez. Clique numa linha do histórico para ver aquele momento.

## Mãos guiadas (D26)
table-mode-guided = Mão guiada
table-subtitle-guided = Uma mão roteirizada: leia cada frase e clique na jogada que ela pede. Nada aqui é avaliado.
table-guided-title = Mão guiada · { $name }
table-guided-step = passo { $n } de { $of }
table-guided-continue = Continuar
table-guided-wrong = Desta vez não é { $action }
table-guided-playing = Os outros jogadores estão agindo…
table-guided-done = Mão concluída. Jogue de novo quando quiser.
table-guided-again = Jogar de novo
table-guided-back = Voltar à lição
