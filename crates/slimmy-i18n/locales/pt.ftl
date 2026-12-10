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
notice-action-failed = Uma otimização automática falhou. Nada foi perdido; consulte o registro de atividade.
notice-mount-failed = Não foi possível montar { $path }. Os dados estão seguros; execute “slimmy repair”.
notice-disk-pressure = { $path } está quase cheio: restam { $size }.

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

status-saved = Economizado até agora: { $size }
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
action-docker-remove = Remover recursos do Docker
action-docker-build-cache-prune = Limpar o cache de build do Docker
action-restore = Restaurar
risk-low = baixo
risk-medium = médio
risk-high = alto
reversibility-reversible = sim
reversibility-content-preserving = sim, conteúdo intacto
reversibility-requires-downtime = sim, breve pausa
reversibility-irreversible = não

reason-active = em uso neste momento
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
reason-unsupported = não compatível com este sistema de arquivos
reason-compressible-content = conteúdo compressível
reason-unused-regenerable = regenerável e sem uso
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
phase-optimize-verify = Verificando
phase-optimize-switch = Alternando
phase-optimize-cleanup = Finalizando
phase-restore-prepare = Preparando
phase-restore-export = Restaurando
phase-restore-verify = Verificando
phase-restore-switch = Alternando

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
repair-rolled-back = operação interrompida desfeita
repair-completed = operação interrompida concluída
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
help-repair = Concluir ou desfazer operações interrompidas e trazer de volta os diretórios gerenciados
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
rescue-verify-ok = Cada bloco de { $files } foi lido e corresponde à sua soma de verificação ({ $size }).
