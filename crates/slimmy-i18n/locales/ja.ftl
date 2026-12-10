# Slimmy — 日本語。
# コマンド名、オプション名、設定キー名は翻訳しません。

app-name = Slimmy
app-tagline = ディスクの空き容量を、自動で安全に増やします。

## 単位

unit-b = B
unit-kib = KiB
unit-mib = MiB
unit-gib = GiB
unit-tib = TiB
unit-pib = PiB
unit-hour = 時間
unit-minute = 分
unit-second = 秒

## 件数

count-files = { $count } 個のファイル
count-projects = { $count } 件のプロジェクト
count-directories = { $count } 個のディレクトリ
count-actions = { $count } 件の操作
count-warnings = { $count } 件の警告

## 通知

notice-optimized = 承認済みフォルダーで Slimmy が { $size } を解放しました。
notice-action-failed = 自動最適化が失敗しました。データは失われていません。アクティビティログを確認してください。
notice-mount-failed = { $path } をマウントできませんでした。データは無事です。「slimmy repair」を実行してください。
notice-disk-pressure = { $path } の空きがほとんどありません（残り { $size }）。

## 共通の語句とラベル

label-error = エラー:
label-warning = 警告:
word-yes = はい
word-no = いいえ
word-free = 空き
confirm-choices = [y/N]
confirm-yes = はい
confirm-needs-yes = このコマンドには確認が必要です。端末で実行するか、内容を確認したうえで --yes を付けてください。
progress-remaining = 残り約 { $time }
list-more = …ほか { $count } 件
dry-run-note = 何も変更していません。

## 表の列

column-action = 操作
column-activity = 活動
column-backend = 方式
column-content = 内容
column-count = 件数
column-created = 作成日
column-date = 日付
column-description = 説明
column-directory = ディレクトリ
column-driver = ドライバー
column-duration = 所要時間
column-ecosystem = エコシステム
column-estimate = 見積もり
column-filesystem = ファイルシステム
column-free = 空き
column-fuse = FUSE
column-gc = 自動クリーンアップ
column-id = ID
column-image = イメージ
column-kind = 種類
column-last-used = 最終使用
column-location = 場所
column-name = 名前
column-native-compression = ネイティブ圧縮
column-number = 番号
column-on-disk = 使用量
column-outcome = 結果
column-project = プロジェクト
column-projects = プロジェクト数
column-protection = 保護の理由
column-ratio = 比率
column-reflink = コピーオンライト
column-regenerable = 再生成可能
column-reversibility = 元に戻せる
column-risk = リスク
column-rule = ルール
column-savable = 節約可能
column-saved = 節約済み
column-selected = 選択
column-source = 出所
column-state = 状態
column-target = 対象
column-unused = 未使用
column-used-by = 使用元
column-volume = ボリューム

## スキャン

scan-title = スキャン
scan-summary = { $time } で { $files } 個のファイルをスキャンし、{ $projects } 件のプロジェクトを見つけました。
scan-incomplete = スキャンが中断されました。この数値は一部のみです。
scan-on-disk = ディスク上の依存関係・ビルド成果物・キャッシュ: { $size }
scan-savable = 何も削除せずに節約できる容量: { $size }
scan-savable-detail = 圧縮 { $compression }、重複排除 { $dedup }
scan-regenerable = 求めに応じて削除できる再生成可能な内容: { $size }
scan-estimates-note = これはサンプルにもとづく見積もりです。実際の節約量は各操作の後に計測します。
scan-next-step = 計画を見るには「slimmy optimize --dry-run」、実行するには「slimmy optimize」を実行してください。

## 状態

status-saved = これまでの節約量: { $size }
status-saved-detail = 圧縮 { $compression }、重複排除 { $dedup }
status-freed-cleanup = 再生成可能な内容の削除で解放: { $size }
status-managed = 管理中のディレクトリ { $count } 個（利用可能 { $served } 個）
status-repair-hint = 「slimmy repair」を実行すると利用可能に戻ります。
status-automation-off = 自動最適化はオフです。「slimmy config set automation.enabled true」でオンにできます。
status-last-scan = 前回のスキャン（{ $time }）: まだ { $size } 節約できます。
status-no-scan = まだスキャンしていません。「slimmy scan」を実行してください。
state-managed = 管理中
state-excluded = 除外
state-disabled = 無効
state-mounted = 利用可能
state-not-mounted = 未マウント
state-stale = マウントヘルパーが停止
state-obstructed = このパスには別のものがあります
state-migrating = 中断された操作
state-native = ファイルシステムで圧縮済み

## 計画と実行

plan-title = 計画
plan-empty = 今のところ実行する価値のある操作はありません。
plan-selected = { $count } 件の操作を選択、約 { $size } の節約見込みです。
plan-unselected = 提案のみで未選択の操作が { $count } 件あります。「slimmy apply --only」で選べます。
plan-skipped = 対象外にしたディレクトリ: { $count } 個
plan-next-step = 選択した操作を実行するには「slimmy apply」を実行してください。
apply-title = 結果
apply-nothing = 実行することはありません。
apply-no-plan = 保存された計画がありません。先に「slimmy plan」を実行してください
apply-unknown-action = 計画に { $number } 番の操作はありません
apply-downtime-note = 各ディレクトリは移動中に短時間利用できなくなります。使用中のディレクトリはスキップします。
apply-confirm = { $count } 件の操作（約 { $size }）を実行しますか？
apply-saved = { $time } で { $size } を節約しました。
apply-measured-note = サイズは各操作の前後にディスク上で計測しています。
apply-failures = { $count } 件の操作が失敗しました。データは失われていません。詳細は「slimmy history」で確認できます。
cleanup-explanation = Slimmy が元に戻せない操作は削除だけです。これらのディレクトリを作り直せるのは、お使いのツール（再インストールや再ビルド）だけです。
cleanup-confirm = 再生成可能なディレクトリ { $count } 個（{ $size }）も削除しますか？
outcome-done = 完了
outcome-skipped = スキップ
outcome-failed = 失敗
outcome-cancelled = キャンセル

action-compress-native = ファイルシステムで圧縮
action-adopt-into-store = 圧縮
action-dedup-files = 同一ファイルを共有
action-clean-directory = 削除
action-docker-remove = Docker リソースを削除
action-docker-build-cache-prune = Docker ビルドキャッシュを整理
action-restore = 復元
risk-low = 低
risk-medium = 中
risk-high = 高
reversibility-reversible = はい
reversibility-content-preserving = はい（内容は変わりません）
reversibility-requires-downtime = はい（短い中断あり）
reversibility-irreversible = いいえ

reason-active = 現在使用中
reason-already-managed = 管理済み
reason-changed = スキャン後に変更あり
reason-disabled = 設定で無効
reason-experimental-backend = 実験的な方式が必要（既定ではオフ）
reason-link-source = 他のディレクトリから参照されています
reason-no-executor = Docker を利用できません
reason-not-approved = 承認済みフォルダーの外
reason-not-worth-it = 節約量が少なすぎます
reason-protected = ユーザーが除外
reason-recently-used = 最近使用
reason-unsupported = このファイルシステムでは非対応
reason-compressible-content = 圧縮可能な内容
reason-unused-regenerable = 再生成可能かつ未使用
reason-duplicate-content = 同一ファイル

kind-dependencies = 依存関係
kind-build-artifacts = ビルド成果物
kind-project-cache = プロジェクトキャッシュ
kind-global-cache = 共有キャッシュ
kind-toolchain = ツールチェーン
tier-hot = 使用中
tier-warm = 最近
tier-cold = 休止中

ecosystem-rust = Rust
ecosystem-javascript = JavaScript
ecosystem-php = PHP
ecosystem-python = Python
ecosystem-cpp = C/C++
ecosystem-jvm = Java/JVM
ecosystem-go = Go
ecosystem-dotnet = .NET
ecosystem-swift = Swift
ecosystem-zig = Zig
ecosystem-dart = Dart/Flutter
ecosystem-ruby = Ruby
ecosystem-elixir = Elixir
ecosystem-android = Android
ecosystem-docker = Docker

backend-slimstore-fuse = Slimmy ストア
backend-btrfs-compression = Btrfs 圧縮
backend-zfs-compression = ZFS 圧縮
backend-ntfs-compression = NTFS 圧縮
backend-reflink-dedup = コピーオンライトによる共有

phase-scan-volumes = ディスクを確認中
phase-scan-discover = プロジェクトを検索中
phase-scan-measure = 計測中
phase-scan-estimate = 節約量を見積もり中
phase-scan-duplicates = 同一ファイルを検索中
phase-scan-done = スキャン完了
phase-optimize-prepare = 準備中
phase-optimize-import = 圧縮中
phase-optimize-verify = 検証中
phase-optimize-switch = 切り替え中
phase-optimize-cleanup = 仕上げ中
phase-restore-prepare = 準備中
phase-restore-export = 復元中
phase-restore-verify = 検証中
phase-restore-switch = 切り替え中

warning-permission-denied = アクセスが拒否されました
warning-unreadable = 読み取れません
warning-not-a-directory = ディレクトリではありません
warning-skipped-mount = 別のファイルシステムのため未走査
warning-skipped-other-user = 別のユーザーの所有
warning-too-deep = 階層が深すぎます
warning-more-warnings = その他の警告は省略

## プロジェクトと管理ディレクトリ

projects-title = プロジェクト
managed-title = 管理中のディレクトリ
managed-none = Slimmy はまだディレクトリを管理していません。
projects-approved = 自動最適化を承認済み
projects-excluded = 決して触れない
projects-added = { $path } を自動最適化の対象として承認しました。
projects-add-excluded = { $path } は除外されています。先に scan.protected から外してください
projects-excluded-done = Slimmy は { $path } 以下には一切触れません。
projects-excluded-managed = その中の { $count } 個のディレクトリは既に管理中で、そのまま残ります。「slimmy projects restore」で復元できます。
restore-done = { $path } は通常のディレクトリに戻りました（{ $size }、{ $time }）。
restore-left = まだ { $count } 個のディレクトリが管理中です。

## 圧縮と重複排除

compression-title = 圧縮
compression-saved = 圧縮による節約量（実測）: { $size }
compression-settings = コーデック { $codec }、レベル: 使用中 { $hot }、最近 { $warm }、休止中 { $cold }
compression-now = 管理中の内容: { $content }、実際の使用量 { $disk }。
dedup-title = 重複排除
dedup-disabled = 重複排除は設定で無効になっています。
dedup-saved = 同一ファイルの共有による節約量（実測）: { $size }
dedup-found = 前回のスキャン（{ $time }）: { $groups } グループに同一ファイル { $files } 個、約 { $size } を共有できます。
dedup-explanation = 同一ファイルは保存領域を共有しつつ独立しています。一方を変更しても、もう一方が変わることはありません。

## 検証と修復

verify-offline-note = 検証中、ディレクトリは一時的に利用できなくなります。使用中のディレクトリはスキップします。
verify-ok = { $path }: 問題なし（{ $blocks } ブロック、{ $size }）。
verify-damaged = { $path }: { $count } 件の問題が見つかりました。
verify-summary-damaged = { $count } 件の問題が見つかりました。上に挙げたファイルが影響を受けています
repair-nothing = 修復するものはありません。
repair-rolled-back = 中断された操作を取り消しました
repair-completed = 中断された操作を完了しました
repair-mounted = 利用可能
repair-not-mounted = マウントできません
repair-stale = マウントヘルパーが応答しません
repair-failed = 失敗

## デーモン

daemon-running = デーモンは実行中です（プロセス { $pid }、{ $since } から）。
daemon-not-running = デーモンは実行されていません。
daemon-already-running = デーモンは既に実行中です。
daemon-started = デーモンは実行中です。
daemon-stopped = デーモンを停止しました。
daemon-stopped-mounts = 管理中のディレクトリ { $count } 個は引き続き利用できます。デーモンが再び動くまでは見守る者がいません。
daemon-stop-timeout = デーモンが時間内に停止しませんでした。操作を終えている途中かもしれません
daemon-executable-missing = slimmy と同じ場所にも PATH にも slimmyd が見つかりません
daemon-installed = デーモンはセッションと一緒に起動するようになりました。
daemon-uninstalled = デーモンはセッションと一緒に起動しなくなりました。
daemon-uninstall-warning = 再起動後、管理中のディレクトリ { $count } 個にはデーモンが必要です。デーモンなしで使うには「slimmy repair」を実行してください。
daemon-uninstall-confirm = デーモンをセッションと一緒に起動しないようにしますか？
daemon-working = 作業中: { $job }
daemon-holding = 待機中: { $reason }
daemon-idle = 待機中。承認済みフォルダーを見守っています。
daemon-idle-manual = 待機中。自動最適化はオフです。
daemon-paused = 「slimmy resume」まで自動処理を一時停止しています。
daemon-paused-until = { $time } まで自動処理を一時停止しています。
daemon-resumed = 自動処理を再開しました。
daemon-next-cycle = 次回の確認: { $time }
daemon-disk-pressure = { $path } の空きがほとんどありません。
pause-mounts-note = 一時停止中も管理中のディレクトリは利用できます。
job-scan = スキャン
job-apply = 最適化
job-restore = 復元
job-automatic = 自動最適化
holding-paused = 一時停止中
holding-on-battery = バッテリー駆動中
holding-busy = コンピューターが混雑中
holding-low-memory = メモリ不足
service-not-installed = セッションと一緒に起動しません（「slimmy daemon install」）。
service-installed = セッションと一緒に起動するよう設定済みです。
service-running = セッションによって起動されました。
service-unavailable = このセッションにはサービスマネージャーがありません。「slimmy daemon start」で起動してください。
config-reload-failed = 実行中のデーモンが新しい設定を読み込みませんでした。再起動してください。

## Docker

docker-title = Docker { $version }（{ $context }）
docker-disabled = Docker 対応はオフです（docker.enabled）。
docker-not-found = このユーザーが使える Docker デーモンが見つかりません
docker-images = イメージ
docker-containers = コンテナー
docker-volumes = ボリューム
docker-networks = ネットワーク
docker-build-cache = ビルドキャッシュ
docker-builders = ビルダー
docker-anonymous = 匿名
docker-count-resources = { $count } 個のリソース
docker-volumes-note = ボリュームは参考として表示しています。名前を指定しない限り、Slimmy がボリュームを削除することはありません。
docker-volumes-never = ボリュームは整理の対象になりません。
docker-coolify = ここでは Coolify が動いていて自分で整理します。タグ付きイメージ、コンテナー、ネットワークは Coolify に任せます。
docker-advice-title = おすすめ
docker-cleanup-title = Docker の整理
docker-cleanup-empty = 削除できるものはありません。すべて使用中、新しい、または保護されています。
docker-cleanup-cache = 整理できるビルドキャッシュ: 約 { $size }
docker-cleanup-estimate = 解放されるのは最大 { $size } です（残すイメージと共有しているレイヤーは残ります）。
docker-cleanup-kept = 未使用ですが残すリソース: { $count } 個
docker-cleanup-confirm = { $count } 件を削除しますか？元に戻せません。
docker-cleanup-done = { $size } を解放しました（実測）。
docker-cache-summary = { $count } 件のレコードで { $size }、うち使用中 { $in_use }。
docker-cache-gc-hint = キャッシュを継続的に抑えるには、BuildKit 自身の自動クリーンアップを有効にしてください:「slimmy docker cache gc --budget 20GB」。
docker-cache-prune-confirm = 今すぐビルドキャッシュを整理しますか？次回以降のビルドで必要なものは作り直されます。
docker-gc-needs-budget = --budget で上限を指定するか（例: 20GB）、docker.build_cache_budget_bytes を設定してください
docker-gc-desktop = Docker Desktop はこの設定を独自の環境設定（Settings, Docker Engine）に保存しています。Slimmy は変更しません
docker-gc-unchanged = 自動クリーンアップは既にこの設定です。
docker-gc-validated = dockerd --validate で確認しました。
docker-gc-not-validated = このファイルを確認するための dockerd がここにはありません。
docker-gc-confirm = { $path } に書き込みますか？
docker-gc-written = 書き込みました。
docker-gc-backup = 以前のファイルは { $path } として保存してあります。
docker-gc-restart = Docker はこのファイルを起動時に読み込みます。Slimmy は Docker を再起動しません。コンテナーを止めてよいときにご自身で再起動してください。
docker-gc-how-to-write = 何も書き込んでいません。ファイルを変更するには --write を付けてください（バックアップを残します）。
docker-protect-title = 整理で決して削除しないもの
docker-protect-labels = ラベル
docker-protect-images = イメージ
docker-protect-compose = Compose プロジェクト
docker-protect-always = さらに常に残すもの: 使用中のものすべて、新しいイメージ、各リポジトリの最新バージョン。
docker-protect-remove-what = 何を外すか指定してください: --label、--image、--compose-project
docker-volumes-remove-warning = ボリュームには作り直せないデータが入っています。使用も保護もされていなければ、次のボリュームを削除します:
docker-volumes-remove-confirm = { $count } 個のボリュームを完全に削除しますか？
docker-kind-image = イメージ
docker-kind-container = コンテナー
docker-kind-network = ネットワーク
docker-kind-volume = ボリューム
docker-outcome-removed = 削除済み
docker-outcome-gone = 既にありません
docker-outcome-protected = 保護中
docker-outcome-in-use = 使用中
docker-outcome-refused = 拒否
docker-outcome-failed = 失敗
protection-in-use = 使用中
protection-builtin = 組み込み
protection-label = ラベル
protection-pinned = イメージのパターン
protection-compose-project = Compose プロジェクト
protection-coolify = Coolify
protection-recent = 新しい
protection-rollback = ロールバック用に保持
advice-coolify-manages-cleanup = Coolify が Docker を自分で整理します。整理は Coolify に任せ、Slimmy はビルドキャッシュに使ってください。
advice-log-rotation = このログドライバーでは、max-size を設定しない限りコンテナーのログが際限なく増えます。
advice-build-cache-over-budget = ビルドキャッシュが上限を超えています。
advice-build-cache-large = ビルドキャッシュが大きくなっています。上限を設定してください。
advice-builder-without-gc = このビルダーには自動クリーンアップがありません。
advice-large-image = 大きなイメージです。軽いベースイメージやマルチステージビルドが役立ちます。
advice-stopped-containers = 停止中のコンテナーがデータを保持しています。
advice-unused-volumes-review = 未使用のボリュームにデータが残っています。「slimmy docker volumes」でご自身で確認してください。
advice-native-compression-possible = Docker のストレージは圧縮に対応したファイルシステム上にあります。
advice-remote-context = このコンテキストは別のマシンです。そのディスクはこのマシンのものではありません。

## 履歴・設定・診断

history-title = 履歴
history-empty = まだ何も実行していません。
history-clear-confirm = 節約量の集計も含めて、履歴をすべて消去しますか？
history-cleared = { $count } 件の記録を削除しました。
rules-builtin = 組み込み
rules-user = ユーザー定義
doctor-config = 設定
doctor-rules = 検出ルール
doctor-fuse = FUSE
doctor-mount-helper = マウントヘルパー
doctor-fusermount = fusermount
doctor-state = 状態データベース
doctor-volume = ボリューム
doctor-managed = 管理中のディレクトリ
doctor-service = サービス
doctor-daemon = デーモン
doctor-docker = Docker
doctor-fuse-missing = 利用不可: ここでは圧縮ストアを提供できません
doctor-helper-missing = slimmy と同じ場所にも PATH にも slimmy-fs が見つかりません
doctor-fusermount-missing = 見つかりません。fuse3 パッケージをインストールしてください
doctor-daemon-running = 実行中
doctor-healthy = すべて正常です。
doctor-problems = 問題が見つかりました。✗ の付いた行を確認してください。

## ベンチマーク・アンインストール・マニュアル

benchmark-missing = slimmy-bench ツールがインストールされていません。ソースリポジトリに含まれています（cargo build -p slimmy-benchmarks）
uninstall-managed = Slimmy はまだ { $count } 個のディレクトリを管理しています:
uninstall-choose = 通常のディレクトリに戻すには --restore-all、そのまま残すには --leave-managed を選んでください
uninstall-confirm = Slimmy のサービスを削除し、デーモンを停止しますか？
uninstall-history-exported = 履歴を { $path } に保存しました。
uninstall-restored = { $path } を復元しました。
uninstall-stopped = すべてにアクセスできる状態を保つため、アンインストールをここで止めました。空き容量を増やすか、これらのディレクトリを使っているプログラムを閉じてから、もう一度試してください。
uninstall-done = サービスを削除し、デーモンを停止しました。
uninstall-left-managed = まだ { $count } 個のディレクトリが管理中です。
uninstall-recovery = 次回の再起動までは利用できます。その後は「slimmy repair」または単体ツール「slimmy-rescue」で読み取れます。どちらかを残しておいてください。
uninstall-data-kept = Slimmy のデータは { $path } に残ります。勝手に削除されることはありません。
uninstall-packages = プログラム本体は、インストールに使ったツールで削除してください。
man-written = { $count } ページを { $path } に書き込みました。

## エラー

error-io = ファイル操作に失敗しました。
error-permission-denied = 権限がありません。
error-not-found = 見つかりません。
error-no-space = 空き容量が足りません。
error-config = 設定が正しくありません。
error-invalid = 指定どおりには実行できません。
error-unsupported = ここでは対応していません。
error-busy = 使用中のものがあります。
error-integrity = 整合性チェックに失敗しました。
error-cancelled = キャンセルしました。
error-refused = 安全のためのルールにより拒否しました。
error-protocol = デーモンとこのプログラムが通信できません。
error-docker = Docker が問題を報告しました。
error-db = 状態データベースが問題を報告しました。
error-daemon-unavailable = デーモンが実行されていません。
hint-busy = 使用しているプログラムを閉じるか、実行中の操作が終わるのを待ってから、もう一度試してください。
hint-daemon-unavailable = 「slimmy daemon start」で起動してください。
hint-no-space = 何も変更していません。空き容量を増やしてから、もう一度試してください。
hint-protocol = 両方のバージョンをそろえるため、デーモンを再起動してください。
hint-integrity = このチェックでは何も変更していません。影響を受けたファイルを元から復元してください。

## コマンドの説明

help-scan = 何も変更せずに、容量を占めているものと節約できる量を調べる
help-status = Slimmy が管理しているもの、節約した量、デーモンの状態を表示する
help-optimize = スキャンして計画を示し、確認後に実行する
help-plan = 前回のスキャンから計画を作り、「slimmy apply」用に保存する
help-apply = 「slimmy plan」で保存した計画を実行する
help-projects = プロジェクトとディレクトリ: 一覧、承認、除外、復元
help-projects-list = 前回のスキャンのプロジェクトと Slimmy が管理するディレクトリ
help-projects-add = フォルダーを自動最適化の対象として承認する
help-projects-exclude = フォルダー以下には一切触れない
help-projects-restore = 管理中のディレクトリを通常のディレクトリに戻す
help-compression = 透過的な圧縮
help-compression-status = 現在の状態と実測の節約量を表示する
help-dedup = 重複排除
help-dedup-status = 現在の状態と実測の節約量を表示する
help-daemon = バックグラウンドサービス
help-daemon-start = バックグラウンドサービスを起動する
help-daemon-stop = 停止する（管理中のディレクトリは引き続き利用可能）
help-daemon-status = 何をしているかを表示する
help-daemon-install = 今後はセッションと一緒に起動する
help-daemon-uninstall = セッションと一緒に起動しないようにする
help-pause = 自動処理を一時停止する
help-resume = 自動処理を再開する
help-docker = Docker と BuildKit: 分析と選択的な整理
help-docker-scan = イメージ、コンテナー、ボリューム、ネットワーク、ビルドキャッシュを、それぞれの保護理由とともに一覧表示する
help-docker-status = Docker のディスク使用量とおすすめをまとめて表示する
help-docker-cleanup = 未使用のイメージと、指定すれば停止中のコンテナーや未使用のネットワークを削除する
help-docker-protect = 整理で決して削除しないものを表示・変更する
help-docker-cache = ビルドキャッシュ: 使用量、整理、BuildKit 自身の自動クリーンアップ
help-docker-cache-status = ビルドキャッシュとビルダーを表示する
help-docker-cache-prune = BuildKit に今すぐキャッシュを整理させる
help-docker-cache-gc = Docker の daemon.json で BuildKit の自動クリーンアップを有効にする
help-docker-volumes = ボリュームを一覧表示し、明示的に指定したものだけを削除する
help-history = 実行した内容を実測サイズとともに表示する
help-config = 設定を読み取る・変更する
help-config-show = 設定全体を出力する
help-config-get = 1 つの値を出力する
help-config-set = 1 つの値を変更する（保存前に検証）
help-config-path = 設定ファイルの場所を出力する
help-config-rules = 組み込みとユーザー定義の検出ルールを一覧表示する
help-doctor = このマシンとこのインストールが正常か確認する
help-verify = 保存されたすべてのブロックを読み直して確認する
help-repair = 中断された操作を完了または取り消し、管理中のディレクトリを利用可能に戻す
help-benchmark = 再現可能なベンチマークを実行する（slimmy-bench ツールが必要）
help-uninstall = データへのアクセスを失わずに Slimmy の削除を準備する
help-completions = シェル補完スクリプトを出力する
help-man = マニュアルページを書き出す

## 救出ツール（slimmy-rescue）

rescue-about = Slimmy やそのデーモン、データベースなしで、Slimmy ストアからファイルを取り出す
rescue-help-find = このユーザーのストアを一覧表示する
rescue-help-info = ストアの概要を表示し、構造が読み取れるか確認する
rescue-help-list = ストア内のファイルを一覧表示する
rescue-help-verify = 何も書き込まずに、すべてのブロックを読んでチェックサムと照合する
rescue-help-extract = ストアのファイルを新しい空のフォルダーにコピーする
rescue-none = Slimmy ストアが見つかりません。確認した場所:
rescue-unknown-origin = 出所不明
rescue-state-ready = 読み取り可能
rescue-state-interrupted = 操作が中断
rescue-state-in-use = 使用中
rescue-in-use = 別のプログラムがこのストアを開いています。おそらくそのディレクトリを提供するためです。
rescue-in-use-hint = 今読み取ると、最後に保存された状態になります。先にディレクトリをアンマウントするか、--allow-in-use を付けてください。
rescue-label-store = ストア
rescue-label-origin = 所属先
rescue-label-created = 作成日時
rescue-format = 形式: { $name } バージョン { $version }、ブロックサイズ { $size }
rescue-log = メタデータログのレコード: { $records }（ログファイル: { $files }）
rescue-log-damaged = メタデータログがログファイル { $file } の { $offset } バイト目で破損しています。その直前の状態でファイルを表示しています。
rescue-segments = 保存済みブロック: { $blocks }（セグメントファイル: { $segments }、ディスク上 { $size }）
rescue-torn = セグメント末尾の読み取れないバイトを無視しました（書き込みの中断または破損）: { $size }
rescue-segment-error = セグメント { $id } を読み取れませんでした: { $error }
rescue-contents = 内容: { $files }、{ $dirs }、リンク: { $links }、{ $size }
rescue-missing = どのセグメントにもないブロック: { $count }。該当ファイルのその部分はゼロになります。
rescue-interrupted = このストアに対する操作が中断されています（{ $operation }）。Slimmy がまだインストールされていれば、「slimmy repair」で完了または取り消しできます。
rescue-no-space = 取り出しには { $needed } 必要ですが、{ $path } の空きは { $free } しかありません。
rescue-extracting = { $path } に取り出しています
rescue-extracted = 取り出し完了: { $files }、{ $dirs }、リンク: { $links }、{ $size }（{ $time }）。
rescue-damaged = 破損したファイル（読み取れなかった部分はゼロ）: { $count }
rescue-bad-blocks = 読み取れないブロック: { $count }
rescue-warnings = 完全には再現できなかったもの: { $count }
rescue-store-untouched = ストアは読み取っただけで、中身は何も変わっていません。
rescue-move-hint = 結果を確認し、{ $path } に置くべきものなら移動してください。
rescue-verify-ok = { $files } のすべてのブロックを読み取り、チェックサムと一致しました（{ $size }）。
