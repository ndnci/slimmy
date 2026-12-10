# Slimmy — 简体中文。
# 命令名、选项名和配置键名不翻译。

app-name = Slimmy
app-tagline = 自动、安全地腾出更多磁盘空间。

## 单位

unit-b = B
unit-kib = KiB
unit-mib = MiB
unit-gib = GiB
unit-tib = TiB
unit-pib = PiB
unit-hour = 小时
unit-minute = 分
unit-second = 秒

## 计数

count-files = { $count } 个文件
count-projects = { $count } 个项目
count-directories = { $count } 个目录
count-actions = { $count } 项操作
count-warnings = { $count } 条警告

## 通知

notice-optimized = Slimmy 已在你批准的文件夹中释放 { $size }。
notice-action-failed = 一次自动优化失败。没有丢失任何数据；请查看活动日志。
notice-mount-failed = 无法挂载 { $path }。数据是安全的；请运行“slimmy repair”。
notice-disk-pressure = { $path } 快满了：仅剩 { $size }。

## 常用词语与标签

label-error = 错误：
label-warning = 警告：
word-yes = 是
word-no = 否
word-free = 可用
confirm-choices = [y/N]
confirm-yes = 是
confirm-needs-yes = 此命令需要确认。请在终端中运行，或在确认其作用后加上 --yes。
progress-remaining = 剩余约 { $time }
list-more = ……另有 { $count } 项
dry-run-note = 未做任何更改。

## 表格列

column-action = 操作
column-activity = 活跃度
column-backend = 方式
column-content = 内容
column-count = 数量
column-created = 创建时间
column-date = 日期
column-description = 说明
column-directory = 目录
column-driver = 驱动
column-duration = 耗时
column-ecosystem = 生态
column-estimate = 估计
column-filesystem = 文件系统
column-free = 可用
column-fuse = FUSE
column-gc = 自动清理
column-id = ID
column-image = 镜像
column-kind = 类型
column-last-used = 最近使用
column-location = 位置
column-name = 名称
column-native-compression = 原生压缩
column-number = 序号
column-on-disk = 占用
column-outcome = 结果
column-project = 项目
column-projects = 项目数
column-protection = 保护原因
column-ratio = 比例
column-reflink = 写时复制
column-regenerable = 可重新生成
column-reversibility = 可撤销
column-risk = 风险
column-rule = 规则
column-savable = 可节省
column-saved = 已节省
column-selected = 选中
column-source = 来源
column-state = 状态
column-target = 目标
column-unused = 未使用
column-used-by = 使用者
column-volume = 卷

## 扫描

scan-title = 扫描
scan-summary = 在 { $time } 内扫描了 { $files } 个文件，发现 { $projects } 个项目。
scan-incomplete = 扫描被中断：这些数字不完整。
scan-on-disk = 磁盘上的依赖、构建产物和缓存：{ $size }
scan-savable = 无需删除任何内容即可节省：{ $size }
scan-savable-detail = 压缩 { $compression }，去重 { $dedup }
scan-regenerable = 可按需删除的可重新生成内容：{ $size }
scan-estimates-note = 以上为抽样估计。实际节省量在每次操作后测量。
scan-next-step = 运行“slimmy optimize --dry-run”查看计划，或运行“slimmy optimize”执行计划。

## 状态

status-saved = 迄今已节省：{ $size }
status-saved-detail = 压缩 { $compression }，去重 { $dedup }
status-freed-cleanup = 删除可重新生成内容所释放：{ $size }
status-managed = 托管目录 { $count } 个，其中 { $served } 个可用
status-repair-hint = 运行“slimmy repair”使其恢复可用。
status-automation-off = 自动优化已关闭。用“slimmy config set automation.enabled true”开启。
status-last-scan = 上次扫描 { $time }：仍可节省 { $size }。
status-no-scan = 尚未扫描。请运行“slimmy scan”。
state-managed = 已托管
state-excluded = 已排除
state-disabled = 已停用
state-mounted = 可用
state-not-mounted = 未挂载
state-stale = 挂载助手已停止
state-obstructed = 该路径被其他内容占用
state-migrating = 操作被中断
state-native = 已由文件系统压缩

## 计划与执行

plan-title = 计划
plan-empty = 目前没有值得执行的操作。
plan-selected = 已选中 { $count } 项操作，预计节省约 { $size }。
plan-unselected = 另有 { $count } 项操作已提出但未选中；可用“slimmy apply --only”选择。
plan-skipped = 跳过了 { $count } 个目录：
plan-next-step = 运行“slimmy apply”执行选中的操作。
apply-title = 结果
apply-nothing = 无事可做。
apply-no-plan = 没有已保存的计划；请先运行“slimmy plan”
apply-unknown-action = 计划中没有编号为 { $number } 的操作
apply-downtime-note = 每个目录在移动期间会短暂不可用。正在使用的目录会被跳过。
apply-confirm = 执行 { $count } 项操作（约 { $size }）？
apply-saved = 用时 { $time }，节省 { $size }。
apply-measured-note = 大小均在每项操作前后于磁盘上实测。
apply-failures = { $count } 项操作失败。没有丢失任何数据；详情见“slimmy history”。
cleanup-explanation = 删除是 Slimmy 唯一无法撤销的操作。只有你的工具（重新安装或重新构建）才能重建这些目录。
cleanup-confirm = 同时删除 { $count } 个可重新生成的目录（{ $size }）？
outcome-done = 完成
outcome-skipped = 已跳过
outcome-failed = 失败
outcome-cancelled = 已取消

action-compress-native = 使用文件系统压缩
action-adopt-into-store = 压缩
action-dedup-files = 共享相同文件
action-clean-directory = 删除
action-docker-remove = 移除 Docker 资源
action-docker-build-cache-prune = 清理 Docker 构建缓存
action-restore = 还原
risk-low = 低
risk-medium = 中
risk-high = 高
reversibility-reversible = 是
reversibility-content-preserving = 是，内容不变
reversibility-requires-downtime = 是，短暂中断
reversibility-irreversible = 否

reason-active = 正在使用
reason-already-managed = 已托管
reason-changed = 扫描后已变化
reason-disabled = 已在配置中关闭
reason-experimental-backend = 需要实验性方式（默认关闭）
reason-link-source = 其他目录链接到其中
reason-no-executor = Docker 不可用
reason-not-approved = 不在批准的文件夹内
reason-not-worth-it = 可节省空间太少
reason-protected = 已被你排除
reason-recently-used = 最近使用过
reason-unsupported = 此文件系统不支持
reason-compressible-content = 可压缩内容
reason-unused-regenerable = 可重新生成且未使用
reason-duplicate-content = 相同文件

kind-dependencies = 依赖
kind-build-artifacts = 构建产物
kind-project-cache = 项目缓存
kind-global-cache = 共享缓存
kind-toolchain = 工具链
tier-hot = 活跃
tier-warm = 近期
tier-cold = 闲置

ecosystem-rust = Rust
ecosystem-javascript = JavaScript
ecosystem-php = PHP
ecosystem-python = Python
ecosystem-cpp = C 和 C++
ecosystem-jvm = Java 和 JVM
ecosystem-go = Go
ecosystem-dotnet = .NET
ecosystem-swift = Swift
ecosystem-zig = Zig
ecosystem-dart = Dart 和 Flutter
ecosystem-ruby = Ruby
ecosystem-elixir = Elixir
ecosystem-android = Android
ecosystem-docker = Docker

backend-slimstore-fuse = Slimmy 存储
backend-btrfs-compression = Btrfs 压缩
backend-zfs-compression = ZFS 压缩
backend-ntfs-compression = NTFS 压缩
backend-reflink-dedup = 写时复制共享

phase-scan-volumes = 正在检查磁盘
phase-scan-discover = 正在查找项目
phase-scan-measure = 正在测量
phase-scan-estimate = 正在估算节省量
phase-scan-duplicates = 正在查找相同文件
phase-scan-done = 扫描完成
phase-optimize-prepare = 正在准备
phase-optimize-import = 正在压缩
phase-optimize-verify = 正在校验
phase-optimize-switch = 正在切换
phase-optimize-cleanup = 正在收尾
phase-restore-prepare = 正在准备
phase-restore-export = 正在还原
phase-restore-verify = 正在校验
phase-restore-switch = 正在切换

warning-permission-denied = 拒绝访问
warning-unreadable = 无法读取
warning-not-a-directory = 不是目录
warning-skipped-mount = 其他文件系统，未进入
warning-skipped-other-user = 属于其他用户
warning-too-deep = 嵌套过深
warning-more-warnings = 其余警告未列出

## 项目与托管目录

projects-title = 项目
managed-title = 托管目录
managed-none = Slimmy 尚未托管任何目录。
projects-approved = 已批准自动优化
projects-excluded = 永不触碰
projects-added = 已批准对 { $path } 自动优化。
projects-add-excluded = { $path } 已被排除；请先将其从 scan.protected 中移除
projects-excluded-done = Slimmy 永远不会触碰 { $path } 下的任何内容。
projects-excluded-managed = 其中已有 { $count } 个目录处于托管状态并将保持不变；可用“slimmy projects restore”还原。
restore-done = { $path } 已恢复为普通目录（{ $size }，{ $time }）。
restore-left = 仍有 { $count } 个目录处于托管状态。

## 压缩与去重

compression-title = 压缩
compression-saved = 压缩节省（实测）：{ $size }
compression-settings = 编解码器 { $codec }；级别：活跃 { $hot }，近期 { $warm }，闲置 { $cold }
compression-now = 托管内容：{ $content }，实际占用 { $disk }。
dedup-title = 去重
dedup-disabled = 去重已在配置中关闭。
dedup-saved = 共享相同文件节省（实测）：{ $size }
dedup-found = 上次扫描（{ $time }）：{ $groups } 组中共有 { $files } 个相同文件，约 { $size } 可共享。
dedup-explanation = 相同文件共享存储但彼此独立：修改其中一个绝不会改变另一个。

## 校验与修复

verify-offline-note = 目录在校验时会短暂不可用。正在使用的目录会被跳过。
verify-ok = { $path }：完好（{ $blocks } 个块，{ $size }）。
verify-damaged = { $path }：发现 { $count } 个问题。
verify-summary-damaged = 发现 { $count } 个问题；受影响的文件已在上方列出
repair-nothing = 无需修复。
repair-rolled-back = 已撤销中断的操作
repair-completed = 已完成中断的操作
repair-mounted = 可用
repair-not-mounted = 无法挂载
repair-stale = 挂载助手无响应
repair-failed = 失败

## 守护进程

daemon-running = 守护进程正在运行（进程 { $pid }，自 { $since } 起）。
daemon-not-running = 守护进程未运行。
daemon-already-running = 守护进程已在运行。
daemon-started = 守护进程正在运行。
daemon-stopped = 守护进程已停止。
daemon-stopped-mounts = { $count } 个托管目录仍然可用。在守护进程重新运行之前，无人照看它们。
daemon-stop-timeout = 守护进程未能及时停止；它可能正在完成一项操作
daemon-executable-missing = 在 slimmy 旁边和 PATH 中都找不到 slimmyd 程序
daemon-installed = 守护进程现在会随你的会话启动。
daemon-uninstalled = 守护进程不再随你的会话启动。
daemon-uninstall-warning = 重启后，{ $count } 个托管目录需要守护进程。没有它时，请运行“slimmy repair”使其可用。
daemon-uninstall-confirm = 不再随会话启动守护进程？
daemon-working = 正在进行：{ $job }
daemon-holding = 正在等待：{ $reason }
daemon-idle = 空闲，正在监视批准的文件夹。
daemon-idle-manual = 空闲。自动优化已关闭。
daemon-paused = 自动任务已暂停，直到运行“slimmy resume”。
daemon-paused-until = 自动任务已暂停至 { $time }。
daemon-resumed = 自动任务继续进行。
daemon-next-cycle = 下次检查：{ $time }
daemon-disk-pressure = { $path } 快满了。
pause-mounts-note = 暂停期间，托管目录仍然可用。
job-scan = 扫描
job-apply = 优化
job-restore = 还原
job-automatic = 自动优化
holding-paused = 已暂停
holding-on-battery = 正在使用电池
holding-busy = 电脑正忙
holding-low-memory = 内存不足
service-not-installed = 未设置为随会话启动（“slimmy daemon install”）。
service-installed = 已设置为随会话启动。
service-running = 已由你的会话启动。
service-unavailable = 此会话中没有服务管理器；请用“slimmy daemon start”启动。
config-reload-failed = 正在运行的守护进程未采用新配置；请重启它。

## Docker

docker-title = Docker { $version }（{ $context }）
docker-disabled = Docker 支持已关闭（docker.enabled）。
docker-not-found = 找不到此用户可用的 Docker 守护进程
docker-images = 镜像
docker-containers = 容器
docker-volumes = 卷
docker-networks = 网络
docker-build-cache = 构建缓存
docker-builders = 构建器
docker-anonymous = 匿名
docker-count-resources = { $count } 个资源
docker-volumes-note = 卷仅作展示。除非你点名，Slimmy 绝不移除任何卷。
docker-volumes-never = 卷永远不会纳入清理。
docker-coolify = 此处运行着 Coolify，它会自行清理：带标签的镜像、容器和网络交由它处理。
docker-advice-title = 建议
docker-cleanup-title = Docker 清理
docker-cleanup-empty = 没有可移除的内容：一切都在使用中、较新或受保护。
docker-cleanup-cache = 可清理的构建缓存：约 { $size }
docker-cleanup-estimate = 最多释放 { $size }（与保留镜像共享的层不会释放）。
docker-cleanup-kept = 保留 { $count } 个未使用的资源：
docker-cleanup-confirm = 移除 { $count } 项？此操作无法撤销。
docker-cleanup-done = 已释放 { $size }（实测）。
docker-cache-summary = { $count } 条记录共 { $size }，其中 { $in_use } 正在使用。
docker-cache-gc-hint = 要让缓存长期保持在限额内，请开启 BuildKit 自带的自动清理：“slimmy docker cache gc --budget 20GB”。
docker-cache-prune-confirm = 现在清理构建缓存？之后的构建会重新生成所需内容。
docker-gc-needs-budget = 请用 --budget 指定限额（例如 20GB），或设置 docker.build_cache_budget_bytes
docker-gc-desktop = Docker Desktop 将此设置保存在其偏好设置中（Settings, Docker Engine）；Slimmy 不会修改它
docker-gc-unchanged = 自动清理已经是这样设置的。
docker-gc-validated = 已用 dockerd --validate 校验。
docker-gc-not-validated = 此处没有 dockerd 可用于校验该文件。
docker-gc-confirm = 写入 { $path }？
docker-gc-written = 已写入。
docker-gc-backup = 原文件已保存为 { $path }。
docker-gc-restart = Docker 在启动时读取此文件。Slimmy 不会重启 Docker：请在可以停止容器时自行重启。
docker-gc-how-to-write = 未写入任何内容。加上 --write 即可修改该文件（会保留备份）。
docker-protect-title = 清理时永不移除
docker-protect-labels = 标签
docker-protect-images = 镜像
docker-protect-compose = Compose 项目
docker-protect-always = 另外始终保留：一切正在使用的内容、较新的镜像以及每个仓库的最新版本。
docker-protect-remove-what = 请指明要移除的内容：--label、--image 或 --compose-project
docker-volumes-remove-warning = 卷中保存着无法重建的数据。若没有任何东西使用或保护以下卷，它们将被删除：
docker-volumes-remove-confirm = 永久删除 { $count } 个卷？
docker-kind-image = 镜像
docker-kind-container = 容器
docker-kind-network = 网络
docker-kind-volume = 卷
docker-outcome-removed = 已移除
docker-outcome-gone = 已不存在
docker-outcome-protected = 受保护
docker-outcome-in-use = 使用中
docker-outcome-refused = 已拒绝
docker-outcome-failed = 失败
protection-in-use = 使用中
protection-builtin = 内置
protection-label = 标签
protection-pinned = 镜像模式
protection-compose-project = Compose 项目
protection-coolify = Coolify
protection-recent = 较新
protection-rollback = 保留以便回滚
advice-coolify-manages-cleanup = Coolify 会自行清理 Docker；交给它处理，Slimmy 用于构建缓存即可。
advice-log-rotation = 使用此日志驱动时，若未设置 max-size，容器日志会无限增长。
advice-build-cache-over-budget = 构建缓存已超出限额。
advice-build-cache-large = 构建缓存很大；请设置限额。
advice-builder-without-gc = 此构建器没有自动清理。
advice-large-image = 镜像较大；更精简的基础镜像或多阶段构建会有帮助。
advice-stopped-containers = 已停止的容器占用着数据。
advice-unused-volumes-review = 未使用的卷中有数据；请用“slimmy docker volumes”自行检查。
advice-native-compression-possible = Docker 的存储位于支持压缩的文件系统上。
advice-remote-context = 此上下文是另一台机器：它的磁盘不是本机磁盘。

## 历史、配置与诊断

history-title = 历史
history-empty = 尚未执行任何操作。
history-clear-confirm = 清除全部历史，包括节省量计数？
history-cleared = 已删除 { $count } 条记录。
rules-builtin = 内置
rules-user = 自定义
doctor-config = 配置
doctor-rules = 检测规则
doctor-fuse = FUSE
doctor-mount-helper = 挂载助手
doctor-fusermount = fusermount
doctor-state = 状态数据库
doctor-volume = 卷
doctor-managed = 托管目录
doctor-service = 服务
doctor-daemon = 守护进程
doctor-docker = Docker
doctor-fuse-missing = 不可用：此处无法提供压缩存储
doctor-helper-missing = 在 slimmy 旁边和 PATH 中都找不到 slimmy-fs 程序
doctor-fusermount-missing = 未找到；请安装 fuse3 软件包
doctor-daemon-running = 正在运行
doctor-healthy = 一切正常。
doctor-problems = 发现问题；请查看标有 ✗ 的行。

## 基准测试、卸载与手册

benchmark-missing = 未安装 slimmy-bench 工具；它随源代码仓库提供（cargo build -p slimmy-benchmarks）
uninstall-managed = Slimmy 仍托管着 { $count } 个目录：
uninstall-choose = 选择 --restore-all 将它们恢复为普通目录，或选择 --leave-managed 保持原样
uninstall-confirm = 移除 Slimmy 的服务并停止其守护进程？
uninstall-history-exported = 历史已保存到 { $path }。
uninstall-restored = { $path } 已还原。
uninstall-stopped = 卸载在此暂停，以确保一切仍可访问。请腾出空间或关闭正在使用这些目录的程序，然后重试。
uninstall-done = 服务已移除，守护进程已停止。
uninstall-left-managed = 仍有 { $count } 个目录处于托管状态。
uninstall-recovery = 在下次重启前它们仍然可用。之后可用“slimmy repair”或独立工具“slimmy-rescue”读取；请保留其中之一。
uninstall-data-kept = Slimmy 的数据保留在 { $path }；它绝不会替你删除。
uninstall-packages = 请用安装这些程序时所用的工具来卸载它们。
man-written = 已将 { $count } 个页面写入 { $path }。

## 错误

error-io = 文件操作失败。
error-permission-denied = 权限不足。
error-not-found = 未找到。
error-no-space = 可用空间不足。
error-config = 配置无效。
error-invalid = 无法按要求执行。
error-unsupported = 此处不支持。
error-busy = 有内容正在使用。
error-integrity = 完整性检查失败。
error-cancelled = 已取消。
error-refused = 被安全规则拒绝。
error-protocol = 守护进程与本程序无法相互理解。
error-docker = Docker 报告了一个问题。
error-db = 状态数据库报告了一个问题。
error-daemon-unavailable = 守护进程未运行。
hint-busy = 请关闭正在使用它的程序，或等待当前操作完成后重试。
hint-daemon-unavailable = 用“slimmy daemon start”启动它。
hint-no-space = 未做任何更改。请腾出空间后重试。
hint-protocol = 请重启守护进程，使两者版本一致。
hint-integrity = 此检查未做任何更改。请从来源还原受影响的文件。

## 命令说明

help-scan = 找出占用空间的内容并估算可节省量，不做任何更改
help-status = 显示 Slimmy 托管的内容、已节省的空间以及守护进程的状态
help-optimize = 扫描、展示计划，并在确认后执行
help-plan = 根据上次扫描生成计划并保存，供“slimmy apply”使用
help-apply = 执行“slimmy plan”保存的计划
help-projects = 项目与目录：列出、批准、排除、还原
help-projects-list = 上次扫描的项目以及 Slimmy 托管的目录
help-projects-add = 批准某个文件夹进行自动优化
help-projects-exclude = 永不触碰某个文件夹下的任何内容
help-projects-restore = 将托管目录恢复为普通目录
help-compression = 透明压缩
help-compression-status = 显示当前状态和实测节省量
help-dedup = 去重
help-dedup-status = 显示当前状态和实测节省量
help-daemon = 后台服务
help-daemon-start = 启动后台服务
help-daemon-stop = 停止它；托管目录仍然可用
help-daemon-status = 显示它正在做什么
help-daemon-install = 从现在起随会话启动
help-daemon-uninstall = 不再随会话启动
help-pause = 暂停自动任务
help-resume = 继续自动任务
help-docker = Docker 与 BuildKit：分析与选择性清理
help-docker-scan = 列出镜像、容器、卷、网络和构建缓存，以及保护各项的原因
help-docker-status = 汇总 Docker 的磁盘占用和建议
help-docker-cleanup = 移除未使用的镜像，并可按需移除已停止的容器和未使用的网络
help-docker-protect = 查看或修改清理时永不移除的内容
help-docker-cache = 构建缓存：占用、清理以及 BuildKit 自带的自动清理
help-docker-cache-status = 显示构建缓存和构建器
help-docker-cache-prune = 让 BuildKit 立即清理其缓存
help-docker-cache-gc = 在 Docker 的 daemon.json 中开启 BuildKit 自动清理
help-docker-volumes = 列出卷；仅删除明确点名的卷
help-history = 已执行的操作及实测大小
help-config = 读取或修改配置
help-config-show = 输出完整配置
help-config-get = 输出单个值
help-config-set = 修改单个值；保存前会校验结果
help-config-path = 输出配置文件的位置
help-config-rules = 列出内置和自定义的检测规则
help-doctor = 检查本机和本次安装是否正常
help-verify = 重新读取并校验每个已存储的块
help-repair = 完成或撤销中断的操作，并恢复托管目录
help-benchmark = 运行可复现的基准测试（需要 slimmy-bench 工具）
help-uninstall = 在不丢失任何数据访问的前提下准备卸载 Slimmy
help-completions = 输出 shell 补全脚本
help-man = 写入手册页

## 救援工具（slimmy-rescue）

rescue-about = 无需 Slimmy、其守护进程或数据库，即可从 Slimmy 存储中取出文件
rescue-help-find = 列出此用户的存储
rescue-help-info = 描述一个存储并检查其结构是否可读
rescue-help-list = 列出存储中的文件
rescue-help-verify = 读取每个块并与其校验和比对，不写入任何内容
rescue-help-extract = 将存储中的文件复制到一个新的空文件夹
rescue-none = 未找到 Slimmy 存储。已查找：
rescue-unknown-origin = 来源未知
rescue-state-ready = 可读
rescue-state-interrupted = 操作被中断
rescue-state-in-use = 使用中
rescue-in-use = 另一个程序打开了此存储，很可能是为了提供其目录。
rescue-in-use-hint = 现在读取会得到它最后保存的状态。请先卸载该目录，或加上 --allow-in-use。
rescue-label-store = 存储
rescue-label-origin = 所属目录
rescue-label-created = 创建时间
rescue-format = 格式：{ $name } 第 { $version } 版，块大小 { $size }
rescue-log = 元数据日志记录：{ $records }（日志文件：{ $files }）
rescue-log-damaged = 元数据日志在日志文件 { $file } 的第 { $offset } 字节处损坏。显示的是该位置之前的文件状态。
rescue-segments = 已存储的块：{ $blocks }（段文件：{ $segments }，磁盘占用 { $size }）
rescue-torn = 段末尾无法读取的字节已忽略（写入中断或损坏）：{ $size }
rescue-segment-error = 无法读取段 { $id }：{ $error }
rescue-contents = 内容：{ $files }，{ $dirs }，链接：{ $links }，{ $size }
rescue-missing = 所有段中都缺失的块：{ $count }。受影响的文件在相应位置将为零。
rescue-interrupted = 此存储上的一项操作被中断（{ $operation }）。如果 Slimmy 仍已安装，“slimmy repair”会完成或撤销它。
rescue-no-space = 提取需要 { $needed }，但 { $path } 只有 { $free } 可用。
rescue-extracting = 正在提取到 { $path }
rescue-extracted = 已提取：{ $files }，{ $dirs }，链接：{ $links }，{ $size }，用时 { $time }。
rescue-damaged = 已损坏的文件（无法读取的部分以零填充）：{ $count }
rescue-bad-blocks = 无法读取的块：{ $count }
rescue-warnings = 未能完全还原：{ $count }
rescue-store-untouched = 存储只被读取，其中没有任何更改。
rescue-move-hint = 请检查结果；如果它属于 { $path }，再将其移动过去。
rescue-verify-ok = { $files } 的每个块都已读取并与校验和一致（{ $size }）。
