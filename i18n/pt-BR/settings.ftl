# Configurações (spec §15.1).

settings-language = Idioma
settings-language-pt = Português (Brasil)
settings-language-en = English (US)
settings-retention = Retenção das revisões
settings-retention-body = A chance de você lembrar de um item quando ele vence. Mais alto significa mais revisões.
settings-retention-value = { $pct }%
settings-optimizer = Intervalos das revisões
settings-optimizer-body = O app pode ajustar os intervalos à sua memória, a partir do seu histórico de revisões. Leva alguns segundos.
settings-optimizer-count = Revisões registradas: { $count }
settings-optimizer-locked = Disponível a partir de { $need } revisões ({ $remaining ->
    [1] falta 1
   *[other] faltam { $left }
}).
settings-optimizer-custom = Em uso: intervalos ajustados à sua memória.
settings-optimizer-default = Em uso: intervalos padrão.
settings-optimizer-run = Ajustar
settings-optimizer-running = Ajustando…
settings-optimizer-reset = Voltar ao padrão
settings-optimizer-done = Intervalos ajustados. Valem a partir das próximas revisões.
settings-optimizer-reset-done = Os intervalos padrão estão de volta.
settings-optimizer-nothing = Ainda não há histórico suficiente para ajustar: a maioria dos itens foi revisada uma vez só. Os intervalos atuais continuam em uso.
settings-optimizer-failed = Não foi possível mudar os intervalos. Os atuais continuam em uso. Veja se há espaço livre no disco e tente de novo.
settings-optimizer-unread = Não foi possível ler o seu histórico de revisões. Feche e abra o { -product } e tente de novo.
settings-backups = Backups
settings-backups-body = Uma cópia a cada 24 horas de uso e ao sair (no máximo uma por hora). Ficam os últimos 7 dias e 4 semanas.
settings-backup-folder = Pasta: { $path }
settings-backup-none = Sem pasta de backup.
settings-backup-last = Último backup: { $when }
settings-backup-never = Nenhum backup ainda.
settings-backup-now = Fazer backup agora
settings-backup-change = Mudar pasta…
settings-export = Exportar…
settings-import = Importar…
settings-import-confirm = Substituir todos os seus dados pelo arquivo escolhido? Um backup dos dados atuais é feito antes.
settings-import-yes = Substituir
settings-cancel = Cancelar
settings-done = Feito: { $path }
settings-failed-backup = O backup não foi feito. Veja se a pasta de backup ainda existe e se há espaço livre no disco, ou escolha outra pasta.
settings-failed-backup-folder = A pasta de backup não mudou: não foi possível salvar a escolha. Veja se há espaço livre no disco e tente de novo.
settings-failed-export = Seus dados não foram exportados. Veja se há espaço livre no disco, ou escolha outra pasta.
settings-failed-import-backup = Nada foi importado: o backup dos dados atuais, feito antes de importar, falhou. Veja se a pasta de backup ainda existe e se há espaço livre no disco, ou escolha outra pasta.
settings-failed-import = Não foi possível importar esse arquivo. Veja se ele ainda está lá e se há espaço livre no disco, e tente de novo.
settings-failed-import-other = Esse arquivo não tem dados do { -product }, e nada foi substituído. Escolha um backup ou um arquivo exportado pelo app.
settings-failed-import-newer = Esse arquivo é de uma versão mais nova do { -product }, e nada foi substituído. Atualize o app e importe de novo.
settings-failed-library = Não foi possível usar essa pasta: ela não tem uma biblioteca pós-flop completa. A biblioteca em uso não mudou. Escolha outra pasta.
settings-grading = Como as notas são dadas
settings-grading-body = O máximo de EV que uma decisão pode perder para ser correta, imprecisão ou erro, nesta ordem. Acima disso é erro grave. Estes limites são fixos.
settings-grading-abs = Em big blinds: { $values }
settings-grading-rel = Em % do pote: { $values }

settings-theme = Tema
settings-style = Estilo visual
settings-style-theme-note = O estilo { $style } tem as próprias cores. Os temas valem para o estilo Clássico; o tema que você escolheu fica guardado.
style-classic = Clássico
style-salao = Salão
style-cockpit = Cockpit
style-baralho = Baralho
settings-style-current = Em uso
style-salao-about = Mesa de cassino: feltro, dourado e letra com serifa.
style-cockpit-about = Painéis e números, tudo à vista de uma vez.
style-baralho-about = Claro e colorido, com cara de carta.
style-classic-about = O visual original. O único que troca de tema.
theme-default = Petróleo (padrão)
theme-midnight = Meia-noite
theme-daylight = Dia
settings-layout = Layout da mesa
settings-layout-body = Onde a tela da mesa coloca os painéis. A mesa cresce para ocupar o espaço dela. Para mover ou redimensionar painéis, use Editar layout na tela da mesa.
layout-default = Painel à direita
layout-panel-left = Painel à esquerda
layout-wide-panel = Painel largo
layout-cockpit = Padrão
settings-layout-save = Salvar uma cópia
settings-layout-reset = Voltar ao padrão
settings-layout-delete = Excluir esta cópia
settings-layout-copy-name = Meu layout { $n }
settings-library = Biblioteca pós-flop
settings-library-body = Os spots pós-flop resolvidos. Sem eles, os spots pós-flop e as mãos depois do flop ficam desligados.
settings-library-folder = Pasta: { $path }
settings-library-ok = Instalada: { $count ->
    [1] 1 situação pós-flop.
   *[other] { $count } situações pós-flop.
}
settings-library-missing = A biblioteca não está nesta pasta. Escolha a pasta certa.
settings-library-change = Trocar pasta…

# Animations (#59).
settings-animations = Animações
settings-animations-body = Transição entre telas, cartas sendo distribuídas e fichas indo para o pote. Reduzidas mantém só as transições suaves.
settings-animations-on = Ligadas
settings-animations-reduced = Reduzidas
settings-animations-off = Desligadas
settings-animation-speed = Velocidade das animações
settings-animation-speed-body = A rapidez das animações e do replay da mesa até a sua vez.
settings-animation-speed-body-off = Com as animações desligadas, isto só muda o ritmo do replay da mesa até a sua vez.
settings-animation-speed-slow = Lenta
settings-animation-speed-normal = Normal
settings-animation-speed-fast = Rápida
settings-animation-speed-very-fast = Muito rápida

# Abas (D18).
settings-tab-general = Geral
settings-tab-appearance = Aparência
settings-tab-study = Estudo
settings-tab-data = Dados
settings-tab-updates = Atualizações

# Atualizações (D18).
update-title = Versão
update-installed = Versão instalada: { $version }
update-status-idle = Ainda não verificado nesta sessão.
update-status-checking = Procurando atualizações…
update-status-up-to-date = Você está na versão mais recente.
update-status-available = Nova versão disponível: { $version }
update-status-downloading = Baixando a versão { $version }… { $pct }%
update-status-ready = A versão { $version } está pronta para instalar.
update-failed-check = Não foi possível procurar atualizações. Veja a sua conexão com a internet e tente de novo.
update-failed-download = O download não terminou. Veja a sua conexão e o espaço livre no disco, e tente de novo.
update-failed-damaged = O arquivo baixado chegou com defeito e foi apagado. Verifique e baixe de novo.
update-failed-install = O instalador não abriu. Verifique e baixe de novo, ou instale pela página Todas as versões.
update-check-now = Verificar agora
update-download = Baixar
update-install-now = Reiniciar e atualizar
update-notes = Novidades
update-skip = Pular esta versão
update-all-versions = Todas as versões
update-on-exit = Ela será instalada sozinha quando você fechar o { -product }.
update-automatic = Automático
update-auto-check = Verificar automaticamente
update-auto-check-body = Ao abrir o { -product } e a cada 6 horas com ele aberto.
update-auto-download = Baixar automaticamente
update-auto-download-body = Baixa a nova versão em segundo plano assim que ela aparece.
update-auto-install = Instalar ao fechar
update-auto-install-body = Quando você fecha o { -product }, a versão baixada é instalada em silêncio. Na próxima vez que abrir, já está atualizado.
update-channel = Canal
update-channel-body = Quais versões você quer receber.
update-channel-stable = Estável
update-channel-beta = Beta
update-channel-alpha = Alpha
update-channel-stable-body = Só versões finais.
update-channel-beta-body = Versões de teste quase prontas, além das estáveis.
update-channel-alpha-body = Cada mudança assim que fica pronta. Chega primeiro, mas pode ter bugs.
update-mode = Avisos
update-mode-notify = Avisar
update-mode-silent = Silencioso
update-mode-notify-body = Um cartão no canto da tela avisa quando há uma versão nova e quando ela está pronta.
update-mode-silent-body = Sem cartão: o que estiver no automático acontece sem avisar. Você vê o estado aqui e no ícone da bandeja.
settings-study-mode = Como as lições abrem
settings-study-mode-body = A mesma escolha fica na engrenagem da tela de Lições.
settings-study-level-body = Os níveis até ele ficam abertos, sem prova. A mesma escolha fica na engrenagem da tela de Lições.

# Registro de erros.
settings-log = Registro de erros
settings-log-body = Quando algo falha, os detalhes ficam aqui. O registro tem tamanho limitado e guarda só mensagens de erro e caminhos de pastas, nunca suas mãos ou respostas.
settings-log-folder = Pasta: { $path }
settings-log-open = Abrir pasta
