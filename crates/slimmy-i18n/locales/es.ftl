# Slimmy — Español.
# Los nombres de comandos, opciones y claves de configuración no se traducen.

app-name = Slimmy
app-tagline = Más espacio libre en disco, de forma automática y segura.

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

## Recuentos

count-files = { $count ->
    [one] { $count } archivo
   *[other] { $count } archivos
}
count-projects = { $count ->
    [one] { $count } proyecto
   *[other] { $count } proyectos
}
count-directories = { $count ->
    [one] { $count } directorio
   *[other] { $count } directorios
}
count-actions = { $count ->
    [one] { $count } acción
   *[other] { $count } acciones
}
count-warnings = { $count ->
    [one] { $count } advertencia
   *[other] { $count } advertencias
}

## Notificaciones

notice-optimized = Slimmy liberó { $size } en tus carpetas aprobadas.
notice-compacted = Slimmy devolvió { $size } que aún ocupaban archivos eliminados o reescritos.
notice-rewritten = { $path } se reescribe sin parar ({ $size } al día). Le conviene más ser una carpeta normal: Slimmy puede restaurarla.
notice-action-failed = Slimmy no pudo optimizar { $path }. Quedó como estaba; el registro de actividad explica por qué.
notice-mount-failed = No se pudo montar { $path }. Sus datos están a salvo; ejecuta «slimmy repair».
notice-mounts-failed = No se pudieron montar { $count } carpetas gestionadas. Sus datos están a salvo; ejecuta «slimmy repair».
notice-disk-pressure = { $path } está casi lleno: quedan { $size }.
notice-disk-writes = En el disco { $path } se escribe mucho más de lo habitual: unos { $size } al día. «slimmy disk» muestra los detalles.
notice-disk-wear = El disco { $path } se está desgastando. «slimmy disk» muestra los detalles.
notice-cycle-failed = Slimmy no pudo terminar de optimizar. Lo que no se pudo hacer quedó como estaba; el registro de actividad explica por qué.
notice-cycle-started = Slimmy está revisando tus carpetas aprobadas.
time-in = en { $span }
time-ago = hace { $span }
time-soon = en un momento
time-just-now = ahora mismo

## Palabras y etiquetas comunes

label-error = error:
label-warning = aviso:
word-yes = sí
word-no = no
word-free = libres
confirm-choices = [s/N]
confirm-yes = sí
confirm-needs-yes = Este comando necesita una confirmación. Ejecútalo en una terminal o añade --yes cuando hayas comprobado lo que hace.
progress-remaining = quedan unos { $time }
list-more = { $count ->
    [one] … y { $count } más
   *[other] … y { $count } más
}
dry-run-note = No se cambió nada.

## Columnas

column-action = Acción
column-activity = Actividad
column-backend = Método
column-content = Contenido
column-count = Cantidad
column-created = Creación
column-date = Fecha
column-description = Descripción
column-directory = Directorio
column-driver = Controlador
column-duration = Duración
column-ecosystem = Ecosistema
column-estimate = Estimación
column-filesystem = Sistema de archivos
column-free = Libre
column-fuse = FUSE
column-gc = Limpieza automática
column-id = ID
column-image = Imagen
column-kind = Tipo
column-last-used = Último uso
column-location = Ubicación
column-name = Nombre
column-native-compression = Compresión nativa
column-number = N.º
column-on-disk = En disco
column-outcome = Resultado
column-project = Proyecto
column-projects = Proyectos
column-protection = Protegido por
column-ratio = Proporción
column-reflink = Copia en escritura
column-regenerable = Regenerable
column-reversibility = Reversible
column-risk = Riesgo
column-rule = Regla
column-savable = Ahorro posible
column-saved = Ahorrado
column-selected = Sel.
column-source = Origen
column-state = Estado
column-target = Destino
column-unused = Sin usar
column-used-by = Usado por
column-volume = Volumen

## Análisis

scan-title = Análisis
scan-summary = { $projects ->
    [one] { $files } archivos analizados en { $time }, { $projects } proyecto encontrado.
   *[other] { $files } archivos analizados en { $time }, { $projects } proyectos encontrados.
}
scan-incomplete = El análisis se interrumpió: estas cifras son parciales.
scan-on-disk = Dependencias, resultados de compilación y cachés en disco: { $size }
scan-savable = Ahorro posible sin borrar nada: { $size }
scan-savable-detail = compresión { $compression }, deduplicación { $dedup }
scan-regenerable = Contenido regenerable que podría borrarse si lo pides: { $size }
scan-estimates-note = Son estimaciones a partir de muestras. El ahorro real se mide después de cada operación.
scan-next-step = Ejecuta «slimmy optimize --dry-run» para ver el plan o «slimmy optimize» para llevarlo a cabo.

## Estado

status-saved = Acumulado desde el principio, medido en cada operación: { $size }
status-gain-now = Espacio ahorrado ahora mismo: { $size }
status-loss-now = Los almacenes ocupan { $size } más que sus archivos
status-unmeasured = { $count ->
    [one] 1 carpeta no se cuenta: no está montada, o la montó una versión anterior de Slimmy.
   *[other] { $count } carpetas no se cuentan: no están montadas, o las montó una versión anterior de Slimmy.
}
status-store-bigger = { $path } ocupa { $disk } para { $content } de archivos
status-waste = Se pueden recuperar hasta { $size }
status-compact-hint = `slimmy compact --all` lo devuelve ya; el servicio lo hace solo cuando hay suficiente.
status-rewritten = { $path } se reescribe demasiado para un almacén: { $written } al día para { $content } de archivos
status-rewritten-hint = `slimmy projects restore { $path }` la convierte de nuevo en una carpeta normal, que la optimización automática dejará en paz.
status-saved-detail = compresión { $compression }, deduplicación { $dedup }
status-freed-cleanup = liberado al borrar contenido regenerable: { $size }
status-managed = { $count ->
    [one] { $count } directorio gestionado, { $served } disponible
   *[other] { $count } directorios gestionados, { $served } disponibles
}
status-repair-hint = Ejecuta «slimmy repair» para recuperarlos.
status-automation-off = La optimización automática está desactivada. Actívala con «slimmy config set automation.enabled true».
status-last-scan = Último análisis { $time }: aún se pueden ahorrar { $size }.
status-no-scan = Aún no hay ningún análisis. Ejecuta «slimmy scan».
state-managed = gestionado
state-excluded = excluido
state-disabled = desactivada
state-mounted = disponible
state-not-mounted = sin montar
state-stale = servicio de montaje detenido
state-obstructed = hay otra cosa en esta ruta
state-migrating = operación interrumpida
state-native = comprimido por el sistema de archivos

## Plan y ejecución

plan-title = Plan
plan-empty = Ahora mismo no hay nada que merezca la pena hacer.
plan-selected = { $count ->
    [one] { $count } acción seleccionada, unos { $size } de ahorro.
   *[other] { $count } acciones seleccionadas, unos { $size } de ahorro.
}
plan-unselected = { $count ->
    [one] Se ofrece { $count } acción sin seleccionar; elígela con «slimmy apply --only».
   *[other] Se ofrecen { $count } acciones sin seleccionar; elígelas con «slimmy apply --only».
}
plan-skipped = { $count ->
    [one] { $count } directorio dejado fuera:
   *[other] { $count } directorios dejados fuera:
}
plan-next-step = Ejecuta «slimmy apply» para llevar a cabo las acciones seleccionadas.
apply-title = Resultados
apply-nothing = Nada que hacer.
apply-no-plan = no hay ningún plan guardado; ejecuta antes «slimmy plan»
apply-unknown-action = el plan no tiene ninguna acción número { $number }
apply-downtime-note = Cada directorio deja de estar disponible un momento mientras se mueve. Los directorios en uso se omiten.
apply-confirm = { $count ->
    [one] ¿Llevar a cabo { $count } acción (unos { $size })?
   *[other] ¿Llevar a cabo { $count } acciones (unos { $size })?
}
apply-saved = { $size } ahorrados en { $time }.
apply-measured-note = Los tamaños se miden en disco antes y después de cada acción.
apply-failures = { $count ->
    [one] Falló { $count } acción. No se perdió nada; «slimmy history» tiene los detalles.
   *[other] Fallaron { $count } acciones. No se perdió nada; «slimmy history» tiene los detalles.
}
cleanup-explanation = Borrar es lo único que Slimmy no puede deshacer. Solo tus herramientas pueden reconstruir estos directorios (instalando o compilando de nuevo).
cleanup-not-asked = No hay nadie para elegir los borrados, así que no se ha seleccionado ninguno. Para hacerlos, ejecuta «slimmy plan --cleanup» y luego «slimmy apply --only» con sus números.
cleanup-confirm = { $count ->
    [one] ¿Borrar también { $count } directorio regenerable ({ $size })?
   *[other] ¿Borrar también { $count } directorios regenerables ({ $size })?
}
outcome-done = hecho
outcome-skipped = omitido
outcome-failed = fallido
outcome-cancelled = cancelado

action-compress-native = Comprimir con el sistema de archivos
action-adopt-into-store = Comprimir
action-dedup-files = Compartir archivos idénticos
action-clean-directory = Borrar
action-prune-cache = Podar con su herramienta
action-clean-variants = Borrar compilaciones antiguas
action-docker-remove = Quitar recursos de Docker
action-docker-build-cache-prune = Purgar la caché de compilación de Docker
action-restore = Restaurar
action-compact = Compactar
action-fix-access = Devolverte los archivos
risk-low = bajo
risk-medium = medio
risk-high = alto
reversibility-reversible = sí
reversibility-content-preserving = sí, contenido intacto
reversibility-requires-downtime = sí, pausa breve
reversibility-irreversible = no

reason-active = en uso ahora mismo
reason-deleted-instead = borrado en su lugar
reason-rebuilt-on-next-build = en uso: si se borra, la próxima compilación lo reconstruye
reason-unmovable = una parte pertenece a otro usuario (a menudo un contenedor Docker)
reason-failed-before = falló la última vez y no ha cambiado desde entonces
reason-already-managed = ya gestionado
reason-changed = cambió desde el análisis
reason-disabled = desactivado en la configuración
reason-experimental-backend = necesita un método experimental (desactivado por defecto)
reason-link-source = otros directorios enlazan hacia él
reason-no-executor = Docker no está disponible
reason-not-approved = fuera de las carpetas aprobadas
reason-not-worth-it = ahorro demasiado pequeño
reason-protected = excluido por ti
reason-recently-used = usado recientemente
reason-left-alone = se deja como está: se reescribe demasiado para un almacén
reason-unsupported = no compatible con este sistema de archivos
reason-compressible-content = contenido comprimible
reason-unused-regenerable = regenerable y sin usar
reason-worktree-orphaned = su worktree se quitó del repositorio: nada volverá a compilarlo
reason-worktree-branch-deleted = la rama de su worktree se borró, normalmente tras fusionarla
reason-rebuildable-cache = caché de la herramienta, se reconstruye sola
reason-tool-prune = solo lo que ya no se usa, por la propia herramienta
reason-superseded-builds = compilaciones antiguas sustituidas por otras más recientes y sin usar desde hace una semana
estimate-after-run = se mide después
reason-duplicate-content = archivos idénticos

kind-dependencies = dependencias
kind-build-artifacts = resultados de compilación
kind-project-cache = caché del proyecto
kind-global-cache = caché compartida
kind-toolchain = cadena de herramientas
tier-hot = activo
tier-warm = reciente
tier-cold = inactivo

ecosystem-rust = Rust
ecosystem-javascript = JavaScript
ecosystem-php = PHP
ecosystem-python = Python
ecosystem-cpp = C y C++
ecosystem-jvm = Java y JVM
ecosystem-go = Go
ecosystem-dotnet = .NET
ecosystem-swift = Swift
ecosystem-zig = Zig
ecosystem-dart = Dart y Flutter
ecosystem-ruby = Ruby
ecosystem-elixir = Elixir
ecosystem-android = Android
ecosystem-docker = Docker

backend-slimstore-fuse = Almacén de Slimmy
backend-btrfs-compression = Compresión de Btrfs
backend-zfs-compression = Compresión de ZFS
backend-ntfs-compression = Compresión de NTFS
backend-reflink-dedup = compartición por copia en escritura

phase-scan-volumes = Revisando los discos
phase-scan-discover = Buscando proyectos
phase-scan-measure = Midiendo
phase-scan-estimate = Estimando el ahorro
phase-scan-duplicates = Buscando archivos idénticos
phase-scan-done = Análisis terminado
phase-optimize-prepare = Preparando
phase-optimize-import = Comprimiendo
phase-optimize-move = Moviendo archivos por lotes
phase-optimize-verify = Verificando
phase-optimize-switch = Cambiando
phase-optimize-cleanup = Terminando
phase-restore-prepare = Preparando
phase-restore-export = Restaurando
phase-restore-verify = Verificando
phase-restore-switch = Cambiando
phase-compact = Compactando
phase-repair-search = Buscando puntos de montaje movidos

warning-permission-denied = acceso denegado
warning-unreadable = no se pudo leer
warning-not-a-directory = no es un directorio
warning-skipped-mount = otro sistema de archivos, no se recorrió
warning-skipped-other-user = pertenece a otro usuario
warning-too-deep = anidamiento demasiado profundo
warning-more-warnings = más advertencias sin listar

## Proyectos y directorios gestionados

projects-title = Proyectos
managed-title = Directorios gestionados
managed-none = Slimmy aún no gestiona ningún directorio.
projects-approved = Aprobados para la optimización automática
projects-excluded = Nunca se tocan
projects-added = { $path } queda aprobado para la optimización automática.
projects-add-excluded = { $path } está excluido; quítalo antes de scan.protected
projects-excluded-done = Slimmy nunca tocará nada dentro de { $path }.
projects-excluded-managed = { $count ->
    [one] { $count } directorio que contiene ya está gestionado y sigue así; restáuralo con «slimmy projects restore».
   *[other] { $count } directorios que contiene ya están gestionados y siguen así; restáuralos con «slimmy projects restore».
}
restore-done = { $path } vuelve a ser un directorio normal ({ $size }, { $time }).
restore-left-alone = La optimización automática la dejará en paz (automation.skip).
restore-left = { $count ->
    [one] { $count } directorio sigue gestionado.
   *[other] { $count } directorios siguen gestionados.
}

## Compresión y deduplicación

compression-title = Compresión
compression-saved = Ahorrado por compresión, medido: { $size }
compression-settings = Códec { $codec }; niveles: activo { $hot }, reciente { $warm }, inactivo { $cold }
compression-now = Contenido gestionado: { $content }, almacenado en { $disk }.
dedup-title = Deduplicación
dedup-disabled = La deduplicación está desactivada en la configuración.
dedup-saved = Ahorrado al compartir archivos idénticos, medido: { $size }
dedup-found = Último análisis ({ $time }): { $files } archivos idénticos en { $groups } grupos, unos { $size } por compartir.
dedup-explanation = Los archivos idénticos comparten su almacenamiento y siguen siendo independientes: cambiar uno nunca cambia otro.

## Verificación y reparación

compact-offline-note = Un directorio deja de estar disponible un momento mientras se compacta su almacén. Los directorios en uso se omiten.
compact-done = { $path }: { $size } recuperados.
compact-total = Total recuperado: { $size }.
update-checking = Buscando una nueva versión…
update-up-to-date = Slimmy { $version } es la última versión.
update-none-published = Todavía no se ha publicado ninguna versión en este canal.
update-available = Slimmy { $version } está disponible (instalada: { $current }).
update-notes = Novedades: { $url }
update-confirm = ¿Instalar Slimmy { $version } ahora?
update-installing = Instalando Slimmy { $version }…
update-installed = Slimmy { $version } está instalado.
update-daemon-restarted = El daemon usa ahora la nueva versión. Los directorios gestionados siguieron accesibles todo el tiempo.
update-daemon-restart-failed = No se pudo reiniciar el daemon ({ $reason }). Reinícialo con slimmy daemon stop y luego slimmy daemon start.
update-how-package = Esta copia se instaló desde un paquete. Actualízala con:
update-how-page = Esta copia se actualiza igual que se instaló. Descarga la nueva versión desde:
update-how-source = Esta copia se compiló desde el código fuente o se copió a mano. Descarga la nueva versión desde:
update-check-only = Instálala con slimmy update.
verify-offline-note = Un directorio deja de estar disponible un momento mientras se verifica. Los directorios en uso se omiten.
verify-ok = { $path }: intacto ({ $blocks } bloques, { $size }).
verify-damaged = { $count ->
    [one] { $path }: { $count } problema encontrado.
   *[other] { $path }: { $count } problemas encontrados.
}
verify-summary-damaged = { $count ->
    [one] { $count } problema encontrado; afecta a los archivos listados arriba
   *[other] { $count } problemas encontrados; afectan a los archivos listados arriba
}
repair-nothing = Nada que reparar.
repair-elsewhere = { $path }: aquí no hay ninguna carpeta gestionada. Esta carpeta solo se usa para buscar puntos de montaje movidos.
repair-rolled-back = operación interrumpida deshecha
repair-completed = operación interrumpida terminada
repair-returned-incomplete = devuelto a su sitio, pero se perdieron archivos en un traslado fallido: reinstálalo con su herramienta
repair-mounted = disponible
repair-not-mounted = no se pudo montar
repair-stale = el servicio de montaje no responde
repair-failed = fallido

## Daemon

daemon-running = El daemon está en marcha (proceso { $pid }, desde { $since }).
daemon-not-running = El daemon no está en marcha.
daemon-already-running = El daemon ya está en marcha.
daemon-started = El daemon está en marcha.
daemon-stopped = El daemon está detenido.
daemon-stopped-mounts = { $count ->
    [one] { $count } directorio gestionado sigue disponible. Nada lo vigila hasta que el daemon vuelva a funcionar.
   *[other] { $count } directorios gestionados siguen disponibles. Nada los vigila hasta que el daemon vuelva a funcionar.
}
daemon-stop-timeout = el daemon no se detuvo a tiempo; puede que esté terminando una operación
daemon-executable-missing = no se encontró el programa slimmyd junto a slimmy ni en el PATH
daemon-installed = El daemon se inicia ahora con tu sesión.
daemon-uninstalled = El daemon ya no se inicia con tu sesión.
daemon-uninstall-warning = { $count ->
    [one] { $count } directorio gestionado necesita el daemon tras un reinicio. Sin él, ejecuta «slimmy repair» para dejarlo disponible.
   *[other] { $count } directorios gestionados necesitan el daemon tras un reinicio. Sin él, ejecuta «slimmy repair» para dejarlos disponibles.
}
daemon-uninstall-confirm = ¿Dejar de iniciar el daemon con tu sesión?
daemon-working = Trabajando: { $job }
daemon-holding = En espera: { $reason }
daemon-idle = En reposo, vigilando las carpetas aprobadas.
daemon-idle-manual = En reposo. La optimización automática está desactivada.
daemon-paused = El trabajo automático está en pausa hasta «slimmy resume».
daemon-paused-until = El trabajo automático está en pausa hasta { $time }.
daemon-resumed = El trabajo automático continúa.
daemon-next-cycle = Próxima comprobación: { $time }
daemon-disk-pressure = { $path } está casi lleno.
pause-mounts-note = Los directorios gestionados siguen disponibles durante la pausa.
job-scan = análisis
job-apply = optimización
job-restore = restauración
job-compact = devolución de espacio
job-automatic = optimización automática
holding-paused = en pausa
holding-on-battery = con batería
holding-busy = el equipo está ocupado
holding-low-memory = poca memoria
service-not-installed = No se inicia con tu sesión («slimmy daemon install»).
service-installed = Configurado para iniciarse con tu sesión.
service-running = Iniciado por tu sesión.
service-unavailable = No hay gestor de servicios en esta sesión; inícialo con «slimmy daemon start».
config-reload-failed = El daemon en marcha no adoptó la nueva configuración; reinícialo.

## Docker

docker-title = Docker { $version } ({ $context })
docker-disabled = La compatibilidad con Docker está desactivada (docker.enabled).
docker-not-found = no se encontró ningún daemon de Docker para este usuario
docker-images = Imágenes
docker-containers = Contenedores
docker-volumes = Volúmenes
docker-networks = Redes
docker-build-cache = Caché de compilación
docker-builders = Builders
docker-anonymous = anónimo
docker-count-resources = { $count ->
    [one] { $count } recurso
   *[other] { $count } recursos
}
docker-volumes-note = Los volúmenes se listan a título informativo. Slimmy nunca borra uno si no lo nombras.
docker-volumes-never = Los volúmenes nunca forman parte de una limpieza.
docker-coolify = Aquí funciona Coolify, que hace su propia limpieza: las imágenes etiquetadas, los contenedores y las redes se le dejan a él.
docker-advice-title = Recomendaciones
docker-cleanup-title = Limpieza de Docker
docker-cleanup-empty = Nada que quitar: todo está en uso, es reciente o está protegido.
docker-cleanup-cache = Caché de compilación que se puede purgar: unos { $size }
docker-cleanup-estimate = Se liberarían como mucho { $size } (las capas compartidas con imágenes que se conservan se quedan).
docker-cleanup-kept = { $count ->
    [one] Se conserva { $count } recurso sin usar:
   *[other] Se conservan { $count } recursos sin usar:
}
docker-cleanup-confirm = { $count ->
    [one] ¿Quitar { $count } elemento? No se puede deshacer.
   *[other] ¿Quitar { $count } elementos? No se puede deshacer.
}
docker-cleanup-done = { $size } liberados, medidos.
docker-cache-summary = { $size } en { $count } registros, { $in_use } en uso.
docker-cache-gc-hint = Para mantener la caché acotada de forma permanente, activa la limpieza automática de BuildKit: «slimmy docker cache gc --budget 20GB».
docker-cache-prune-confirm = ¿Purgar ahora la caché de compilación? Las próximas compilaciones reconstruirán lo que necesiten.
docker-gc-needs-budget = indica un presupuesto con --budget (por ejemplo 20GB) o define docker.build_cache_budget_bytes
docker-gc-desktop = Docker Desktop guarda este ajuste en sus propias preferencias (Settings, Docker Engine); Slimmy no lo edita
docker-gc-unchanged = La limpieza automática ya está configurada así.
docker-gc-validated = Comprobado con dockerd --validate.
docker-gc-not-validated = dockerd no está disponible aquí para comprobar este archivo.
docker-gc-confirm = ¿Escribir { $path }?
docker-gc-written = Escrito.
docker-gc-backup = El archivo anterior se conserva como { $path }.
docker-gc-restart = Docker lee este archivo al arrancar. Slimmy no reinicia Docker: hazlo cuando detener tus contenedores sea aceptable.
docker-gc-how-to-write = No se escribió nada. Añade --write para cambiar el archivo (se conserva una copia de seguridad).
docker-protect-title = Nunca se quita en una limpieza
docker-protect-labels = Etiquetas
docker-protect-images = Imágenes
docker-protect-compose = Proyectos de Compose
docker-protect-always = También se conserva siempre: todo lo que está en uso, las imágenes recientes y las versiones más nuevas de cada repositorio.
docker-protect-remove-what = indica qué quitar: --label, --image o --compose-project
docker-volumes-remove-warning = Un volumen contiene datos que nada puede reconstruir. Estos se borrarán si nada los usa ni los protege:
docker-volumes-remove-confirm = { $count ->
    [one] ¿Borrar { $count } volumen para siempre?
   *[other] ¿Borrar { $count } volúmenes para siempre?
}
docker-kind-image = imagen
docker-kind-container = contenedor
docker-kind-network = red
docker-kind-volume = volumen
docker-outcome-removed = quitado
docker-outcome-gone = ya no existía
docker-outcome-protected = protegido
docker-outcome-in-use = en uso
docker-outcome-refused = rechazado
docker-outcome-failed = fallido
protection-in-use = en uso
protection-builtin = integrado
protection-label = etiqueta
protection-pinned = patrón de imagen
protection-compose-project = proyecto de Compose
protection-coolify = Coolify
protection-recent = reciente
protection-rollback = conservado para volver atrás
advice-coolify-manages-cleanup = Coolify limpia Docker por su cuenta; déjalo y usa Slimmy para la caché de compilación.
advice-log-rotation = Con este controlador de registros, los registros de los contenedores crecen sin límite si no se define max-size.
advice-build-cache-over-budget = La caché de compilación supera su presupuesto.
advice-build-cache-large = La caché de compilación es grande; ponle un presupuesto.
advice-builder-without-gc = Este builder no tiene limpieza automática.
advice-large-image = Imagen grande; una base más ligera o una compilación por etapas ayudaría.
advice-stopped-containers = Hay contenedores detenidos que guardan datos.
advice-unused-volumes-review = Hay volúmenes sin usar que guardan datos; revísalos tú con «slimmy docker volumes».
advice-native-compression-possible = El almacenamiento de Docker está en un sistema de archivos capaz de comprimir.
advice-remote-context = Este contexto es otra máquina: su disco no es este.

## Historial, configuración, diagnóstico

history-title = Historial
history-empty = Aún no se ha hecho nada.
history-clear-confirm = ¿Olvidar todo el historial, incluidos los contadores de ahorro?
history-cleared = { $count ->
    [one] { $count } entrada eliminada.
   *[other] { $count } entradas eliminadas.
}
rules-builtin = integrada
rules-user = tuya
doctor-config = Configuración
doctor-rules = Reglas de detección
doctor-fuse = FUSE
doctor-mount-helper = Servicio de montaje
doctor-fusermount = fusermount
doctor-state = Base de datos de estado
doctor-volume = Volumen
doctor-disk = Disco
doctor-managed = Directorios gestionados
doctor-service = Servicio
doctor-daemon = Daemon
doctor-docker = Docker
doctor-fuse-missing = no disponible: aquí no se pueden servir almacenes comprimidos
doctor-helper-missing = no se encontró el programa slimmy-fs junto a slimmy ni en el PATH
doctor-fusermount-missing = no encontrado; instala el paquete fuse3
doctor-daemon-running = en marcha
doctor-healthy = Todo parece estar en buen estado.
doctor-problems = Se encontraron problemas; mira las líneas marcadas con ✗.

## Benchmark, desinstalación, manual

benchmark-missing = la herramienta slimmy-bench no está instalada; viene con el repositorio de código (cargo build -p slimmy-benchmarks)
uninstall-managed = { $count ->
    [one] Slimmy aún gestiona { $count } directorio:
   *[other] Slimmy aún gestiona { $count } directorios:
}
uninstall-choose = elige --restore-all para convertirlos de nuevo en directorios normales, o --leave-managed para dejarlos como están
uninstall-confirm = ¿Quitar el servicio de Slimmy y detener su daemon?
uninstall-history-exported = Historial guardado en { $path }.
uninstall-restored = { $path } restaurado.
uninstall-stopped = La desinstalación se detiene aquí para que todo siga accesible. Libera espacio o cierra los programas que usan estos directorios y vuelve a intentarlo.
uninstall-done = El servicio se ha quitado y el daemon está detenido.
uninstall-left-managed = { $count ->
    [one] { $count } directorio sigue gestionado.
   *[other] { $count } directorios siguen gestionados.
}
uninstall-recovery = Siguen disponibles hasta el próximo reinicio. Después, «slimmy repair» o la herramienta independiente «slimmy-rescue» pueden leerlos; conserva una de las dos.
uninstall-data-kept = Los datos de Slimmy se conservan en { $path }; nunca se borran por ti.
uninstall-packages = Quita los programas con la herramienta con la que los instalaste.
man-written = { $count ->
    [one] { $count } página escrita en { $path }.
   *[other] { $count } páginas escritas en { $path }.
}

## Errores

error-io = Falló una operación con un archivo.
error-permission-denied = Permiso denegado.
error-not-found = No encontrado.
error-no-space = No hay suficiente espacio libre.
error-config = La configuración no es válida.
error-invalid = No se puede hacer tal como se pidió.
error-unsupported = No compatible aquí.
error-busy = Algo está en uso.
error-integrity = Falló una comprobación de integridad.
error-cancelled = Cancelado.
error-refused = Rechazado por una regla de seguridad.
error-protocol = El daemon y este programa no se entienden.
error-docker = Docker informó de un problema.
error-db = La base de datos de estado informó de un problema.
error-daemon-unavailable = El daemon no está en marcha.
error-network = Una solicitud de red ha fallado.
hint-busy = Cierra los programas que lo usan, o espera a que termine la operación en curso, y vuelve a intentarlo.
hint-daemon-unavailable = Inícialo con «slimmy daemon start».
hint-no-space = No se cambió nada. Libera espacio y vuelve a intentarlo.
hint-protocol = Reinicia el daemon para que ambos tengan la misma versión.
hint-integrity = Esta comprobación no cambió nada. Restaura los archivos afectados desde su origen.

## Descripciones de los comandos

help-scan = Encontrar lo que ocupa espacio y estimar lo que se puede ahorrar, sin cambiar nada
help-status = Mostrar lo que gestiona Slimmy, lo que ha ahorrado y lo que hace el daemon
help-optimize = Analizar, mostrar el plan y llevarlo a cabo tras confirmarlo
help-plan = Crear el plan del último análisis y guardarlo para «slimmy apply»
help-apply = Llevar a cabo el plan guardado por «slimmy plan»
help-projects = Proyectos y directorios: listar, aprobar, excluir, restaurar
help-projects-list = Proyectos del último análisis y directorios que gestiona Slimmy
help-projects-add = Aprobar una carpeta para la optimización automática
help-projects-exclude = No tocar nunca nada dentro de una carpeta
help-projects-restore = Convertir los directorios gestionados de nuevo en directorios normales
help-compression = Compresión transparente
help-compression-status = Mostrar el estado actual y el ahorro medido
help-dedup = Deduplicación
help-dedup-status = Mostrar el estado actual y el ahorro medido
help-daemon = El servicio en segundo plano
help-daemon-start = Iniciar el servicio en segundo plano
help-daemon-stop = Detenerlo; los directorios gestionados siguen disponibles
help-daemon-status = Mostrar lo que está haciendo
help-daemon-install = Iniciarlo con tu sesión a partir de ahora
help-daemon-uninstall = Dejar de iniciarlo con tu sesión
help-pause = Pausar el trabajo automático
help-resume = Dejar que el trabajo automático continúe
help-docker = Docker y BuildKit: análisis y limpieza selectiva
help-docker-scan = Listar imágenes, contenedores, volúmenes, redes y caché de compilación con lo que protege a cada uno
help-docker-status = Resumir el uso de disco de Docker y las recomendaciones
help-docker-cleanup = Quitar las imágenes sin usar y, si se pide, los contenedores detenidos y las redes sin usar
help-docker-protect = Mostrar o cambiar lo que una limpieza nunca quita
help-docker-cache = Caché de compilación: uso, purga y limpieza automática de BuildKit
help-docker-cache-status = Mostrar la caché de compilación y los builders
help-docker-cache-prune = Pedir a BuildKit que purgue su caché ahora
help-docker-cache-gc = Activar la limpieza automática de BuildKit en el daemon.json de Docker
help-docker-volumes = Listar los volúmenes; borrar solo los nombrados expresamente
help-history = Lo que se hizo, con tamaños medidos
help-config = Leer o cambiar la configuración
help-config-show = Mostrar toda la configuración
help-config-get = Mostrar un valor
help-config-set = Cambiar un valor; el resultado se valida antes de guardarse
help-config-path = Mostrar dónde está el archivo de configuración
help-config-rules = Listar las reglas de detección, integradas y tuyas
help-doctor = Comprobar que este equipo y esta instalación están en buen estado
help-verify = Releer cada bloque almacenado y comprobarlo
help-compact = Recuperar el espacio de los datos que los directorios gestionados ya no usan
help-update = Buscar una nueva versión de Slimmy e instalarla
help-repair = Terminar o deshacer las operaciones interrumpidas y recuperar los directorios gestionados
help-tune = Ajustes de las herramientas que evitan ocupar espacio
help-tune-list = Los ajustes ofrecidos para las herramientas de este equipo y su estado
help-tune-apply = Aplicar uno en el archivo de configuración de la herramienta, recordando lo que había
help-tune-undo = Volver a poner lo que había antes de que Slimmy lo cambiara
help-disk = El desgaste de los discos y lo que se escribe en ellos cada día
help-disk-trim = Comunicar ahora a los discos el espacio liberado; el sistema pide el administrador
tune-title = Ajustes de las herramientas
disk-none = Aquí no se puede examinar ningún disco local. Esto solo funciona en Linux.
disk-volumes = Volúmenes: { $paths }
disk-trim-supported = TRIM: compatible
disk-trim-blocked = TRIM: el disco lo admite, pero una capa superior (casi siempre el cifrado) no lo transmite
disk-trim-unsupported = TRIM: no compatible
disk-wear = Desgaste: { $percent } de la resistencia prevista ya consumida
disk-wear-unknown = Desgaste: desconocido. El disco no lo indica o falta UDisks (versión 2.10 o posterior para discos NVMe).
disk-lifetime-written = Escrito durante toda su vida: { $size }
disk-written-per-day = Escrito cada día: { $size } de media
disk-written-unknown = Escrito cada día: aún no se sabe. El servicio de Slimmy lo cuenta por días completos.
disk-slimmy-per-day = Las carpetas que sirve Slimmy escriben unos { $size } al día, en todos los discos juntos.
disk-alert-worn = Este disco ha consumido { $percent } de su resistencia prevista. Haga copia de lo importante y prevea sustituirlo.
disk-alert-wearing-fast = Este disco se desgasta deprisa. Al ritmo observado, meses restantes hasta el final de su resistencia prevista: unos { $months }. Es una estimación.
disk-alert-unusual-writes = Se escribe mucho más de lo habitual: unos { $size } al día en los últimos 3 días, frente a { $usual } antes.
disk-schedule-on = El sistema ejecuta TRIM por su cuenta, normalmente una vez por semana.
disk-schedule-off = El sistema no ejecuta TRIM por su cuenta.
disk-schedule-last = Último TRIM: { $when }
disk-trim-password = Es el sistema quien ejecuta TRIM y puede pedir la contraseña de administrador. Slimmy nunca la ve.
disk-trim-done = TRIM terminado. Espacio comunicado a los discos como libre: { $size }.
disk-trim-hint = Se han liberado { $size }. Para comunicarlo al SSD ahora, sin esperar al próximo TRIM del sistema: slimmy disk trim
tune-empty = No se ofrece ningún ajuste para las herramientas de este equipo.
tune-applied = { $id }: aplicado en { $file }. «slimmy tune undo { $id }» vuelve a poner lo que había.
tune-undone = { $id }: { $file } está como antes.
tune-column-id = Ajuste
tune-column-setting = Efecto
tune-column-state = Estado
tune-state-available = sin aplicar
tune-state-applied = aplicado por Slimmy
tune-state-already = ya aplicado por usted
tune-note = Cada ajuste cambia una sola clave del archivo de la herramienta; el resto del archivo se conserva.
tuning-rust-dev-line-tables-only = Compilaciones de depuración de Rust más ligeras
tuning-rust-dev-line-tables-only-detail = Las compilaciones de depuración conservan los números de línea de los backtraces y omiten el resto de la información de depuración: la salida es más pequeña. Los depuradores muestran menos variables. Se aplica a todos los proyectos, antes que su propio Cargo.toml.
tuning-javascript-yarn-global-cache = Una sola caché de Yarn para todos los proyectos
tuning-javascript-yarn-global-cache-detail = Yarn 2 y 3 copian cada paquete en el .yarn/cache de cada proyecto; este ajuste comparte una sola caché. Yarn 4 ya lo hace. El .yarnrc.yml de un proyecto sigue decidiendo por él.
help-benchmark = Ejecutar los benchmarks reproducibles (necesita la herramienta slimmy-bench)
help-uninstall = Preparar la retirada de Slimmy sin perder el acceso a ningún dato
help-completions = Mostrar un script de autocompletado para la shell
help-man = Escribir las páginas del manual

## Herramienta de rescate (slimmy-rescue)

rescue-about = Extraer los archivos de un almacén de Slimmy sin Slimmy, su servicio ni su base de datos
rescue-help-find = Listar los almacenes de este usuario
rescue-help-info = Describir un almacén y comprobar que su estructura se puede leer
rescue-help-list = Listar los archivos de un almacén
rescue-help-verify = Leer cada bloque y compararlo con su suma de comprobación, sin escribir nada
rescue-help-extract = Copiar los archivos de un almacén a una carpeta nueva y vacía
rescue-none = No se encontró ningún almacén de Slimmy. Lugares revisados:
rescue-unknown-origin = origen desconocido
rescue-shared = almacén compartido, { $count ->
    [one] una carpeta
   *[other] { $count } carpetas
}
rescue-state-ready = legible
rescue-state-interrupted = operación interrumpida
rescue-state-in-use = en uso
rescue-in-use = Otro programa tiene abierto este almacén, probablemente para servir su carpeta.
rescue-in-use-hint = Leerlo ahora da su último estado guardado. Desmonte antes la carpeta o añada --allow-in-use.
rescue-label-store = Almacén
rescue-label-origin = Pertenece a
rescue-label-created = Creado
rescue-format = Formato: { $name } versión { $version }, bloques de { $size }
rescue-log = Registros del diario de metadatos: { $records } (archivos de diario: { $files })
rescue-log-damaged = El diario de metadatos está dañado en el archivo { $file }, en el byte { $offset }. Los archivos se muestran tal como estaban justo antes.
rescue-segments = Bloques almacenados: { $blocks } (archivos de segmento: { $segments }, { $size } en disco)
rescue-torn = Bytes ilegibles al final de los segmentos, ignorados (escritura interrumpida o daño): { $size }
rescue-segment-error = No se pudo leer el segmento { $id }: { $error }
rescue-contents = Contenido: { $files }, { $dirs }, enlaces: { $links }, { $size }
rescue-missing = Bloques ausentes de todos los segmentos: { $count }. Los archivos afectados tendrán ceros en su lugar.
rescue-interrupted = Se interrumpió una operación en este almacén ({ $operation }). Si Slimmy sigue instalado, «slimmy repair» la termina o la deshace.
rescue-no-space = La extracción necesita { $needed }, pero solo hay { $free } libres en { $path }.
rescue-extracting = Extrayendo en { $path }
rescue-extracted = Extraído: { $files }, { $dirs }, enlaces: { $links }, { $size } en { $time }.
rescue-damaged = Archivos dañados, con ceros donde no se pudo leer su contenido: { $count }
rescue-bad-blocks = bloques ilegibles: { $count }
rescue-warnings = No reproducido exactamente: { $count }
rescue-store-untouched = El almacén solo se leyó; no cambió nada en él.
rescue-move-hint = Compruebe el resultado y luego muévalo a { $path } si es ahí donde corresponde.
rescue-move-member-hint = Compruebe { $folder } y luego muévalo a { $path } si es ahí donde corresponde.
rescue-verify-ok = Se leyó cada bloque de { $files } y coincidió con su suma de comprobación ({ $size }).

## Desktop application (slimmy-desktop)

desk-on = Activado
desk-off = Desactivado
desk-loading = Cargando…
desk-loading-detail = Leyendo el estado de Slimmy en este equipo.
desk-load-failed = No se pudo leer el estado de Slimmy
desk-starting = Iniciando…
desk-saved = Guardado.
desk-done = Hecho.
desk-dismiss = Cerrar
desk-close = Cerrar
desk-collapse = Contraer
desk-expand = Expandir
desk-notifications = Notificaciones
desk-action-failed = No ha funcionado
desk-open-activity = Abrir la actividad
desk-waiting-daemon = Empieza en cuanto termine la comprobación automática.
desk-cancel = Cancelar
desk-continue = Continuar
desk-pause = Pausar
desk-resume = Reanudar
desk-retry = Reintentar
desk-refresh = Actualizar
desk-enable = Activar
desk-remove = Quitar
desk-remove-item = Quitar { $item }
desk-add = Añadir
desk-add-to = Añadir a { $list }
desk-browse = Elegir una carpeta…
desk-back = Atrás
desk-next = Siguiente
desk-skip = Omitir la configuración
desk-finish = Terminar
desk-get-started = Empezar
desk-none = Ninguno
desk-auto = Automático
desk-never = Nunca
desk-unlimited = Sin límite
desk-available = disponible
desk-unavailable = no disponible
desk-idle = inactivo
desk-estimate = estimación
desk-list-empty = Nada todavía.
desk-search = Buscar proyectos
desk-search-placeholder = Nombre o ruta
desk-path = Carpeta
desk-path-placeholder = ~/Proyectos
desk-pattern = Patrón
desk-pattern-placeholder = **/vendor/**
desk-docker-protect-input = Etiqueta, imagen o proyecto Compose
desk-docker-protect-placeholder = com.example.keep o postgres:*
desk-filter = Filtro
desk-sort = Ordenar por
desk-reveal = Mostrar en el gestor de archivos
desk-see-all = Ver todo
desk-version = Versión

desk-nav = Secciones
desk-nav-dashboard = Panel
desk-nav-projects = Proyectos
desk-nav-docker = Docker
desk-nav-storage = Almacenamiento
desk-nav-activity = Actividad
desk-nav-settings = Ajustes

desk-daemon = Servicio en segundo plano
desk-daemon-active = Activo
desk-daemon-working = Trabajando
desk-daemon-paused = En pausa
desk-daemon-holding = En espera
desk-daemon-manual = Automatización desactivada
desk-daemon-off = Detenido
desk-daemon-off-detail = El servicio en segundo plano no está en marcha: nada ocurre automáticamente.
desk-daemon-start = Iniciarlo
desk-daemon-job = { $job }, iniciado { $time } por { $origin }
desk-origin-schedule = la programación
desk-origin-cli = la línea de comandos
desk-origin-desktop = esta aplicación
desk-until = hasta { $time }
desk-until-resumed = hasta que lo reanude
desk-next-cycle = próxima comprobación { $time }
desk-pause-hour = Pausar una hora
desk-pause-hour-detail = Sin trabajo automático durante una hora; luego se reanuda solo.
desk-pause-forever-detail = Sin trabajo automático hasta que lo reanudes.
desk-paused-for = { $minutes ->
    [one] El trabajo automático está en pausa durante { $minutes } minuto.
   *[other] El trabajo automático está en pausa durante { $minutes } minutos.
}
desk-service = Iniciar con la sesión
desk-service-running = Iniciado por su sesión
desk-service-installed = Se inicia con su sesión
desk-service-not-installed = No se inicia con su sesión
desk-service-unavailable = No hay gestor de servicios aquí
desk-service-install = Iniciar con mi sesión
desk-service-uninstall = Dejar de iniciar con mi sesión

desk-job-scan = Analizando
desk-job-plan = Preparando el plan
desk-job-optimize = Optimizando
desk-job-fix-access = Devolviendo las carpetas
desk-job-restore = Restaurando
desk-job-repair = Reparando
desk-job-verify = Verificando
desk-job-compact = Devolviendo espacio
desk-job-compact-failed = No se pudo devolver el espacio
desk-job-trim = Ejecutando TRIM
desk-job-docker = Analizando Docker
desk-job-docker-cleanup = Limpiando Docker
desk-job-docker-cache-prune = Podando la caché de compilación
desk-job-scan-failed = El análisis falló
desk-job-plan-failed = No se pudo preparar el plan
desk-job-optimize-failed = La optimización falló
desk-job-fix-access-failed = No se han podido devolver las carpetas
desk-job-restore-failed = La restauración falló
desk-job-repair-failed = La reparación falló
desk-job-verify-failed = La verificación falló
desk-job-trim-failed = TRIM no se ha ejecutado
desk-job-docker-failed = No se pudo analizar Docker
desk-job-docker-cleanup-failed = La limpieza de Docker falló
desk-job-docker-cache-prune-failed = No se pudo podar la caché de compilación
desk-job-paused = En pausa en un punto seguro
desk-cancelling = Deteniendo en el próximo punto seguro…
desk-files-scanned = { $count ->
    [one] { $count } archivo examinado
   *[other] { $count } archivos examinados
}
desk-files-processed = { $count ->
    [one] { $count } archivo procesado
   *[other] { $count } archivos procesados
}
desk-rate = { $size }/s
desk-saved-so-far = { $size } ahorrados hasta ahora
desk-errors = { $count ->
    [one] { $count } error
   *[other] { $count } errores
}

desk-scan-done = Análisis completado
desk-scan-partial = El análisis se detuvo antes: las cifras son parciales
desk-scan-done-detail = { $projects ->
    [one] { $projects } proyecto, { $size } de dependencias, compilaciones y cachés, en { $time }.
   *[other] { $projects } proyectos, { $size } de dependencias, compilaciones y cachés, en { $time }.
}
desk-optimize-done = Optimización completada
desk-optimize-partial = Optimización terminada con fallos
desk-optimize-done-detail = { $failed ->
    [0] { $saved } ahorrados y { $freed } liberados, medidos en disco, en { $time }.
    [one] { $saved } ahorrados y { $freed } liberados, medidos en disco, en { $time }. { $failed } acción falló; no se perdió nada.
   *[other] { $saved } ahorrados y { $freed } liberados, medidos en disco, en { $time }. { $failed } acciones fallaron; no se perdió nada.
}
desk-optimize-saved-detail = { $failed ->
    [0] { $saved } ahorrados, medidos en disco, en { $time }.
    [one] { $saved } ahorrados, medidos en disco, en { $time }. { $failed } acción falló; no se perdió nada.
   *[other] { $saved } ahorrados, medidos en disco, en { $time }. { $failed } acciones fallaron; no se perdió nada.
}
desk-restore-done = { $count ->
    [one] { $count } carpeta restaurada
   *[other] { $count } carpetas restauradas
}
desk-repair-done = { $count ->
    [one] { $count } carpeta comprobada y servida
   *[other] { $count } carpetas comprobadas y servidas
}
desk-verify-ok = { $count ->
    [one] { $count } carpeta verificada: cada bloque coincide
   *[other] { $count } carpetas verificadas: cada bloque coincide
}
desk-verify-damaged = Se encontraron daños
desk-cancelled = Detenido
desk-cancelled-detail = Detenido en un punto seguro. Todo está como antes del paso en curso.
desk-docker-cleaned = { $count ->
    [one] { $count } recurso de Docker eliminado, { $size } liberados (medido)
   *[other] { $count } recursos de Docker eliminados, { $size } liberados (medido)
}
desk-docker-refused = { $count ->
    [one] { $count } se conservó: Docker se negó o pasó a estar en uso.
   *[other] { $count } se conservaron: Docker se negó o pasaron a estar en uso.
}
desk-docker-cache-pruned = Caché de compilación podada: { $size } liberados (medido)
desk-notice-scanned = Análisis completado: se podrían ahorrar unos { $size } sin borrar nada.
desk-notice-update = Slimmy { $version } está disponible.

desk-scan = Analizar
desk-scan-detail = Volver a revisar tus carpetas. Solo lee; no cambia nada.
desk-scan-my-computer = Analizar mi equipo
desk-review-title = Revisar el plan
desk-tune-title = Evitar el desperdicio en el origen
desk-tune-detail = Ajustes de sus herramientas que evitan ocupar espacio. Cada uno cambia una sola línea del archivo de la herramienta y se puede deshacer.
desk-tune-apply = Aplicar
desk-tune-undo = Deshacer
desk-tune-applied = Ajuste aplicado.
desk-tune-undone = Ajuste restablecido como estaba.
desk-tune-is-applied = Aplicado por Slimmy.
desk-review-detail = Todavía no ha cambiado nada. Elija lo que Slimmy puede hacer, revise la lista y luego optimice.
desk-review-and-optimize = Revisar y optimizar
desk-ready-title =
    { $count ->
    [one] ≈ { $size } por ahorrar en { $count } carpeta
    *[other] ≈ { $size } por ahorrar en { $count } carpetas
    }
desk-review-step-allow = Lo que Slimmy puede hacer
desk-review-step-allow-detail = Nada cambia antes del último paso.
desk-review-step-folders = Carpetas
desk-review-step-folders-detail = Comprimido o compartido, cada archivo se queda donde está, y todo se puede deshacer.
desk-review-step-deletions = Eliminaciones
desk-review-step-deletions-detail = Solo se elimina lo que marque. Se puede regenerar, no deshacer.
desk-review-step-confirm = Confirmar
desk-review-step-confirm-detail = Cómo se mueven las carpetas y lo que cada disco debería recuperar.
desk-plan-preparing = Se está preparando el plan a partir del último análisis.
desk-last-scan = Último análisis { $time }
desk-no-scan-yet = Aún no hay análisis
desk-first-scan = Descubra qué se puede ahorrar
desk-first-scan-detail = Un análisis solo lee: mide dependencias, compilaciones y cachés, y estima lo que ahorrarían la compresión y la compartición.
desk-rule-warnings = { $count ->
    [0] Todas las reglas cargadas
    [one] No se pudo leer { $count } archivo de reglas; vea «slimmy config rules».
   *[other] No se pudieron leer { $count } archivos de reglas; vea «slimmy config rules».
}

desk-stat-storage = Almacenamiento
desk-stat-free = { $size } libres
desk-stat-managed = Gestionado por Slimmy
desk-stat-managed-detail = { $count ->
    [one] { $count } carpeta con { $size }
   *[other] { $count } carpetas con { $size }
}
desk-stat-saved = Acumulado desde el principio
desk-stat-gain = Ahorro actual
desk-stat-loss = Pérdida actual
desk-stat-gain-detail = hasta { $size } recuperables
desk-stat-saved-detail = compresión { $compression }, compartición { $dedup }, medido
desk-stat-freed = Liberado al borrar
desk-stat-freed-detail = contenido regenerable que decidió borrar
desk-stat-remaining = Aún ahorrable
desk-stat-remaining-detail = estimado a partir del último análisis
desk-stat-sizes = Tamaño en disco
desk-stat-sizes-detail = { $logical } de contenido
desk-stat-projects = Proyectos
desk-stat-projects-detail = { $count } optimizados

desk-chart-title = Espacio a lo largo del tiempo
desk-chart-label = Espacio ahorrado y liberado a lo largo del tiempo, medido: { $size } en total
desk-chart-empty = La curva aparece tras las primeras optimizaciones.
desk-ecosystems-title = Por ecosistema
desk-ecosystems-legend = En disco · ahorrable (estimación)
desk-ecosystems-empty = Analice para ver adónde va el espacio.
desk-health-title = Estado del almacenamiento
desk-health-nothing = Nada gestionado todavía
desk-health-ok = { $count ->
    [one] { $count } carpeta servida con normalidad
   *[other] { $count } carpetas servidas con normalidad
}
desk-health-problems = { $count ->
    [one] { $count } carpeta requiere atención
   *[other] { $count } carpetas requieren atención
}
desk-native-compression = Compresión del sistema de archivos
desk-repair = Reparar
desk-repair-detail = Terminar o deshacer las operaciones interrumpidas y volver a servir cada carpeta gestionada.
desk-recent-title = Actividad reciente

desk-allow-compression = Comprimir
desk-allow-compression-detail = Los archivos siguen en su sitio y se leen igual; ocupan menos. Reversible.
desk-allow-dedup = Compartir archivos idénticos
desk-allow-dedup-detail = Los archivos idénticos comparten su almacenamiento y siguen siendo independientes. Reversible.
desk-allow-cleanup = Borrar contenido regenerable
desk-allow-cleanup-detail = Solo lo que sus herramientas reconstruyen (dependencias, compilaciones). Irreversible; elegido uno a uno.
desk-category-compression = { $count ->
    [one] Compresión · { $count } carpeta
   *[other] Compresión · { $count } carpetas
}
desk-category-dedup = { $count ->
    [one] Compartición · { $count } grupo
   *[other] Compartición · { $count } grupos
}
desk-category-cleanup = { $count ->
    [one] Borrado · { $count } carpeta
   *[other] Borrado · { $count } carpetas
}
desk-category-docker = { $count ->
    [one] Docker · { $count } acción
   *[other] Docker · { $count } acciones
}
desk-category-not-allowed = No permitido arriba: quedan intactos.
desk-allow-docker = Quitar datos de Docker sin usar
desk-allow-docker-detail = Imágenes, contenedores detenidos y caché de compilación que nada usa. Los volúmenes nunca se tocan. Se eligen uno a uno.
desk-category-access = { $count ->
    [one] Acceso · { $count } carpeta
   *[other] Acceso · { $count } carpetas
}
desk-cleanup-summary = { $count ->
    [one] Se borrará { $count } carpeta ({ $size }).
   *[other] Se borrarán { $count } carpetas ({ $size }).
}
desk-nothing-selected = No hay nada seleccionado: marca en el plan de abajo lo que se debe hacer.
desk-undo = Deshacer: { $value }
desk-irreversible = No se puede deshacer
desk-no-plan = Aún no hay plan
desk-no-plan-detail = Analice, o prepare una vista previa a partir del último análisis.
desk-plan-empty-detail = Todo lo encontrado ya está optimizado, en uso, protegido o es demasiado pequeño para que valga la pena.
desk-plan-total = { $count ->
    [one] { $count } acción, unos { $size }
   *[other] { $count } acciones, unos { $size }
}
desk-optimize-now = Optimizar ahora
desk-optimize-amount = Optimizar ≈ { $size }
desk-optimize-project = Optimizar ahora
desk-optimize-project-detail = Selecciona lo que ahorra espacio en este proyecto sin borrar nada, para confirmarlo en el panel. La revisión automática lo haría cuando el proyecto esté tranquilo.
desk-fix-access-hint = Parte de esta carpeta pertenece a otro usuario, normalmente root porque la creó un contenedor Docker. Para evitarlo, ejecuta el contenedor con tu usuario (user: "$UID:$GID" en Compose).
desk-fix-access-detail = Te devuelve la propiedad de esta carpeta. El sistema pide la contraseña de administrador; Slimmy nunca la ve.
desk-fix-all = Devolver todo ({ $count })
desk-fix-all-detail = Le devuelve de una vez todas las carpetas que no se pudieron mover. El sistema pide la contraseña de administrador como mucho una vez, y solo si otro usuario es dueño de una parte.
desk-fixed =
    { $count ->
    [one] { $count } carpeta vuelve a ser suya
    *[other] { $count } carpetas vuelven a ser suyas
    }
desk-fixed-password =
    { $count ->
    [one] { $count } necesitó la contraseña de administrador; las demás solo había que volver a abrirlas.
    *[other] { $count } necesitaron la contraseña de administrador; las demás solo había que volver a abrirlas.
    }
desk-optimize-them = Optimizarlas ahora

desk-projects-empty = Aún no hay proyectos
desk-projects-subtitle = { $count ->
    [one] { $count } proyecto encontrado en el análisis del { $time }
   *[other] { $count } proyectos encontrados en el análisis del { $time }
}
desk-filter-all = Todos
desk-filter-optimized = Optimizados
desk-filter-savable = Ahorrables
desk-filter-protected = Protegidos
desk-sort-size = Tamaño
desk-sort-savings = Ahorro
desk-sort-name = Nombre
desk-sort-activity = Actividad
desk-state-protected = protegido
desk-state-optimized = optimizado
desk-state-approved = aún sin optimizar
desk-no-match = Ningún proyecto coincide
desk-no-match-detail = Cambie la búsqueda o el filtro.
desk-logical = { $size } de contenido
desk-before-after = Antes → después
desk-saved-measured = { $size } ahorrados, medidos
desk-directories = Carpetas
desk-approve = Aprobar para la automatización
desk-unapprove = Quitar de la automatización
desk-approve-detail = El servicio en segundo plano podrá comprimir y compartir archivos aquí, nunca borrar.
desk-protect = No tocar nunca
desk-unprotect = Volver a permitir
desk-protect-detail = Slimmy nunca cambiará nada dentro de esta carpeta.
desk-restore-confirm-title = ¿Restaurar { $path }?
desk-restore-confirm-body = Vuelve a ser una carpeta normal, con exactamente los mismos archivos. Deja de estar disponible un momento mientras se mueve y necesita todo su tamaño libre en disco.
desk-tech-target = Regla { $rule } · { $ecosystem } · regenerable: { $regenerable } · contenido { $logical } · compartido { $shared } · { $files } archivos · indicio { $evidence }
desk-tech-project = Git: { $git } · worktree: { $worktree } · monorepo: { $monorepo } · manifiestos: { $manifests }
desk-tech-managed = Guardado en { $location } · { $codec } nivel { $level } · { $files } archivos · desde { $created }

desk-docker-off = El soporte de Docker está desactivado
desk-docker-subtitle = Imágenes, contenedores, volúmenes y caché de compilación, solo lectura hasta que limpie.
desk-docker-analyze = Analizar Docker
desk-docker-analyze-title = Analizar el espacio que usa Docker
desk-docker-analyze-detail = Slimmy lee lo que Docker contiene y lo que lo usa. Nada se elimina sin su confirmación, y los volúmenes nunca.
desk-docker-failed = No se pudo leer Docker
desk-docker-header = Docker { $version } · contexto { $context } · leído { $time }
desk-docker-tab-overview = Resumen
desk-docker-tab-images = Imágenes
desk-docker-tab-containers = Contenedores
desk-docker-tab-volumes = Volúmenes
desk-docker-tab-build-cache = Caché de compilación
desk-docker-tab-builders = Builders
desk-docker-tab-policies = Retención
desk-docker-tab-protected = Protegidos
desk-docker-tab-cleanup = Vista previa de la limpieza
desk-docker-images-detail = { $count } imágenes, { $unused } solo en las no usadas
desk-docker-containers-detail = { $count } contenedores, { $stopped } detenidos
desk-docker-volumes-detail = { $count } volúmenes, { $unused } sin usar
desk-docker-cache-detail = { $size } en uso
desk-docker-engine = Motor
desk-docker-kind = Tipo
desk-docker-desktop = Docker Desktop
desk-docker-rootless = Docker sin root
desk-docker-engine-kind = Docker Engine
desk-storage-driver = Controlador de almacenamiento
desk-root-dir = Carpeta de datos
desk-log-driver = Controlador de registros
desk-endpoint = Punto de acceso
desk-exclusive = Solo propio
desk-writable = Escrito
desk-compose = Proyecto Compose
desk-current = Actual
desk-configured = configurado
desk-not-configured = ninguno
desk-buildx-missing = Docker Buildx no está instalado: no se pueden listar los builders.
desk-docker-cache-prune = Podar la caché de compilación
desk-docker-clean = Limpiar
desk-docker-opt-images = Imágenes sin usar
desk-docker-opt-containers = Contenedores detenidos
desk-docker-opt-networks = Redes sin usar
desk-docker-opt-build-cache = Caché de compilación por encima del presupuesto o más antigua que el límite
desk-cfg-docker-image-min-age-hours = Conservar imágenes más recientes que
desk-cfg-docker-keep-versions-per-repository = Versiones conservadas por repositorio
desk-cfg-docker-build-cache-budget-bytes = Presupuesto de la caché de compilación
desk-cfg-docker-build-cache-min-age-hours = Conservar caché de compilación más reciente que
desk-cfg-docker-prune-stopped-containers = Eliminar contenedores detenidos
desk-cfg-docker-prune-unused-networks = Eliminar redes sin usar

desk-storage-subtitle = Los discos, lo que sus sistemas de archivos pueden hacer y cada carpeta que gestiona Slimmy.
desk-volume-usage = { $used } usados de { $total } · { $free } libres
desk-read-only = solo lectura
desk-removable = extraíble
desk-network = red
desk-cap-compression = compresión
desk-cap-reflink = copia en escritura
desk-cap-fuse = FUSE
desk-cap-sparse = archivos dispersos
desk-cap-dedupe-range = compartición de extents
desk-cap-hardlinks = enlaces duros
desk-cap-per-directory = compresión por carpeta
desk-backends = Métodos
desk-stability-validated = listo
desk-stability-experimental = experimental
desk-stability-unavailable = no aquí
desk-backend-reason-not-btrfs = no es un sistema de archivos Btrfs
desk-backend-reason-volume-not-writable = solo lectura o remoto
desk-backend-reason-dataset-wide-setting = un ajuste de todo el dataset, que decide usted
desk-backend-reason-not-ntfs = no es un volumen NTFS en Windows
desk-backend-reason-linux-only = solo Linux
desk-backend-reason-fuse-not-available = FUSE no está disponible
desk-backend-reason-native-compression-preferred = el sistema de archivos ya comprime
desk-backend-reason-no-atomic-extent-sharing = sin compartición segura de extents
desk-backend-reason-no-copy-on-write = sin copia en escritura
desk-no-volumes = No se encontró ningún disco
desk-no-volumes-detail = Slimmy no pudo listar los sistemas de archivos montados.
desk-managed-title = Carpetas gestionadas
desk-disks-title = Estado de los discos
desk-trim-now = Ejecutar TRIM ahora
desk-content = Contenido
desk-verify = Verificar
desk-compact = Compactar
desk-compact-detail = Devuelve el espacio que los archivos eliminados o reescritos aún ocupan en los almacenes. Ningún archivo cambia y las carpetas siguen disponibles.
desk-compact-done = { $size } recuperados
desk-compact-nothing = Nada que valga la pena recuperar
desk-rewritten-detail = La compresión aporta poco ahí y desgasta el disco. Restaurada, vuelve a ser una carpeta normal que la optimización automática deja en paz.
desk-left-alone = Carpetas que se dejan en paz
desk-restore-all = Restaurar todo
desk-restore-all-body = Cada carpeta gestionada vuelve a ser una carpeta normal. Cada una necesita todo su tamaño libre en disco, y las carpetas en uso se omiten.
desk-fuse-missing = FUSE no está disponible: las carpetas comprimidas no se pueden servir en este equipo.

desk-activity-subtitle = Lo que se ejecuta, lo previsto y cada resultado, medido.
desk-export-csv = Exportar CSV
desk-now-title = Ahora
desk-no-job = No se ejecuta nada en esta aplicación.
desk-scheduled = Previsto
desk-last-cycle = Última comprobación automática
desk-interrupted-title = Operaciones interrumpidas
desk-interrupted-detail = Estas carpetas se estaban moviendo cuando algo se detuvo. Sus datos están a salvo; la reparación termina o deshace cada operación.
desk-history-all = Todo
desk-history-done = Hecho
desk-history-failed = Fallido
desk-history-cancelled = Detenido
desk-failures = { $count } fallidas de { $total } operaciones
desk-diagnostics = Diagnóstico
desk-config-file = Archivo de configuración
desk-data-dir = Datos
desk-rules-dir = Reglas
desk-rules = Reglas
desk-fuse = FUSE
desk-open-logs = Abrir la carpeta de registros
desk-open-data = Abrir la carpeta de datos
desk-logs-journal = Cuando su sesión inicia el servicio en segundo plano, su registro está en el diario del sistema (journalctl --user -u slimmy).
desk-log-tail = Últimas líneas del registro

desk-settings-subtitle = Los cambios se aplican al instante y llegan al servicio en segundo plano.
desk-settings-general = General
desk-settings-automation = Automatización
desk-settings-locations = Ubicaciones analizadas
desk-settings-exclusions = Exclusiones
desk-settings-backends = Métodos de almacenamiento
desk-settings-compression = Compresión
desk-settings-dedup = Deduplicación
desk-settings-docker = Docker
desk-settings-performance = Rendimiento
desk-settings-notifications = Notificaciones
desk-settings-appearance = Apariencia
desk-settings-language = Idioma
desk-settings-privacy = Privacidad
desk-settings-updates = Actualizaciones
desk-settings-advanced = Avanzado
desk-settings-recovery = Recuperación
desk-settings-general-detail = El servicio en segundo plano hace el trabajo automático; esta aplicación solo lo muestra y le da órdenes. Cerrar la aplicación nunca lo detiene.
desk-settings-automation-detail = El trabajo automático solo comprime y comparte archivos, solo en carpetas aprobadas, y nunca borra nada.
desk-settings-locations-detail = Dónde buscan los análisis proyectos y cachés.
desk-settings-exclusions-detail = Las carpetas protegidas nunca se modifican. Los patrones ocultan rutas por completo a los análisis.
desk-settings-backends-detail = Cómo comprime Slimmy depende del sistema de archivos. Los métodos listos están cubiertos por pruebas de extremo a extremo; los experimentales se activan a mano.
desk-settings-compression-detail = Los niveles altos ahorran más y cuestan más procesador al escribir. La lectura sigue siendo rápida en todos los niveles.
desk-settings-performance-detail = El trabajo automático se aparta cuando el equipo está ocupado, con batería o con poca memoria.
desk-settings-language-detail = La interfaz cambia al instante. «Automático» sigue al sistema.
desk-settings-advanced-detail = Todo esto también está en el archivo de configuración y con «slimmy config».
desk-settings-recovery-detail = Si algo salió mal (un fallo, un disco lleno), estas acciones devuelven cada carpeta gestionada a un estado conocido.
desk-show-onboarding = Volver a ver la guía de bienvenida
desk-scan-roots = Carpetas que analizar
desk-exclude-patterns = Patrones excluidos de los análisis
desk-experimental-warning = Los métodos experimentales aún no están probados con cargas reales. Guarde copias de lo importante.
desk-see-storage = Ver los métodos de cada disco
desk-codec-zstd = Zstandard (equilibrado)
desk-codec-lz4 = LZ4 (el más rápido)
desk-codec-none = Ninguno
desk-theme-auto = Como el sistema
desk-theme-light = Claro
desk-theme-dark = Oscuro
desk-language-auto = Automático
desk-privacy-title = Sin telemetría
desk-privacy-detail = Slimmy no recopila nada ni envía nada sobre ti. Su única solicitud de red es la búsqueda de actualizaciones, cuando la pides o la activas.
desk-settings-updates-detail = Slimmy busca nuevas versiones solo cuando lo pides, o una vez al día si lo activas abajo. Pide a GitHub la lista de versiones y no envía nada sobre este ordenador.
desk-cfg-updates-check-automatically = Buscar nuevas versiones automáticamente
desk-cfg-updates-check-automatically-detail = Una vez al día, mientras la aplicación está abierta.
desk-cfg-updates-channel = Versiones ofrecidas
desk-update-channel-auto = Recomendado
desk-update-channel-stable = Solo estables
desk-update-channel-pre-release = También preversiones
desk-update-installed-version = Versión instalada
desk-update-check = Comprobar ahora
desk-update-checking = Comprobando…
desk-update-last-checked = Última comprobación: { $date }
desk-update-install = Instalar la { $version }
desk-update-installing = Instalando la { $version }…
desk-update-restart = Slimmy { $version } está instalado. Reinicia la aplicación para usarla.
desk-update-open-page = Abrir la página de descarga
desk-update-copy-command = Copiar el comando
desk-update-copied = Comando copiado.
desk-update-failed = La actualización ha fallado: { $reason }
desk-clear-history = Borrar el historial
desk-open-config = Abrir el archivo de configuración
desk-open-rules = Abrir la carpeta de reglas
desk-cli-hint = Cada ajuste también está disponible en la línea de comandos: «slimmy config set clave valor».
desk-rescue-title = Si el propio Slimmy no arranca
desk-rescue-detail = La herramienta autónoma «slimmy-rescue» lee un almacén directamente y extrae sus archivos, sin el demonio, la base de datos ni FUSE.
desk-tray-unavailable = Sin icono en la bandeja en esta sesión
desk-tray-unavailable-detail = Este escritorio no muestra iconos de bandeja. En GNOME, la extensión AppIndicator los añade; Slimmy nunca la instala por usted. Cerrar la ventana sale de la aplicación; el servicio en segundo plano sigue funcionando.

desk-cfg-automation-enabled = Optimización automática
desk-cfg-automation-enabled-detail = Comprimir y compartir archivos en carpetas aprobadas cuando el equipo está inactivo.
desk-cfg-automation-compress = Comprimir
desk-cfg-automation-dedup = Compartir archivos idénticos
desk-cfg-automation-adopt-cold = Mover solo las carpetas inactivas desde hace tiempo
desk-cfg-automation-adopt-cold-detail = Activado: solo las carpetas sin cambios desde hace mucho (30 días por defecto) pasan a un almacén comprimido. Desactivado: también las que no cambian desde hace unas horas. Una carpeta en uso nunca se mueve, y todas siguen en el mismo sitio.
desk-cfg-automation-scan-interval-minutes = Comprobar cada
desk-cfg-automation-disk-pressure-percent = Avisar cuando el espacio libre baje de
desk-cfg-automation-act-on-disk-pressure = Actuar antes cuando un disco está casi lleno
desk-cfg-automation-act-on-disk-pressure-detail = Por debajo del umbral anterior, las carpetas sin uso durante 15 minutos se comprimen sin esperar y el servicio revisa cada media hora. Las carpetas en uso nunca se tocan.
desk-cfg-automation-compact = Devolver el espacio automáticamente
desk-cfg-automation-compact-detail = Los archivos eliminados o reescritos siguen ocupando espacio en los almacenes comprimidos. Slimmy lo devuelve cuando hay suficiente, incluso con la optimización automática desactivada. Las carpetas siguen disponibles.
desk-cfg-automation-managed-quota-bytes = Espacio máximo que puede gestionar Slimmy
desk-cfg-scan-estimate-compression = Estimar la compresión durante los análisis
desk-cfg-scan-estimate-compression-detail = Lee muestras de archivos para estimar el ahorro. Análisis más lentos, mejores estimaciones.
desk-cfg-scan-hot-window-secs = Considerar en uso si cambió hace menos de
desk-cfg-scan-cold-after-secs = Considerar inactivo tras
desk-cfg-compression-experimental-backends = Permitir métodos experimentales
desk-cfg-compression-experimental-backends-detail = Por ejemplo la compresión de Btrfs y la compartición por copia en escritura.
desk-cfg-compression-codec = Método
desk-cfg-compression-level-hot = Nivel para proyectos activos
desk-cfg-compression-level-warm = Nivel para proyectos recientes
desk-cfg-compression-level-cold = Nivel para proyectos inactivos
desk-cfg-compression-min-gain-percent = Omitir si la ganancia es menor que
desk-cfg-compression-block-size-kib = Tamaño de bloque
desk-cfg-compression-cache-mib = Caché de lectura
desk-cfg-dedup-enabled = Compartir archivos idénticos
desk-cfg-dedup-min-file-size = Ignorar archivos menores que
desk-cfg-docker-enabled = Soporte de Docker
desk-cfg-docker-enabled-detail = Analizar Docker y proponer limpiezas. Desactivado, Slimmy nunca contacta con Docker.
desk-cfg-performance-workers = Tareas en paralelo
desk-cfg-performance-pause-above-load-percent = Pausar cuando el procesador esté más ocupado que
desk-cfg-performance-pause-on-battery = Pausar con batería
desk-cfg-performance-min-available-memory-mib = Pausar cuando la memoria libre baje de
desk-cfg-notifications-enabled = Notificaciones
desk-cfg-notifications-on-completion = Cuando termina una operación
desk-cfg-notifications-on-error = Cuando algo falla
desk-cfg-notifications-on-disk-pressure = Cuando un disco está casi lleno
desk-cfg-notifications-on-disk-wear = Cuando un disco se desgasta demasiado rápido
desk-cfg-notifications-on-cycle-start = Cuando empieza una revisión automática
desk-cfg-appearance-theme = Tema
desk-cfg-appearance-text-scale = Tamaño del texto
desk-cfg-appearance-reduce-motion = Reducir el movimiento
desk-cfg-appearance-reduce-motion-detail = Sin animaciones.
desk-cfg-appearance-tray-icon = Icono en la bandeja
desk-cfg-appearance-tray-icon-detail = Acceso rápido a Slimmy desde la bandeja del sistema. Se aplica en el próximo inicio.
desk-cfg-appearance-show-technical-details = Mostrar detalles técnicos
desk-cfg-appearance-show-technical-details-detail = Reglas, códecs, identificadores y rutas que ayudan a entender o comunicar un problema.

desk-onb-step = Paso { $step } de { $total }
desk-onb-0-title = Bienvenido a Slimmy
desk-onb-0-body = Slimmy recupera el espacio en disco ocupado por dependencias, compilaciones y cachés, sin romper sus proyectos.
desk-onb-point-compress-title = Comprimir donde están las cosas
desk-onb-point-compress-body = Las carpetas siguen en el mismo sitio y se leen igual; solo ocupan menos.
desk-onb-point-dedup-title = Guardar una sola vez los archivos idénticos
desk-onb-point-dedup-body = Las copias de un mismo archivo comparten su almacenamiento y siguen siendo independientes.
desk-onb-point-undo-title = Todo se puede deshacer
desk-onb-point-undo-body = Restaure cualquier carpeta como carpeta normal en cualquier momento. Borrar nunca es automático.
desk-onb-point-safe-title = Nada cambia sin usted
desk-onb-point-safe-body = Primero ve el plan. Slimmy solo actúa en las carpetas que usted aprueba.
desk-onb-1-title = Elija su idioma
desk-onb-1-body = Podrá cambiarlo después en los ajustes.
desk-onb-2-title = Sus discos
desk-onb-2-body = Slimmy comprobó lo que puede hacer cada sistema de archivos. No necesita entender los detalles.
desk-onb-volume-ok = Puede comprimir ({ $method })
desk-onb-volume-native = El sistema de archivos puede comprimir
desk-onb-volume-none = Solo análisis
desk-onb-3-title = Buscar espacio que ahorrar
desk-onb-3-body = El análisis solo lee. Tarda de unos segundos a unos minutos.
desk-onb-scan-note = Un análisis no cambia nada. Puede detenerlo en cualquier momento.
desk-onb-4-title = Analizando…
desk-onb-4-body = Estas cifras vienen directamente del análisis en curso.
desk-onb-5-title = Lo que se podría ahorrar
desk-onb-5-body = Estimado a partir de muestras de sus archivos. El ahorro real se mide después.
desk-onb-found = Encontrado
desk-onb-regenerable = Regenerable
desk-onb-regenerable-detail = podría borrarse y reconstruirse con sus herramientas, solo si lo pide
desk-onb-docker = Docker
desk-onb-docker-detail = imágenes, contenedores y caché de compilación que nada usa
desk-onb-6-title = Lo que se encontró
desk-onb-6-body = Los tipos de contenido y los ecosistemas de los que proceden.
desk-onb-kinds = Tipos de contenido
desk-onb-7-title = ¿Qué puede hacer Slimmy?
desk-onb-7-body = La compresión y la compartición son reversibles. El borrado está desactivado salvo que lo active.
desk-onb-allowed-note = Puede cambiar estas opciones en cualquier momento.
desk-onb-8-title = El plan
desk-onb-8-body = Cada línea dice qué pasaría, por qué, cuánto debería ahorrar y si se puede deshacer. Desmarque lo que quiera dejar como está.
desk-onb-9-title = Listo
desk-onb-9-body = Slimmy va a realizar las acciones seleccionadas, una carpeta tras otra.
desk-onb-optimize-note = Las carpetas en uso se omiten y quedan para más tarde. Puede pausar o detener en un punto seguro.
desk-onb-10-title = Optimizando…
desk-onb-10-body = Cada carpeta pasa a su almacén, y cada archivo se verifica allí antes de retirar el original. Sus archivos nunca corren peligro.
desk-onb-11-title = Resultados
desk-onb-11-body = Medidos en disco, antes y después de cada acción.
desk-onb-12-title = Mantenerse ligero automáticamente
desk-onb-12-body = El servicio en segundo plano puede hacerlo por usted cuando el equipo está inactivo, solo en las carpetas que apruebe.
desk-onb-automation = Optimización automática
desk-onb-automation-detail = Funciona cuando el equipo está inactivo; se pausa con batería o cuando está ocupado.
desk-onb-compress = Comprimir
desk-onb-compress-detail = Reversible.
desk-onb-dedup = Compartir archivos idénticos
desk-onb-dedup-detail = Reversible.
desk-onb-no-folders = No se encontró ninguna carpeta de proyectos. Añada carpetas más tarde en los ajustes.
desk-onb-cleanup-never = El trabajo automático nunca borra nada.

desk-tray-open = Abrir Slimmy
desk-tray-saved = Ahorrado: { $size }
desk-tray-scan = Analizar ahora
desk-tray-pause-job = Pausar la operación
desk-tray-resume-job = Reanudar la operación
desk-tray-quit = Salir de Slimmy (el servicio en segundo plano sigue)

## Ventana, selección, traslado de carpetas, cierre

desk-window-minimize = Minimizar
desk-window-maximize = Maximizar
desk-window-restore = Restaurar
desk-window-close = Cerrar
desk-onb-scan-roots-note = Solo se examinan estas carpetas. Deje las que contienen sus proyectos para un análisis más rápido.
desk-select-all = Seleccionar todo ({ $count })
desk-select-all-detail = { $selected } seleccionadas. Las eliminaciones se eligen en su propia lista, más abajo.
desk-category-selected = { $selected } seleccionadas · ≈ { $size }
desk-recommended = Recomendado
desk-migration-title = ¿Cómo trasladar las carpetas a sus almacenes?
desk-migration-copy = Copiar primero
desk-migration-copy-detail = Cada carpeta se copia entera y se verifica, y luego se cambia. Sigue utilizable hasta el cambio.
desk-migration-copy-needs = Necesita hasta { $needs } de espacio libre; ahora hay { $free } libres.
desk-migration-copy-impossible = No es posible aquí: necesitaría { $needs } de espacio libre, y solo hay { $free } libres.
desk-migration-in-place = Ahorro de espacio
desk-migration-in-place-detail = Los archivos se trasladan en pequeños lotes, cada uno verificado antes de borrar sus originales: el espacio se libera sobre la marcha. Cada carpeta no está disponible mientras se traslada.
desk-migration-in-place-needs = Necesita unos { $needs } de espacio libre. Cancelar surte efecto cuando termina la carpeta en curso.
desk-migration-reserve = Sea cual sea el modo, Slimmy siempre deja { $reserve } libres en el disco.
desk-migration-choice-auto = Automático
desk-migration-choice-copy = Copiar primero
desk-migration-choice-in-place = Ahorro de espacio
desk-cfg-compression-migration = Traslado de carpetas a los almacenes
desk-cfg-compression-migration-detail = Automático ahorra espacio: los archivos se mueven en pequeños lotes verificados, así el disco nunca se llena. Copiar primero necesita espacio libre para todo el almacén, pero cada carpeta sigue usable mientras se mueve.
desk-cfg-appearance-keep-running = Seguir funcionando al cerrar la ventana
desk-cfg-appearance-keep-running-detail = Una operación iniciada aquí continúa, y el icono de la bandeja permanece. Salga desde su menú. Desactivado: cerrar la ventana cierra Slimmy.
desk-quit-busy = ¿Salir de Slimmy mientras trabaja?
desk-quit-busy-detail = La operación se detiene en su próximo punto seguro y luego Slimmy se cierra. Lo terminado queda hecho, y nada queda a medias.
desk-quit = Salir
desk-notice-continuing = Slimmy termina la operación en segundo plano y luego se cierra. Vuelva a abrirlo para seguirla.

## Disk rings

desk-disk-effect-title = Disco { $disk }
desk-disk-effect-usage = Usado: { $before } → { $after }
desk-disk-effect-estimated = ≈ { $size } de { $total } por recuperar (estimación)
desk-disk-effect-measured = { $size } de { $total } recuperados (medido)
desk-disk-effect-share = del disco
desk-disk-effect-label = { $disk }: { $share } del disco, uso de { $before } a { $after }

## Updates offered

desk-onb-updates = Avisarme cuando salga una nueva versión
desk-onb-updates-detail = Una vez al día, Slimmy pregunta a GitHub el número de la última versión. No se envía nada sobre usted y no se instala nada sin usted.
desk-restart = Reiniciar ahora
desk-update-how = Cómo actualizar
desk-update-later = Más tarde

detached-none = No hay almacenes desvinculados.
detached-entry = { $path } — { $state } · { $size } (almacén: { $store })
detached-member = Miembro del almacén para slimmy-rescue: { $member }
detached-identity = Punto de montaje original encontrado en { $path }.
detached-candidate = Posible punto de montaje en { $path }. Comprueba la ruta antes de vincularlo.
detached-trash-path = Encontrado en la papelera en { $path }.
detached-discard-hint = Eliminarla definitivamente: slimmy projects discard { $path }
detached-restore-hint = Recuperar sus archivos en otra carpeta: slimmy projects restore { $path } --to <NEW>
detached-aside-hint = Renombrar lo que hay allí y volver a servir los archivos almacenados: slimmy repair { $path }
detached-recreated = { $path } se ha vuelto a crear desde entonces. Slimmy conserva una copia antigua, que ocupa { $size }.
detached-unfinished = La incorporación de esta carpeta se interrumpió y nunca terminó: la copia puede contener solo una parte de sus archivos.
detached-original = El resto de la carpeta original se conserva en { $path }.
detached-relocate-confirm = ¿Vincular el almacén de { $from } a { $to }?
detached-relocated = Almacén disponible en { $path }.
detached-discard-confirm = ¿Eliminar definitivamente la copia que Slimmy conserva de { $path } ({ $size })? Esta acción no se puede deshacer.
detached-discard-kept = La carpeta que está ahora en { $path } no se toca.
detached-discarded = Almacén de { $path } eliminado.
detached-repair-hint = Ejecuta «slimmy projects detached» para consultar los almacenes bloqueados y las opciones de recuperación.
detached-stale = el proceso de montaje dejó de responder
detached-interrupted = operación interrumpida
detached-trashed = en la papelera
detached-missing = ruta ausente
detached-unavailable = ruta no disponible
detached-offline = desmontado
detached-occupied = creada de nuevo
help-projects-detached = Buscar almacenes desvinculados y posibles puntos de montaje nuevos
help-projects-relocate = Vincular un almacén desvinculado a un nuevo punto de montaje
help-projects-discard = Eliminar definitivamente la copia antigua de una carpeta desaparecida o creada de nuevo
detached-discard-terminal = Confirma la eliminación en un terminal interactivo.

guided-search = Carpeta donde buscar puntos de montaje movidos (Intro para omitir):
guided-review = ¿Revisar los almacenes restantes uno por uno?
guided-actions = Acción para { $path } (número, Intro para omitir):
guided-relocate-bulk = ¿Vincular los almacenes a las rutas mostradas arriba?
guided-title = Almacenes desvinculados
guided-find = Buscar en otra carpeta
guided-relocate = Vincular
guided-relocate-many = Vincular las sugerencias
guided-choose = Elegir destino
guided-restore-elsewhere = Restaurar en otra carpeta
guided-set-aside = Renombrar lo que hay y volver a servir los archivos almacenados
guided-set-aside-confirm = Lo que hay ahora en { $path } se renombra, al lado, añadiendo «.set-aside». No se elimina nada.
guided-set-aside-done = { $path } vuelve a estar disponible. Lo que había allí está ahora en { $aside }.
guided-new-path = Ruta de destino
guided-discard = Eliminar definitivamente
guided-discard-selected = Eliminar selección
guided-select-discard = Seleccionar para eliminar definitivamente
guided-discard-preview = ¿Eliminar definitivamente los archivos almacenados de las rutas siguientes? Esta acción no se puede deshacer.
    { $paths }
guided-export = Exportar una copia
guided-exported = Copia exportada a { $path }.
