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
notice-compacted = Slimmy вернул { $size }, которые ещё занимали удалённые или перезаписанные файлы.
notice-rewritten = { $path } постоянно перезаписывается ({ $size } в день). Обычная папка подойдёт лучше: Slimmy может её восстановить.
notice-action-failed = Slimmy не смог оптимизировать { $path }. Папка осталась как была; причина — в журнале действий.
notice-mount-failed = Не удалось смонтировать { $path }. Данные в сохранности; выполните «slimmy repair».
notice-mounts-failed = Не удалось смонтировать управляемые папки: { $count }. Данные в сохранности; выполните «slimmy repair».
notice-disk-pressure = { $path } почти заполнен: осталось { $size }.
notice-disk-writes = На диск { $path } записывается намного больше обычного: около { $size } в день. Подробности: «slimmy disk».
notice-disk-wear = Диск { $path } изнашивается. Подробности: «slimmy disk».
notice-cycle-failed = Slimmy не смог завершить оптимизацию. То, что не удалось, осталось как было; причина — в журнале действий.
notice-cycle-started = Slimmy проверяет одобренные папки.
time-in = через { $span }
time-ago = { $span } назад
time-soon = через мгновение
time-just-now = только что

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

status-saved = Всего за всё время, по замерам каждой операции: { $size }
status-gain-now = Сейчас экономится: { $size }
status-loss-now = Хранилища занимают на { $size } больше, чем их файлы
status-unmeasured = Не учтено папок: { $count }. Они не подключены или подключены старой версией Slimmy.
status-store-bigger = { $path } занимает { $disk } при { $content } файлов
status-waste = Можно вернуть до { $size }
status-compact-hint = `slimmy compact --all` вернёт его сразу; служба делает это сама, когда накопится достаточно.
status-rewritten = { $path } слишком часто перезаписывается для хранилища: { $written } в день при { $content } файлов
status-rewritten-hint = `slimmy projects restore { $path }` снова сделает её обычной папкой, и автоматическая оптимизация её больше не тронет.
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
cleanup-not-asked = Некому выбрать удаления, поэтому ни одно не выбрано. Чтобы удалить, выполните «slimmy plan --cleanup», затем «slimmy apply --only» с их номерами.
cleanup-confirm = Удалить также восстановимые каталоги ({ $count }, { $size })?
outcome-done = выполнено
outcome-skipped = пропущено
outcome-failed = ошибка
outcome-cancelled = отменено

action-compress-native = Сжать средствами файловой системы
action-adopt-into-store = Сжать
action-dedup-files = Объединить одинаковые файлы
action-clean-directory = Удалить
action-prune-cache = Почистить его инструментом
action-clean-variants = Удалить старые сборки
action-docker-remove = Удалить ресурсы Docker
action-docker-build-cache-prune = Очистить кэш сборки Docker
action-restore = Восстановить
action-compact = Уплотнить
action-fix-access = Вернуть вам файлы
risk-low = низкий
risk-medium = средний
risk-high = высокий
reversibility-reversible = да
reversibility-content-preserving = да, содержимое не меняется
reversibility-requires-downtime = да, короткая пауза
reversibility-irreversible = нет

reason-active = используется прямо сейчас
reason-deleted-instead = вместо этого удаляется
reason-rebuilt-on-next-build = используется: после удаления пересоберётся при следующей сборке
reason-unmovable = часть принадлежит другому пользователю (часто контейнеру Docker)
reason-failed-before = в прошлый раз не удалось, с тех пор без изменений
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
reason-left-alone = не трогается: слишком часто перезаписывается для хранилища
reason-unsupported = не поддерживается на этой файловой системе
reason-compressible-content = сжимаемое содержимое
reason-unused-regenerable = восстановимо и не используется
reason-worktree-orphaned = его рабочее дерево удалено из репозитория: его больше ничто не соберёт
reason-worktree-branch-deleted = ветка его рабочего дерева удалена, обычно после слияния
reason-rebuildable-cache = кэш инструмента, создаётся заново сам
reason-tool-prune = только то, что больше не используется, самим инструментом
reason-superseded-builds = старые сборки, заменённые более новыми и не использовавшиеся неделю
estimate-after-run = измеряется после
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
phase-optimize-move = Перенос файлов пакетами
phase-optimize-verify = Проверка
phase-optimize-switch = Переключение
phase-optimize-cleanup = Завершение
phase-restore-prepare = Подготовка
phase-restore-export = Восстановление
phase-restore-verify = Проверка
phase-restore-switch = Переключение
phase-compact = Уплотнение
phase-repair-search = Поиск перемещённых точек подключения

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
restore-left-alone = Автоматическая оптимизация не будет его трогать (automation.skip).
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

compact-offline-note = Пока хранилище каталога уплотняется, каталог ненадолго недоступен. Используемые каталоги пропускаются.
compact-done = { $path }: освобождено { $size }.
compact-total = Всего освобождено: { $size }.
update-checking = Поиск новой версии…
update-up-to-date = Slimmy { $version } — последняя версия.
update-none-published = В этом канале ещё не опубликовано ни одной версии.
update-available = Доступна Slimmy { $version } (установлена: { $current }).
update-notes = Что нового: { $url }
update-confirm = Установить Slimmy { $version } сейчас?
update-installing = Установка Slimmy { $version }…
update-installed = Slimmy { $version } установлена.
update-daemon-restarted = Демон теперь работает на новой версии. Управляемые каталоги всё это время оставались доступны.
update-daemon-restart-failed = Не удалось перезапустить демон ({ $reason }). Перезапустите его командами slimmy daemon stop, затем slimmy daemon start.
update-how-package = Эта копия установлена из пакета. Обновите её так:
update-how-page = Эта копия обновляется тем же способом, каким была установлена. Скачайте новую версию здесь:
update-how-source = Эта копия собрана из исходного кода или скопирована вручную. Скачайте новую версию здесь:
update-check-only = Установите её командой slimmy update.
verify-offline-note = Во время проверки каталог ненадолго недоступен. Используемые каталоги пропускаются.
verify-ok = { $path }: без повреждений (блоков: { $blocks }, { $size }).
verify-damaged = { $path }: найдено проблем: { $count }.
verify-summary-damaged = Найдено проблем: { $count }; затронуты файлы, перечисленные выше
repair-nothing = Чинить нечего.
repair-elsewhere = { $path }: здесь нет управляемых папок. В этой папке только ищутся перемещённые точки монтирования.
repair-rolled-back = прерванная операция отменена
repair-completed = прерванная операция завершена
repair-returned-incomplete = возвращена на место, но часть файлов потеряна при неудачном перемещении: переустановите её своим инструментом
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
job-compact = возврат места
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
doctor-disk = Диск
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
error-network = Сетевой запрос не удался.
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
help-compact = Вернуть место данных, которые управляемые каталоги больше не используют
help-update = Найти новую версию Slimmy и установить её
help-repair = Завершить или отменить прерванные операции и вернуть управляемые каталоги
help-tune = Настройки инструментов, которые не дают занимать место
help-tune-list = Настройки, предлагаемые для инструментов этой машины, и их состояние
help-tune-apply = Применить одну в файле настроек инструмента, запомнив прежнее значение
help-tune-undo = Вернуть то, что было до изменения Slimmy
help-disk = Износ дисков и сколько на них записывается за день
help-disk-trim = Сообщить дискам об освобождённом месте сейчас; система запросит администратора
tune-title = Настройки инструментов
disk-none = Здесь нельзя проверить ни один локальный диск. Это работает только в Linux.
disk-volumes = Тома: { $paths }
disk-trim-supported = TRIM: поддерживается
disk-trim-blocked = TRIM: диск поддерживает его, но слой над ним (чаще всего шифрование) не передаёт команду
disk-trim-unsupported = TRIM: не поддерживается
disk-wear = Износ: израсходовано { $percent } расчётного ресурса
disk-wear-unknown = Износ: неизвестен. Диск его не сообщает, или нет UDisks (для дисков NVMe нужна версия 2.10 или новее).
disk-lifetime-written = Записано за всё время работы: { $size }
disk-written-per-day = Записывается за день: в среднем { $size }
disk-written-unknown = Записывается за день: пока неизвестно. Служба Slimmy считает это за полные дни.
disk-slimmy-per-day = Папки, которые обслуживает Slimmy, записывают около { $size } в день на все диски вместе.
disk-alert-worn = Этот диск израсходовал { $percent } расчётного ресурса. Сохраните копию важных данных и запланируйте замену.
disk-alert-wearing-fast = Этот диск быстро изнашивается. При нынешнем темпе до конца расчётного ресурса осталось месяцев: около { $months }. Это оценка.
disk-alert-unusual-writes = Записывается намного больше обычного: около { $size } в день за последние 3 дня, раньше — { $usual }.
disk-schedule-on = Система сама запускает TRIM, обычно раз в неделю.
disk-schedule-off = Система не запускает TRIM сама.
disk-schedule-last = Последний TRIM: { $when }
disk-trim-password = TRIM запускает сама система и может запросить пароль администратора. Slimmy его никогда не видит.
disk-trim-done = TRIM выполнен. Дискам сообщено о свободном месте: { $size }.
disk-trim-hint = Освобождено { $size }. Чтобы сообщить об этом SSD сейчас, не дожидаясь следующего TRIM системы: slimmy disk trim
tune-empty = Для инструментов этой машины настроек не предлагается.
tune-applied = { $id }: записано в { $file }. «slimmy tune undo { $id }» вернёт прежнее значение.
tune-undone = { $id }: { $file } возвращён в прежнее состояние.
tune-column-id = Настройка
tune-column-setting = Что делает
tune-column-state = Состояние
tune-state-available = не применена
tune-state-applied = применена Slimmy
tune-state-already = уже задана вами
tune-note = Каждая настройка меняет один ключ в файле инструмента; остальное содержимое файла сохраняется.
tuning-rust-dev-line-tables-only = Отладочные сборки Rust меньше
tuning-rust-dev-line-tables-only-detail = Отладочные сборки сохраняют номера строк для трассировок и опускают остальную отладочную информацию — результат сборки меньше. Отладчики показывают меньше переменных. Действует для всех проектов, раньше их собственного Cargo.toml.
tuning-javascript-yarn-global-cache = Один кэш Yarn для всех проектов
tuning-javascript-yarn-global-cache-detail = Yarn 2 и 3 копируют каждый пакет в .yarn/cache каждого проекта; эта настройка делает кэш общим. Yarn 4 уже так делает. Собственный .yarnrc.yml проекта по-прежнему решает за него.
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
rescue-shared = общее хранилище, { $count ->
    [one] { $count } папка
    [few] { $count } папки
   *[many] { $count } папок
}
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
rescue-move-member-hint = Проверьте { $folder }, затем переместите его в { $path }, если ему место там.
rescue-verify-ok = Каждый блок из { $files } прочитан и совпал со своей контрольной суммой ({ $size }).

## Desktop application (slimmy-desktop)

desk-on = Вкл.
desk-off = Выкл.
desk-loading = Загрузка…
desk-loading-detail = Чтение состояния Slimmy на этом компьютере.
desk-load-failed = Не удалось прочитать состояние Slimmy
desk-starting = Запуск…
desk-saved = Сохранено.
desk-done = Готово.
desk-dismiss = Закрыть
desk-close = Закрыть
desk-collapse = Свернуть
desk-expand = Развернуть
desk-notifications = Уведомления
desk-action-failed = Не получилось
desk-open-activity = Открыть журнал
desk-waiting-daemon = Начнётся, как только закончится автоматическая проверка.
desk-cancel = Отмена
desk-continue = Продолжить
desk-pause = Пауза
desk-resume = Возобновить
desk-retry = Повторить
desk-refresh = Обновить
desk-enable = Включить
desk-remove = Удалить
desk-remove-item = Удалить { $item }
desk-add = Добавить
desk-add-to = Добавить в «{ $list }»
desk-browse = Выбрать папку…
desk-back = Назад
desk-next = Далее
desk-skip = Пропустить настройку
desk-finish = Готово
desk-get-started = Начать
desk-none = Нет
desk-auto = Автоматически
desk-never = Никогда
desk-unlimited = Без ограничений
desk-available = доступно
desk-unavailable = недоступно
desk-idle = простаивает
desk-estimate = оценка
desk-list-empty = Пока пусто.
desk-search = Поиск проектов
desk-search-placeholder = Имя или путь
desk-path = Папка
desk-path-placeholder = ~/Проекты
desk-pattern = Шаблон
desk-pattern-placeholder = **/vendor/**
desk-docker-protect-input = Метка, образ или проект Compose
desk-docker-protect-placeholder = com.example.keep или postgres:*
desk-filter = Фильтр
desk-sort = Сортировка
desk-reveal = Показать в файловом менеджере
desk-see-all = Показать всё
desk-version = Версия

desk-nav = Разделы
desk-nav-dashboard = Обзор
desk-nav-projects = Проекты
desk-nav-docker = Docker
desk-nav-storage = Хранилище
desk-nav-activity = Активность
desk-nav-settings = Настройки

desk-daemon = Фоновая служба
desk-daemon-active = Активна
desk-daemon-working = Работает
desk-daemon-paused = Приостановлена
desk-daemon-holding = Ожидает
desk-daemon-manual = Автоматизация выключена
desk-daemon-off = Не запущена
desk-daemon-off-detail = Фоновая служба не запущена: ничего не происходит автоматически.
desk-daemon-start = Запустить
desk-daemon-job = { $job }, запущено { $time }, источник: { $origin }
desk-origin-schedule = расписание
desk-origin-cli = командная строка
desk-origin-desktop = это приложение
desk-until = до { $time }
desk-until-resumed = пока вы не возобновите
desk-next-cycle = следующая проверка { $time }
desk-pause-hour = Пауза на час
desk-pause-hour-detail = Час без автоматической работы; потом она возобновится сама.
desk-pause-forever-detail = Без автоматической работы, пока вы её не возобновите.
desk-paused-for = { $minutes ->
    [one] Автоматическая работа приостановлена на { $minutes } минуту.
    [few] Автоматическая работа приостановлена на { $minutes } минуты.
    [many] Автоматическая работа приостановлена на { $minutes } минут.
   *[other] Автоматическая работа приостановлена на { $minutes } минуты.
}
desk-service = Запуск вместе с сеансом
desk-service-running = Запущена вашим сеансом
desk-service-installed = Запускается вместе с сеансом
desk-service-not-installed = Не запускается вместе с сеансом
desk-service-unavailable = Здесь нет менеджера служб
desk-service-install = Запускать вместе с моим сеансом
desk-service-uninstall = Больше не запускать вместе с сеансом

desk-job-scan = Сканирование
desk-job-plan = Подготовка плана
desk-job-optimize = Оптимизация
desk-job-fix-access = Возврат папок
desk-job-restore = Восстановление
desk-job-repair = Исправление
desk-job-verify = Проверка
desk-job-compact = Возврат места
desk-job-compact-failed = Не удалось вернуть место
desk-job-trim = Выполняется TRIM
desk-job-docker = Анализ Docker
desk-job-docker-cleanup = Очистка Docker
desk-job-docker-cache-prune = Сокращение кэша сборки
desk-job-scan-failed = Сканирование не удалось
desk-job-plan-failed = Не удалось подготовить план
desk-job-optimize-failed = Оптимизация не удалась
desk-job-fix-access-failed = Не удалось вернуть папки
desk-job-restore-failed = Восстановление не удалось
desk-job-repair-failed = Исправление не удалось
desk-job-verify-failed = Проверка не удалась
desk-job-trim-failed = TRIM не выполнен
desk-job-docker-failed = Не удалось проанализировать Docker
desk-job-docker-cleanup-failed = Очистка Docker не удалась
desk-job-docker-cache-prune-failed = Не удалось сократить кэш сборки
desk-job-paused = Приостановлено в безопасной точке
desk-cancelling = Остановка в следующей безопасной точке…
desk-files-scanned = Просмотрено файлов: { $count }
desk-files-processed = Обработано файлов: { $count }
desk-rate = { $size }/с
desk-saved-so-far = Сэкономлено на данный момент: { $size }
desk-errors = Ошибок: { $count }

desk-scan-done = Сканирование завершено
desk-scan-partial = Сканирование прервано досрочно: данные неполные
desk-scan-done-detail = Проектов: { $projects }; { $size } зависимостей, сборок и кэшей; за { $time }.
desk-optimize-done = Оптимизация завершена
desk-optimize-partial = Оптимизация завершена с ошибками
desk-optimize-done-detail = { $failed ->
    [0] Сэкономлено { $saved }, освобождено { $freed } (измерено на диске) за { $time }.
   *[other] Сэкономлено { $saved }, освобождено { $freed } (измерено на диске) за { $time }. Не удалось действий: { $failed }; ничего не потеряно.
}
desk-optimize-saved-detail = { $failed ->
    [0] Сэкономлено { $saved } (измерено на диске) за { $time }.
   *[other] Сэкономлено { $saved } (измерено на диске) за { $time }. Не удалось действий: { $failed }; ничего не потеряно.
}
desk-restore-done = Восстановлено папок: { $count }
desk-repair-done = Проверено и обслуживается папок: { $count }
desk-verify-ok = Проверено папок: { $count }; все блоки совпадают
desk-verify-damaged = Обнаружены повреждения
desk-cancelled = Остановлено
desk-cancelled-detail = Остановлено в безопасной точке. Всё как до текущего шага.
desk-docker-cleaned = Удалено ресурсов Docker: { $count }; освобождено { $size } (измерено)
desk-docker-refused = Оставлено: { $count } — Docker отказал или ресурс начал использоваться.
desk-docker-cache-pruned = Кэш сборки сокращён: освобождено { $size } (измерено)
desk-notice-scanned = Сканирование завершено: можно сэкономить около { $size }, ничего не удаляя.
desk-notice-update = Доступна Slimmy { $version }.

desk-scan = Сканировать
desk-scan-detail = Заново осмотреть папки. Только чтение; ничего не меняется.
desk-scan-my-computer = Сканировать мой компьютер
desk-review-title = Проверка плана
desk-tune-title = Устранить расход места у источника
desk-tune-detail = Настройки ваших инструментов, которые не дают занимать место. Каждая меняет одну строку в файле инструмента и отменяется.
desk-tune-apply = Применить
desk-tune-undo = Отменить
desk-tune-applied = Настройка применена.
desk-tune-undone = Настройка возвращена как была.
desk-tune-is-applied = Применено Slimmy.
desk-review-detail = Пока ничего не изменилось. Выберите, что может делать Slimmy, проверьте список и запустите оптимизацию.
desk-review-and-optimize = Проверить и оптимизировать
desk-ready-title =
    { $count ->
    [one] ≈ { $size } можно сэкономить в { $count } папке
    *[other] ≈ { $size } можно сэкономить в папках: { $count }
    }
desk-review-step-allow = Что может делать Slimmy
desk-review-step-allow-detail = До последнего шага ничего не меняется.
desk-review-step-folders = Папки
desk-review-step-folders-detail = Сжатые или общие, файлы остаются на своих местах, и всё можно отменить.
desk-review-step-deletions = Удаления
desk-review-step-deletions-detail = Удаляется только отмеченное. Это можно пересоздать, но не отменить.
desk-review-step-confirm = Подтверждение
desk-review-step-confirm-detail = Как перемещаются папки и сколько должен получить каждый диск.
desk-plan-preparing = План готовится по последнему сканированию.
desk-last-scan = Последнее сканирование { $time }
desk-no-scan-yet = Сканирований ещё не было
desk-first-scan = Узнайте, что можно сэкономить
desk-first-scan-detail = Сканирование только читает: оно измеряет зависимости, сборки и кэши и оценивает, сколько дадут сжатие и общее хранение.
desk-rule-warnings = { $count ->
    [0] Все правила загружены
   *[other] Не удалось прочитать файлов правил: { $count }; см. «slimmy config rules».
}

desk-stat-storage = Хранилище
desk-stat-free = свободно { $size }
desk-stat-managed = Под управлением Slimmy
desk-stat-managed-detail = Папок: { $count }, { $size }
desk-stat-saved = Всего за всё время
desk-stat-gain = Экономия сейчас
desk-stat-loss = Потери сейчас
desk-stat-gain-detail = можно вернуть до { $size }
desk-stat-saved-detail = сжатие { $compression }, общее хранение { $dedup }, измерено
desk-stat-freed = Освобождено удалением
desk-stat-freed-detail = восстановимое содержимое, которое вы решили удалить
desk-stat-remaining = Ещё можно сэкономить
desk-stat-remaining-detail = оценка по последнему сканированию
desk-stat-sizes = Размер на диске
desk-stat-sizes-detail = { $logical } содержимого
desk-stat-projects = Проекты
desk-stat-projects-detail = оптимизировано: { $count }

desk-chart-title = Место со временем
desk-chart-label = Сэкономленное и освобождённое место со временем, измерено: всего { $size }
desk-chart-empty = Кривая появится после первых оптимизаций.
desk-ecosystems-title = По экосистемам
desk-ecosystems-legend = На диске · можно сэкономить (оценка)
desk-ecosystems-empty = Запустите сканирование, чтобы увидеть, куда уходит место.
desk-health-title = Состояние хранилища
desk-health-nothing = Пока ничего не управляется
desk-health-ok = Папок обслуживается нормально: { $count }
desk-health-problems = Папок требуют внимания: { $count }
desk-native-compression = Сжатие файловой системы
desk-repair = Исправить
desk-repair-detail = Завершает или откатывает прерванные операции и снова обслуживает каждую управляемую папку.
desk-recent-title = Недавняя активность

desk-allow-compression = Сжимать
desk-allow-compression-detail = Файлы остаются на месте и читаются так же; занимают меньше места. Обратимо.
desk-allow-dedup = Объединять одинаковые файлы
desk-allow-dedup-detail = Одинаковые файлы делят место и остаются независимыми. Обратимо.
desk-allow-cleanup = Удалять восстановимое содержимое
desk-allow-cleanup-detail = Только то, что ваши инструменты пересобирают (зависимости, сборки). Необратимо; выбирается по одному.
desk-category-compression = Сжатие · папок: { $count }
desk-category-dedup = Общее хранение · групп: { $count }
desk-category-cleanup = Удаление · папок: { $count }
desk-category-docker = Docker · действий: { $count }
desk-category-not-allowed = Не разрешено выше: останется без изменений.
desk-allow-docker = Удалять неиспользуемые данные Docker
desk-allow-docker-detail = Образы, остановленные контейнеры и кэш сборки, которые ничем не используются. Тома не затрагиваются никогда. Выбирается по одному.
desk-category-access = Доступ · папок: { $count }
desk-cleanup-summary = Будет удалено папок: { $count } ({ $size }).
desk-nothing-selected = Ничего не выбрано: отметьте в плане ниже, что нужно сделать.
desk-undo = Обратимо: { $value }
desk-irreversible = Необратимо
desk-no-plan = Плана пока нет
desk-no-plan-detail = Запустите сканирование или подготовьте предпросмотр по последнему.
desk-plan-empty-detail = Всё найденное уже оптимизировано, используется, защищено или слишком мало, чтобы этим заниматься.
desk-plan-total = Действий: { $count }, около { $size }
desk-optimize-now = Оптимизировать сейчас
desk-optimize-amount = Оптимизировать ≈ { $size }
desk-optimize-project = Оптимизировать сейчас
desk-optimize-project-detail = Выбирает то, что экономит место в этом проекте без удаления, для подтверждения на главной странице. Автоматическая проверка сделает это, когда проект будет в покое.
desk-fix-access-hint = Часть этой папки принадлежит другому пользователю, обычно root, потому что её создал контейнер Docker. Чтобы этого избежать, запускайте контейнер от своего пользователя (user: "$UID:$GID" в Compose).
desk-fix-access-detail = Снова делает вас владельцем этой папки. Система запросит пароль администратора; Slimmy его никогда не видит.
desk-fix-all = Вернуть все ({ $count })
desk-fix-all-detail = Возвращает вам сразу все папки, которые не удалось переместить. Система спросит пароль администратора не более одного раза и только если частью владеет другой пользователь.
desk-fixed =
    { $count ->
    [one] { $count } папка снова ваша
    *[other] Папок снова ваших: { $count }
    }
desk-fixed-password =
    { $count ->
    [one] Пароль администратора понадобился для { $count }; остальные нужно было лишь снова открыть.
    *[other] Пароль администратора понадобился для { $count }; остальные нужно было лишь снова открыть.
    }
desk-optimize-them = Оптимизировать сейчас

desk-projects-empty = Проектов пока нет
desk-projects-subtitle = Проектов найдено сканированием { $time }: { $count }
desk-filter-all = Все
desk-filter-optimized = Оптимизированные
desk-filter-savable = Можно сэкономить
desk-filter-protected = Защищённые
desk-sort-size = Размер
desk-sort-savings = Экономия
desk-sort-name = Имя
desk-sort-activity = Активность
desk-state-protected = защищён
desk-state-optimized = оптимизирован
desk-state-approved = ещё не оптимизирован
desk-no-match = Нет подходящих проектов
desk-no-match-detail = Измените поиск или фильтр.
desk-logical = { $size } содержимого
desk-before-after = До → после
desk-saved-measured = Сэкономлено { $size }, измерено
desk-directories = Папки
desk-approve = Одобрить для автоматизации
desk-unapprove = Исключить из автоматизации
desk-approve-detail = Фоновая служба сможет сжимать и объединять здесь файлы, но никогда не удалять.
desk-protect = Никогда не трогать
desk-unprotect = Снова разрешить
desk-protect-detail = Slimmy никогда ничего не изменит в этой папке.
desk-restore-confirm-title = Восстановить { $path }?
desk-restore-confirm-body = Папка снова станет обычной, с точно теми же файлами. Во время переноса она ненадолго недоступна и требует на диске свободного места, равного её размеру.
desk-tech-target = Правило { $rule } · { $ecosystem } · восстановимо: { $regenerable } · содержимое { $logical } · общее { $shared } · файлов { $files } · признак { $evidence }
desk-tech-project = Git: { $git } · worktree: { $worktree } · монорепозиторий: { $monorepo } · манифесты: { $manifests }
desk-tech-managed = Хранится в { $location } · { $codec } уровень { $level } · файлов { $files } · с { $created }

desk-docker-off = Поддержка Docker выключена
desk-docker-subtitle = Образы, контейнеры, тома и кэш сборки; только чтение до очистки.
desk-docker-analyze = Проанализировать Docker
desk-docker-analyze-title = Анализ места, занятого Docker
desk-docker-analyze-detail = Slimmy читает, что хранит Docker и что это использует. Ничего не удаляется без вашего подтверждения, а тома — никогда.
desk-docker-failed = Не удалось прочитать Docker
desk-docker-header = Docker { $version } · контекст { $context } · прочитано { $time }
desk-docker-tab-overview = Обзор
desk-docker-tab-images = Образы
desk-docker-tab-containers = Контейнеры
desk-docker-tab-volumes = Тома
desk-docker-tab-build-cache = Кэш сборки
desk-docker-tab-builders = Сборщики
desk-docker-tab-policies = Хранение
desk-docker-tab-protected = Защищённые
desk-docker-tab-cleanup = Предпросмотр очистки
desk-docker-images-detail = образов: { $count }; { $unused } только в неиспользуемых
desk-docker-containers-detail = контейнеров: { $count }; остановлено: { $stopped }
desk-docker-volumes-detail = томов: { $count }; не используется: { $unused }
desk-docker-cache-detail = используется { $size }
desk-docker-engine = Движок
desk-docker-kind = Тип
desk-docker-desktop = Docker Desktop
desk-docker-rootless = Docker без root
desk-docker-engine-kind = Docker Engine
desk-storage-driver = Драйвер хранилища
desk-root-dir = Папка данных
desk-log-driver = Драйвер журналов
desk-endpoint = Точка подключения
desk-exclusive = Только своё
desk-writable = Записано
desk-compose = Проект Compose
desk-current = Текущий
desk-configured = настроено
desk-not-configured = нет
desk-buildx-missing = Docker Buildx не установлен: список сборщиков недоступен.
desk-docker-cache-prune = Сократить кэш сборки
desk-docker-clean = Очистить
desk-docker-opt-images = Неиспользуемые образы
desk-docker-opt-containers = Остановленные контейнеры
desk-docker-opt-networks = Неиспользуемые сети
desk-docker-opt-build-cache = Кэш сборки сверх бюджета или старше предела
desk-cfg-docker-image-min-age-hours = Сохранять образы новее, чем
desk-cfg-docker-keep-versions-per-repository = Версий на репозиторий
desk-cfg-docker-build-cache-budget-bytes = Бюджет кэша сборки
desk-cfg-docker-build-cache-min-age-hours = Сохранять кэш сборки новее, чем
desk-cfg-docker-prune-stopped-containers = Удалять остановленные контейнеры
desk-cfg-docker-prune-unused-networks = Удалять неиспользуемые сети

desk-storage-subtitle = Диски, возможности их файловых систем и каждая папка под управлением Slimmy.
desk-volume-usage = Занято { $used } из { $total } · свободно { $free }
desk-read-only = только чтение
desk-removable = съёмный
desk-network = сетевой
desk-cap-compression = сжатие
desk-cap-reflink = copy-on-write
desk-cap-fuse = FUSE
desk-cap-sparse = разрежённые файлы
desk-cap-dedupe-range = общие экстенты
desk-cap-hardlinks = жёсткие ссылки
desk-cap-per-directory = сжатие по папкам
desk-backends = Методы
desk-stability-validated = готов
desk-stability-experimental = экспериментальный
desk-stability-unavailable = недоступен здесь
desk-backend-reason-not-btrfs = не файловая система Btrfs
desk-backend-reason-volume-not-writable = только чтение или удалённый
desk-backend-reason-dataset-wide-setting = настройка всего набора данных, оставлена вам
desk-backend-reason-not-ntfs = не том NTFS в Windows
desk-backend-reason-linux-only = только Linux
desk-backend-reason-fuse-not-available = FUSE недоступен
desk-backend-reason-native-compression-preferred = файловая система сжимает сама
desk-backend-reason-no-atomic-extent-sharing = нет безопасного объединения экстентов
desk-backend-reason-no-copy-on-write = нет copy-on-write
desk-no-volumes = Диски не найдены
desk-no-volumes-detail = Slimmy не удалось получить список смонтированных файловых систем.
desk-managed-title = Управляемые папки
desk-disks-title = Состояние дисков
desk-trim-now = Запустить TRIM сейчас
desk-content = Содержимое
desk-verify = Проверить
desk-compact = Уплотнить
desk-compact-detail = Возвращает место, которое удалённые и перезаписанные файлы ещё занимают в хранилищах. Файлы не меняются, папки остаются доступными.
desk-compact-done = Возвращено { $size }
desk-compact-nothing = Возвращать нечего
desk-rewritten-detail = Сжатие там мало даёт и изнашивает диск. После восстановления это обычная папка, которую автоматическая оптимизация не трогает.
desk-left-alone = Папки, которые не трогаются
desk-restore-all = Восстановить всё
desk-restore-all-body = Каждая управляемая папка снова станет обычной. Каждой нужно свободное место на диске, равное её размеру; используемые папки пропускаются.
desk-fuse-missing = FUSE недоступен: сжатые папки не могут обслуживаться на этом компьютере.

desk-activity-subtitle = Что выполняется, что запланировано, и каждый измеренный результат.
desk-export-csv = Экспорт в CSV
desk-now-title = Сейчас
desk-no-job = В этом приложении ничего не выполняется.
desk-scheduled = Запланировано
desk-last-cycle = Последняя автоматическая проверка
desk-interrupted-title = Прерванные операции
desk-interrupted-detail = Эти папки перемещались, когда что-то остановилось. Данные в безопасности; исправление завершит или откатит каждую операцию.
desk-history-all = Все
desk-history-done = Выполнено
desk-history-failed = С ошибкой
desk-history-cancelled = Остановлено
desk-failures = Не удалось: { $count } из { $total } операций
desk-diagnostics = Диагностика
desk-config-file = Файл конфигурации
desk-data-dir = Данные
desk-rules-dir = Правила
desk-rules = Правила
desk-fuse = FUSE
desk-open-logs = Открыть папку журналов
desk-open-data = Открыть папку данных
desk-logs-journal = Если фоновую службу запускает сеанс, её журнал находится в системном журнале (journalctl --user -u slimmy).
desk-log-tail = Последние строки журнала

desk-settings-subtitle = Изменения применяются сразу и передаются фоновой службе.
desk-settings-general = Общие
desk-settings-automation = Автоматизация
desk-settings-locations = Места сканирования
desk-settings-exclusions = Исключения
desk-settings-backends = Методы хранения
desk-settings-compression = Сжатие
desk-settings-dedup = Дедупликация
desk-settings-docker = Docker
desk-settings-performance = Производительность
desk-settings-notifications = Уведомления
desk-settings-appearance = Внешний вид
desk-settings-language = Язык
desk-settings-privacy = Конфиденциальность
desk-settings-updates = Обновления
desk-settings-advanced = Дополнительно
desk-settings-recovery = Восстановление
desk-settings-general-detail = Автоматическую работу выполняет фоновая служба; это приложение лишь показывает её и отдаёт ей команды. Закрытие приложения никогда её не останавливает.
desk-settings-automation-detail = Автоматическая работа только сжимает и объединяет файлы, только в одобренных папках, и никогда ничего не удаляет.
desk-settings-locations-detail = Где сканирование ищет проекты и кэши.
desk-settings-exclusions-detail = Защищённые папки никогда не изменяются. Шаблоны полностью скрывают пути от сканирования.
desk-settings-backends-detail = Способ сжатия зависит от файловой системы. Готовые методы покрыты сквозными тестами; экспериментальные нужно включить самостоятельно.
desk-settings-compression-detail = Более высокие уровни экономят больше и тратят больше процессора при записи. Чтение остаётся быстрым на любом уровне.
desk-settings-performance-detail = Автоматическая работа уступает, когда компьютер занят, работает от батареи или мало памяти.
desk-settings-language-detail = Интерфейс меняется сразу. «Автоматически» следует системе.
desk-settings-advanced-detail = Всё это есть и в файле конфигурации, и через «slimmy config».
desk-settings-recovery-detail = Если что-то пошло не так (сбой, заполненный диск), эти действия приводят каждую управляемую папку в известное состояние.
desk-show-onboarding = Снова показать приветственное руководство
desk-scan-roots = Папки для сканирования
desk-exclude-patterns = Шаблоны, исключённые из сканирования
desk-experimental-warning = Экспериментальные методы ещё не проверены на реальных нагрузках. Храните копии важного.
desk-see-storage = Методы каждого диска
desk-codec-zstd = Zstandard (сбалансированный)
desk-codec-lz4 = LZ4 (самый быстрый)
desk-codec-none = Нет
desk-theme-auto = Как в системе
desk-theme-light = Светлая
desk-theme-dark = Тёмная
desk-language-auto = Автоматически
desk-privacy-title = Никакой телеметрии
desk-privacy-detail = Slimmy ничего не собирает и ничего не отправляет о вас. Единственный сетевой запрос — проверка обновлений, когда вы её запрашиваете или включаете.
desk-settings-updates-detail = Slimmy ищет новые версии только по вашей просьбе или раз в день, если включить это ниже. Он запрашивает у GitHub список версий и ничего не отправляет об этом компьютере.
desk-cfg-updates-check-automatically = Автоматически искать новые версии
desk-cfg-updates-check-automatically-detail = Раз в день, пока приложение открыто.
desk-cfg-updates-channel = Предлагаемые версии
desk-update-channel-auto = Рекомендуемые
desk-update-channel-stable = Только стабильные
desk-update-channel-pre-release = И предварительные
desk-update-installed-version = Установленная версия
desk-update-check = Проверить сейчас
desk-update-checking = Проверка…
desk-update-last-checked = Последняя проверка: { $date }
desk-update-install = Установить { $version }
desk-update-installing = Установка { $version }…
desk-update-restart = Slimmy { $version } установлена. Перезапустите приложение, чтобы пользоваться ею.
desk-update-open-page = Открыть страницу загрузки
desk-update-copy-command = Скопировать команду
desk-update-copied = Команда скопирована.
desk-update-failed = Обновление не удалось: { $reason }
desk-clear-history = Очистить историю
desk-open-config = Открыть файл конфигурации
desk-open-rules = Открыть папку правил
desk-cli-hint = Любая настройка доступна и из командной строки: «slimmy config set ключ значение».
desk-rescue-title = Если сам Slimmy не запускается
desk-rescue-detail = Отдельная утилита «slimmy-rescue» читает хранилище напрямую и извлекает его файлы без службы, базы данных и FUSE.
desk-tray-unavailable = В этом сеансе нет значка в области уведомлений
desk-tray-unavailable-detail = Этот рабочий стол не показывает значки в области уведомлений. В GNOME их добавляет расширение AppIndicator; Slimmy никогда не устанавливает его за вас. Закрытие окна закрывает приложение; фоновая служба продолжает работать.

desk-cfg-automation-enabled = Автоматическая оптимизация
desk-cfg-automation-enabled-detail = Сжимать и объединять файлы в одобренных папках, когда компьютер простаивает.
desk-cfg-automation-compress = Сжимать
desk-cfg-automation-dedup = Объединять одинаковые файлы
desk-cfg-automation-adopt-cold = Переносить только давно не используемые папки
desk-cfg-automation-adopt-cold-detail = Включено: в сжатое хранилище переносятся только папки, которые давно не менялись (по умолчанию 30 дней). Выключено: также папки, не менявшиеся несколько часов. Используемая папка никогда не переносится, и все папки остаются на том же месте.
desk-cfg-automation-scan-interval-minutes = Проверять каждые
desk-cfg-automation-disk-pressure-percent = Предупреждать, когда свободного места меньше
desk-cfg-automation-act-on-disk-pressure = Действовать раньше, когда диск почти заполнен
desk-cfg-automation-act-on-disk-pressure-detail = Ниже указанного порога папки, не использовавшиеся 15 минут, сжимаются без ожидания, а служба проверяет каждые полчаса. Используемые папки никогда не трогаются.
desk-cfg-automation-compact = Возвращать место автоматически
desk-cfg-automation-compact-detail = Удалённые и перезаписанные файлы ещё занимают место в сжатых хранилищах. Slimmy возвращает его, когда накопится достаточно, даже если автоматическая оптимизация выключена. Папки остаются доступными.
desk-cfg-automation-managed-quota-bytes = Максимум места под управлением Slimmy
desk-cfg-scan-estimate-compression = Оценивать сжатие при сканировании
desk-cfg-scan-estimate-compression-detail = Читает образцы файлов для оценки экономии. Сканирование медленнее, оценки точнее.
desk-cfg-scan-hot-window-secs = Считать используемым, если изменено менее чем
desk-cfg-scan-cold-after-secs = Считать неактивным через
desk-cfg-compression-experimental-backends = Разрешить экспериментальные методы
desk-cfg-compression-experimental-backends-detail = Например, сжатие Btrfs и общее хранение через copy-on-write.
desk-cfg-compression-codec = Метод
desk-cfg-compression-level-hot = Уровень для активных проектов
desk-cfg-compression-level-warm = Уровень для недавних проектов
desk-cfg-compression-level-cold = Уровень для неактивных проектов
desk-cfg-compression-min-gain-percent = Пропускать, если выигрыш меньше
desk-cfg-compression-block-size-kib = Размер блока
desk-cfg-compression-cache-mib = Кэш чтения
desk-cfg-dedup-enabled = Объединять одинаковые файлы
desk-cfg-dedup-min-file-size = Пропускать файлы меньше
desk-cfg-docker-enabled = Поддержка Docker
desk-cfg-docker-enabled-detail = Анализировать Docker и предлагать очистку. Когда выключено, Slimmy никогда не обращается к Docker.
desk-cfg-performance-workers = Параллельных задач
desk-cfg-performance-pause-above-load-percent = Пауза, когда процессор загружен больше чем
desk-cfg-performance-pause-on-battery = Пауза при работе от батареи
desk-cfg-performance-min-available-memory-mib = Пауза, когда свободной памяти меньше
desk-cfg-notifications-enabled = Уведомления
desk-cfg-notifications-on-completion = Когда операция завершена
desk-cfg-notifications-on-error = Когда что-то не удалось
desk-cfg-notifications-on-disk-pressure = Когда диск почти заполнен
desk-cfg-notifications-on-disk-wear = Когда диск изнашивается слишком быстро
desk-cfg-notifications-on-cycle-start = Когда начинается автоматическая проверка
desk-cfg-appearance-theme = Тема
desk-cfg-appearance-text-scale = Размер текста
desk-cfg-appearance-reduce-motion = Уменьшить движение
desk-cfg-appearance-reduce-motion-detail = Без анимаций.
desk-cfg-appearance-tray-icon = Значок в области уведомлений
desk-cfg-appearance-tray-icon-detail = Быстрый доступ к Slimmy из области уведомлений. Вступает в силу при следующем запуске.
desk-cfg-appearance-show-technical-details = Показывать технические подробности
desk-cfg-appearance-show-technical-details-detail = Правила, кодеки, идентификаторы и пути, полезные, чтобы понять проблему или сообщить о ней.

desk-onb-step = Шаг { $step } из { $total }
desk-onb-0-title = Добро пожаловать в Slimmy
desk-onb-0-body = Slimmy возвращает место на диске, занятое зависимостями, сборками и кэшами, не ломая ваши проекты.
desk-onb-point-compress-title = Сжимает на месте
desk-onb-point-compress-body = Папки остаются там же и читаются так же; просто занимают меньше места.
desk-onb-point-dedup-title = Хранит одинаковые файлы один раз
desk-onb-point-dedup-body = Копии одного файла делят место и остаются независимыми.
desk-onb-point-undo-title = Всё можно отменить
desk-onb-point-undo-body = Восстановите любую папку как обычную в любой момент. Удаление никогда не происходит автоматически.
desk-onb-point-safe-title = Без вас ничего не меняется
desk-onb-point-safe-body = Сначала вы видите план. Slimmy действует только в одобренных вами папках.
desk-onb-1-title = Выберите язык
desk-onb-1-body = Его можно изменить позже в настройках.
desk-onb-2-title = Ваши диски
desk-onb-2-body = Slimmy проверил возможности каждой файловой системы. Разбираться в подробностях не нужно.
desk-onb-volume-ok = Может сжимать ({ $method })
desk-onb-volume-native = Файловая система умеет сжимать
desk-onb-volume-none = Только анализ
desk-onb-3-title = Поиск места для освобождения
desk-onb-3-body = Сканирование только читает. Оно занимает от нескольких секунд до нескольких минут.
desk-onb-scan-note = Сканирование ничего не меняет. Его можно остановить в любой момент.
desk-onb-4-title = Сканирование…
desk-onb-4-body = Эти числа поступают прямо из текущего сканирования.
desk-onb-5-title = Что можно сэкономить
desk-onb-5-body = Оценка по образцам ваших файлов. Реальная экономия измеряется потом.
desk-onb-found = Найдено
desk-onb-regenerable = Восстановимо
desk-onb-regenerable-detail = может быть удалено и пересобрано вашими инструментами, только если вы попросите
desk-onb-docker = Docker
desk-onb-docker-detail = образы, контейнеры и кэш сборки, которые ничем не используются
desk-onb-6-title = Что найдено
desk-onb-6-body = Виды содержимого и экосистемы, из которых оно происходит.
desk-onb-kinds = Виды содержимого
desk-onb-7-title = Что может делать Slimmy?
desk-onb-7-body = Сжатие и общее хранение обратимы. Удаление выключено, пока вы его не включите.
desk-onb-allowed-note = Эти решения можно изменить в любой момент.
desk-onb-8-title = План
desk-onb-8-body = Каждая строка говорит, что произойдёт, почему, сколько это сэкономит и можно ли это отменить. Снимите отметку с того, что хотите оставить как есть.
desk-onb-9-title = Всё готово
desk-onb-9-body = Сейчас Slimmy выполнит выбранные действия, по одной папке за раз.
desk-onb-optimize-note = Используемые папки пропускаются и откладываются. Можно приостановить или остановиться в безопасной точке.
desk-onb-10-title = Оптимизация…
desk-onb-10-body = Каждая папка переносится в своё хранилище, и каждый файл проверяется там до удаления оригинала. Ваши файлы никогда не под угрозой.
desk-onb-11-title = Результаты
desk-onb-11-body = Измерено на диске до и после каждого действия.
desk-onb-12-title = Оставаться лёгким автоматически
desk-onb-12-body = Фоновая служба может делать это за вас, когда компьютер простаивает, только в одобренных папках.
desk-onb-automation = Автоматическая оптимизация
desk-onb-automation-detail = Работает, когда компьютер простаивает; останавливается при работе от батареи или под нагрузкой.
desk-onb-compress = Сжимать
desk-onb-compress-detail = Обратимо.
desk-onb-dedup = Объединять одинаковые файлы
desk-onb-dedup-detail = Обратимо.
desk-onb-no-folders = Папки с проектами не найдены. Добавьте папки позже в настройках.
desk-onb-cleanup-never = Автоматическая работа никогда ничего не удаляет.

desk-tray-open = Открыть Slimmy
desk-tray-saved = Сэкономлено: { $size }
desk-tray-scan = Сканировать сейчас
desk-tray-pause-job = Приостановить операцию
desk-tray-resume-job = Возобновить операцию
desk-tray-quit = Выйти из Slimmy (фоновая служба продолжит работу)

## Окно, выбор, перенос папок, закрытие

desk-window-minimize = Свернуть
desk-window-maximize = Развернуть
desk-window-restore = Восстановить
desk-window-close = Закрыть
desk-onb-scan-roots-note = Проверяются только эти папки. Оставьте те, где лежат ваши проекты, — так анализ пройдёт быстрее.
desk-select-all = Выбрать все ({ $count })
desk-select-all-detail = Выбрано: { $selected }. Удаления выбираются в отдельном списке ниже.
desk-category-selected = Выбрано: { $selected } · ≈ { $size }
desk-recommended = Рекомендуется
desk-migration-title = Как переносить папки в хранилища?
desk-migration-copy = Сначала копия
desk-migration-copy-detail = Каждая папка копируется целиком, проверяется, затем подменяется. До подмены она остаётся доступной.
desk-migration-copy-needs = Нужно до { $needs } свободного места; сейчас свободно { $free }.
desk-migration-copy-impossible = Здесь невозможно: нужно { $needs } свободного места, а свободно только { $free }.
desk-migration-in-place = Экономия места
desk-migration-in-place-detail = Файлы переносятся небольшими пакетами, каждый проверяется до удаления оригиналов: место освобождается по ходу. Каждая папка недоступна, пока переносится.
desk-migration-in-place-needs = Нужно около { $needs } свободного места. Отмена срабатывает, когда текущая папка закончена.
desk-migration-reserve = В любом режиме Slimmy всегда оставляет на диске { $reserve } свободными.
desk-migration-choice-auto = Автоматически
desk-migration-choice-copy = Сначала копия
desk-migration-choice-in-place = Экономия места
desk-cfg-compression-migration = Перенос папок в хранилища
desk-cfg-compression-migration-detail = Автоматически — экономия места: файлы переносятся небольшими проверенными партиями, диск никогда не заполняется. «Сначала копия» требует места под всё хранилище, но каждая папка остаётся доступной во время переноса.
desk-cfg-appearance-keep-running = Продолжать работу после закрытия окна
desk-cfg-appearance-keep-running-detail = Запущенная здесь операция продолжается, а значок в трее остаётся. Выход — через его меню. Выключено: закрытие окна завершает Slimmy.
desk-quit-busy = Выйти из Slimmy, пока он работает?
desk-quit-busy-detail = Операция остановится в ближайшей безопасной точке, затем Slimmy закроется. Законченное останется сделанным, ничего не останется наполовину.
desk-quit = Выйти
desk-notice-continuing = Slimmy завершит операцию в фоне и затем закроется. Откройте его снова, чтобы следить за ней.

## Disk rings

desk-disk-effect-title = Диск { $disk }
desk-disk-effect-usage = Занято: { $before } → { $after }
desk-disk-effect-estimated = ≈ { $size } из { $total } можно вернуть (оценка)
desk-disk-effect-measured = Возвращено { $size } из { $total } (измерено)
desk-disk-effect-share = диска
desk-disk-effect-label = { $disk }: { $share } диска, занято было { $before }, станет { $after }

## Updates offered

desk-onb-updates = Сообщать о выходе новой версии
desk-onb-updates-detail = Раз в день Slimmy запрашивает у GitHub номер последней версии. О вас ничего не отправляется, и ничего не устанавливается без вас.
desk-restart = Перезапустить
desk-update-how = Как обновить
desk-update-later = Позже

detached-none = Отсоединённых хранилищ нет.
detached-entry = { $path } — { $state } · { $size } (хранилище: { $store })
detached-member = Элемент хранилища для slimmy-rescue: { $member }
detached-identity = Исходная точка монтирования найдена по пути { $path }.
detached-candidate = Возможная точка монтирования: { $path }. Проверьте путь перед подключением.
detached-trash-path = Элемент найден в корзине по пути { $path }.
detached-discard-hint = Удалить безвозвратно: slimmy projects discard { $path }
detached-restore-hint = Вернуть файлы в другую папку: slimmy projects restore { $path } --to <NEW>
detached-aside-hint = Переименовать то, что там находится, и снова подключить сохранённые файлы: slimmy repair { $path }
detached-recreated = { $path } с тех пор создана заново. Slimmy хранит её старую копию, которая занимает { $size }.
detached-unfinished = Перенос этой папки был прерван и не завершён: в копии может быть только часть файлов.
detached-original = Остаток исходной папки хранится в { $path }.
detached-relocate-confirm = Подключить хранилище { $from } по пути { $to }?
detached-relocated = Хранилище доступно по пути { $path }.
detached-discard-confirm = Безвозвратно удалить копию { $path }, которую хранит Slimmy ({ $size })? Это действие нельзя отменить.
detached-discard-kept = Папка, которая сейчас находится в { $path }, не затрагивается.
detached-discarded = Хранилище { $path } удалено.
detached-repair-hint = Выполните «slimmy projects detached», чтобы проверить заблокированные хранилища и варианты восстановления.
detached-stale = процесс монтирования не отвечает
detached-interrupted = операция прервана
detached-trashed = в корзине
detached-missing = путь не найден
detached-unavailable = путь недоступен
detached-offline = размонтировано
detached-occupied = создана заново
help-projects-detached = Поиск отсоединённых хранилищ и возможных новых точек монтирования
help-projects-relocate = Подключить отсоединённое хранилище к новой точке монтирования
help-projects-discard = Безвозвратно удалить старую копию исчезнувшей или заново созданной папки
detached-discard-terminal = Подтвердите удаление в интерактивном терминале.

guided-search = Папка для поиска перемещённых точек монтирования (Enter для пропуска):
guided-review = Проверить оставшиеся хранилища по одному?
guided-actions = Действие для { $path } (номер, Enter для пропуска):
guided-relocate-bulk = Подключить хранилища по указанным выше путям?
guided-title = Отсоединённые хранилища
guided-find = Искать в другой папке
guided-relocate = Подключить
guided-relocate-many = Подключить по предложенным путям
guided-choose = Выбрать путь
guided-restore-elsewhere = Восстановить в другую папку
guided-set-aside = Переименовать имеющееся и снова подключить сохранённые файлы
guided-set-aside-confirm = То, что сейчас находится в { $path }, будет переименовано рядом с добавлением «.set-aside». Ничего не удаляется.
guided-set-aside-done = { $path } снова доступна. То, что там было, теперь в { $aside }.
guided-new-path = Путь назначения
guided-discard = Удалить безвозвратно
guided-discard-selected = Удалить выбранное
guided-select-discard = Выбрать для безвозвратного удаления
guided-discard-preview = Безвозвратно удалить сохранённые файлы по указанным ниже путям? Это действие нельзя отменить.
    { $paths }
guided-export = Экспортировать копию
guided-exported = Копия экспортирована в { $path }.
