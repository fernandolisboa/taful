# Strings da tela de lições, do leitor de lições e do quiz.

## Catálogo (D23): títulos de níveis e temas, conferidos pelo content-check

level-primeiros-passos = Primeiros passos
level-primeiros-passos-about = Nunca joguei
level-fundamentos = Fundamentos
level-fundamentos-about = Sei as regras
level-iniciante = Iniciante
level-iniciante-about = Jogo por diversão
level-intermediario = Intermediário
level-intermediario-about = Jogo e estudo
level-avancado = Avançado
level-avancado-about = Estudo e ganho
level-pro = Pró
level-pro-about = Quero o nível mais alto

theme-basics = O básico
theme-math = Matemática
theme-preflop = Pré-flop
theme-postflop = Pós-flop
theme-reading = Leitura do jogo
theme-formats = Outros formatos
theme-mind = Mente e banca

## Seletor "Ver por" da tela de lições

tree-view-by = Ver por
tree-view-journey = Jornada
tree-view-themes = Temas
tree-view-glossary = Glossário
tree-soon = Em breve

## Aba Glossário (D28)

tree-glossary-search = Buscar um termo ou uma definição
tree-glossary-count = { $count ->
    [1] 1 termo
   *[other] { $count } termos
}
tree-glossary-count-filtered = { $shown } de { $total } termos
tree-glossary-empty = Nenhum termo com “{ $query }”.
tree-glossary-clear = Limpar
tree-glossary-taught-in = Aprenda em

## Skill tree

tree-state-done = Concluída
tree-state-locked = Bloqueada
tree-minutes = { $minutes } min
tree-best = Melhor { $score }

## Lesson reader

lesson-none = Escolha uma lição na lista para começar a ler.
lesson-open-tree = Ver as lições
lesson-locked-note = Esta lição ainda está bloqueada: conclua os pré-requisitos primeiro. Dá para ler, mas o quiz espera.
lesson-glossary = Termos desta lição
lesson-take-quiz = Fazer o quiz
lesson-retake-quiz = Fazer o quiz de novo
lesson-picture-you = Você
lesson-render-error = Não foi possível abrir esta lição. Tente outra; se continuar, instale a versão mais nova do { -product }.

## Quiz

quiz-title = Quiz
quiz-progress = Pergunta { $n } de { $total }
quiz-type-answer = Digite a resposta e aperte Enter
quiz-check = Conferir
quiz-next = Próxima
quiz-finish = Ver resultado
quiz-correct = Certo
quiz-wrong = Quase. Resposta: { $answer }
quiz-failed = { $score }. Para passar você precisa de { $pass }; as perguntas erradas foram para as suas revisões.
quiz-unlocked = Liberadas: { $lessons }

tree-track-progress = { $done } de { $total }
tree-start = Começar
tree-half-count = +{ $count } pela metade
tree-half = falta a mão guiada
tree-half-play = Jogar a mão
tree-lessons = { $count ->
    [1] 1 lição
   *[other] { $count } lições
}
tree-track-locked = { $count ->
    [1] 1 lição
   *[other] { $count } lições
} · fechadas por enquanto. Clique para dar uma olhada.

## Modo de estudo (D24): a engrenagem da tela de Lições e Configurações › Estudo

study-mode-title = Modo de estudo
study-mode-gear = Modo de estudo
study-mode-prova = Prova
study-mode-prova-line = O seu nível fica aberto; uma prova curta abre o próximo.
study-mode-prova-about = Todas as lições do nível em que você está ficam abertas, na ordem que quiser. Quando se sentir pronto, faça a prova do nível para abrir o próximo. Dá para fazer a prova antes, para pular um nível que você já conhece.
study-mode-guiado = Guiado
study-mode-guiado-line = Uma lição de cada vez, na ordem da Jornada.
study-mode-guiado-about = A próxima lição abre quando você passa no quiz da anterior. Bom para quem está começando e prefere não escolher. A prova de nível continua valendo para pular um nível.
study-mode-livre = Livre
study-mode-livre-line = Tudo aberto; a lição recomendada fica marcada.
study-mode-livre-about = Nada fica bloqueado. A próxima lição recomendada fica destacada, e uma lição que depende de outras que você ainda não fez abre com um aviso curto. As provas de nível mostram onde você está.
study-mode-note = Trocar de modo não apaga nada: lições concluídas e provas aprovadas continuam valendo.

## Provas de nível (D24)

tree-test = Prova do nível
tree-test-take = Fazer a prova
tree-test-retake = Refazer
tree-test-passed = Prova aprovada
tree-test-meta = { $questions } perguntas · { $pass } para passar
tree-opens-with = Abre com a prova de { $level }
tree-next-test = Você terminou as lições abertas. A prova de { $level } abre o próximo nível.
level-test-title = Prova de { $level }
level-test-intro = { $questions } perguntas das lições deste nível. Acerte { $need } para passar. Passar abre o próximo nível; as lições não ficam marcadas como concluídas, e as perguntas erradas não vão para as revisões.
level-test-intro-last = { $questions } perguntas das lições deste nível. Acerte { $need } para passar. Este é o último nível: passar não marca as lições como concluídas, e as perguntas erradas não vão para as revisões.
level-test-start = Começar a prova
level-test-save-failed = O resultado da prova não foi salvo. Veja se há espaço livre no disco e escolha “Ver resultado” de novo.
level-test-error = Não foi possível continuar a prova. Tente de novo daqui a pouco.
level-test-passed = Aprovado com { $score }.
level-test-opened = Aberto agora: { $levels }.
level-test-failed = { $score }. Para passar você precisa de { $pass }. Tente de novo quando quiser: as perguntas mudam a cada tentativa.
lesson-locked-test = Esta lição é de um nível ainda fechado. Ele abre quando você passa na prova de { $level }. Dá para ler, mas o quiz espera.
lesson-locked-step = No modo Guiado as lições abrem uma de cada vez. Dá para ler esta, mas o quiz espera.
lesson-locked-step-next = No modo Guiado as lições abrem uma de cada vez; a próxima é { $lesson }. Dá para ler esta, mas o quiz espera.
lesson-missing = Esta lição usa o que foi visto em { $lessons }. Dá para ler mesmo assim.


## Mão guiada (D26)
lesson-guided-title = Mão guiada: { $name }
lesson-guided-body = Jogue uma mão na mesa de verdade, passo a passo. A lição fica concluída quando você passa no quiz e termina a mão.
lesson-guided-play = Jogar a mão guiada
lesson-guided-again = Jogar a mão guiada de novo
lesson-guided-finished = Mão concluída.

## Pergunta de nível (D25): primeira abertura, engrenagem e Configurações › Estudo

level-question-welcome = Boas-vindas ao { -product }
level-question-change = Seu nível
level-question-title = Qual é o seu nível no poker?
level-question-lead = A Jornada começa no nível que você escolher, e todos até ele ficam abertos. Nada fica marcado como feito, e não tem prova.
level-question-note = Pular começa em { $level }. Dá para mudar depois, na engrenagem da tela de Lições.
level-question-change-note = Lições concluídas e provas aprovadas continuam valendo.
level-question-skip = Pular
level-question-cancel = Cancelar
level-question-current = Atual
study-level-title = Seu nível
study-level-line = A Jornada começa em { $level }.
study-level-change = Mudar

## Spot do solver dentro da lição (D33)

lesson-spot-title = Sua vez: { $spot }
lesson-spot-loading = Preparando o spot…
lesson-spot-loading-river = Resolvendo o river…
lesson-spot-prompt = Sua vez. Escolha uma ação.
lesson-spot-redo = Refazer o spot
lesson-spot-recorded = Esta primeira resposta conta como uma decisão da mesa. Refazer o spot não conta.
lesson-spot-not-recorded = Só para treinar: a primeira resposta é a que conta.
lesson-spot-note = Nota da lição
lesson-spot-unavailable = Aqui entra um spot do solver
lesson-spot-no-library = Ele usa a biblioteca pós-flop, que não está neste computador. Escolha a pasta dela em Configurações › Dados. A lição funciona sem ele.
lesson-spot-unreadable = Não foi possível ler a biblioteca pós-flop. Confira a pasta dela em Configurações › Dados. A lição funciona sem ele.
lesson-spot-no-flop = A biblioteca instalada ainda não tem este flop. A lição funciona sem ele.
lesson-spot-no-profile = A biblioteca instalada não tem dados do perfil deste spot. A lição funciona sem ele.
lesson-spot-not-in-library = A biblioteca instalada não tem esta situação. A lição funciona sem ele.

## Lesson page heading and next step (#155)

lesson-back = ← Lições
lesson-back-arrow = ←
lesson-place = { $level } · Lição { $n } de { $total }
lesson-place-short = { $level } · { $n } de { $total }
lesson-place-test = { $level } · Prova do nível
lesson-place-test-short = { $level } · prova do nível
lesson-step-read = Leitura
lesson-step-read-note = texto da lição
lesson-step-minutes = { $minutes } min
lesson-step-quiz = Quiz
lesson-step-quiz-passed = aprovado com { $score }
lesson-step-quiz-best = melhor até agora: { $score }
lesson-step-quiz-todo = falta fazer
lesson-step-guided = Mão guiada
lesson-step-guided-todo = falta jogar
lesson-step-done = concluída
lesson-step-play = Jogar agora
lesson-quiz-done = Quiz: aprovado com { $score }
lesson-quiz-done-plain = Quiz: aprovado
lesson-quiz-done-count = { $right } de { $total } perguntas certas. Passa com { $pass }.
lesson-quiz-again = Refazer o quiz
lesson-next-guided-eyebrow = Falta um passo para concluir
lesson-next-guided-body = Jogue uma mão na mesa de verdade, passo a passo. Ela fecha a lição.
lesson-next-lesson-eyebrow = Lição concluída · próxima do nível
lesson-next-lesson-eyebrow-other = Lição concluída · próxima lição
lesson-next-lesson-body = { $level } · lição { $n } de { $total } · { $minutes } min
lesson-next-lesson-body-plain = { $level } · lição { $n } de { $total }
lesson-next-open = Abrir a próxima lição
lesson-next-link = Próxima lição →
lesson-next-back = Voltar às lições
lesson-next-test-eyebrow = Nível completo · { $total } de { $total } lições
lesson-next-test-body = { $questions } perguntas sorteadas das lições do nível. Acerte { $need } para abrir { $opens }.
lesson-next-test-body-plain = { $questions } perguntas sorteadas das lições do nível. Acerte { $need } para passar.
lesson-next-test-start = Fazer a prova
lesson-next-done-eyebrow = Lição concluída
lesson-next-done-title = Tudo em dia por aqui
lesson-next-done-body = Não há outra lição aberta agora. Volte às lições para rever alguma ou trocar de nível.
key-enter = Enter
