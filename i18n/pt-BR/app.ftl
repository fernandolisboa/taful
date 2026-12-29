# App shell strings, pt-BR. en-US is the source locale; every key and
# variable there must exist here (checked by tests in taful-app).

-product = Taful

app-name = { -product }
app-tagline = Treinador de No-Limit Hold'em
window-title = { -product } · Treinador de No-Limit Hold'em

## Navigation (spec §15.1)

nav-home = Início
nav-skill-tree = Lições
nav-lesson = Lição
nav-group-learn = Aprender
nav-group-practice = Praticar
nav-group-analyze = Analisar
nav-table = Mesa
nav-hand-review = Revisão de mãos
nav-trainers = Treinos
nav-calc = Cálculo mental
nav-ranges = Ranges de preflop
nav-textures = Texturas de flop
nav-review = Revisões
nav-settings = Configurações

## Screen descriptions shown until each screen is built

screen-home-body = Seu próximo passo, as revisões do dia, seus maiores vazamentos e atalhos.
screen-skill-tree-body = Do zero ao pró, por nível ou por tema. Na engrenagem você escolhe como as lições abrem.
screen-lesson-body = Lições com glossário ao passar o mouse e um quiz no final.
screen-table-body = Modo spot e mãos completas contra o bot de referência, com cada decisão avaliada pela perda de EV.
screen-hand-review-body = Cada decisão da mão com a nota, e um replay passo a passo.
screen-trainers-body = Exercícios curtos, de 2 a 5 minutos. Cada um vira revisão quando você erra.
screen-calc-body = Exercícios cronometrados de pot odds, equity e combos, com a conta exata ao lado do atalho.
screen-ranges-body = Pinte as mãos que você joga num spot, ou responda mão a mão contra o relógio.
screen-textures-body = Leia o flop e diga quem ele favorece, depois chute com que frequência e com que tamanho o solver aposta.
screen-review-body = Sua fila de repetição espaçada: spots que você errou, perguntas de quiz erradas e cálculos lentos ou errados, numa sessão só.
screen-settings-body = Idioma, aparência, estudo, seus dados e atualizações, cada um na sua aba.
screen-coming-in = Chega no { $milestone }.

## Footer

footer-version = Versão { $version }
footer-offline = Local-first: seus dados ficam neste computador.

# Ícone na bandeja do sistema (D18).
tray-open = Abrir o { -product }
tray-check-updates = Verificar atualizações
tray-install-update = Reiniciar e atualizar para { $version }
tray-quit = Sair

# Falhas ao salvar.
notice-save-failed = Não foi possível salvar o que você acabou de fazer. Veja se há espaço livre no disco.
notice-backup-failed = O backup automático falhou. Confira a pasta de backup.
notice-open-data = Abrir Dados

# A janela que aparece quando os dados não abrem.
failure-data-title = Não foi possível abrir seus dados
failure-data-body = O arquivo de dados do { -product } pode estar danificado ou em uso por outro programa. Nada foi apagado. Tente de novo; se continuar, volte para um backup.
failure-newer-title = Seus dados são de uma versão mais nova
failure-newer-body = Uma versão mais nova do { -product } já abriu estes dados, e esta não consegue ler o formato. Nada foi apagado. Instale a versão mais nova para continuar.
failure-busy-title = O { -product } já está aberto, mas não responde
failure-busy-body = Feche o outro { -product } (no Gerenciador de Tarefas, se a janela não aparecer) e tente de novo.
failure-data-folder = Seus dados: { $path }
failure-retry = Tentar de novo
failure-backups = Seus backups
failure-backups-latest = Mais recente: { $file }
failure-backups-none = Nenhum backup nesta pasta. Se você escolheu outra nas configurações, procure nela.
failure-restore-1 = 1. Na pasta de dados, mova para outro lugar os arquivos que começam com taful.sqlite.
failure-restore-2 = 2. Copie o backup para a pasta de dados e mude o nome da cópia para taful.sqlite.
failure-restore-3 = 3. Volte aqui e escolha Tentar de novo.
failure-open-backups = Abrir backups
failure-open-data = Abrir pasta de dados
failure-detail = Detalhe do erro: { $error }
folder-open-failed = A pasta não abriu. Se ela fica em outro disco, veja se ele está conectado.
