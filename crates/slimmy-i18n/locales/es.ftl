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
notice-action-failed = Falló una optimización automática. No se perdió nada; consulta el registro de actividad.
notice-mount-failed = No se pudo montar { $path }. Sus datos están a salvo; ejecuta «slimmy repair».
notice-disk-pressure = { $path } está casi lleno: quedan { $size }.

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

status-saved = Ahorrado hasta ahora: { $size }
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
action-docker-remove = Quitar recursos de Docker
action-docker-build-cache-prune = Purgar la caché de compilación de Docker
action-restore = Restaurar
risk-low = bajo
risk-medium = medio
risk-high = alto
reversibility-reversible = sí
reversibility-content-preserving = sí, contenido intacto
reversibility-requires-downtime = sí, pausa breve
reversibility-irreversible = no

reason-active = en uso ahora mismo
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
reason-unsupported = no compatible con este sistema de archivos
reason-compressible-content = contenido comprimible
reason-unused-regenerable = regenerable y sin usar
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
phase-optimize-verify = Verificando
phase-optimize-switch = Cambiando
phase-optimize-cleanup = Terminando
phase-restore-prepare = Preparando
phase-restore-export = Restaurando
phase-restore-verify = Verificando
phase-restore-switch = Cambiando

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
repair-rolled-back = operación interrumpida deshecha
repair-completed = operación interrumpida terminada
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
help-repair = Terminar o deshacer las operaciones interrumpidas y recuperar los directorios gestionados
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
rescue-verify-ok = Se leyó cada bloque de { $files } y coincidió con su suma de comprobación ({ $size }).
