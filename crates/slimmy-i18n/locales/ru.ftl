# Slimmy — Русский.
# Названия команд, параметров и ключей конфигурации не переводятся.

app-name = Slimmy
app-tagline = Больше свободного места на диске — автоматически и безопасно.

## Единицы

unit-b = Б
unit-kib = КиБ
unit-mib = МиБ
unit-gib = ГиБ
unit-tib = ТиБ
unit-pib = ПиБ
unit-hour = ч
unit-minute = мин
unit-second = с

## Количества

count-files = { $count ->
    [one] { $count } файл
    [few] { $count } файла
    [many] { $count } файлов
   *[other] { $count } файла
}
count-projects = { $count ->
    [one] { $count } проект
    [few] { $count } проекта
    [many] { $count } проектов
   *[other] { $count } проекта
}
count-directories = { $count ->
    [one] { $count } каталог
    [few] { $count } каталога
    [many] { $count } каталогов
   *[other] { $count } каталога
}
count-actions = { $count ->
    [one] { $count } действие
    [few] { $count } действия
    [many] { $count } действий
   *[other] { $count } действия
}
count-warnings = { $count ->
    [one] { $count } предупреждение
    [few] { $count } предупреждения
    [many] { $count } предупреждений
   *[other] { $count } предупреждения
}

## Уведомления

notice-optimized = Slimmy освободил { $size } в одобренных папках.
notice-action-failed = Автоматическая оптимизация не удалась. Ничего не потеряно; подробности — в журнале действий.
notice-mount-failed = Не удалось смонтировать { $path }. Данные в сохранности; выполните «slimmy repair».
notice-disk-pressure = { $path } почти заполнен: осталось { $size }.

## Общие слова и метки

label-error = ошибка:
label-warning = внимание:
word-yes = да
word-no = нет
word-free = свободно
confirm-choices = [д/Н]
confirm-yes = да
confirm-needs-yes = Эта команда требует подтверждения. Запустите её в терминале или добавьте --yes, проверив, что она делает.
progress-remaining = осталось около { $time }
list-more = … и ещё { $count }
dry-run-note = Ничего не изменено.

## Столбцы

column-action = Действие
column-activity = Активность
column-backend = Способ
column-content = Содержимое
column-count = Количество
column-created = Создано
column-date = Дата
column-description = Описание
column-directory = Каталог
column-driver = Драйвер
column-duration = Длительность
column-ecosystem = Экосистема
column-estimate = Оценка
column-filesystem = Файловая система
column-free = Свободно
column-fuse = FUSE
column-gc = Автоочистка
column-id = ID
column-image = Образ
column-kind = Тип
column-last-used = Последнее использование
column-location = Расположение
column-name = Имя
column-native-compression = Встроенное сжатие
column-number = №
column-on-disk = На диске
column-outcome = Результат
column-project = Проект
column-projects = Проекты
column-protection = Защищено
column-ratio = Доля
column-reflink = Копирование при записи
column-regenerable = Восстановимо
column-reversibility = Обратимо
column-risk = Риск
column-rule = Правило
column-savable = Можно сэкономить
column-saved = Сэкономлено
column-selected = Выбр.
column-source = Источник
column-state = Состояние
column-target = Цель
column-unused = Не используется
column-used-by = Используется
column-volume = Том

## Сканирование

scan-title = Сканирование
scan-summary = Просмотрено файлов: { $files } за { $time }, найдено проектов: { $projects }.
scan-incomplete = Сканирование было прервано: эти цифры неполные.
scan-on-disk = Зависимости, результаты сборки и кэши на диске: { $size }
scan-savable = Можно сэкономить, ничего не удаляя: { $size }
scan-savable-detail = сжатие { $compression }, дедупликация { $dedup }
scan-regenerable = Восстановимое содержимое, которое можно удалить по запросу: { $size }
scan-estimates-note = Это оценки по выборке. Реальная экономия измеряется после каждой операции.
scan-next-step = Выполните «slimmy optimize --dry-run», чтобы увидеть план, или «slimmy optimize», чтобы выполнить его.

## Состояние

status-saved = Сэкономлено на данный момент: { $size }
status-saved-detail = сжатие { $compression }, дедупликация { $dedup }
status-freed-cleanup = освобождено удалением восстановимого содержимого: { $size }
status-managed = Управляемых каталогов: { $count }, доступно: { $served }
status-repair-hint = Выполните «slimmy repair», чтобы вернуть их.
status-automation-off = Автоматическая оптимизация выключена. Включите её командой «slimmy config set automation.enabled true».
status-last-scan = Последнее сканирование { $time }: ещё можно сэкономить { $size }.
status-no-scan = Сканирования ещё не было. Выполните «slimmy scan».
state-managed = управляется
state-excluded = исключён
state-disabled = отключено
state-mounted = доступен
state-not-mounted = не смонтирован
state-stale = помощник монтирования остановлен
state-obstructed = по этому пути находится что-то другое
state-migrating = прерванная операция
state-native = сжат файловой системой

## План и выполнение

plan-title = План
plan-empty = Сейчас нет ничего, что стоило бы делать.
plan-selected = Выбрано действий: { $count }, около { $size } экономии.
plan-unselected = Предложено, но не выбрано действий: { $count }; выберите их через «slimmy apply --only».
plan-skipped = Пропущено каталогов: { $count }:
plan-next-step = Выполните «slimmy apply», чтобы выполнить выбранные действия.
apply-title = Результаты
apply-nothing = Делать нечего.
apply-no-plan = нет сохранённого плана; сначала выполните «slimmy plan»
apply-unknown-action = в плане нет действия номер { $number }
apply-downtime-note = Каждый каталог ненадолго недоступен во время переноса. Используемые каталоги пропускаются.
apply-confirm = Выполнить действия ({ $count }, около { $size })?
apply-saved = Сэкономлено { $size } за { $time }.
apply-measured-note = Размеры измеряются на диске до и после каждого действия.
apply-failures = Не удалось выполнить действий: { $count }. Ничего не потеряно; подробности — в «slimmy history».
cleanup-explanation = Удаление — единственное, что Slimmy не может отменить. Восстановить эти каталоги могут только ваши инструменты (повторной установкой или сборкой).
cleanup-confirm = Удалить также восстановимые каталоги ({ $count }, { $size })?
outcome-done = выполнено
outcome-skipped = пропущено
outcome-failed = ошибка
outcome-cancelled = отменено

action-compress-native = Сжать средствами файловой системы
action-adopt-into-store = Сжать
action-dedup-files = Объединить одинаковые файлы
action-clean-directory = Удалить
action-docker-remove = Удалить ресурсы Docker
action-docker-build-cache-prune = Очистить кэш сборки Docker
action-restore = Восстановить
risk-low = низкий
risk-medium = средний
risk-high = высокий
reversibility-reversible = да
reversibility-content-preserving = да, содержимое не меняется
reversibility-requires-downtime = да, короткая пауза
reversibility-irreversible = нет

reason-active = используется прямо сейчас
reason-already-managed = уже управляется
reason-changed = изменился после сканирования
reason-disabled = отключено в конфигурации
reason-experimental-backend = нужен экспериментальный способ (по умолчанию выключен)
reason-link-source = на него ссылаются другие каталоги
reason-no-executor = Docker недоступен
reason-not-approved = вне одобренных папок
reason-not-worth-it = слишком мала экономия
reason-protected = исключён вами
reason-recently-used = недавно использовался
reason-unsupported = не поддерживается на этой файловой системе
reason-compressible-content = сжимаемое содержимое
reason-unused-regenerable = восстановимо и не используется
reason-duplicate-content = одинаковые файлы

kind-dependencies = зависимости
kind-build-artifacts = результаты сборки
kind-project-cache = кэш проекта
kind-global-cache = общий кэш
kind-toolchain = инструментарий
tier-hot = активный
tier-warm = недавний
tier-cold = неактивный

ecosystem-rust = Rust
ecosystem-javascript = JavaScript
ecosystem-php = PHP
ecosystem-python = Python
ecosystem-cpp = C и C++
ecosystem-jvm = Java и JVM
ecosystem-go = Go
ecosystem-dotnet = .NET
ecosystem-swift = Swift
ecosystem-zig = Zig
ecosystem-dart = Dart и Flutter
ecosystem-ruby = Ruby
ecosystem-elixir = Elixir
ecosystem-android = Android
ecosystem-docker = Docker

backend-slimstore-fuse = Хранилище Slimmy
backend-btrfs-compression = Сжатие Btrfs
backend-zfs-compression = Сжатие ZFS
backend-ntfs-compression = Сжатие NTFS
backend-reflink-dedup = общие блоки с копированием при записи

phase-scan-volumes = Проверка дисков
phase-scan-discover = Поиск проектов
phase-scan-measure = Измерение
phase-scan-estimate = Оценка экономии
phase-scan-duplicates = Поиск одинаковых файлов
phase-scan-done = Сканирование завершено
phase-optimize-prepare = Подготовка
phase-optimize-import = Сжатие
phase-optimize-verify = Проверка
phase-optimize-switch = Переключение
phase-optimize-cleanup = Завершение
phase-restore-prepare = Подготовка
phase-restore-export = Восстановление
phase-restore-verify = Проверка
phase-restore-switch = Переключение

warning-permission-denied = доступ запрещён
warning-unreadable = не удалось прочитать
warning-not-a-directory = не каталог
warning-skipped-mount = другая файловая система, не просматривалась
warning-skipped-other-user = принадлежит другому пользователю
warning-too-deep = слишком глубокая вложенность
warning-more-warnings = остальные предупреждения не показаны

## Проекты и управляемые каталоги

projects-title = Проекты
managed-title = Управляемые каталоги
managed-none = Slimmy пока не управляет ни одним каталогом.
projects-approved = Одобрены для автоматической оптимизации
projects-excluded = Никогда не затрагиваются
projects-added = { $path } одобрен для автоматической оптимизации.
projects-add-excluded = { $path } исключён; сначала уберите его из scan.protected
projects-excluded-done = Slimmy никогда ничего не тронет внутри { $path }.
projects-excluded-managed = Каталоги внутри него уже управляются и останутся такими ({ $count }); восстановите их через «slimmy projects restore».
restore-done = { $path } снова обычный каталог ({ $size }, { $time }).
restore-left = Каталогов всё ещё под управлением: { $count }.

## Сжатие и дедупликация

compression-title = Сжатие
compression-saved = Сэкономлено сжатием, измерено: { $size }
compression-settings = Кодек { $codec }; уровни: активный { $hot }, недавний { $warm }, неактивный { $cold }
compression-now = Управляемое содержимое: { $content }, занимает { $disk }.
dedup-title = Дедупликация
dedup-disabled = Дедупликация отключена в конфигурации.
dedup-saved = Сэкономлено объединением одинаковых файлов, измерено: { $size }
dedup-found = Последнее сканирование ({ $time }): одинаковых файлов — { $files } в группах ({ $groups }), можно объединить около { $size }.
dedup-explanation = Одинаковые файлы делят место на диске и остаются независимыми: изменение одного никогда не меняет другой.

## Проверка и восстановление

verify-offline-note = Во время проверки каталог ненадолго недоступен. Используемые каталоги пропускаются.
verify-ok = { $path }: без повреждений (блоков: { $blocks }, { $size }).
verify-damaged = { $path }: найдено проблем: { $count }.
verify-summary-damaged = Найдено проблем: { $count }; затронуты файлы, перечисленные выше
repair-nothing = Чинить нечего.
repair-rolled-back = прерванная операция отменена
repair-completed = прерванная операция завершена
repair-mounted = доступен
repair-not-mounted = не удалось смонтировать
repair-stale = помощник монтирования не отвечает
repair-failed = ошибка

## Демон

daemon-running = Демон работает (процесс { $pid }, с { $since }).
daemon-not-running = Демон не запущен.
daemon-already-running = Демон уже работает.
daemon-started = Демон работает.
daemon-stopped = Демон остановлен.
daemon-stopped-mounts = Управляемые каталоги остаются доступными ({ $count }). Пока демон не запущен снова, за ними никто не следит.
daemon-stop-timeout = демон не остановился вовремя; возможно, он завершает операцию
daemon-executable-missing = программа slimmyd не найдена ни рядом со slimmy, ни в PATH
daemon-installed = Теперь демон запускается вместе с вашим сеансом.
daemon-uninstalled = Демон больше не запускается вместе с вашим сеансом.
daemon-uninstall-warning = После перезагрузки управляемым каталогам ({ $count }) нужен демон. Без него выполните «slimmy repair», чтобы сделать их доступными.
daemon-uninstall-confirm = Больше не запускать демон вместе с сеансом?
daemon-working = Работает: { $job }
daemon-holding = Ожидает: { $reason }
daemon-idle = Простаивает, следит за одобренными папками.
daemon-idle-manual = Простаивает. Автоматическая оптимизация выключена.
daemon-paused = Автоматическая работа приостановлена до «slimmy resume».
daemon-paused-until = Автоматическая работа приостановлена до { $time }.
daemon-resumed = Автоматическая работа продолжается.
daemon-next-cycle = Следующая проверка: { $time }
daemon-disk-pressure = { $path } почти заполнен.
pause-mounts-note = Во время паузы управляемые каталоги остаются доступными.
job-scan = сканирование
job-apply = оптимизация
job-restore = восстановление
job-automatic = автоматическая оптимизация
holding-paused = приостановлено
holding-on-battery = работа от батареи
holding-busy = компьютер занят
holding-low-memory = мало памяти
service-not-installed = Не запускается вместе с сеансом («slimmy daemon install»).
service-installed = Настроен на запуск вместе с сеансом.
service-running = Запущен вашим сеансом.
service-unavailable = В этом сеансе нет менеджера служб; запустите демон командой «slimmy daemon start».
config-reload-failed = Работающий демон не принял новую конфигурацию; перезапустите его.

## Docker

docker-title = Docker { $version } ({ $context })
docker-disabled = Поддержка Docker отключена (docker.enabled).
docker-not-found = для этого пользователя не найден демон Docker
docker-images = Образы
docker-containers = Контейнеры
docker-volumes = Тома
docker-networks = Сети
docker-build-cache = Кэш сборки
docker-builders = Сборщики
docker-anonymous = анонимный
docker-count-resources = { $count ->
    [one] { $count } ресурс
    [few] { $count } ресурса
    [many] { $count } ресурсов
   *[other] { $count } ресурса
}
docker-volumes-note = Тома показаны для сведения. Slimmy никогда не удаляет том, если вы не назвали его.
docker-volumes-never = Тома никогда не входят в очистку.
docker-coolify = Здесь работает Coolify, который сам наводит порядок: образы с тегами, контейнеры и сети оставлены ему.
docker-advice-title = Рекомендации
docker-cleanup-title = Очистка Docker
docker-cleanup-empty = Удалять нечего: всё используется, недавно создано или защищено.
docker-cleanup-cache = Кэш сборки, который можно очистить: около { $size }
docker-cleanup-estimate = Освободится не больше { $size } (слои, общие с оставляемыми образами, сохранятся).
docker-cleanup-kept = Неиспользуемые ресурсы, которые сохраняются ({ $count }):
docker-cleanup-confirm = Удалить элементы ({ $count })? Это нельзя отменить.
docker-cleanup-done = Освобождено { $size }, измерено.
docker-cache-summary = { $size } в записях ({ $count }), используется { $in_use }.
docker-cache-gc-hint = Чтобы кэш всегда оставался в пределах, включите собственную автоочистку BuildKit: «slimmy docker cache gc --budget 20GB».
docker-cache-prune-confirm = Очистить кэш сборки сейчас? Следующие сборки заново создадут всё нужное.
docker-gc-needs-budget = укажите лимит через --budget (например, 20GB) или задайте docker.build_cache_budget_bytes
docker-gc-desktop = Docker Desktop хранит эту настройку в своих параметрах (Settings, Docker Engine); Slimmy её не меняет
docker-gc-unchanged = Автоочистка уже настроена так.
docker-gc-validated = Проверено командой dockerd --validate.
docker-gc-not-validated = Здесь нет dockerd, чтобы проверить этот файл.
docker-gc-confirm = Записать { $path }?
docker-gc-written = Записано.
docker-gc-backup = Прежний файл сохранён как { $path }.
docker-gc-restart = Docker читает этот файл при запуске. Slimmy не перезапускает Docker: сделайте это, когда остановка контейнеров допустима.
docker-gc-how-to-write = Ничего не записано. Добавьте --write, чтобы изменить файл (резервная копия сохранится).
docker-protect-title = Никогда не удаляется при очистке
docker-protect-labels = Метки
docker-protect-images = Образы
docker-protect-compose = Проекты Compose
docker-protect-always = Также всегда сохраняются: всё используемое, недавние образы и самые новые версии каждого репозитория.
docker-protect-remove-what = укажите, что убрать: --label, --image или --compose-project
docker-volumes-remove-warning = Том хранит данные, которые ничто не сможет восстановить. Эти тома будут удалены, если их никто не использует и не защищает:
docker-volumes-remove-confirm = Безвозвратно удалить тома ({ $count })?
docker-kind-image = образ
docker-kind-container = контейнер
docker-kind-network = сеть
docker-kind-volume = том
docker-outcome-removed = удалено
docker-outcome-gone = уже нет
docker-outcome-protected = защищено
docker-outcome-in-use = используется
docker-outcome-refused = отказано
docker-outcome-failed = ошибка
protection-in-use = используется
protection-builtin = встроенный
protection-label = метка
protection-pinned = шаблон образа
protection-compose-project = проект Compose
protection-coolify = Coolify
protection-recent = недавний
protection-rollback = сохранён для отката
advice-coolify-manages-cleanup = Coolify сам очищает Docker; оставьте это ему, а Slimmy используйте для кэша сборки.
advice-log-rotation = С этим драйвером журналов логи контейнеров растут без ограничений, пока не задан max-size.
advice-build-cache-over-budget = Кэш сборки превысил лимит.
advice-build-cache-large = Кэш сборки велик; задайте лимит.
advice-builder-without-gc = У этого сборщика нет автоочистки.
advice-large-image = Большой образ; помогут более лёгкая база или многоэтапная сборка.
advice-stopped-containers = Остановленные контейнеры хранят данные.
advice-unused-volumes-review = Неиспользуемые тома хранят данные; просмотрите их сами командой «slimmy docker volumes».
advice-native-compression-possible = Хранилище Docker находится на файловой системе со сжатием.
advice-remote-context = Этот контекст — другая машина: её диск — не этот.

## История, конфигурация, диагностика

history-title = История
history-empty = Пока ничего не сделано.
history-clear-confirm = Забыть всю историю, включая счётчики экономии?
history-cleared = Удалено записей: { $count }.
rules-builtin = встроенное
rules-user = ваше
doctor-config = Конфигурация
doctor-rules = Правила обнаружения
doctor-fuse = FUSE
doctor-mount-helper = Помощник монтирования
doctor-fusermount = fusermount
doctor-state = База состояния
doctor-volume = Том
doctor-managed = Управляемые каталоги
doctor-service = Служба
doctor-daemon = Демон
doctor-docker = Docker
doctor-fuse-missing = недоступно: сжатые хранилища здесь не могут быть подключены
doctor-helper-missing = программа slimmy-fs не найдена ни рядом со slimmy, ни в PATH
doctor-fusermount-missing = не найден; установите пакет fuse3
doctor-daemon-running = работает
doctor-healthy = Всё в порядке.
doctor-problems = Найдены проблемы; смотрите строки с отметкой ✗.

## Бенчмарки, удаление, справка

benchmark-missing = инструмент slimmy-bench не установлен; он входит в репозиторий исходного кода (cargo build -p slimmy-benchmarks)
uninstall-managed = Slimmy всё ещё управляет каталогами ({ $count }):
uninstall-choose = выберите --restore-all, чтобы снова сделать их обычными каталогами, или --leave-managed, чтобы оставить как есть
uninstall-confirm = Удалить службу Slimmy и остановить демон?
uninstall-history-exported = История сохранена в { $path }.
uninstall-restored = { $path } восстановлен.
uninstall-stopped = Удаление остановлено здесь, чтобы всё оставалось доступным. Освободите место или закройте программы, использующие эти каталоги, и повторите попытку.
uninstall-done = Служба удалена, демон остановлен.
uninstall-left-managed = Каталогов всё ещё под управлением: { $count }.
uninstall-recovery = Они остаются доступными до следующей перезагрузки. После неё их прочитает «slimmy repair» или отдельный инструмент «slimmy-rescue»; сохраните один из двух.
uninstall-data-kept = Данные Slimmy остаются в { $path }; они никогда не удаляются за вас.
uninstall-packages = Сами программы удалите тем же инструментом, которым устанавливали.
man-written = Страниц записано: { $count }, в { $path }.

## Ошибки

error-io = Ошибка файловой операции.
error-permission-denied = Доступ запрещён.
error-not-found = Не найдено.
error-no-space = Недостаточно свободного места.
error-config = Конфигурация недействительна.
error-invalid = Так сделать нельзя.
error-unsupported = Здесь не поддерживается.
error-busy = Что-то используется.
error-integrity = Проверка целостности не пройдена.
error-cancelled = Отменено.
error-refused = Отклонено правилом безопасности.
error-protocol = Демон и эта программа не понимают друг друга.
error-docker = Docker сообщил о проблеме.
error-db = База состояния сообщила о проблеме.
error-daemon-unavailable = Демон не запущен.
hint-busy = Закройте использующие это программы или дождитесь окончания текущей операции, затем повторите попытку.
hint-daemon-unavailable = Запустите его командой «slimmy daemon start».
hint-no-space = Ничего не изменено. Освободите место и повторите попытку.
hint-protocol = Перезапустите демон, чтобы версии совпадали.
hint-integrity = Эта проверка ничего не изменила. Восстановите затронутые файлы из их источника.

## Описания команд

help-scan = Найти, что занимает место, и оценить возможную экономию, ничего не меняя
help-status = Показать, чем управляет Slimmy, сколько сэкономлено и что делает демон
help-optimize = Просканировать, показать план и выполнить его после подтверждения
help-plan = Составить план по последнему сканированию и сохранить его для «slimmy apply»
help-apply = Выполнить план, сохранённый «slimmy plan»
help-projects = Проекты и каталоги: список, одобрение, исключение, восстановление
help-projects-list = Проекты последнего сканирования и каталоги под управлением Slimmy
help-projects-add = Одобрить папку для автоматической оптимизации
help-projects-exclude = Никогда ничего не трогать внутри папки
help-projects-restore = Снова сделать управляемые каталоги обычными
help-compression = Прозрачное сжатие
help-compression-status = Показать текущее состояние и измеренную экономию
help-dedup = Дедупликация
help-dedup-status = Показать текущее состояние и измеренную экономию
help-daemon = Фоновая служба
help-daemon-start = Запустить фоновую службу
help-daemon-stop = Остановить её; управляемые каталоги остаются доступными
help-daemon-status = Показать, что она делает
help-daemon-install = Запускать её вместе с сеансом
help-daemon-uninstall = Больше не запускать её вместе с сеансом
help-pause = Приостановить автоматическую работу
help-resume = Продолжить автоматическую работу
help-docker = Docker и BuildKit: анализ и выборочная очистка
help-docker-scan = Показать образы, контейнеры, тома, сети и кэш сборки с тем, что защищает каждый
help-docker-status = Кратко показать использование диска Docker и рекомендации
help-docker-cleanup = Удалить неиспользуемые образы, а по запросу — остановленные контейнеры и неиспользуемые сети
help-docker-protect = Показать или изменить то, что очистка никогда не удаляет
help-docker-cache = Кэш сборки: использование, очистка и собственная автоочистка BuildKit
help-docker-cache-status = Показать кэш сборки и сборщики
help-docker-cache-prune = Попросить BuildKit очистить кэш сейчас
help-docker-cache-gc = Включить автоочистку BuildKit в daemon.json Docker
help-docker-volumes = Показать тома; удалять только явно названные
help-history = Что было сделано, с измеренными размерами
help-config = Прочитать или изменить конфигурацию
help-config-show = Вывести всю конфигурацию
help-config-get = Вывести одно значение
help-config-set = Изменить одно значение; результат проверяется перед сохранением
help-config-path = Показать, где лежит файл конфигурации
help-config-rules = Показать правила обнаружения, встроенные и ваши
help-doctor = Проверить, что эта машина и эта установка в порядке
help-verify = Перечитать и проверить каждый сохранённый блок
help-repair = Завершить или отменить прерванные операции и вернуть управляемые каталоги
help-benchmark = Запустить воспроизводимые бенчмарки (нужен инструмент slimmy-bench)
help-uninstall = Подготовить удаление Slimmy, не теряя доступа к данным
help-completions = Вывести скрипт автодополнения для оболочки
help-man = Записать страницы справки

## Инструмент восстановления (slimmy-rescue)

rescue-about = Извлечь файлы из хранилища Slimmy без Slimmy, его службы и его базы данных
rescue-help-find = Показать хранилища этого пользователя
rescue-help-info = Описать хранилище и проверить, что его структура читается
rescue-help-list = Показать файлы хранилища
rescue-help-verify = Прочитать каждый блок и сверить его с контрольной суммой, ничего не записывая
rescue-help-extract = Скопировать файлы хранилища в новую пустую папку
rescue-none = Хранилища Slimmy не найдены. Проверенные места:
rescue-unknown-origin = источник неизвестен
rescue-state-ready = читается
rescue-state-interrupted = операция прервана
rescue-state-in-use = используется
rescue-in-use = Это хранилище открыто другой программой, скорее всего чтобы обслуживать его каталог.
rescue-in-use-hint = Если прочитать его сейчас, вы получите последнее сохранённое состояние. Сначала отмонтируйте каталог или укажите --allow-in-use.
rescue-label-store = Хранилище
rescue-label-origin = Принадлежит
rescue-label-created = Создано
rescue-format = Формат: { $name } версии { $version }, блоки по { $size }
rescue-log = Записей в журнале метаданных: { $records } (файлов журнала: { $files })
rescue-log-damaged = Журнал метаданных повреждён в файле { $file } на байте { $offset }. Файлы показаны в том виде, в каком они были непосредственно перед этим.
rescue-segments = Сохранённых блоков: { $blocks } (файлов сегментов: { $segments }, { $size } на диске)
rescue-torn = Нечитаемые байты в конце сегментов пропущены (прерванная запись или повреждение): { $size }
rescue-segment-error = Не удалось прочитать сегмент { $id }: { $error }
rescue-contents = Содержимое: { $files }, { $dirs }, ссылок: { $links }, { $size }
rescue-missing = Блоков нет ни в одном сегменте: { $count }. В затронутых файлах на их месте будут нули.
rescue-interrupted = Операция над этим хранилищем была прервана ({ $operation }). Если Slimmy ещё установлен, «slimmy repair» завершит или отменит её.
rescue-no-space = Для извлечения нужно { $needed }, но в { $path } свободно только { $free }.
rescue-extracting = Извлечение в { $path }
rescue-extracted = Извлечено: { $files }, { $dirs }, ссылок: { $links }, { $size } за { $time }.
rescue-damaged = Повреждённых файлов (нечитаемые части заполнены нулями): { $count }
rescue-bad-blocks = нечитаемых блоков: { $count }
rescue-warnings = Воспроизведено не в точности: { $count }
rescue-store-untouched = Хранилище было только прочитано; в нём ничего не изменилось.
rescue-move-hint = Проверьте результат, затем переместите его в { $path }, если ему место там.
rescue-verify-ok = Каждый блок из { $files } прочитан и совпал со своей контрольной суммой ({ $size }).
