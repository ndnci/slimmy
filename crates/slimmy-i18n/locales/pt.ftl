# Slimmy — Português.
# Os nomes de comandos, opções e chaves de configuração não são traduzidos.

app-name = Slimmy
app-tagline = Mais espaço livre em disco, de forma automática e segura.

## Unidades

unit-b = B
unit-kib = KiB
unit-mib = MiB
unit-gib = GiB
unit-tib = TiB
unit-pib = PiB
unit-hour = h
unit-minute = min
unit-second = s

## Contagens

count-files = { $count ->
    [one] { $count } arquivo
   *[other] { $count } arquivos
}
count-projects = { $count ->
    [one] { $count } projeto
   *[other] { $count } projetos
}
count-directories = { $count ->
    [one] { $count } diretório
   *[other] { $count } diretórios
}
count-actions = { $count ->
    [one] { $count } ação
   *[other] { $count } ações
}
count-warnings = { $count ->
    [one] { $count } aviso
   *[other] { $count } avisos
}

## Notificações

notice-optimized = O Slimmy liberou { $size } nas suas pastas aprovadas.
notice-compacted = O Slimmy devolveu { $size } ainda ocupados por arquivos excluídos ou reescritos.
notice-rewritten = { $path } é reescrita constantemente ({ $size } por dia). Uma pasta normal seria melhor: o Slimmy pode restaurá-la.
notice-action-failed = O Slimmy não conseguiu otimizar { $path }. Ficou como estava; o registro de atividade explica o motivo.
notice-mount-failed = Não foi possível montar { $path }. Os dados estão seguros; execute “slimmy repair”.
notice-mounts-failed = Não foi possível montar { $count } pastas geridas. Os dados estão seguros; execute “slimmy repair”.
notice-disk-pressure = { $path } está quase cheio: restam { $size }.
notice-disk-writes = Está sendo gravado muito mais que o normal no disco { $path }: cerca de { $size } por dia. “slimmy disk” mostra os detalhes.
notice-disk-wear = O disco { $path } está se desgastando. “slimmy disk” mostra os detalhes.
notice-cycle-failed = O Slimmy não conseguiu terminar a otimização. O que não pôde ser feito ficou como estava; o registro de atividade explica o motivo.
notice-cycle-started = O Slimmy está verificando suas pastas aprovadas.
time-in = em { $span }
time-ago = há { $span }
time-soon = em instantes
time-just-now = agora mesmo

## Palavras e rótulos comuns

label-error = erro:
label-warning = aviso:
word-yes = sim
word-no = não
word-free = livres
confirm-choices = [s/N]
confirm-yes = sim
confirm-needs-yes = Este comando precisa de uma confirmação. Execute-o em um terminal, ou adicione --yes depois de conferir o que ele faz.
progress-remaining = restam cerca de { $time }
list-more = { $count ->
    [one] … e mais { $count }
   *[other] … e mais { $count }
}
dry-run-note = Nada foi alterado.

## Colunas

column-action = Ação
column-activity = Atividade
column-backend = Método
column-content = Conteúdo
column-count = Quantidade
column-created = Criação
column-date = Data
column-description = Descrição
column-directory = Diretório
column-driver = Driver
column-duration = Duração
column-ecosystem = Ecossistema
column-estimate = Estimativa
column-filesystem = Sistema de arquivos
column-free = Livre
column-fuse = FUSE
column-gc = Limpeza automática
column-id = ID
column-image = Imagem
column-kind = Tipo
column-last-used = Último uso
column-location = Local
column-name = Nome
column-native-compression = Compressão nativa
column-number = N.º
column-on-disk = Em disco
column-outcome = Resultado
column-project = Projeto
column-projects = Projetos
column-protection = Protegido por
column-ratio = Proporção
column-reflink = Cópia na escrita
column-regenerable = Regenerável
column-reversibility = Reversível
column-risk = Risco
column-rule = Regra
column-savable = Economia possível
column-saved = Economizado
column-selected = Sel.
column-source = Origem
column-state = Estado
column-target = Alvo
column-unused = Sem uso
column-used-by = Usado por
column-volume = Volume

## Análise

scan-title = Análise
scan-summary = { $projects ->
    [one] { $files } arquivos analisados em { $time }, { $projects } projeto encontrado.
   *[other] { $files } arquivos analisados em { $time }, { $projects } projetos encontrados.
}
scan-incomplete = A análise foi interrompida: estes números são parciais.
scan-on-disk = Dependências, resultados de compilação e caches em disco: { $size }
scan-savable = Economia possível sem apagar nada: { $size }
scan-savable-detail = compressão { $compression }, desduplicação { $dedup }
scan-regenerable = Conteúdo regenerável que poderia ser apagado a pedido: { $size }
scan-estimates-note = São estimativas feitas a partir de amostras. A economia real é medida depois de cada operação.
scan-next-step = Execute “slimmy optimize --dry-run” para ver o plano, ou “slimmy optimize” para executá-lo.

## Estado

status-saved = Acumulado desde o início, medido em cada operação: { $size }
status-gain-now = Espaço poupado neste momento: { $size }
status-loss-now = Os armazenamentos ocupam { $size } a mais do que os seus ficheiros
status-unmeasured = { $count ->
    [one] { $count } pasta não é contada: não está montada, ou foi montada por uma versão anterior do Slimmy.
   *[other] { $count } pastas não são contadas: não estão montadas, ou foram montadas por uma versão anterior do Slimmy.
}
status-store-bigger = { $path } ocupa { $disk } para { $content } de ficheiros
status-waste = É possível recuperar até { $size }
status-compact-hint = `slimmy compact --all` devolve-o já; o serviço fá-lo sozinho quando há o suficiente.
status-rewritten = { $path } é reescrita demasiado para um armazenamento: { $written } por dia para { $content } de ficheiros
status-rewritten-hint = `slimmy projects restore { $path }` volta a torná-la uma pasta normal, que a otimização automática deixará em paz.
status-saved-detail = compressão { $compression }, desduplicação { $dedup }
status-freed-cleanup = liberado ao apagar conteúdo regenerável: { $size }
status-managed = { $count ->
    [one] { $count } diretório gerenciado, { $served } disponível
   *[other] { $count } diretórios gerenciados, { $served } disponíveis
}
status-repair-hint = Execute “slimmy repair” para trazê-los de volta.
status-automation-off = A otimização automática está desligada. Ligue-a com “slimmy config set automation.enabled true”.
status-last-scan = Última análise { $time }: ainda é possível economizar { $size }.
status-no-scan = Nenhuma análise ainda. Execute “slimmy scan”.
state-managed = gerenciado
state-excluded = excluído
state-disabled = desativada
state-mounted = disponível
state-not-mounted = não montado
state-stale = serviço de montagem parado
state-obstructed = há outra coisa neste caminho
state-migrating = operação interrompida
state-native = comprimido pelo sistema de arquivos

## Plano e execução

plan-title = Plano
plan-empty = Não há nada que valha a pena fazer agora.
plan-selected = { $count ->
    [one] { $count } ação selecionada, cerca de { $size } a economizar.
   *[other] { $count } ações selecionadas, cerca de { $size } a economizar.
}
plan-unselected = { $count ->
    [one] { $count } ação é oferecida, mas não está selecionada; escolha-a com “slimmy apply --only”.
   *[other] { $count } ações são oferecidas, mas não estão selecionadas; escolha-as com “slimmy apply --only”.
}
plan-skipped = { $count ->
    [one] { $count } diretório deixado de fora:
   *[other] { $count } diretórios deixados de fora:
}
plan-next-step = Execute “slimmy apply” para realizar as ações selecionadas.
apply-title = Resultados
apply-nothing = Nada a fazer.
apply-no-plan = nenhum plano salvo; execute antes “slimmy plan”
apply-unknown-action = o plano não tem a ação número { $number }
apply-downtime-note = Cada diretório fica indisponível por um instante enquanto é movido. Diretórios em uso são ignorados.
apply-confirm = { $count ->
    [one] Realizar { $count } ação (cerca de { $size })?
   *[other] Realizar { $count } ações (cerca de { $size })?
}
apply-saved = { $size } economizados em { $time }.
apply-measured-note = Os tamanhos são medidos em disco antes e depois de cada ação.
apply-failures = { $count ->
    [one] { $count } ação falhou. Nada foi perdido; “slimmy history” traz os detalhes.
   *[other] { $count } ações falharam. Nada foi perdido; “slimmy history” traz os detalhes.
}
cleanup-explanation = Apagar é a única coisa que o Slimmy não consegue desfazer. Só as suas ferramentas podem reconstruir estes diretórios (instalando ou compilando de novo).
cleanup-not-asked = Não há ninguém para escolher as eliminações, por isso nenhuma foi selecionada. Para as fazer, execute “slimmy plan --cleanup” e depois “slimmy apply --only” com os seus números.
cleanup-confirm = { $count ->
    [one] Apagar também { $count } diretório regenerável ({ $size })?
   *[other] Apagar também { $count } diretórios regeneráveis ({ $size })?
}
outcome-done = feito
outcome-skipped = ignorado
outcome-failed = falhou
outcome-cancelled = cancelado

action-compress-native = Comprimir com o sistema de arquivos
action-adopt-into-store = Comprimir
action-dedup-files = Compartilhar arquivos idênticos
action-clean-directory = Apagar
action-prune-cache = Podar com a sua ferramenta
action-clean-variants = Apagar compilações antigas
action-docker-remove = Remover recursos do Docker
action-docker-build-cache-prune = Limpar o cache de build do Docker
action-restore = Restaurar
action-compact = Compactar
action-fix-access = Devolver os arquivos a você
risk-low = baixo
risk-medium = médio
risk-high = alto
reversibility-reversible = sim
reversibility-content-preserving = sim, conteúdo intacto
reversibility-requires-downtime = sim, breve pausa
reversibility-irreversible = não

reason-active = em uso neste momento
reason-deleted-instead = apagado em vez disso
reason-rebuilt-on-next-build = em uso: se apagado, a próxima compilação o reconstrói
reason-unmovable = uma parte pertence a outro usuário (muitas vezes um contêiner Docker)
reason-failed-before = falhou da última vez e não mudou desde então
reason-already-managed = já gerenciado
reason-changed = alterado desde a análise
reason-disabled = desligado na configuração
reason-experimental-backend = precisa de um método experimental (desligado por padrão)
reason-link-source = outros diretórios apontam para dentro dele
reason-no-executor = o Docker não está disponível
reason-not-approved = fora das pastas aprovadas
reason-not-worth-it = economia pequena demais
reason-protected = excluído por você
reason-recently-used = usado recentemente
reason-left-alone = deixada como está: reescrita demasiado para um armazenamento
reason-unsupported = não compatível com este sistema de arquivos
reason-compressible-content = conteúdo compressível
reason-unused-regenerable = regenerável e sem uso
reason-worktree-orphaned = o seu worktree foi removido do repositório: nada voltará a compilá-lo
reason-worktree-branch-deleted = o branch do seu worktree foi apagado, geralmente depois do merge
reason-rebuildable-cache = cache da ferramenta, refeito sozinho
reason-tool-prune = só o que já não é usado, pela própria ferramenta
reason-superseded-builds = compilações antigas substituídas por outras mais recentes e sem uso há uma semana
estimate-after-run = medido depois
reason-duplicate-content = arquivos idênticos

kind-dependencies = dependências
kind-build-artifacts = resultados de compilação
kind-project-cache = cache do projeto
kind-global-cache = cache compartilhado
kind-toolchain = cadeia de ferramentas
tier-hot = ativo
tier-warm = recente
tier-cold = parado

ecosystem-rust = Rust
ecosystem-javascript = JavaScript
ecosystem-php = PHP
ecosystem-python = Python
ecosystem-cpp = C e C++
ecosystem-jvm = Java e JVM
ecosystem-go = Go
ecosystem-dotnet = .NET
ecosystem-swift = Swift
ecosystem-zig = Zig
ecosystem-dart = Dart e Flutter
ecosystem-ruby = Ruby
ecosystem-elixir = Elixir
ecosystem-android = Android
ecosystem-docker = Docker

backend-slimstore-fuse = Armazenamento Slimmy
backend-btrfs-compression = Compressão Btrfs
backend-zfs-compression = Compressão ZFS
backend-ntfs-compression = Compressão NTFS
backend-reflink-dedup = compartilhamento por cópia na escrita

phase-scan-volumes = Examinando os discos
phase-scan-discover = Procurando projetos
phase-scan-measure = Medindo
phase-scan-estimate = Estimando a economia
phase-scan-duplicates = Procurando arquivos idênticos
phase-scan-done = Análise concluída
phase-optimize-prepare = Preparando
phase-optimize-import = Comprimindo
phase-optimize-move = Movendo arquivos em lotes
phase-optimize-verify = Verificando
phase-optimize-switch = Alternando
phase-optimize-cleanup = Finalizando
phase-restore-prepare = Preparando
phase-restore-export = Restaurando
phase-restore-verify = Verificando
phase-restore-switch = Alternando
phase-compact = Compactando
phase-repair-search = Procurando pontos de montagem movidos

warning-permission-denied = acesso negado
warning-unreadable = não foi possível ler
warning-not-a-directory = não é um diretório
warning-skipped-mount = outro sistema de arquivos, não percorrido
warning-skipped-other-user = pertence a outro usuário
warning-too-deep = aninhamento profundo demais
warning-more-warnings = outros avisos não listados

## Projetos e diretórios gerenciados

projects-title = Projetos
managed-title = Diretórios gerenciados
managed-none = O Slimmy ainda não gerencia nenhum diretório.
projects-approved = Aprovados para a otimização automática
projects-excluded = Nunca tocados
projects-added = { $path } está aprovado para a otimização automática.
projects-add-excluded = { $path } está excluído; remova-o antes de scan.protected
projects-excluded-done = O Slimmy nunca tocará em nada dentro de { $path }.
projects-excluded-managed = { $count ->
    [one] { $count } diretório dentro dele já é gerenciado e continua assim; restaure-o com “slimmy projects restore”.
   *[other] { $count } diretórios dentro dele já são gerenciados e continuam assim; restaure-os com “slimmy projects restore”.
}
restore-done = { $path } voltou a ser um diretório comum ({ $size }, { $time }).
restore-left-alone = A otimização automática vai deixá-la em paz (automation.skip).
restore-left = { $count ->
    [one] { $count } diretório continua gerenciado.
   *[other] { $count } diretórios continuam gerenciados.
}

## Compressão e desduplicação

compression-title = Compressão
compression-saved = Economizado por compressão, medido: { $size }
compression-settings = Codec { $codec }; níveis: ativo { $hot }, recente { $warm }, parado { $cold }
compression-now = Conteúdo gerenciado: { $content }, armazenado em { $disk }.
dedup-title = Desduplicação
dedup-disabled = A desduplicação está desligada na configuração.
dedup-saved = Economizado ao compartilhar arquivos idênticos, medido: { $size }
dedup-found = Última análise ({ $time }): { $files } arquivos idênticos em { $groups } grupos, cerca de { $size } a compartilhar.
dedup-explanation = Arquivos idênticos compartilham o armazenamento e continuam independentes: alterar um nunca altera o outro.

## Verificação e reparo

compact-offline-note = Um diretório fica indisponível por um instante enquanto o seu armazém é compactado. Diretórios em uso são ignorados.
compact-done = { $path }: { $size } recuperados.
compact-total = Total recuperado: { $size }.
update-checking = A procurar uma nova versão…
update-up-to-date = Slimmy { $version } é a versão mais recente.
update-none-published = Ainda não foi publicada nenhuma versão neste canal.
update-available = Slimmy { $version } está disponível (instalada: { $current }).
update-notes = Novidades: { $url }
update-confirm = Instalar Slimmy { $version } agora?
update-installing = A instalar Slimmy { $version }…
update-installed = Slimmy { $version } está instalado.
update-daemon-restarted = O daemon usa agora a nova versão. Os diretórios geridos continuaram acessíveis o tempo todo.
update-daemon-restart-failed = Não foi possível reiniciar o daemon ({ $reason }). Reinicie-o com slimmy daemon stop e depois slimmy daemon start.
update-how-package = Esta cópia foi instalada a partir de um pacote. Atualize-a com:
update-how-page = Esta cópia é atualizada da mesma forma que foi instalada. Transfira a nova versão em:
update-how-source = Esta cópia foi compilada a partir do código-fonte ou copiada à mão. Transfira a nova versão em:
update-check-only = Instale-a com slimmy update.
verify-offline-note = Um diretório fica indisponível por um instante enquanto é verificado. Diretórios em uso são ignorados.
verify-ok = { $path }: íntegro ({ $blocks } blocos, { $size }).
verify-damaged = { $count ->
    [one] { $path }: { $count } problema encontrado.
   *[other] { $path }: { $count } problemas encontrados.
}
verify-summary-damaged = { $count ->
    [one] { $count } problema encontrado; os arquivos listados acima são afetados
   *[other] { $count } problemas encontrados; os arquivos listados acima são afetados
}
repair-nothing = Nada a reparar.
repair-elsewhere = { $path }: nenhuma pasta gerenciada aqui. Esta pasta só é usada para procurar pontos de montagem movidos.
repair-rolled-back = operação interrompida desfeita
repair-completed = operação interrompida concluída
repair-returned-incomplete = devolvido ao lugar, mas alguns arquivos se perderam numa movimentação que falhou: reinstale-o com a sua ferramenta
repair-mounted = disponível
repair-not-mounted = não foi possível montar
repair-stale = o serviço de montagem não responde
repair-failed = falhou

## Daemon

daemon-running = O daemon está em execução (processo { $pid }, desde { $since }).
daemon-not-running = O daemon não está em execução.
daemon-already-running = O daemon já está em execução.
daemon-started = O daemon está em execução.
daemon-stopped = O daemon está parado.
daemon-stopped-mounts = { $count ->
    [one] { $count } diretório gerenciado continua disponível. Nada o vigia até o daemon voltar a rodar.
   *[other] { $count } diretórios gerenciados continuam disponíveis. Nada os vigia até o daemon voltar a rodar.
}
daemon-stop-timeout = o daemon não parou a tempo; talvez esteja terminando uma operação
daemon-executable-missing = o programa slimmyd não foi encontrado ao lado de slimmy nem no PATH
daemon-installed = O daemon agora inicia com a sua sessão.
daemon-uninstalled = O daemon não inicia mais com a sua sessão.
daemon-uninstall-warning = { $count ->
    [one] { $count } diretório gerenciado precisa do daemon depois de uma reinicialização. Sem ele, execute “slimmy repair” para torná-lo disponível.
   *[other] { $count } diretórios gerenciados precisam do daemon depois de uma reinicialização. Sem ele, execute “slimmy repair” para torná-los disponíveis.
}
daemon-uninstall-confirm = Parar de iniciar o daemon com a sua sessão?
daemon-working = Trabalhando: { $job }
daemon-holding = Aguardando: { $reason }
daemon-idle = Parado, vigiando as pastas aprovadas.
daemon-idle-manual = Parado. A otimização automática está desligada.
daemon-paused = O trabalho automático está em pausa até “slimmy resume”.
daemon-paused-until = O trabalho automático está em pausa até { $time }.
daemon-resumed = O trabalho automático continua.
daemon-next-cycle = Próxima verificação: { $time }
daemon-disk-pressure = { $path } está quase cheio.
pause-mounts-note = Os diretórios gerenciados continuam disponíveis durante a pausa.
job-scan = análise
job-apply = otimização
job-restore = restauração
job-compact = devolução de espaço
job-automatic = otimização automática
holding-paused = em pausa
holding-on-battery = na bateria
holding-busy = o computador está ocupado
holding-low-memory = pouca memória
service-not-installed = Não inicia com a sua sessão (“slimmy daemon install”).
service-installed = Configurado para iniciar com a sua sessão.
service-running = Iniciado pela sua sessão.
service-unavailable = Não há gerenciador de serviços nesta sessão; inicie-o com “slimmy daemon start”.
config-reload-failed = O daemon em execução não adotou a nova configuração; reinicie-o.

## Docker

docker-title = Docker { $version } ({ $context })
docker-disabled = O suporte ao Docker está desligado (docker.enabled).
docker-not-found = nenhum daemon do Docker encontrado para este usuário
docker-images = Imagens
docker-containers = Contêineres
docker-volumes = Volumes
docker-networks = Redes
docker-build-cache = Cache de build
docker-builders = Builders
docker-anonymous = anônimo
docker-count-resources = { $count ->
    [one] { $count } recurso
   *[other] { $count } recursos
}
docker-volumes-note = Os volumes são listados para informação. O Slimmy nunca remove um sem que você o indique pelo nome.
docker-volumes-never = Volumes nunca fazem parte de uma limpeza.
docker-coolify = O Coolify roda aqui e faz a própria limpeza: imagens com tag, contêineres e redes ficam por conta dele.
docker-advice-title = Recomendações
docker-cleanup-title = Limpeza do Docker
docker-cleanup-empty = Nada a remover: tudo está em uso, é recente ou está protegido.
docker-cleanup-cache = Cache de build que pode ser limpo: cerca de { $size }
docker-cleanup-estimate = No máximo { $size } seriam liberados (camadas compartilhadas com imagens mantidas permanecem).
docker-cleanup-kept = { $count ->
    [one] { $count } recurso sem uso é mantido:
   *[other] { $count } recursos sem uso são mantidos:
}
docker-cleanup-confirm = { $count ->
    [one] Remover { $count } item? Isso não pode ser desfeito.
   *[other] Remover { $count } itens? Isso não pode ser desfeito.
}
docker-cleanup-done = { $size } liberados, medidos.
docker-cache-summary = { $size } em { $count } registros, { $in_use } em uso.
docker-cache-gc-hint = Para manter o cache limitado de forma permanente, ligue a limpeza automática do BuildKit: “slimmy docker cache gc --budget 20GB”.
docker-cache-prune-confirm = Limpar o cache de build agora? Os próximos builds reconstroem o que precisarem.
docker-gc-needs-budget = informe um orçamento com --budget (por exemplo 20GB) ou defina docker.build_cache_budget_bytes
docker-gc-desktop = O Docker Desktop guarda este ajuste nas próprias preferências (Settings, Docker Engine); o Slimmy não o edita
docker-gc-unchanged = A limpeza automática já está configurada assim.
docker-gc-validated = Conferido com dockerd --validate.
docker-gc-not-validated = o dockerd não está disponível aqui para conferir este arquivo.
docker-gc-confirm = Gravar { $path }?
docker-gc-written = Gravado.
docker-gc-backup = O arquivo anterior fica guardado como { $path }.
docker-gc-restart = O Docker lê este arquivo ao iniciar. O Slimmy não reinicia o Docker: faça isso quando parar os seus contêineres for aceitável.
docker-gc-how-to-write = Nada foi gravado. Adicione --write para alterar o arquivo (uma cópia de segurança é mantida).
docker-protect-title = Nunca removido por uma limpeza
docker-protect-labels = Labels
docker-protect-images = Imagens
docker-protect-compose = Projetos Compose
docker-protect-always = Também sempre mantidos: tudo o que está em uso, imagens recentes e as versões mais novas de cada repositório.
docker-protect-remove-what = diga o que remover: --label, --image ou --compose-project
docker-volumes-remove-warning = Um volume guarda dados que nada consegue reconstruir. Estes serão apagados se nada os usar nem os proteger:
docker-volumes-remove-confirm = { $count ->
    [one] Apagar { $count } volume definitivamente?
   *[other] Apagar { $count } volumes definitivamente?
}
docker-kind-image = imagem
docker-kind-container = contêiner
docker-kind-network = rede
docker-kind-volume = volume
docker-outcome-removed = removido
docker-outcome-gone = já não existia
docker-outcome-protected = protegido
docker-outcome-in-use = em uso
docker-outcome-refused = recusado
docker-outcome-failed = falhou
protection-in-use = em uso
protection-builtin = embutido
protection-label = label
protection-pinned = padrão de imagem
protection-compose-project = projeto Compose
protection-coolify = Coolify
protection-recent = recente
protection-rollback = mantida para reverter
advice-coolify-manages-cleanup = O Coolify limpa o Docker por conta própria; deixe com ele e use o Slimmy para o cache de build.
advice-log-rotation = Com este driver de log, os logs dos contêineres crescem sem limite enquanto max-size não for definido.
advice-build-cache-over-budget = O cache de build passou do orçamento.
advice-build-cache-large = O cache de build está grande; defina um orçamento.
advice-builder-without-gc = Este builder não tem limpeza automática.
advice-large-image = Imagem grande; uma base mais enxuta ou um build em várias etapas ajudaria.
advice-stopped-containers = Contêineres parados guardam dados.
advice-unused-volumes-review = Volumes sem uso guardam dados; revise-os você mesmo com “slimmy docker volumes”.
advice-native-compression-possible = O armazenamento do Docker está em um sistema de arquivos capaz de comprimir.
advice-remote-context = Este contexto é outra máquina: o disco dela não é este.

## Histórico, configuração, diagnóstico

history-title = Histórico
history-empty = Nada foi feito ainda.
history-clear-confirm = Esquecer todo o histórico, incluindo os contadores de economia?
history-cleared = { $count ->
    [one] { $count } entrada removida.
   *[other] { $count } entradas removidas.
}
rules-builtin = embutida
rules-user = sua
doctor-config = Configuração
doctor-rules = Regras de detecção
doctor-fuse = FUSE
doctor-mount-helper = Serviço de montagem
doctor-fusermount = fusermount
doctor-state = Banco de dados de estado
doctor-volume = Volume
doctor-disk = Disco
doctor-managed = Diretórios gerenciados
doctor-service = Serviço
doctor-daemon = Daemon
doctor-docker = Docker
doctor-fuse-missing = indisponível: armazenamentos comprimidos não podem ser servidos aqui
doctor-helper-missing = o programa slimmy-fs não foi encontrado ao lado de slimmy nem no PATH
doctor-fusermount-missing = não encontrado; instale o pacote fuse3
doctor-daemon-running = em execução
doctor-healthy = Tudo parece em ordem.
doctor-problems = Foram encontrados problemas; veja as linhas marcadas com ✗.

## Benchmark, desinstalação, manual

benchmark-missing = a ferramenta slimmy-bench não está instalada; ela acompanha o repositório de código (cargo build -p slimmy-benchmarks)
uninstall-managed = { $count ->
    [one] O Slimmy ainda gerencia { $count } diretório:
   *[other] O Slimmy ainda gerencia { $count } diretórios:
}
uninstall-choose = escolha --restore-all para transformá-los de volta em diretórios comuns, ou --leave-managed para mantê-los como estão
uninstall-confirm = Remover o serviço do Slimmy e parar o daemon?
uninstall-history-exported = Histórico salvo em { $path }.
uninstall-restored = { $path } restaurado.
uninstall-stopped = A desinstalação para aqui para que tudo continue acessível. Libere espaço ou feche os programas que usam estes diretórios e tente de novo.
uninstall-done = O serviço foi removido e o daemon está parado.
uninstall-left-managed = { $count ->
    [one] { $count } diretório continua gerenciado.
   *[other] { $count } diretórios continuam gerenciados.
}
uninstall-recovery = Eles continuam disponíveis até a próxima reinicialização. Depois disso, “slimmy repair” ou a ferramenta independente “slimmy-rescue” consegue lê-los; mantenha uma das duas.
uninstall-data-kept = Os dados do Slimmy ficam em { $path }; eles nunca são apagados por você.
uninstall-packages = Remova os programas com a ferramenta que você usou para instalá-los.
man-written = { $count ->
    [one] { $count } página gravada em { $path }.
   *[other] { $count } páginas gravadas em { $path }.
}

## Erros

error-io = Uma operação com arquivo falhou.
error-permission-denied = Permissão negada.
error-not-found = Não encontrado.
error-no-space = Espaço livre insuficiente.
error-config = A configuração não é válida.
error-invalid = Não é possível fazer isso como foi pedido.
error-unsupported = Não compatível aqui.
error-busy = Algo está em uso.
error-integrity = Uma verificação de integridade falhou.
error-cancelled = Cancelado.
error-refused = Recusado por uma regra de segurança.
error-protocol = O daemon e este programa não se entendem.
error-docker = O Docker relatou um problema.
error-db = O banco de dados de estado relatou um problema.
error-daemon-unavailable = O daemon não está em execução.
error-network = Um pedido de rede falhou.
hint-busy = Feche os programas que o usam, ou espere a operação em andamento terminar, e tente de novo.
hint-daemon-unavailable = Inicie-o com “slimmy daemon start”.
hint-no-space = Nada foi alterado. Libere espaço e tente de novo.
hint-protocol = Reinicie o daemon para que os dois fiquem na mesma versão.
hint-integrity = Esta verificação não alterou nada. Restaure os arquivos afetados a partir da origem.

## Descrições dos comandos

help-scan = Encontrar o que ocupa espaço e estimar o que pode ser economizado, sem alterar nada
help-status = Mostrar o que o Slimmy gerencia, o que economizou e o que o daemon está fazendo
help-optimize = Analisar, mostrar o plano e executá-lo após confirmação
help-plan = Montar o plano da última análise e salvá-lo para “slimmy apply”
help-apply = Executar o plano salvo por “slimmy plan”
help-projects = Projetos e diretórios: listar, aprovar, excluir, restaurar
help-projects-list = Projetos da última análise e diretórios gerenciados pelo Slimmy
help-projects-add = Aprovar uma pasta para a otimização automática
help-projects-exclude = Nunca tocar em nada dentro de uma pasta
help-projects-restore = Transformar diretórios gerenciados de volta em diretórios comuns
help-compression = Compressão transparente
help-compression-status = Mostrar o estado atual e a economia medida
help-dedup = Desduplicação
help-dedup-status = Mostrar o estado atual e a economia medida
help-daemon = O serviço em segundo plano
help-daemon-start = Iniciar o serviço em segundo plano
help-daemon-stop = Pará-lo; os diretórios gerenciados continuam disponíveis
help-daemon-status = Mostrar o que ele está fazendo
help-daemon-install = Iniciá-lo com a sua sessão de agora em diante
help-daemon-uninstall = Parar de iniciá-lo com a sua sessão
help-pause = Suspender o trabalho automático
help-resume = Deixar o trabalho automático continuar
help-docker = Docker e BuildKit: análise e limpeza seletiva
help-docker-scan = Listar imagens, contêineres, volumes, redes e cache de build com o que protege cada um
help-docker-status = Resumir o uso de disco do Docker e as recomendações
help-docker-cleanup = Remover imagens sem uso e, a pedido, contêineres parados e redes sem uso
help-docker-protect = Mostrar ou alterar o que uma limpeza nunca remove
help-docker-cache = Cache de build: uso, limpeza e a limpeza automática do BuildKit
help-docker-cache-status = Mostrar o cache de build e os builders
help-docker-cache-prune = Pedir ao BuildKit que limpe o cache agora
help-docker-cache-gc = Ligar a limpeza automática do BuildKit no daemon.json do Docker
help-docker-volumes = Listar volumes; remover apenas os indicados explicitamente
help-history = O que foi feito, com tamanhos medidos
help-config = Ler ou alterar a configuração
help-config-show = Mostrar toda a configuração
help-config-get = Mostrar um valor
help-config-set = Alterar um valor; o resultado é validado antes de ser salvo
help-config-path = Mostrar onde fica o arquivo de configuração
help-config-rules = Listar as regras de detecção, embutidas e suas
help-doctor = Conferir se esta máquina e esta instalação estão em ordem
help-verify = Reler cada bloco armazenado e conferi-lo
help-compact = Recuperar o espaço dos dados que os diretórios geridos já não usam
help-update = Procurar uma nova versão do Slimmy e instalá-la
help-repair = Concluir ou desfazer operações interrompidas e trazer de volta os diretórios gerenciados
help-tune = Definições das ferramentas que evitam ocupar espaço
help-tune-list = As definições propostas para as ferramentas desta máquina e o seu estado
help-tune-apply = Aplicar uma no ficheiro de configuração da ferramenta, guardando o que lá estava
help-tune-undo = Repor o que lá estava antes de o Slimmy a mudar
help-disk = O desgaste dos discos e o que é gravado neles por dia
help-disk-trim = Informar agora aos discos o espaço liberado; o sistema pede o administrador
tune-title = Definições das ferramentas
disk-none = Nenhum disco local pode ser examinado aqui. Isso só funciona no Linux.
disk-volumes = Volumes: { $paths }
disk-trim-supported = TRIM: compatível
disk-trim-blocked = TRIM: o disco é compatível, mas uma camada acima dele (quase sempre a criptografia) não o repassa
disk-trim-unsupported = TRIM: não compatível
disk-wear = Desgaste: { $percent } da resistência prevista já consumida
disk-wear-unknown = Desgaste: desconhecido. O disco não informa ou falta o UDisks (versão 2.10 ou posterior para discos NVMe).
disk-lifetime-written = Gravado em toda a sua vida: { $size }
disk-written-per-day = Gravado por dia: { $size } em média
disk-written-unknown = Gravado por dia: ainda não se sabe. O serviço do Slimmy conta em dias completos.
disk-slimmy-per-day = As pastas servidas pelo Slimmy gravam cerca de { $size } por dia, somando todos os discos.
disk-alert-worn = Este disco já consumiu { $percent } da resistência prevista. Faça backup do que importa e planeje a troca.
disk-alert-wearing-fast = Este disco se desgasta rápido. No ritmo observado, meses restantes até o fim da resistência prevista: cerca de { $months }. É uma estimativa.
disk-alert-unusual-writes = Está sendo gravado muito mais que o normal: cerca de { $size } por dia nos últimos 3 dias, contra { $usual } antes.
disk-schedule-on = O sistema executa o TRIM sozinho, normalmente uma vez por semana.
disk-schedule-off = O sistema não executa o TRIM sozinho.
disk-schedule-last = Último TRIM: { $when }
disk-trim-password = É o sistema que executa o TRIM e pode pedir a senha de administrador. O Slimmy nunca a vê.
disk-trim-done = TRIM concluído. Espaço informado aos discos como livre: { $size }.
disk-trim-hint = { $size } foram liberados. Para informar o SSD agora, sem esperar o próximo TRIM do sistema: slimmy disk trim
tune-empty = Nenhuma definição proposta para as ferramentas desta máquina.
tune-applied = { $id }: aplicada em { $file }. «slimmy tune undo { $id }» repõe o que lá estava.
tune-undone = { $id }: { $file } está como antes.
tune-column-id = Definição
tune-column-setting = Efeito
tune-column-state = Estado
tune-state-available = não aplicada
tune-state-applied = aplicada pelo Slimmy
tune-state-already = já aplicada por si
tune-note = Cada definição muda uma só chave do ficheiro da ferramenta; o resto do ficheiro mantém-se.
tuning-rust-dev-line-tables-only = Builds de depuração Rust mais leves
tuning-rust-dev-line-tables-only-detail = As builds de depuração mantêm os números de linha dos backtraces e deixam de fora o resto da informação de depuração: a saída fica mais pequena. Os depuradores mostram menos variáveis. Aplica-se a todos os projetos, antes do seu próprio Cargo.toml.
tuning-javascript-yarn-global-cache = Uma só cache do Yarn para todos os projetos
tuning-javascript-yarn-global-cache-detail = O Yarn 2 e 3 copiam cada pacote para a .yarn/cache de cada projeto; esta definição partilha uma só cache. O Yarn 4 já o faz. O .yarnrc.yml de um projeto continua a decidir por ele.
help-benchmark = Executar os benchmarks reproduzíveis (precisa da ferramenta slimmy-bench)
help-uninstall = Preparar a remoção do Slimmy sem perder o acesso a nenhum dado
help-completions = Mostrar um script de autocompletar para o shell
help-man = Gravar as páginas de manual

## Ferramenta de recuperação (slimmy-rescue)

rescue-about = Extrair os arquivos de um armazenamento do Slimmy sem o Slimmy, o seu serviço ou o seu banco de dados
rescue-help-find = Listar os armazenamentos deste usuário
rescue-help-info = Descrever um armazenamento e verificar que sua estrutura é legível
rescue-help-list = Listar os arquivos de um armazenamento
rescue-help-verify = Ler cada bloco e compará-lo com sua soma de verificação, sem escrever nada
rescue-help-extract = Copiar os arquivos de um armazenamento para uma pasta nova e vazia
rescue-none = Nenhum armazenamento do Slimmy encontrado. Locais verificados:
rescue-unknown-origin = origem desconhecida
rescue-shared = armazenamento compartilhado, { $count ->
    [one] uma pasta
   *[other] { $count } pastas
}
rescue-state-ready = legível
rescue-state-interrupted = operação interrompida
rescue-state-in-use = em uso
rescue-in-use = Outro programa está com este armazenamento aberto, provavelmente para servir a sua pasta.
rescue-in-use-hint = Lê-lo agora dá o seu último estado salvo. Desmonte a pasta primeiro ou use --allow-in-use.
rescue-label-store = Armazenamento
rescue-label-origin = Pertence a
rescue-label-created = Criado
rescue-format = Formato: { $name } versão { $version }, blocos de { $size }
rescue-log = Registros do diário de metadados: { $records } (arquivos de diário: { $files })
rescue-log-damaged = O diário de metadados está danificado no arquivo { $file }, no byte { $offset }. Os arquivos são mostrados como estavam logo antes.
rescue-segments = Blocos armazenados: { $blocks } (arquivos de segmento: { $segments }, { $size } no disco)
rescue-torn = Bytes ilegíveis no fim dos segmentos, ignorados (gravação interrompida ou dano): { $size }
rescue-segment-error = Não foi possível ler o segmento { $id }: { $error }
rescue-contents = Conteúdo: { $files }, { $dirs }, links: { $links }, { $size }
rescue-missing = Blocos ausentes de todos os segmentos: { $count }. Os arquivos afetados terão zeros no lugar.
rescue-interrupted = Uma operação neste armazenamento foi interrompida ({ $operation }). Se o Slimmy ainda estiver instalado, "slimmy repair" a conclui ou desfaz.
rescue-no-space = A extração precisa de { $needed }, mas só há { $free } livres em { $path }.
rescue-extracting = Extraindo para { $path }
rescue-extracted = Extraído: { $files }, { $dirs }, links: { $links }, { $size } em { $time }.
rescue-damaged = Arquivos danificados, com zeros onde o conteúdo não pôde ser lido: { $count }
rescue-bad-blocks = blocos ilegíveis: { $count }
rescue-warnings = Não reproduzido exatamente: { $count }
rescue-store-untouched = O armazenamento foi apenas lido; nada nele mudou.
rescue-move-hint = Confira o resultado e depois mova-o para { $path } se for lá o seu lugar.
rescue-move-member-hint = Confira { $folder } e depois mova-o para { $path } se for lá o seu lugar.
rescue-verify-ok = Cada bloco de { $files } foi lido e corresponde à sua soma de verificação ({ $size }).

## Desktop application (slimmy-desktop)

desk-on = Ligado
desk-off = Desligado
desk-loading = A carregar…
desk-loading-detail = A ler o estado do Slimmy neste computador.
desk-load-failed = Não foi possível ler o estado do Slimmy
desk-starting = A iniciar…
desk-saved = Guardado.
desk-done = Concluído.
desk-dismiss = Fechar
desk-close = Fechar
desk-collapse = Recolher
desk-expand = Expandir
desk-notifications = Notificações
desk-action-failed = Não funcionou
desk-open-activity = Abrir a atividade
desk-waiting-daemon = Começa assim que a verificação automática terminar.
desk-cancel = Cancelar
desk-continue = Continuar
desk-pause = Pausar
desk-resume = Retomar
desk-retry = Tentar novamente
desk-refresh = Atualizar
desk-enable = Ativar
desk-remove = Remover
desk-remove-item = Remover { $item }
desk-add = Adicionar
desk-add-to = Adicionar a { $list }
desk-browse = Escolher uma pasta…
desk-back = Voltar
desk-next = Seguinte
desk-skip = Saltar a configuração
desk-finish = Terminar
desk-get-started = Começar
desk-none = Nenhum
desk-auto = Automático
desk-never = Nunca
desk-unlimited = Sem limite
desk-available = disponível
desk-unavailable = indisponível
desk-idle = inativo
desk-estimate = estimativa
desk-list-empty = Ainda nada.
desk-search = Procurar projetos
desk-search-placeholder = Nome ou caminho
desk-path = Pasta
desk-path-placeholder = ~/Projetos
desk-pattern = Padrão
desk-pattern-placeholder = **/vendor/**
desk-docker-protect-input = Etiqueta, imagem ou projeto Compose
desk-docker-protect-placeholder = com.example.keep ou postgres:*
desk-filter = Filtro
desk-sort = Ordenar por
desk-reveal = Mostrar no gestor de ficheiros
desk-see-all = Ver tudo
desk-version = Versão

desk-nav = Secções
desk-nav-dashboard = Visão geral
desk-nav-projects = Projetos
desk-nav-docker = Docker
desk-nav-storage = Armazenamento
desk-nav-activity = Atividade
desk-nav-settings = Definições

desk-daemon = Serviço em segundo plano
desk-daemon-active = Ativo
desk-daemon-working = A trabalhar
desk-daemon-paused = Em pausa
desk-daemon-holding = Em espera
desk-daemon-manual = Automação desligada
desk-daemon-off = Não está em execução
desk-daemon-off-detail = O serviço em segundo plano não está em execução: nada acontece automaticamente.
desk-daemon-start = Iniciá-lo
desk-daemon-job = { $job }, iniciado { $time } por { $origin }
desk-origin-schedule = o agendamento
desk-origin-cli = a linha de comandos
desk-origin-desktop = esta aplicação
desk-until = até { $time }
desk-until-resumed = até retomar
desk-next-cycle = próxima verificação { $time }
desk-pause-hour = Pausar uma hora
desk-pause-hour-detail = Nenhum trabalho automático durante uma hora; depois volta sozinho.
desk-pause-forever-detail = Nenhum trabalho automático até você retomá-lo.
desk-paused-for = { $minutes ->
    [one] O trabalho automático está em pausa durante { $minutes } minuto.
   *[other] O trabalho automático está em pausa durante { $minutes } minutos.
}
desk-service = Iniciar com a sessão
desk-service-running = Iniciado pela sua sessão
desk-service-installed = Inicia com a sua sessão
desk-service-not-installed = Não inicia com a sua sessão
desk-service-unavailable = Nenhum gestor de serviços aqui
desk-service-install = Iniciar com a minha sessão
desk-service-uninstall = Deixar de iniciar com a minha sessão

desk-job-scan = A analisar
desk-job-plan = A preparar o plano
desk-job-optimize = A otimizar
desk-job-fix-access = A devolver as pastas
desk-job-restore = A restaurar
desk-job-repair = A reparar
desk-job-verify = A verificar
desk-job-compact = A devolver espaço
desk-job-compact-failed = Não foi possível devolver o espaço
desk-job-trim = Executando o TRIM
desk-job-docker = A analisar o Docker
desk-job-docker-cleanup = A limpar o Docker
desk-job-docker-cache-prune = A reduzir a cache de compilação
desk-job-scan-failed = A análise falhou
desk-job-plan-failed = Não foi possível preparar o plano
desk-job-optimize-failed = A otimização falhou
desk-job-fix-access-failed = Não foi possível devolver as pastas
desk-job-restore-failed = O restauro falhou
desk-job-repair-failed = A reparação falhou
desk-job-verify-failed = A verificação falhou
desk-job-trim-failed = O TRIM não foi executado
desk-job-docker-failed = Não foi possível analisar o Docker
desk-job-docker-cleanup-failed = A limpeza do Docker falhou
desk-job-docker-cache-prune-failed = Não foi possível reduzir a cache de compilação
desk-job-paused = Em pausa num ponto seguro
desk-cancelling = A parar no próximo ponto seguro…
desk-files-scanned = { $count ->
    [one] { $count } ficheiro analisado
   *[other] { $count } ficheiros analisados
}
desk-files-processed = { $count ->
    [one] { $count } ficheiro processado
   *[other] { $count } ficheiros processados
}
desk-rate = { $size }/s
desk-saved-so-far = { $size } poupados até agora
desk-errors = { $count ->
    [one] { $count } erro
   *[other] { $count } erros
}

desk-scan-done = Análise concluída
desk-scan-partial = Análise interrompida mais cedo: dados parciais
desk-scan-done-detail = { $projects ->
    [one] { $projects } projeto, { $size } de dependências, compilações e caches, em { $time }.
   *[other] { $projects } projetos, { $size } de dependências, compilações e caches, em { $time }.
}
desk-optimize-done = Otimização concluída
desk-optimize-partial = Otimização terminada com erros
desk-optimize-done-detail = { $failed ->
    [0] { $saved } poupados e { $freed } libertados, medidos no disco, em { $time }.
    [one] { $saved } poupados e { $freed } libertados, medidos no disco, em { $time }. { $failed } ação falhou; nada se perdeu.
   *[other] { $saved } poupados e { $freed } libertados, medidos no disco, em { $time }. { $failed } ações falharam; nada se perdeu.
}
desk-optimize-saved-detail = { $failed ->
    [0] { $saved } poupados, medidos no disco, em { $time }.
    [one] { $saved } poupados, medidos no disco, em { $time }. { $failed } ação falhou; nada se perdeu.
   *[other] { $saved } poupados, medidos no disco, em { $time }. { $failed } ações falharam; nada se perdeu.
}
desk-restore-done = { $count ->
    [one] { $count } pasta restaurada
   *[other] { $count } pastas restauradas
}
desk-repair-done = { $count ->
    [one] { $count } pasta verificada e servida
   *[other] { $count } pastas verificadas e servidas
}
desk-verify-ok = { $count ->
    [one] { $count } pasta verificada: todos os blocos coincidem
   *[other] { $count } pastas verificadas: todos os blocos coincidem
}
desk-verify-damaged = Foram encontrados danos
desk-cancelled = Interrompido
desk-cancelled-detail = Parado num ponto seguro. Tudo está como antes do passo em curso.
desk-docker-cleaned = { $count ->
    [one] { $count } recurso Docker removido, { $size } libertados (medidos)
   *[other] { $count } recursos Docker removidos, { $size } libertados (medidos)
}
desk-docker-refused = { $count ->
    [one] { $count } foi mantido: o Docker recusou ou passou a estar em uso.
   *[other] { $count } foram mantidos: o Docker recusou ou passaram a estar em uso.
}
desk-docker-cache-pruned = Cache de compilação reduzida: { $size } libertados (medidos)
desk-notice-scanned = Análise concluída: cerca de { $size } podem ser poupados sem apagar nada.
desk-notice-update = Slimmy { $version } está disponível.

desk-scan = Analisar
desk-scan-detail = Examinar de novo as suas pastas. Só lê; não muda nada.
desk-scan-my-computer = Analisar o meu computador
desk-review-title = Rever o plano
desk-tune-title = Evitar o desperdício na origem
desk-tune-detail = Definições das suas ferramentas que evitam ocupar espaço. Cada uma muda uma só linha do ficheiro da ferramenta e pode ser anulada.
desk-tune-apply = Aplicar
desk-tune-undo = Anular
desk-tune-applied = Definição aplicada.
desk-tune-undone = Definição reposta como estava.
desk-tune-is-applied = Aplicada pelo Slimmy.
desk-review-detail = Ainda nada mudou. Escolha o que o Slimmy pode fazer, verifique a lista e depois otimize.
desk-review-and-optimize = Rever e otimizar
desk-ready-title =
    { $count ->
    [one] ≈ { $size } a poupar em { $count } pasta
    *[other] ≈ { $size } a poupar em { $count } pastas
    }
desk-review-step-allow = O que o Slimmy pode fazer
desk-review-step-allow-detail = Nada muda antes do último passo.
desk-review-step-folders = Pastas
desk-review-step-folders-detail = Comprimido ou partilhado, cada ficheiro fica onde está, e tudo pode ser anulado.
desk-review-step-deletions = Eliminações
desk-review-step-deletions-detail = Só é eliminado o que marcar. Pode ser regenerado, não anulado.
desk-review-step-confirm = Confirmar
desk-review-step-confirm-detail = Como as pastas são movidas e o que cada disco deverá recuperar.
desk-plan-preparing = O plano está a ser preparado a partir da última análise.
desk-last-scan = Última análise { $time }
desk-no-scan-yet = Ainda nenhuma análise
desk-first-scan = Descubra o que pode ser poupado
desk-first-scan-detail = Uma análise apenas lê: mede dependências, compilações e caches e estima quanto a compressão e a partilha poupariam.
desk-rule-warnings = { $count ->
    [0] Todas as regras carregadas
    [one] Não foi possível ler { $count } ficheiro de regras; veja «slimmy config rules».
   *[other] Não foi possível ler { $count } ficheiros de regras; veja «slimmy config rules».
}

desk-stat-storage = Armazenamento
desk-stat-free = { $size } livres
desk-stat-managed = Gerido pelo Slimmy
desk-stat-managed-detail = { $count ->
    [one] { $count } pasta com { $size }
   *[other] { $count } pastas com { $size }
}
desk-stat-saved = Acumulado desde o início
desk-stat-gain = Poupança atual
desk-stat-loss = Perda atual
desk-stat-gain-detail = até { $size } recuperáveis
desk-stat-saved-detail = compressão { $compression }, partilha { $dedup }, medidos
desk-stat-freed = Libertado ao apagar
desk-stat-freed-detail = conteúdo regenerável que escolheu apagar
desk-stat-remaining = Ainda poupável
desk-stat-remaining-detail = estimado a partir da última análise
desk-stat-sizes = Tamanho no disco
desk-stat-sizes-detail = { $logical } de conteúdo
desk-stat-projects = Projetos
desk-stat-projects-detail = { $count } otimizados

desk-chart-title = Espaço ao longo do tempo
desk-chart-label = Espaço poupado e libertado ao longo do tempo, medido: { $size } no total
desk-chart-empty = A curva aparece após as primeiras otimizações.
desk-ecosystems-title = Por ecossistema
desk-ecosystems-legend = No disco · poupável (estimativa)
desk-ecosystems-empty = Execute uma análise para ver para onde vai o espaço.
desk-health-title = Estado do armazenamento
desk-health-nothing = Ainda nada gerido
desk-health-ok = { $count ->
    [one] { $count } pasta servida normalmente
   *[other] { $count } pastas servidas normalmente
}
desk-health-problems = { $count ->
    [one] { $count } pasta precisa de atenção
   *[other] { $count } pastas precisam de atenção
}
desk-native-compression = Compressão do sistema de ficheiros
desk-repair = Reparar
desk-repair-detail = Conclui ou anula as operações interrompidas e volta a servir cada pasta gerida.
desk-recent-title = Atividade recente

desk-allow-compression = Comprimir
desk-allow-compression-detail = Os ficheiros ficam onde estão e leem-se da mesma forma; ocupam menos espaço. Reversível.
desk-allow-dedup = Partilhar ficheiros idênticos
desk-allow-dedup-detail = Os ficheiros idênticos partilham o espaço e continuam independentes. Reversível.
desk-allow-cleanup = Apagar conteúdo regenerável
desk-allow-cleanup-detail = Apenas o que as suas ferramentas reconstroem (dependências, compilações). Irreversível; escolhido um a um.
desk-category-compression = { $count ->
    [one] Compressão · { $count } pasta
   *[other] Compressão · { $count } pastas
}
desk-category-dedup = { $count ->
    [one] Partilha · { $count } grupo
   *[other] Partilha · { $count } grupos
}
desk-category-cleanup = { $count ->
    [one] Eliminação · { $count } pasta
   *[other] Eliminação · { $count } pastas
}
desk-category-docker = { $count ->
    [one] Docker · { $count } ação
   *[other] Docker · { $count } ações
}
desk-category-not-allowed = Não permitido acima: ficam intactos.
desk-allow-docker = Remover dados do Docker não usados
desk-allow-docker-detail = Imagens, contêineres parados e cache de build que nada usa. Volumes nunca são tocados. Escolhidos um a um.
desk-category-access = { $count ->
    [one] Acesso · { $count } pasta
   *[other] Acesso · { $count } pastas
}
desk-cleanup-summary = { $count ->
    [one] { $count } pasta ({ $size }) será apagada.
   *[other] { $count } pastas ({ $size }) serão apagadas.
}
desk-nothing-selected = Nada selecionado: marque no plano abaixo o que deve ser feito.
desk-undo = Anulável: { $value }
desk-irreversible = Irreversível
desk-no-plan = Ainda sem plano
desk-no-plan-detail = Execute uma análise ou prepare uma pré-visualização a partir da última.
desk-plan-empty-detail = Tudo o que foi encontrado já está otimizado, em uso, protegido ou é demasiado pequeno para valer a pena.
desk-plan-total = { $count ->
    [one] { $count } ação, cerca de { $size }
   *[other] { $count } ações, cerca de { $size }
}
desk-optimize-now = Otimizar agora
desk-optimize-amount = Otimizar ≈ { $size }
desk-optimize-project = Otimizar agora
desk-optimize-project-detail = Seleciona o que economiza espaço neste projeto sem apagar nada, para você confirmar no painel. A verificação automática faria isso quando o projeto estivesse parado.
desk-fix-access-hint = Parte desta pasta pertence a outro usuário, geralmente root porque um contêiner Docker a criou. Para evitar isso, execute o contêiner com o seu usuário (user: "$UID:$GID" no Compose).
desk-fix-access-detail = Torna você novamente o dono desta pasta. O sistema pede a senha de administrador; o Slimmy nunca a vê.
desk-fix-all = Devolver tudo ({ $count })
desk-fix-all-detail = Devolve-lhe de uma vez todas as pastas que não foi possível mover. O sistema pede a palavra-passe de administrador no máximo uma vez, e só se outro utilizador for dono de uma parte.
desk-fixed =
    { $count ->
    [one] { $count } pasta voltou a ser sua
    *[other] { $count } pastas voltaram a ser suas
    }
desk-fixed-password =
    { $count ->
    [one] { $count } precisou da palavra-passe de administrador; as outras só tinham de ser reabertas.
    *[other] { $count } precisaram da palavra-passe de administrador; as outras só tinham de ser reabertas.
    }
desk-optimize-them = Otimizá-las agora

desk-projects-empty = Ainda sem projetos
desk-projects-subtitle = { $count ->
    [one] { $count } projeto encontrado pela análise de { $time }
   *[other] { $count } projetos encontrados pela análise de { $time }
}
desk-filter-all = Todos
desk-filter-optimized = Otimizados
desk-filter-savable = Poupáveis
desk-filter-protected = Protegidos
desk-sort-size = Tamanho
desk-sort-savings = Poupança
desk-sort-name = Nome
desk-sort-activity = Atividade
desk-state-protected = protegido
desk-state-optimized = otimizado
desk-state-approved = ainda não otimizado
desk-no-match = Nenhum projeto corresponde
desk-no-match-detail = Altere a pesquisa ou o filtro.
desk-logical = { $size } de conteúdo
desk-before-after = Antes → depois
desk-saved-measured = { $size } poupados, medidos
desk-directories = Pastas
desk-approve = Aprovar para a automação
desk-unapprove = Retirar da automação
desk-approve-detail = O serviço em segundo plano poderá comprimir e partilhar ficheiros aqui, nunca apagar.
desk-protect = Nunca tocar
desk-unprotect = Permitir novamente
desk-protect-detail = O Slimmy nunca alterará nada nesta pasta.
desk-restore-confirm-title = Restaurar { $path }?
desk-restore-confirm-body = Volta a ser uma pasta normal, com exatamente os mesmos ficheiros. Fica brevemente indisponível durante a mudança e precisa de todo o seu tamanho livre no disco.
desk-tech-target = Regra { $rule } · { $ecosystem } · regenerável: { $regenerable } · conteúdo { $logical } · partilhado { $shared } · { $files } ficheiros · indício { $evidence }
desk-tech-project = Git: { $git } · worktree: { $worktree } · monorepo: { $monorepo } · manifestos: { $manifests }
desk-tech-managed = Armazenado em { $location } · { $codec } nível { $level } · { $files } ficheiros · desde { $created }

desk-docker-off = O suporte Docker está desligado
desk-docker-subtitle = Imagens, contentores, volumes e cache de compilação, apenas leitura até à limpeza.
desk-docker-analyze = Analisar o Docker
desk-docker-analyze-title = Analisar o espaço usado pelo Docker
desk-docker-analyze-detail = O Slimmy lê o que o Docker contém e o que o usa. Nada é removido sem a sua confirmação, e os volumes nunca.
desk-docker-failed = Não foi possível ler o Docker
desk-docker-header = Docker { $version } · contexto { $context } · lido { $time }
desk-docker-tab-overview = Visão geral
desk-docker-tab-images = Imagens
desk-docker-tab-containers = Contentores
desk-docker-tab-volumes = Volumes
desk-docker-tab-build-cache = Cache de compilação
desk-docker-tab-builders = Builders
desk-docker-tab-policies = Retenção
desk-docker-tab-protected = Protegidos
desk-docker-tab-cleanup = Pré-visualização da limpeza
desk-docker-images-detail = { $count } imagens, { $unused } só nas não usadas
desk-docker-containers-detail = { $count } contentores, { $stopped } parados
desk-docker-volumes-detail = { $count } volumes, { $unused } não usados
desk-docker-cache-detail = { $size } em uso
desk-docker-engine = Motor
desk-docker-kind = Tipo
desk-docker-desktop = Docker Desktop
desk-docker-rootless = Docker sem root
desk-docker-engine-kind = Docker Engine
desk-storage-driver = Controlador de armazenamento
desk-root-dir = Pasta de dados
desk-log-driver = Controlador de registos
desk-endpoint = Endpoint
desk-exclusive = Só próprio
desk-writable = Escrito
desk-compose = Projeto Compose
desk-current = Atual
desk-configured = configurado
desk-not-configured = nenhum
desk-buildx-missing = O Docker Buildx não está instalado: não é possível listar os builders.
desk-docker-cache-prune = Reduzir a cache de compilação
desk-docker-clean = Limpar
desk-docker-opt-images = Imagens não usadas
desk-docker-opt-containers = Contentores parados
desk-docker-opt-networks = Redes não usadas
desk-docker-opt-build-cache = Cache de compilação acima do orçamento ou mais antiga que o limite
desk-cfg-docker-image-min-age-hours = Manter imagens mais recentes que
desk-cfg-docker-keep-versions-per-repository = Versões mantidas por repositório
desk-cfg-docker-build-cache-budget-bytes = Orçamento da cache de compilação
desk-cfg-docker-build-cache-min-age-hours = Manter cache de compilação mais recente que
desk-cfg-docker-prune-stopped-containers = Remover contentores parados
desk-cfg-docker-prune-unused-networks = Remover redes não usadas

desk-storage-subtitle = Os discos, o que os seus sistemas de ficheiros sabem fazer e cada pasta gerida pelo Slimmy.
desk-volume-usage = { $used } usados de { $total } · { $free } livres
desk-read-only = apenas leitura
desk-removable = amovível
desk-network = rede
desk-cap-compression = compressão
desk-cap-reflink = copy-on-write
desk-cap-fuse = FUSE
desk-cap-sparse = ficheiros esparsos
desk-cap-dedupe-range = partilha de extents
desk-cap-hardlinks = ligações físicas
desk-cap-per-directory = compressão por pasta
desk-backends = Métodos
desk-stability-validated = pronto
desk-stability-experimental = experimental
desk-stability-unavailable = não aqui
desk-backend-reason-not-btrfs = não é um sistema de ficheiros Btrfs
desk-backend-reason-volume-not-writable = apenas leitura ou remoto
desk-backend-reason-dataset-wide-setting = uma definição de todo o dataset, deixada para si
desk-backend-reason-not-ntfs = não é um volume NTFS no Windows
desk-backend-reason-linux-only = apenas Linux
desk-backend-reason-fuse-not-available = o FUSE não está disponível
desk-backend-reason-native-compression-preferred = o sistema de ficheiros comprime por si
desk-backend-reason-no-atomic-extent-sharing = sem partilha segura de extents
desk-backend-reason-no-copy-on-write = sem copy-on-write
desk-no-volumes = Nenhum disco encontrado
desk-no-volumes-detail = O Slimmy não conseguiu listar os sistemas de ficheiros montados.
desk-managed-title = Pastas geridas
desk-disks-title = Saúde dos discos
desk-trim-now = Executar o TRIM agora
desk-content = Conteúdo
desk-verify = Verificar
desk-compact = Compactar
desk-compact-detail = Devolve o espaço que ficheiros eliminados ou reescritos ainda ocupam nos armazenamentos. Nenhum ficheiro muda e as pastas continuam utilizáveis.
desk-compact-done = { $size } recuperados
desk-compact-nothing = Nada que valha a pena recuperar
desk-rewritten-detail = A compressão rende pouco ali e desgasta o disco. Restaurada, volta a ser uma pasta normal que a otimização automática deixa em paz.
desk-left-alone = Pastas deixadas em paz
desk-restore-all = Restaurar tudo
desk-restore-all-body = Cada pasta gerida volta a ser uma pasta normal. Cada uma precisa de todo o seu tamanho livre no disco; as pastas em uso são ignoradas.
desk-fuse-missing = O FUSE não está disponível: as pastas comprimidas não podem ser servidas neste computador.

desk-activity-subtitle = O que está em curso, o que está previsto e cada resultado, medido.
desk-export-csv = Exportar CSV
desk-now-title = Agora
desk-no-job = Nada está em curso nesta aplicação.
desk-scheduled = Previsto
desk-last-cycle = Última verificação automática
desk-interrupted-title = Operações interrompidas
desk-interrupted-detail = Estas pastas estavam a ser movidas quando algo parou. Os dados estão seguros; a reparação conclui ou anula cada operação.
desk-history-all = Tudo
desk-history-done = Concluído
desk-history-failed = Falhado
desk-history-cancelled = Interrompido
desk-failures = { $count } falhadas de { $total } operações
desk-diagnostics = Diagnóstico
desk-config-file = Ficheiro de configuração
desk-data-dir = Dados
desk-rules-dir = Regras
desk-rules = Regras
desk-fuse = FUSE
desk-open-logs = Abrir a pasta de registos
desk-open-data = Abrir a pasta de dados
desk-logs-journal = Quando a sessão inicia o serviço em segundo plano, o seu registo está no journal do sistema (journalctl --user -u slimmy).
desk-log-tail = Últimas linhas do registo

desk-settings-subtitle = As alterações aplicam-se de imediato e chegam ao serviço em segundo plano.
desk-settings-general = Geral
desk-settings-automation = Automação
desk-settings-locations = Locais analisados
desk-settings-exclusions = Exclusões
desk-settings-backends = Métodos de armazenamento
desk-settings-compression = Compressão
desk-settings-dedup = Deduplicação
desk-settings-docker = Docker
desk-settings-performance = Desempenho
desk-settings-notifications = Notificações
desk-settings-appearance = Aparência
desk-settings-language = Idioma
desk-settings-privacy = Privacidade
desk-settings-updates = Atualizações
desk-settings-advanced = Avançado
desk-settings-recovery = Recuperação
desk-settings-general-detail = O serviço em segundo plano faz o trabalho automático; esta aplicação apenas o mostra e lhe dá ordens. Fechar a aplicação nunca o para.
desk-settings-automation-detail = O trabalho automático apenas comprime e partilha ficheiros, apenas nas pastas aprovadas, e nunca apaga nada.
desk-settings-locations-detail = Onde as análises procuram projetos e caches.
desk-settings-exclusions-detail = As pastas protegidas nunca são alteradas. Os padrões escondem totalmente os caminhos das análises.
desk-settings-backends-detail = A forma como o Slimmy comprime depende do sistema de ficheiros. Os métodos prontos têm testes de ponta a ponta; os experimentais têm de ser ativados por si.
desk-settings-compression-detail = Níveis mais altos poupam mais e custam mais CPU na escrita. A leitura continua rápida em qualquer nível.
desk-settings-performance-detail = O trabalho automático afasta-se quando o computador está ocupado, a bateria ou com pouca memória.
desk-settings-language-detail = A interface muda de imediato. «Automático» segue o sistema.
desk-settings-advanced-detail = Tudo isto está também no ficheiro de configuração e através de «slimmy config».
desk-settings-recovery-detail = Se algo correu mal (uma falha, um disco cheio), estas ações levam cada pasta gerida a um estado conhecido.
desk-show-onboarding = Ver novamente o guia de boas-vindas
desk-scan-roots = Pastas a analisar
desk-exclude-patterns = Padrões excluídos das análises
desk-experimental-warning = Os métodos experimentais ainda não foram comprovados em cargas reais. Mantenha cópias do que importa.
desk-see-storage = Ver os métodos de cada disco
desk-codec-zstd = Zstandard (equilibrado)
desk-codec-lz4 = LZ4 (o mais rápido)
desk-codec-none = Nenhum
desk-theme-auto = Como o sistema
desk-theme-light = Claro
desk-theme-dark = Escuro
desk-language-auto = Automático
desk-privacy-title = Sem telemetria
desk-privacy-detail = O Slimmy não recolhe nada nem envia nada sobre si. O seu único pedido de rede é a procura de atualizações, quando a pede ou a ativa.
desk-settings-updates-detail = O Slimmy procura novas versões apenas quando pede, ou uma vez por dia se o ativar abaixo. Pede ao GitHub a lista de versões e não envia nada sobre este computador.
desk-cfg-updates-check-automatically = Procurar novas versões automaticamente
desk-cfg-updates-check-automatically-detail = Uma vez por dia, enquanto a aplicação estiver aberta.
desk-cfg-updates-channel = Versões propostas
desk-update-channel-auto = Recomendado
desk-update-channel-stable = Apenas estáveis
desk-update-channel-pre-release = Também pré-versões
desk-update-installed-version = Versão instalada
desk-update-check = Verificar agora
desk-update-checking = A verificar…
desk-update-last-checked = Última verificação: { $date }
desk-update-install = Instalar a { $version }
desk-update-installing = A instalar a { $version }…
desk-update-restart = Slimmy { $version } está instalado. Reinicie a aplicação para o usar.
desk-update-open-page = Abrir a página de transferência
desk-update-copy-command = Copiar o comando
desk-update-copied = Comando copiado.
desk-update-failed = A atualização falhou: { $reason }
desk-clear-history = Limpar o histórico
desk-open-config = Abrir o ficheiro de configuração
desk-open-rules = Abrir a pasta de regras
desk-cli-hint = Cada definição está também disponível na linha de comandos: «slimmy config set chave valor».
desk-rescue-title = Se o próprio Slimmy não iniciar
desk-rescue-detail = A ferramenta autónoma «slimmy-rescue» lê um armazém diretamente e extrai os seus ficheiros, sem daemon, base de dados ou FUSE.
desk-tray-unavailable = Sem ícone na área de notificação nesta sessão
desk-tray-unavailable-detail = Este ambiente de trabalho não mostra ícones na área de notificação. No GNOME, a extensão AppIndicator adiciona-os; o Slimmy nunca a instala por si. Fechar a janela fecha a aplicação; o serviço em segundo plano continua.

desk-cfg-automation-enabled = Otimização automática
desk-cfg-automation-enabled-detail = Comprimir e partilhar ficheiros nas pastas aprovadas quando o computador está inativo.
desk-cfg-automation-compress = Comprimir
desk-cfg-automation-dedup = Partilhar ficheiros idênticos
desk-cfg-automation-adopt-cold = Mover só as pastas inativas há muito tempo
desk-cfg-automation-adopt-cold-detail = Ativado: só as pastas sem alterações há muito tempo (30 dias por omissão) passam para um armazém comprimido. Desativado: também as sem alterações há algumas horas. Uma pasta em uso nunca é movida, e todas ficam no mesmo sítio.
desk-cfg-automation-scan-interval-minutes = Verificar a cada
desk-cfg-automation-disk-pressure-percent = Avisar quando o espaço livre descer abaixo de
desk-cfg-automation-act-on-disk-pressure = Agir mais cedo quando um disco está quase cheio
desk-cfg-automation-act-on-disk-pressure-detail = Abaixo do limite acima, as pastas sem uso há 15 minutos são comprimidas sem esperar, e o serviço verifica a cada meia hora. Pastas em uso nunca são tocadas.
desk-cfg-automation-compact = Devolver o espaço automaticamente
desk-cfg-automation-compact-detail = Arquivos excluídos ou reescritos ainda ocupam espaço nos armazenamentos comprimidos. O Slimmy o devolve quando há o bastante, mesmo com a otimização automática desativada. As pastas continuam utilizáveis.
desk-cfg-automation-managed-quota-bytes = Espaço máximo gerido pelo Slimmy
desk-cfg-scan-estimate-compression = Estimar a compressão durante as análises
desk-cfg-scan-estimate-compression-detail = Lê amostras de ficheiros para estimar a poupança. Análises mais lentas, estimativas melhores.
desk-cfg-scan-hot-window-secs = Considerar em uso se alterado há menos de
desk-cfg-scan-cold-after-secs = Considerar inativo após
desk-cfg-compression-experimental-backends = Permitir métodos experimentais
desk-cfg-compression-experimental-backends-detail = Por exemplo, a compressão Btrfs e a partilha copy-on-write.
desk-cfg-compression-codec = Método
desk-cfg-compression-level-hot = Nível para projetos ativos
desk-cfg-compression-level-warm = Nível para projetos recentes
desk-cfg-compression-level-cold = Nível para projetos inativos
desk-cfg-compression-min-gain-percent = Ignorar se o ganho for inferior a
desk-cfg-compression-block-size-kib = Tamanho do bloco
desk-cfg-compression-cache-mib = Cache de leitura
desk-cfg-dedup-enabled = Partilhar ficheiros idênticos
desk-cfg-dedup-min-file-size = Ignorar ficheiros menores que
desk-cfg-docker-enabled = Suporte Docker
desk-cfg-docker-enabled-detail = Analisar o Docker e propor limpezas. Desligado, o Slimmy nunca contacta o Docker.
desk-cfg-performance-workers = Tarefas em paralelo
desk-cfg-performance-pause-above-load-percent = Pausar quando o processador estiver ocupado acima de
desk-cfg-performance-pause-on-battery = Pausar a bateria
desk-cfg-performance-min-available-memory-mib = Pausar quando a memória livre descer abaixo de
desk-cfg-notifications-enabled = Notificações
desk-cfg-notifications-on-completion = Quando uma operação termina
desk-cfg-notifications-on-error = Quando algo falha
desk-cfg-notifications-on-disk-pressure = Quando um disco está quase cheio
desk-cfg-notifications-on-disk-wear = Quando um disco se desgasta rápido demais
desk-cfg-notifications-on-cycle-start = Quando uma verificação automática começa
desk-cfg-appearance-theme = Tema
desk-cfg-appearance-text-scale = Tamanho do texto
desk-cfg-appearance-reduce-motion = Reduzir o movimento
desk-cfg-appearance-reduce-motion-detail = Sem animações.
desk-cfg-appearance-tray-icon = Ícone na área de notificação
desk-cfg-appearance-tray-icon-detail = Acesso rápido ao Slimmy a partir da área de notificação. Aplica-se no próximo arranque.
desk-cfg-appearance-show-technical-details = Mostrar detalhes técnicos
desk-cfg-appearance-show-technical-details-detail = Regras, codecs, identificadores e caminhos úteis para perceber ou comunicar um problema.

desk-onb-step = Passo { $step } de { $total }
desk-onb-0-title = Bem-vindo ao Slimmy
desk-onb-0-body = O Slimmy recupera o espaço em disco ocupado por dependências, compilações e caches, sem estragar os seus projetos.
desk-onb-point-compress-title = Comprimir onde as coisas estão
desk-onb-point-compress-body = As pastas ficam no mesmo sítio e leem-se da mesma forma; apenas ocupam menos espaço.
desk-onb-point-dedup-title = Guardar uma só vez os ficheiros idênticos
desk-onb-point-dedup-body = As cópias do mesmo ficheiro partilham o espaço e continuam independentes.
desk-onb-point-undo-title = Tudo se pode anular
desk-onb-point-undo-body = Restaure qualquer pasta como pasta normal a qualquer momento. A eliminação nunca é automática.
desk-onb-point-safe-title = Nada muda sem si
desk-onb-point-safe-body = Primeiro vê o plano. O Slimmy só age nas pastas que aprovar.
desk-onb-1-title = Escolha o idioma
desk-onb-1-body = Pode alterá-lo mais tarde nas definições.
desk-onb-2-title = Os seus discos
desk-onb-2-body = O Slimmy verificou o que cada sistema de ficheiros sabe fazer. Não precisa de perceber os detalhes.
desk-onb-volume-ok = Pode comprimir ({ $method })
desk-onb-volume-native = O sistema de ficheiros pode comprimir
desk-onb-volume-none = Apenas análise
desk-onb-3-title = Procurar espaço a recuperar
desk-onb-3-body = A análise apenas lê. Demora de alguns segundos a alguns minutos.
desk-onb-scan-note = Uma análise não altera nada. Pode pará-la a qualquer momento.
desk-onb-4-title = A analisar…
desk-onb-4-body = Estes números vêm diretamente da análise em curso.
desk-onb-5-title = O que poderia ser poupado
desk-onb-5-body = Estimado a partir de amostras dos seus ficheiros. A poupança real é medida depois.
desk-onb-found = Encontrado
desk-onb-regenerable = Regenerável
desk-onb-regenerable-detail = poderia ser apagado e reconstruído pelas suas ferramentas, apenas se o pedir
desk-onb-docker = Docker
desk-onb-docker-detail = imagens, contêineres e cache de build que nada usa
desk-onb-6-title = O que foi encontrado
desk-onb-6-body = Os tipos de conteúdo e os ecossistemas de onde vêm.
desk-onb-kinds = Tipos de conteúdo
desk-onb-7-title = O que pode o Slimmy fazer?
desk-onb-7-body = A compressão e a partilha são reversíveis. A eliminação fica desligada a menos que a ative.
desk-onb-allowed-note = Pode alterar estas escolhas a qualquer momento.
desk-onb-8-title = O plano
desk-onb-8-body = Cada linha diz o que aconteceria, porquê, quanto deveria poupar e se pode ser anulado. Desmarque o que quer deixar como está.
desk-onb-9-title = Pronto
desk-onb-9-body = O Slimmy vai agora executar as ações selecionadas, uma pasta de cada vez.
desk-onb-optimize-note = As pastas em uso são ignoradas e deixadas para depois. Pode pausar ou parar num ponto seguro.
desk-onb-10-title = A otimizar…
desk-onb-10-body = Cada pasta passa para o seu armazenamento, e cada ficheiro é verificado lá antes de o original ser removido. Os seus ficheiros nunca estão em risco.
desk-onb-11-title = Resultados
desk-onb-11-body = Medidos no disco, antes e depois de cada ação.
desk-onb-12-title = Manter-se leve automaticamente
desk-onb-12-body = O serviço em segundo plano pode fazê-lo por si quando o computador está inativo, apenas nas pastas que aprovar.
desk-onb-automation = Otimização automática
desk-onb-automation-detail = Trabalha quando o computador está inativo; para a bateria ou quando está ocupado.
desk-onb-compress = Comprimir
desk-onb-compress-detail = Reversível.
desk-onb-dedup = Partilhar ficheiros idênticos
desk-onb-dedup-detail = Reversível.
desk-onb-no-folders = Nenhuma pasta de projetos encontrada. Adicione pastas mais tarde nas definições.
desk-onb-cleanup-never = O trabalho automático nunca apaga nada.

desk-tray-open = Abrir o Slimmy
desk-tray-saved = Poupado: { $size }
desk-tray-scan = Analisar agora
desk-tray-pause-job = Pausar a operação
desk-tray-resume-job = Retomar a operação
desk-tray-quit = Sair do Slimmy (o serviço em segundo plano continua)

## Janela, seleção, movimentação de pastas, fechamento

desk-window-minimize = Minimizar
desk-window-maximize = Maximizar
desk-window-restore = Restaurar
desk-window-close = Fechar
desk-onb-scan-roots-note = Somente estas pastas são examinadas. Mantenha aquelas onde ficam seus projetos para uma análise mais rápida.
desk-select-all = Selecionar tudo ({ $count })
desk-select-all-detail = { $selected } selecionadas. As exclusões são escolhidas na própria lista, mais abaixo.
desk-category-selected = { $selected } selecionadas · ≈ { $size }
desk-recommended = Recomendado
desk-migration-title = Como mover as pastas para seus armazenamentos?
desk-migration-copy = Copiar primeiro
desk-migration-copy-detail = Cada pasta é copiada inteira e verificada, depois trocada. Continua utilizável até a troca.
desk-migration-copy-needs = Precisa de até { $needs } de espaço livre; { $free } livres agora.
desk-migration-copy-impossible = Não é possível aqui: precisaria de { $needs } de espaço livre, e só há { $free } livres.
desk-migration-in-place = Economia de espaço
desk-migration-in-place-detail = Os arquivos são movidos em pequenos lotes, cada um verificado antes de excluir os originais: o espaço é liberado aos poucos. Cada pasta fica indisponível enquanto é movida.
desk-migration-in-place-needs = Precisa de cerca de { $needs } de espaço livre. Cancelar só vale quando a pasta atual termina.
desk-migration-reserve = Seja qual for o modo, o Slimmy deixa sempre { $reserve } livres no disco.
desk-migration-choice-auto = Automático
desk-migration-choice-copy = Copiar primeiro
desk-migration-choice-in-place = Economia de espaço
desk-cfg-compression-migration = Movimentação de pastas para os armazenamentos
desk-cfg-compression-migration-detail = Automático poupa espaço: os ficheiros movem-se em pequenos lotes verificados, por isso o disco nunca enche. Copiar primeiro precisa de espaço livre para todo o armazém, mas cada pasta continua utilizável enquanto se move.
desk-cfg-appearance-keep-running = Continuar em segundo plano ao fechar a janela
desk-cfg-appearance-keep-running-detail = Uma operação iniciada aqui continua, e o ícone da bandeja permanece. Saia pelo menu dele. Desativado: fechar a janela encerra o Slimmy.
desk-quit-busy = Sair do Slimmy enquanto ele trabalha?
desk-quit-busy-detail = A operação para no próximo ponto seguro, e então o Slimmy fecha. O que terminou fica feito, e nada fica pela metade.
desk-quit = Sair
desk-notice-continuing = O Slimmy termina a operação em segundo plano e depois fecha. Abra-o de novo para acompanhá-la.

## Disk rings

desk-disk-effect-title = Disco { $disk }
desk-disk-effect-usage = Usado: { $before } → { $after }
desk-disk-effect-estimated = ≈ { $size } de { $total } a recuperar (estimativa)
desk-disk-effect-measured = { $size } de { $total } recuperados (medido)
desk-disk-effect-share = do disco
desk-disk-effect-label = { $disk }: { $share } do disco, uso de { $before } para { $after }

## Updates offered

desk-onb-updates = Avisar-me quando sair uma nova versão
desk-onb-updates-detail = Uma vez por dia, o Slimmy pergunta ao GitHub o número da versão mais recente. Nada sobre si é enviado, e nada é instalado sem si.
desk-restart = Reiniciar agora
desk-update-how = Como atualizar
desk-update-later = Mais tarde

detached-none = Nenhum armazenamento desvinculado.
detached-entry = { $path } — { $state } · { $size } (armazenamento: { $store })
detached-member = Membro do armazenamento para slimmy-rescue: { $member }
detached-identity = Ponto de montagem original encontrado em { $path }.
detached-candidate = Possível ponto de montagem em { $path }. Verifique o caminho antes de vincular.
detached-trash-path = Encontrado na lixeira em { $path }.
detached-discard-hint = Excluir definitivamente: slimmy projects discard { $path }
detached-restore-hint = Recuperar os arquivos em outra pasta: slimmy projects restore { $path } --to <NEW>
detached-aside-hint = Renomear o que está lá e servir de novo os arquivos armazenados: slimmy repair { $path }
detached-recreated = { $path } foi recriada desde então. O Slimmy guarda uma cópia antiga, que ocupa { $size }.
detached-unfinished = A inclusão desta pasta foi interrompida e nunca terminou: a cópia pode conter só uma parte dos arquivos.
detached-original = O resto da pasta original está guardado em { $path }.
detached-relocate-confirm = Vincular o armazenamento de { $from } a { $to }?
detached-relocated = Armazenamento disponível em { $path }.
detached-discard-confirm = Excluir permanentemente a cópia que o Slimmy guarda de { $path } ({ $size })? Esta ação não pode ser desfeita.
detached-discard-kept = A pasta que está agora em { $path } não é alterada.
detached-discarded = Armazenamento de { $path } excluído.
detached-repair-hint = Execute «slimmy projects detached» para consultar os armazenamentos bloqueados e as opções de recuperação.
detached-stale = o processo de montagem parou de responder
detached-interrupted = operação interrompida
detached-trashed = na lixeira
detached-missing = caminho ausente
detached-unavailable = caminho indisponível
detached-offline = desmontado
detached-occupied = recriada desde então
help-projects-detached = Encontrar armazenamentos desvinculados e possíveis novos pontos de montagem
help-projects-relocate = Vincular um armazenamento desvinculado a um novo ponto de montagem
help-projects-discard = Excluir permanentemente a cópia antiga de uma pasta que sumiu ou foi recriada
detached-discard-terminal = Confirme a exclusão em um terminal interativo.

guided-search = Pasta onde procurar pontos de montagem movidos (Enter para ignorar):
guided-review = Revisar os armazenamentos restantes um por um?
guided-actions = Ação para { $path } (número, Enter para ignorar):
guided-relocate-bulk = Vincular os armazenamentos aos caminhos mostrados acima?
guided-title = Armazenamentos desvinculados
guided-find = Pesquisar em outra pasta
guided-relocate = Vincular
guided-relocate-many = Vincular sugestões
guided-choose = Escolher destino
guided-restore-elsewhere = Restaurar em outra pasta
guided-set-aside = Renomear o que está lá e servir de novo os arquivos armazenados
guided-set-aside-confirm = O que está agora em { $path } é renomeado, ao lado, com “.set-aside” no final. Nada é excluído.
guided-set-aside-done = { $path } está disponível de novo. O que estava lá agora está em { $aside }.
guided-new-path = Caminho de destino
guided-discard = Excluir permanentemente
guided-discard-selected = Excluir selecionados
guided-select-discard = Selecionar para exclusão permanente
guided-discard-preview = Excluir permanentemente os arquivos armazenados dos caminhos abaixo? Esta ação não pode ser desfeita.
    { $paths }
guided-export = Exportar uma cópia
guided-exported = Cópia exportada para { $path }.
