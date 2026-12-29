# Sessão de revisão (spec §13) e tela inicial.

review-due = { $count ->
    [0] Nada para revisar agora.
    [1] 1 item para revisar.
   *[other] { $count } itens para revisar.
}
review-start = Revisar agora
review-queue-spot_template = Spots da mesa
review-queue-range_hand = Mãos do treino de ranges
review-queue-lesson_quiz = Perguntas dos quizzes
review-queue-calc_exercise = Contas de cálculo mental
review-queue-texture_drill = Flops do treino de texturas
review-next-at = Próxima revisão: { $when }
review-empty = Tudo em dia.
review-from-lesson = Da lição “{ $lesson }”
review-continue = Continuar
review-session-done = { $count ->
    [1] 1 revisão feita nesta sessão.
   *[other] { $count } revisões feitas nesta sessão.
}

home-due-title = Revisões
home-lesson-test = Você terminou as lições abertas. Faça a prova de { $level } em Lições para abrir o próximo nível.
home-lesson-none = Todas as lições concluídas. Novas lições chegam com as atualizações do app.
home-calc-title = Cálculo mental
home-calc-recent = { $total ->
    [1] { $correct } de 1 certa na sua última resposta
   *[other] { $correct } de { $total } certas nas suas últimas respostas
}
home-calc-start = Treinar
home-progress = { $done } de { $total } lições concluídas
home-leaks-title = Maiores leaks
home-leaks-body = Nenhum leak ainda. Um tipo de spot aparece aqui depois de 10 decisões avaliadas, com pelo menos 2 erros.
review-dealing = Distribuindo um spot…

home-calc-short = Treine pot odds, outs e equity contra o relógio.
home-due-short = esperando por você agora

review-empty-body = Spots que você errar na mesa, quizzes errados e cálculos lentos entram aqui sozinhos.

review-go-calc = Treinar cálculo mental

# O próximo passo no Início (D27): revisões, depois a lição, depois a mesa.
next-step-label = Próximo passo
next-step-review = Revisões
next-step-table = Mesa
next-step-review-title = { $count ->
    [1] 1 revisão para hoje
   *[other] { $count } revisões para hoje
}
next-step-review-body = Cerca de { $minutes } min. O que você errou volta antes de você esquecer.
next-step-review-line = Cerca de { $minutes } min
next-step-lesson-place = Lição { $n } de { $total }
next-step-lesson-minutes = { $minutes } min de leitura e um quiz
next-step-lesson-go = Começar lição
next-step-lesson-continue = Continuar lição
next-step-table-title = Treine na mesa
next-step-table-after = Pratique o que viu em “{ $lesson }”: { $practice }.
next-step-table-plain = Pratique { $practice }.
next-step-table-test = Quando quiser, a prova de { $level } abre o próximo nível.
next-step-table-go = Ir para a mesa
next-step-practice-hand = mãos completas contra os bots
next-step-practice-postflop = decisões depois do flop
next-step-practice-rfi = abrir o pote quando todos foldam até você
next-step-practice-vs-open = responder a um raise antes do flop
next-step-practice-squeeze = agir depois de um raise e um call
next-step-practice-vs-3bet = responder a um 3-bet
next-step-practice-vs-4bet = responder a um 4-bet
next-step-practice-vs-allin = responder a um all-in antes do flop
next-step-practice-bvb = jogar small blind contra big blind

# A tela de Revisões (#152): a faixa da sessão, o painel ao lado e os botões.
review-count-label = Revisão
review-count-of = de { $total }
review-kind-spot = Spot
review-kind-range = Range
review-kind-quiz = Quiz
review-kind-calc = Cálculo
review-kind-texture = Textura
review-opponent = Adversário
review-against = Contra { $profile }
review-tally = { $done ->
    [0] 0 feitas
    [1] 1 feita
   *[other] { $done } feitas
} · { $queue } na fila
review-next = Próxima revisão
review-skip = Não sei
review-your-turn = Sua vez
review-turn-spot = Escolha uma ação embaixo da mesa.
review-turn-choice = Escolha uma resposta.
review-turn-type = Digite a resposta e aperte Enter.
review-turn-texture = Marque o que vale para este flop.
review-now = sua vez
review-why = Por que está na fila
review-why-spot = Você errou este spot na mesa.
review-why-range = Você errou esta mão no treino de ranges.
review-why-quiz = Você errou esta pergunta no quiz da lição.
review-why-calc = Este cálculo saiu errado ou devagar da última vez.
review-why-texture = Você errou este flop no treino de texturas.
review-situation = Situação
review-lesson = Lição
review-exercise = Exercício
review-since = Na fila desde
review-since-value = { $day } · { $n }ª revisão
review-until-here = Até aqui
review-back = Volta para a fila
review-back-in = { $days ->
    [0] hoje
    [1] em 1 dia
   *[other] em { $days } dias
}
review-you-marked = Você marcou { $answer }
review-you-typed = Você respondeu { $answer }
review-right-answer = Resposta certa: { $answer }
review-explanation = Explicação
review-timer = { $secs } s · alvo { $target } s
review-how-graded = Como é avaliado
review-how-graded-body = Conta a resposta e o tempo. Certo dentro do tempo-alvo sai da fila por mais dias.
review-target = Tempo-alvo
review-target-value = { $secs } s
review-quiz-eyebrow = Quiz · da lição “{ $lesson }”
review-calc-eyebrow = Cálculo mental · { $kind }
review-answer-yours-right = sua resposta · certa
review-answer-yours = sua resposta
review-answer-right = resposta certa
review-table-turn = { $street } · sua vez no { $position }
review-table-answered = { $street } · você respondeu
review-or-click = ou clique na ação
review-evaluation = Avaliação
review-hand-line = Linha da mão
review-ev-loss = Perda de EV
review-you = você
review-back-short = volta { $when }
