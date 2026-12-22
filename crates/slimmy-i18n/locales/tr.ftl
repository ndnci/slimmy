# Slimmy — Türkçe.
# Komut, seçenek ve yapılandırma anahtarı adları çevrilmez.

app-name = Slimmy
app-tagline = Daha fazla boş disk alanı; otomatik ve güvenli.

## Birimler

unit-b = B
unit-kib = KiB
unit-mib = MiB
unit-gib = GiB
unit-tib = TiB
unit-pib = PiB
unit-hour = sa
unit-minute = dk
unit-second = sn

## Sayılar

count-files = { $count } dosya
count-projects = { $count } proje
count-directories = { $count } dizin
count-actions = { $count } işlem
count-warnings = { $count } uyarı

## Bildirimler

notice-optimized = Slimmy, onayladığınız klasörlerde { $size } yer açtı.
notice-compacted = Slimmy, silinen veya yeniden yazılan dosyaların hâlâ kapladığı { $size } alanı geri verdi.
notice-rewritten = { $path } sürekli yeniden yazılıyor (günde { $size }). Sıradan bir klasör daha uygun olur: Slimmy onu geri yükleyebilir.
notice-action-failed = Slimmy { $path } klasörünü iyileştiremedi. Olduğu gibi bırakıldı; nedeni etkinlik günlüğünde.
notice-mount-failed = { $path } bağlanamadı. Verileri güvende; “slimmy repair” komutunu çalıştırın.
notice-mounts-failed = Yönetilen { $count } klasör bağlanamadı. Verileri güvende; “slimmy repair” komutunu çalıştırın.
notice-disk-pressure = { $path } neredeyse dolu: { $size } kaldı.
notice-disk-writes = { $path } diskine her zamankinden çok daha fazla yazılıyor: günde yaklaşık { $size }. Ayrıntılar için: “slimmy disk”.
notice-disk-wear = { $path } diski aşınıyor. Ayrıntılar için: “slimmy disk”.
notice-cycle-failed = Slimmy iyileştirmeyi bitiremedi. Yapılamayanlar olduğu gibi bırakıldı; nedeni etkinlik günlüğünde.
notice-cycle-started = Slimmy onaylı klasörlerinizi denetliyor.
time-in = { $span } sonra
time-ago = { $span } önce
time-soon = birazdan
time-just-now = az önce

## Genel sözcükler ve etiketler

label-error = hata:
label-warning = uyarı:
word-yes = evet
word-no = hayır
word-free = boş
confirm-choices = [e/H]
confirm-yes = evet
confirm-needs-yes = Bu komut onay ister. Bir terminalde çalıştırın ya da ne yaptığını denetledikten sonra --yes ekleyin.
progress-remaining = yaklaşık { $time } kaldı
list-more = … ve { $count } tane daha
dry-run-note = Hiçbir şey değiştirilmedi.

## Tablo sütunları

column-action = İşlem
column-activity = Etkinlik
column-backend = Yöntem
column-content = İçerik
column-count = Sayı
column-created = Oluşturulma
column-date = Tarih
column-description = Açıklama
column-directory = Dizin
column-driver = Sürücü
column-duration = Süre
column-ecosystem = Ekosistem
column-estimate = Tahmin
column-filesystem = Dosya sistemi
column-free = Boş
column-fuse = FUSE
column-gc = Otomatik temizlik
column-id = Kimlik
column-image = İmaj
column-kind = Tür
column-last-used = Son kullanım
column-location = Konum
column-name = Ad
column-native-compression = Yerel sıkıştırma
column-number = No
column-on-disk = Diskte
column-outcome = Sonuç
column-project = Proje
column-projects = Projeler
column-protection = Koruyan
column-ratio = Oran
column-reflink = Yazınca kopyala
column-regenerable = Yeniden üretilebilir
column-reversibility = Geri alınabilir
column-risk = Risk
column-rule = Kural
column-savable = Kazanılabilir
column-saved = Kazanılan
column-selected = Seç.
column-source = Kaynak
column-state = Durum
column-target = Hedef
column-unused = Kullanılmayan
column-used-by = Kullanan
column-volume = Birim

## Tarama

scan-title = Tarama
scan-summary = { $time } içinde { $files } dosya tarandı, { $projects } proje bulundu.
scan-incomplete = Tarama yarıda kesildi: bu rakamlar eksik.
scan-on-disk = Diskteki bağımlılıklar, derleme çıktıları ve önbellekler: { $size }
scan-savable = Hiçbir şey silmeden kazanılabilecek alan: { $size }
scan-savable-detail = sıkıştırma { $compression }, tekilleştirme { $dedup }
scan-regenerable = İstenirse silinebilecek, yeniden üretilebilir içerik: { $size }
scan-estimates-note = Bunlar örneklere dayanan tahminlerdir. Gerçek kazanç her işlemden sonra ölçülür.
scan-next-step = Planı görmek için “slimmy optimize --dry-run”, uygulamak için “slimmy optimize” komutunu çalıştırın.

## Durum

status-saved = Zaman içinde toplam, her işlemde ölçülen: { $size }
status-gain-now = Şu anda kazanılan alan: { $size }
status-loss-now = Depolar, dosyalarından { $size } fazla yer kaplıyor
status-unmeasured = { $count } klasör sayılmadı: bağlı değil veya Slimmy’nin eski bir sürümü bağladı.
status-store-bigger = { $path }, { $content } dosya için { $disk } yer kaplıyor
status-waste = { $size } kadar alan geri verilebilir
status-compact-hint = `slimmy compact --all` hemen geri verir; yeterince birikince hizmet bunu kendiliğinden yapar.
status-rewritten = { $path } bir depo için fazla yeniden yazılıyor: { $content } dosya için günde { $written }
status-rewritten-hint = `slimmy projects restore { $path }` onu yeniden sıradan bir klasör yapar; otomatik iyileştirme de ona dokunmaz.
status-saved-detail = sıkıştırma { $compression }, tekilleştirme { $dedup }
status-freed-cleanup = yeniden üretilebilir içerik silinerek açılan alan: { $size }
status-managed = { $count } yönetilen dizin, { $served } tanesi kullanılabilir
status-repair-hint = Geri getirmek için “slimmy repair” komutunu çalıştırın.
status-automation-off = Otomatik iyileştirme kapalı. “slimmy config set automation.enabled true” ile açın.
status-last-scan = Son tarama { $time }: hâlâ { $size } kazanılabilir.
status-no-scan = Henüz tarama yapılmadı. “slimmy scan” komutunu çalıştırın.
state-managed = yönetiliyor
state-excluded = hariç tutuldu
state-disabled = devre dışı
state-mounted = kullanılabilir
state-not-mounted = bağlı değil
state-stale = bağlama yardımcısı durmuş
state-obstructed = bu yolda başka bir şey var
state-migrating = yarıda kalmış işlem
state-native = dosya sistemi tarafından sıkıştırılmış

## Plan ve uygulama

plan-title = Plan
plan-empty = Şu anda yapmaya değer bir şey yok.
plan-selected = { $count } işlem seçildi, yaklaşık { $size } kazanılacak.
plan-unselected = { $count } işlem öneriliyor ama seçili değil; “slimmy apply --only” ile seçin.
plan-skipped = { $count } dizin dışarıda bırakıldı:
plan-next-step = Seçili işlemleri uygulamak için “slimmy apply” komutunu çalıştırın.
apply-title = Sonuçlar
apply-nothing = Yapılacak bir şey yok.
apply-no-plan = kayıtlı plan yok; önce “slimmy plan” komutunu çalıştırın
apply-unknown-action = planda { $number } numaralı işlem yok
apply-downtime-note = Her dizin taşınırken kısa bir süre kullanılamaz. Kullanımda olan dizinler atlanır.
apply-confirm = { $count } işlem uygulansın mı (yaklaşık { $size })?
apply-saved = { $time } içinde { $size } kazanıldı.
apply-measured-note = Boyutlar her işlemden önce ve sonra diskte ölçülür.
apply-failures = { $count } işlem başarısız oldu. Hiçbir şey kaybolmadı; ayrıntılar “slimmy history” içinde.
cleanup-explanation = Silmek, Slimmy'nin geri alamadığı tek şeydir. Bu dizinleri yalnızca kendi araçlarınız yeniden oluşturabilir (yeniden kurarak ya da derleyerek).
cleanup-not-asked = Silmeleri seçecek kimse olmadığından hiçbiri seçilmedi. Silmek için “slimmy plan --cleanup”, ardından numaralarıyla “slimmy apply --only” çalıştırın.
cleanup-confirm = Yeniden üretilebilir { $count } dizin de silinsin mi ({ $size })?
outcome-done = tamamlandı
outcome-skipped = atlandı
outcome-failed = başarısız
outcome-cancelled = iptal edildi

action-compress-native = Dosya sistemiyle sıkıştır
action-adopt-into-store = Sıkıştır
action-dedup-files = Aynı dosyaları paylaştır
action-clean-directory = Sil
action-prune-cache = Kendi aracıyla buda
action-clean-variants = Eski derlemeleri sil
action-docker-remove = Docker kaynaklarını kaldır
action-docker-build-cache-prune = Docker derleme önbelleğini temizle
action-restore = Geri yükle
action-compact = Sıkıştırıp düzenle
action-fix-access = Dosyaları size geri ver
risk-low = düşük
risk-medium = orta
risk-high = yüksek
reversibility-reversible = evet
reversibility-content-preserving = evet, içerik değişmez
reversibility-requires-downtime = evet, kısa bir ara
reversibility-irreversible = hayır

reason-active = şu anda kullanımda
reason-deleted-instead = bunun yerine siliniyor
reason-rebuilt-on-next-build = kullanımda: silinirse bir sonraki derlemede yeniden oluşur
reason-unmovable = bir kısmı başka bir kullanıcıya ait (çoğu zaman bir Docker kapsayıcısı)
reason-failed-before = geçen sefer başarısız oldu ve o zamandan beri değişmedi
reason-already-managed = zaten yönetiliyor
reason-changed = taramadan sonra değişmiş
reason-disabled = yapılandırmada kapalı
reason-experimental-backend = deneysel bir yöntem gerektirir (varsayılan olarak kapalı)
reason-link-source = başka dizinler içine bağlantı veriyor
reason-no-executor = Docker kullanılamıyor
reason-not-approved = onaylı klasörlerin dışında
reason-not-worth-it = kazanç çok az
reason-protected = sizin tarafınızdan hariç tutuldu
reason-recently-used = yakın zamanda kullanıldı
reason-left-alone = olduğu gibi bırakıldı: bir depo için çok sık yeniden yazılıyor
reason-unsupported = bu dosya sisteminde desteklenmiyor
reason-compressible-content = sıkıştırılabilir içerik
reason-unused-regenerable = yeniden üretilebilir ve kullanılmıyor
reason-worktree-orphaned = worktree deposundan kaldırıldı: artık hiçbir şey onu yeniden derlemeyecek
reason-worktree-branch-deleted = worktree dalı silindi, genellikle birleştirildikten sonra
reason-rebuildable-cache = araç önbelleği, kendiliğinden yeniden oluşur
reason-tool-prune = yalnızca artık kullanılmayanlar, aracın kendisi tarafından
reason-superseded-builds = daha yenileriyle değiştirilmiş ve bir haftadır kullanılmayan eski derlemeler
estimate-after-run = sonradan ölçülür
reason-duplicate-content = aynı dosyalar

kind-dependencies = bağımlılıklar
kind-build-artifacts = derleme çıktıları
kind-project-cache = proje önbelleği
kind-global-cache = ortak önbellek
kind-toolchain = araç zinciri
tier-hot = etkin
tier-warm = yakın zamanda
tier-cold = beklemede

ecosystem-rust = Rust
ecosystem-javascript = JavaScript
ecosystem-php = PHP
ecosystem-python = Python
ecosystem-cpp = C ve C++
ecosystem-jvm = Java ve JVM
ecosystem-go = Go
ecosystem-dotnet = .NET
ecosystem-swift = Swift
ecosystem-zig = Zig
ecosystem-dart = Dart ve Flutter
ecosystem-ruby = Ruby
ecosystem-elixir = Elixir
ecosystem-android = Android
ecosystem-docker = Docker

backend-slimstore-fuse = Slimmy deposu
backend-btrfs-compression = Btrfs sıkıştırması
backend-zfs-compression = ZFS sıkıştırması
backend-ntfs-compression = NTFS sıkıştırması
backend-reflink-dedup = yazınca kopyala ile paylaşım

phase-scan-volumes = Diskler inceleniyor
phase-scan-discover = Projeler aranıyor
phase-scan-measure = Ölçülüyor
phase-scan-estimate = Kazanç tahmin ediliyor
phase-scan-duplicates = Aynı dosyalar aranıyor
phase-scan-done = Tarama bitti
phase-optimize-prepare = Hazırlanıyor
phase-optimize-import = Sıkıştırılıyor
phase-optimize-move = Dosyalar parti parti taşınıyor
phase-optimize-verify = Doğrulanıyor
phase-optimize-switch = Geçiş yapılıyor
phase-optimize-cleanup = Tamamlanıyor
phase-restore-prepare = Hazırlanıyor
phase-restore-export = Geri yükleniyor
phase-restore-verify = Doğrulanıyor
phase-restore-switch = Geçiş yapılıyor
phase-compact = Sıkıştırılıyor
phase-repair-search = Taşınmış bağlama noktaları aranıyor

warning-permission-denied = erişim reddedildi
warning-unreadable = okunamadı
warning-not-a-directory = dizin değil
warning-skipped-mount = başka bir dosya sistemi, girilmedi
warning-skipped-other-user = başka bir kullanıcıya ait
warning-too-deep = çok derin iç içe
warning-more-warnings = listelenmeyen başka uyarılar

## Projeler ve yönetilen dizinler

projects-title = Projeler
managed-title = Yönetilen dizinler
managed-none = Slimmy henüz hiçbir dizini yönetmiyor.
projects-approved = Otomatik iyileştirme için onaylananlar
projects-excluded = Hiç dokunulmayanlar
projects-added = { $path } otomatik iyileştirme için onaylandı.
projects-add-excluded = { $path } hariç tutulmuş; önce scan.protected içinden kaldırın
projects-excluded-done = Slimmy, { $path } altındaki hiçbir şeye dokunmayacak.
projects-excluded-managed = Altındaki { $count } dizin zaten yönetiliyor ve öyle kalıyor; “slimmy projects restore” ile geri yükleyin.
restore-done = { $path } yeniden sıradan bir dizin ({ $size }, { $time }).
restore-left-alone = Otomatik iyileştirme ona dokunmayacak (automation.skip).
restore-left = { $count } dizin hâlâ yönetiliyor.

## Sıkıştırma ve tekilleştirme

compression-title = Sıkıştırma
compression-saved = Sıkıştırmayla kazanılan, ölçülmüş: { $size }
compression-settings = Kodek { $codec }; düzeyler: etkin { $hot }, yakın zamanda { $warm }, beklemede { $cold }
compression-now = Yönetilen içerik: { $content }, kapladığı alan: { $disk }.
dedup-title = Tekilleştirme
dedup-disabled = Tekilleştirme yapılandırmada kapalı.
dedup-saved = Aynı dosyalar paylaştırılarak kazanılan, ölçülmüş: { $size }
dedup-found = Son tarama ({ $time }): { $groups } grupta { $files } aynı dosya, paylaştırılabilecek yaklaşık { $size }.
dedup-explanation = Aynı dosyalar depolama alanını paylaşır ve bağımsız kalır: birini değiştirmek ötekini asla değiştirmez.

## Doğrulama ve onarım

compact-offline-note = Bir dizinin deposu sıkıştırılırken dizin bir an kullanılamaz. Kullanımda olan dizinler atlanır.
compact-done = { $path }: { $size } geri kazanıldı.
compact-total = Toplam geri kazanılan: { $size }.
update-checking = Yeni sürüm aranıyor…
update-up-to-date = Slimmy { $version } en son sürüm.
update-none-published = Bu kanalda henüz hiçbir sürüm yayımlanmadı.
update-available = Slimmy { $version } mevcut (yüklü: { $current }).
update-notes = Yenilikler: { $url }
update-confirm = Slimmy { $version } şimdi yüklensin mi?
update-installing = Slimmy { $version } yükleniyor…
update-installed = Slimmy { $version } yüklendi.
update-daemon-restarted = Daemon artık yeni sürümle çalışıyor. Yönetilen dizinlere her an erişilebildi.
update-daemon-restart-failed = Daemon yeniden başlatılamadı ({ $reason }). slimmy daemon stop ve ardından slimmy daemon start ile yeniden başlatın.
update-how-package = Bu kopya bir paketten yüklendi. Şununla güncelleyin:
update-how-page = Bu kopya, yüklendiği yolla güncellenir. Yeni sürümü buradan indirin:
update-how-source = Bu kopya kaynak koddan derlendi veya elle kopyalandı. Yeni sürümü buradan indirin:
update-check-only = slimmy update ile yükleyin.
verify-offline-note = Bir dizin doğrulanırken bir an kullanılamaz. Kullanımda olan dizinler atlanır.
verify-ok = { $path }: sağlam ({ $blocks } blok, { $size }).
verify-damaged = { $path }: { $count } sorun bulundu.
verify-summary-damaged = { $count } sorun bulundu; yukarıda listelenen dosyalar etkileniyor
repair-nothing = Onarılacak bir şey yok.
repair-elsewhere = { $path }: burada yönetilen klasör yok. Bu klasörde yalnızca taşınmış bağlama noktaları aranır.
repair-rolled-back = yarıda kalan işlem geri alındı
repair-completed = yarıda kalan işlem tamamlandı
repair-returned-incomplete = yerine kondu, ancak başarısız bir taşımada bazı dosyalar kayboldu: aracıyla yeniden kurun
repair-mounted = kullanılabilir
repair-not-mounted = bağlanamadı
repair-stale = bağlama yardımcısı yanıt vermiyor
repair-failed = başarısız

## Daemon

daemon-running = Daemon çalışıyor (süreç { $pid }, { $since } tarihinden beri).
daemon-not-running = Daemon çalışmıyor.
daemon-already-running = Daemon zaten çalışıyor.
daemon-started = Daemon çalışıyor.
daemon-stopped = Daemon durduruldu.
daemon-stopped-mounts = { $count } yönetilen dizin kullanılabilir kalıyor. Daemon yeniden çalışana kadar onları izleyen olmayacak.
daemon-stop-timeout = daemon zamanında durmadı; bir işlemi bitiriyor olabilir
daemon-executable-missing = slimmyd programı slimmy'nin yanında da PATH içinde de bulunamadı
daemon-installed = Daemon artık oturumunuzla birlikte başlıyor.
daemon-uninstalled = Daemon artık oturumunuzla birlikte başlamıyor.
daemon-uninstall-warning = { $count } yönetilen dizin, yeniden başlatmadan sonra daemon'a ihtiyaç duyar. Daemon olmadan, kullanılabilir kılmak için “slimmy repair” komutunu çalıştırın.
daemon-uninstall-confirm = Daemon artık oturumunuzla birlikte başlatılmasın mı?
daemon-working = Çalışıyor: { $job }
daemon-holding = Bekliyor: { $reason }
daemon-idle = Boşta, onaylı klasörleri izliyor.
daemon-idle-manual = Boşta. Otomatik iyileştirme kapalı.
daemon-paused = Otomatik çalışma “slimmy resume” komutuna kadar duraklatıldı.
daemon-paused-until = Otomatik çalışma { $time } tarihine kadar duraklatıldı.
daemon-resumed = Otomatik çalışma sürüyor.
daemon-next-cycle = Sonraki denetim: { $time }
daemon-disk-pressure = { $path } neredeyse dolu.
pause-mounts-note = Yönetilen dizinler duraklatma sırasında kullanılabilir kalır.
job-scan = tarama
job-apply = iyileştirme
job-restore = geri yükleme
job-compact = alanı geri verme
job-automatic = otomatik iyileştirme
holding-paused = duraklatıldı
holding-on-battery = pilde çalışıyor
holding-busy = bilgisayar meşgul
holding-low-memory = bellek az
service-not-installed = Oturumunuzla birlikte başlamıyor (“slimmy daemon install”).
service-installed = Oturumunuzla birlikte başlayacak şekilde ayarlı.
service-running = Oturumunuz tarafından başlatıldı.
service-unavailable = Bu oturumda hizmet yöneticisi yok; “slimmy daemon start” ile başlatın.
config-reload-failed = Çalışan daemon yeni yapılandırmayı almadı; yeniden başlatın.

## Docker

docker-title = Docker { $version } ({ $context })
docker-disabled = Docker desteği kapalı (docker.enabled).
docker-not-found = bu kullanıcı için Docker daemon'ı bulunamadı
docker-images = İmajlar
docker-containers = Konteynerler
docker-volumes = Birimler
docker-networks = Ağlar
docker-build-cache = Derleme önbelleği
docker-builders = Builder'lar
docker-anonymous = adsız
docker-count-resources = { $count } kaynak
docker-volumes-note = Birimler bilgi için listelenir. Slimmy, adını vermediğiniz hiçbir birimi kaldırmaz.
docker-volumes-never = Birimler hiçbir zaman temizliğin parçası olmaz.
docker-coolify = Burada Coolify çalışıyor ve kendi temizliğini yapıyor: etiketli imajlar, konteynerler ve ağlar ona bırakılır.
docker-advice-title = Öneriler
docker-cleanup-title = Docker temizliği
docker-cleanup-empty = Kaldırılacak bir şey yok: her şey kullanımda, yeni ya da korumalı.
docker-cleanup-cache = Temizlenebilecek derleme önbelleği: yaklaşık { $size }
docker-cleanup-estimate = En fazla { $size } açılır (tutulan imajlarla paylaşılan katmanlar kalır).
docker-cleanup-kept = Kullanılmayan { $count } kaynak tutuluyor:
docker-cleanup-confirm = { $count } öğe kaldırılsın mı? Bu geri alınamaz.
docker-cleanup-done = { $size } açıldı, ölçüldü.
docker-cache-summary = { $count } kayıtta { $size }, { $in_use } kullanımda.
docker-cache-gc-hint = Önbelleği kalıcı olarak sınırlı tutmak için BuildKit'in kendi otomatik temizliğini açın: “slimmy docker cache gc --budget 20GB”.
docker-cache-prune-confirm = Derleme önbelleği şimdi temizlensin mi? Sonraki derlemeler gerekeni yeniden oluşturur.
docker-gc-needs-budget = --budget ile bir bütçe verin (örneğin 20GB) ya da docker.build_cache_budget_bytes değerini ayarlayın
docker-gc-desktop = Docker Desktop bu ayarı kendi tercihlerinde tutar (Settings, Docker Engine); Slimmy onu düzenlemez
docker-gc-unchanged = Otomatik temizlik zaten bu şekilde ayarlı.
docker-gc-validated = dockerd --validate ile denetlendi.
docker-gc-not-validated = Bu dosyayı denetlemek için dockerd burada kullanılamıyor.
docker-gc-confirm = { $path } yazılsın mı?
docker-gc-written = Yazıldı.
docker-gc-backup = Önceki dosya { $path } olarak saklanıyor.
docker-gc-restart = Docker bu dosyayı başlarken okur. Slimmy Docker'ı yeniden başlatmaz: konteynerlerinizi durdurmak uygun olduğunda siz yapın.
docker-gc-how-to-write = Hiçbir şey yazılmadı. Dosyayı değiştirmek için --write ekleyin (bir yedek saklanır).
docker-protect-title = Temizlikte asla kaldırılmayanlar
docker-protect-labels = Etiketler
docker-protect-images = İmajlar
docker-protect-compose = Compose projeleri
docker-protect-always = Ayrıca her zaman tutulur: kullanımdaki her şey, yeni imajlar ve her deponun en yeni sürümleri.
docker-protect-remove-what = neyin kaldırılacağını belirtin: --label, --image ya da --compose-project
docker-volumes-remove-warning = Bir birim, hiçbir şeyin yeniden oluşturamayacağı veriler barındırır. Hiçbir şey kullanmıyor ya da korumuyorsa şunlar silinecek:
docker-volumes-remove-confirm = { $count } birim kalıcı olarak silinsin mi?
docker-kind-image = imaj
docker-kind-container = konteyner
docker-kind-network = ağ
docker-kind-volume = birim
docker-outcome-removed = kaldırıldı
docker-outcome-gone = zaten yok
docker-outcome-protected = korumalı
docker-outcome-in-use = kullanımda
docker-outcome-refused = reddedildi
docker-outcome-failed = başarısız
protection-in-use = kullanımda
protection-builtin = yerleşik
protection-label = etiket
protection-pinned = imaj deseni
protection-compose-project = Compose projesi
protection-coolify = Coolify
protection-recent = yeni
protection-rollback = geri dönüş için tutuluyor
advice-coolify-manages-cleanup = Coolify Docker'ı kendisi temizler; ona bırakın ve Slimmy'yi derleme önbelleği için kullanın.
advice-log-rotation = Bu günlük sürücüsünde max-size ayarlanmadıkça konteyner günlükleri sınırsız büyür.
advice-build-cache-over-budget = Derleme önbelleği bütçesini aşmış.
advice-build-cache-large = Derleme önbelleği büyük; bir bütçe belirleyin.
advice-builder-without-gc = Bu builder'ın otomatik temizliği yok.
advice-large-image = Büyük imaj; daha küçük bir temel imaj ya da çok aşamalı derleme yardımcı olur.
advice-stopped-containers = Durmuş konteynerler veri tutuyor.
advice-unused-volumes-review = Kullanılmayan birimler veri tutuyor; “slimmy docker volumes” ile kendiniz gözden geçirin.
advice-native-compression-possible = Docker'ın depolaması sıkıştırma yapabilen bir dosya sisteminde.
advice-remote-context = Bu bağlam başka bir makine: diski bu disk değil.

## Geçmiş, yapılandırma, tanılama

history-title = Geçmiş
history-empty = Henüz hiçbir şey yapılmadı.
history-clear-confirm = Kazanç sayaçları dahil tüm geçmiş unutulsun mu?
history-cleared = { $count } kayıt kaldırıldı.
rules-builtin = yerleşik
rules-user = sizin
doctor-config = Yapılandırma
doctor-rules = Algılama kuralları
doctor-fuse = FUSE
doctor-mount-helper = Bağlama yardımcısı
doctor-fusermount = fusermount
doctor-state = Durum veritabanı
doctor-volume = Birim
doctor-disk = Disk
doctor-managed = Yönetilen dizinler
doctor-service = Hizmet
doctor-daemon = Daemon
doctor-docker = Docker
doctor-fuse-missing = kullanılamıyor: sıkıştırılmış depolar burada sunulamaz
doctor-helper-missing = slimmy-fs programı slimmy'nin yanında da PATH içinde de bulunamadı
doctor-fusermount-missing = bulunamadı; fuse3 paketini kurun
doctor-daemon-running = çalışıyor
doctor-healthy = Her şey sağlıklı görünüyor.
doctor-problems = Sorunlar bulundu; ✗ ile işaretli satırlara bakın.

## Benchmark, kaldırma, kılavuz

benchmark-missing = slimmy-bench aracı kurulu değil; kaynak deposuyla birlikte gelir (cargo build -p slimmy-benchmarks)
uninstall-managed = Slimmy hâlâ { $count } dizini yönetiyor:
uninstall-choose = onları yeniden sıradan dizinlere çevirmek için --restore-all, oldukları gibi bırakmak için --leave-managed seçin
uninstall-confirm = Slimmy'nin hizmeti kaldırılsın ve daemon'ı durdurulsun mu?
uninstall-history-exported = Geçmiş { $path } dosyasına kaydedildi.
uninstall-restored = { $path } geri yüklendi.
uninstall-stopped = Her şey erişilebilir kalsın diye kaldırma burada durdu. Yer açın ya da bu dizinleri kullanan programları kapatın, sonra yeniden deneyin.
uninstall-done = Hizmet kaldırıldı ve daemon durduruldu.
uninstall-left-managed = { $count } dizin hâlâ yönetiliyor.
uninstall-recovery = Bir sonraki yeniden başlatmaya kadar kullanılabilir kalırlar. Sonrasında “slimmy repair” ya da bağımsız “slimmy-rescue” aracı onları okur; ikisinden birini saklayın.
uninstall-data-kept = Slimmy'nin verileri { $path } içinde tutulur; sizin yerinize asla silinmez.
uninstall-packages = Programların kendisini, onları kurduğunuz araçla kaldırın.
man-written = { $count } sayfa { $path } içine yazıldı.

## Hatalar

error-io = Bir dosya işlemi başarısız oldu.
error-permission-denied = İzin verilmedi.
error-not-found = Bulunamadı.
error-no-space = Yeterli boş alan yok.
error-config = Yapılandırma geçerli değil.
error-invalid = Bu, istendiği şekilde yapılamaz.
error-unsupported = Burada desteklenmiyor.
error-busy = Bir şey kullanımda.
error-integrity = Bir bütünlük denetimi başarısız oldu.
error-cancelled = İptal edildi.
error-refused = Bir güvenlik kuralı tarafından reddedildi.
error-protocol = Daemon ile bu program birbirini anlamıyor.
error-docker = Docker bir sorun bildirdi.
error-db = Durum veritabanı bir sorun bildirdi.
error-daemon-unavailable = Daemon çalışmıyor.
error-network = Bir ağ isteği başarısız oldu.
hint-busy = Onu kullanan programları kapatın ya da süren işlemin bitmesini bekleyin, sonra yeniden deneyin.
hint-daemon-unavailable = “slimmy daemon start” ile başlatın.
hint-no-space = Hiçbir şey değiştirilmedi. Yer açın ve yeniden deneyin.
hint-protocol = İkisi de aynı sürümde olsun diye daemon'ı yeniden başlatın.
hint-integrity = Bu denetim hiçbir şeyi değiştirmedi. Etkilenen dosyaları kaynağından geri yükleyin.

## Komut açıklamaları

help-scan = Hiçbir şeyi değiştirmeden neyin yer kapladığını bul ve ne kadar kazanılabileceğini tahmin et
help-status = Slimmy'nin neyi yönettiğini, ne kadar kazandırdığını ve daemon'ın ne yaptığını göster
help-optimize = Tara, planı göster ve onaydan sonra uygula
help-plan = Son taramanın planını oluştur ve “slimmy apply” için kaydet
help-apply = “slimmy plan” ile kaydedilen planı uygula
help-projects = Projeler ve dizinler: listele, onayla, hariç tut, geri yükle
help-projects-list = Son taramanın projeleri ve Slimmy'nin yönettiği dizinler
help-projects-add = Bir klasörü otomatik iyileştirme için onayla
help-projects-exclude = Bir klasörün altındaki hiçbir şeye asla dokunma
help-projects-restore = Yönetilen dizinleri yeniden sıradan dizinlere çevir
help-compression = Saydam sıkıştırma
help-compression-status = Geçerli durumu ve ölçülen kazancı göster
help-dedup = Tekilleştirme
help-dedup-status = Geçerli durumu ve ölçülen kazancı göster
help-daemon = Arka plan hizmeti
help-daemon-start = Arka plan hizmetini başlat
help-daemon-stop = Durdur; yönetilen dizinler kullanılabilir kalır
help-daemon-status = Ne yaptığını göster
help-daemon-install = Bundan böyle oturumunuzla birlikte başlat
help-daemon-uninstall = Artık oturumunuzla birlikte başlatma
help-pause = Otomatik çalışmayı beklet
help-resume = Otomatik çalışmanın sürmesine izin ver
help-docker = Docker ve BuildKit: çözümleme ve seçici temizlik
help-docker-scan = İmajları, konteynerleri, birimleri, ağları ve derleme önbelleğini, her birini neyin koruduğuyla birlikte listele
help-docker-status = Docker'ın disk kullanımını ve önerileri özetle
help-docker-cleanup = Kullanılmayan imajları ve istenirse durmuş konteynerleri ve kullanılmayan ağları kaldır
help-docker-protect = Temizliğin asla kaldırmadığı şeyleri göster ya da değiştir
help-docker-cache = Derleme önbelleği: kullanım, temizleme ve BuildKit'in kendi otomatik temizliği
help-docker-cache-status = Derleme önbelleğini ve builder'ları göster
help-docker-cache-prune = BuildKit'ten önbelleğini şimdi temizlemesini iste
help-docker-cache-gc = Docker'ın daemon.json dosyasında BuildKit'in otomatik temizliğini aç
help-docker-volumes = Birimleri listele; yalnızca açıkça adı verilenleri kaldır
help-history = Neler yapıldığını, ölçülen boyutlarla göster
help-config = Yapılandırmayı oku ya da değiştir
help-config-show = Tüm yapılandırmayı yazdır
help-config-get = Tek bir değeri yazdır
help-config-set = Tek bir değeri değiştir; sonuç kaydedilmeden önce doğrulanır
help-config-path = Yapılandırma dosyasının yerini yazdır
help-config-rules = Yerleşik ve size ait algılama kurallarını listele
help-doctor = Bu makinenin ve bu kurulumun sağlıklı olduğunu denetle
help-verify = Depolanan her bloğu yeniden oku ve denetle
help-compact = Yönetilen dizinlerin artık kullanmadığı verilerin alanını geri ver
help-update = Slimmy'nin yeni bir sürümünü ara ve yükle
help-repair = Yarıda kalan işlemleri bitir ya da geri al ve yönetilen dizinleri geri getir
help-tune = Baştan yer kaplanmasını önleyen araç ayarları
help-tune-list = Bu makinedeki araçlar için önerilen ayarlar ve durumları
help-tune-apply = Birini aracın yapılandırma dosyasına uygula, önceki değeri hatırla
help-tune-undo = Slimmy değiştirmeden önceki değeri geri koy
help-disk = Disklerin aşınması ve her gün onlara yazılanlar
help-disk-trim = Boşaltılan alanı disklere şimdi bildir; sistem yöneticiyi sorar
tune-title = Araç ayarları
disk-none = Burada hiçbir yerel disk incelenemiyor. Bu yalnızca Linux’ta çalışır.
disk-volumes = Birimler: { $paths }
disk-trim-supported = TRIM: destekleniyor
disk-trim-blocked = TRIM: disk destekliyor, ancak üstündeki bir katman (çoğunlukla şifreleme) iletmiyor
disk-trim-unsupported = TRIM: desteklenmiyor
disk-wear = Aşınma: öngörülen dayanıklılığın { $percent } kadarı kullanıldı
disk-wear-unknown = Aşınma: bilinmiyor. Disk bildirmiyor veya UDisks eksik (NVMe diskler için sürüm 2.10 veya üstü).
disk-lifetime-written = Ömrü boyunca yazılan: { $size }
disk-written-per-day = Her gün yazılan: ortalama { $size }
disk-written-unknown = Her gün yazılan: henüz bilinmiyor. Slimmy hizmeti bunu tam günler üzerinden sayar.
disk-slimmy-per-day = Slimmy’nin sunduğu klasörler tüm disklerde toplam günde yaklaşık { $size } yazıyor.
disk-alert-worn = Bu disk öngörülen dayanıklılığının { $percent } kadarını kullandı. Önemli verileri yedekleyin ve değiştirmeyi planlayın.
disk-alert-wearing-fast = Bu disk hızla aşınıyor. Şimdiye kadarki hızla öngörülen dayanıklılığın sonuna kalan ay: yaklaşık { $months }. Bu bir tahmindir.
disk-alert-unusual-writes = Her zamankinden çok daha fazla yazılıyor: son 3 günde günde yaklaşık { $size }, öncesinde { $usual }.
disk-schedule-on = Sistem TRIM’i kendisi, genellikle haftada bir çalıştırır.
disk-schedule-off = Sistem TRIM’i kendisi çalıştırmıyor.
disk-schedule-last = Son TRIM: { $when }
disk-trim-password = TRIM’i sistemin kendisi çalıştırır ve yönetici parolasını isteyebilir. Slimmy parolayı asla görmez.
disk-trim-done = TRIM tamamlandı. Disklere boş olarak bildirilen alan: { $size }.
disk-trim-hint = { $size } boşaltıldı. SSD’ye sistemin sonraki TRIM’ini beklemeden şimdi bildirmek için: slimmy disk trim
tune-empty = Bu makinedeki araçlar için önerilen ayar yok.
tune-applied = { $id }: { $file } içine uygulandı. “slimmy tune undo { $id }” önceki değeri geri koyar.
tune-undone = { $id }: { $file } eskisi gibi.
tune-column-id = Ayar
tune-column-setting = Etkisi
tune-column-state = Durum
tune-state-available = uygulanmadı
tune-state-applied = Slimmy uyguladı
tune-state-already = zaten sizin ayarınız
tune-note = Her ayar aracın dosyasında tek bir anahtarı değiştirir; dosyanın geri kalanı korunur.
tuning-rust-dev-line-tables-only = Daha küçük Rust hata ayıklama derlemeleri
tuning-rust-dev-line-tables-only-detail = Hata ayıklama derlemeleri geri izlemeler için satır numaralarını tutar, diğer hata ayıklama bilgilerini dışarıda bırakır; derleme çıktısı küçülür. Hata ayıklayıcılar daha az değişken gösterir. Her projeye, kendi Cargo.toml dosyasından önce uygulanır.
tuning-javascript-yarn-global-cache = Tüm projeler için tek Yarn önbelleği
tuning-javascript-yarn-global-cache-detail = Yarn 2 ve 3 her paketi her projenin .yarn/cache klasörüne kopyalar; bu ayar tek bir önbelleği paylaştırır. Yarn 4 bunu zaten yapar. Bir projenin kendi .yarnrc.yml dosyası yine onun için karar verir.
help-benchmark = Yinelenebilir benchmark'ları çalıştır (slimmy-bench aracı gerekir)
help-uninstall = Hiçbir veriye erişimi yitirmeden Slimmy'nin kaldırılmasını hazırla
help-completions = Kabuk tamamlama betiği yazdır
help-man = Kılavuz sayfalarını yaz

## Kurtarma aracı (slimmy-rescue)

rescue-about = Bir Slimmy deposundaki dosyaları Slimmy, hizmeti veya veritabanı olmadan çıkarın
rescue-help-find = Bu kullanıcının depolarını listele
rescue-help-info = Bir depoyu tanımla ve yapısının okunabildiğini denetle
rescue-help-list = Bir deponun dosyalarını listele
rescue-help-verify = Hiçbir şey yazmadan her bloğu oku ve sağlama toplamıyla karşılaştır
rescue-help-extract = Bir deponun dosyalarını yeni ve boş bir klasöre kopyala
rescue-none = Hiç Slimmy deposu bulunamadı. Bakılan yerler:
rescue-unknown-origin = kaynağı bilinmiyor
rescue-shared = paylaşılan depo, { $count } klasör
rescue-state-ready = okunabilir
rescue-state-interrupted = işlem yarıda kaldı
rescue-state-in-use = kullanımda
rescue-in-use = Bu depo başka bir program tarafından açık; büyük olasılıkla dizinini sunmak için.
rescue-in-use-hint = Şimdi okumak son kaydedilmiş durumunu verir. Önce dizini ayırın ya da --allow-in-use ekleyin.
rescue-label-store = Depo
rescue-label-origin = Ait olduğu yer
rescue-label-created = Oluşturulma
rescue-format = Biçim: { $name } sürüm { $version }, { $size } boyutunda bloklar
rescue-log = Üst veri günlüğü kayıtları: { $records } (günlük dosyaları: { $files })
rescue-log-damaged = Üst veri günlüğü { $file } numaralı dosyada, { $offset }. baytta hasarlı. Dosyalar o noktadan hemen önceki hâlleriyle gösteriliyor.
rescue-segments = Depolanan bloklar: { $blocks } (segment dosyaları: { $segments }, diskte { $size })
rescue-torn = Segmentlerin sonundaki okunamayan baytlar yok sayıldı (yarıda kalan yazma ya da hasar): { $size }
rescue-segment-error = { $id } numaralı segment okunamadı: { $error }
rescue-contents = İçerik: { $files }, { $dirs }, bağlantılar: { $links }, { $size }
rescue-missing = Hiçbir segmentte bulunmayan bloklar: { $count }. Etkilenen dosyalarda bu kısımlar sıfır olacak.
rescue-interrupted = Bu depo üzerindeki bir işlem yarıda kaldı ({ $operation }). Slimmy hâlâ kuruluysa "slimmy repair" işlemi tamamlar ya da geri alır.
rescue-no-space = Çıkarma için { $needed } gerekiyor, ancak { $path } konumunda yalnızca { $free } boş.
rescue-extracting = { $path } konumuna çıkarılıyor
rescue-extracted = Çıkarıldı: { $files }, { $dirs }, bağlantılar: { $links }, { $size }, süre { $time }.
rescue-damaged = İçeriği okunamayan yerleri sıfırla doldurulmuş hasarlı dosyalar: { $count }
rescue-bad-blocks = okunamayan bloklar: { $count }
rescue-warnings = Birebir yeniden oluşturulamayanlar: { $count }
rescue-store-untouched = Depo yalnızca okundu; içinde hiçbir şey değişmedi.
rescue-move-hint = Sonucu denetleyin, ardından yeri orasıysa { $path } konumuna taşıyın.
rescue-move-member-hint = { $folder } konumunu denetleyin, ardından yeri orasıysa { $path } konumuna taşıyın.
rescue-verify-ok = { $files } içindeki her blok okundu ve sağlama toplamıyla eşleşti ({ $size }).

## Desktop application (slimmy-desktop)

desk-on = Açık
desk-off = Kapalı
desk-loading = Yükleniyor…
desk-loading-detail = Bu bilgisayardaki Slimmy durumu okunuyor.
desk-load-failed = Slimmy durumu okunamadı
desk-starting = Başlatılıyor…
desk-saved = Kaydedildi.
desk-done = Tamam.
desk-dismiss = Kapat
desk-close = Kapat
desk-collapse = Daralt
desk-expand = Genişlet
desk-notifications = Bildirimler
desk-action-failed = Bu işe yaramadı
desk-open-activity = Etkinliği aç
desk-waiting-daemon = Otomatik denetim biter bitmez başlar.
desk-cancel = İptal
desk-continue = Devam et
desk-pause = Duraklat
desk-resume = Sürdür
desk-retry = Yeniden dene
desk-refresh = Yenile
desk-enable = Etkinleştir
desk-remove = Kaldır
desk-remove-item = { $item } öğesini kaldır
desk-add = Ekle
desk-add-to = { $list } listesine ekle
desk-browse = Klasör seç…
desk-back = Geri
desk-next = İleri
desk-skip = Kurulumu atla
desk-finish = Bitir
desk-get-started = Başla
desk-none = Yok
desk-auto = Otomatik
desk-never = Asla
desk-unlimited = Sınırsız
desk-available = kullanılabilir
desk-unavailable = kullanılamaz
desk-idle = boşta
desk-estimate = tahmin
desk-list-empty = Henüz bir şey yok.
desk-search = Projelerde ara
desk-search-placeholder = Ad veya yol
desk-path = Klasör
desk-path-placeholder = ~/Projeler
desk-pattern = Desen
desk-pattern-placeholder = **/vendor/**
desk-docker-protect-input = Etiket, imaj veya Compose projesi
desk-docker-protect-placeholder = com.example.keep veya postgres:*
desk-filter = Filtre
desk-sort = Sırala
desk-reveal = Dosya yöneticisinde göster
desk-see-all = Tümünü gör
desk-version = Sürüm

desk-nav = Bölümler
desk-nav-dashboard = Genel bakış
desk-nav-projects = Projeler
desk-nav-docker = Docker
desk-nav-storage = Depolama
desk-nav-activity = Etkinlik
desk-nav-settings = Ayarlar

desk-daemon = Arka plan hizmeti
desk-daemon-active = Etkin
desk-daemon-working = Çalışıyor
desk-daemon-paused = Duraklatıldı
desk-daemon-holding = Bekliyor
desk-daemon-manual = Otomasyon kapalı
desk-daemon-off = Çalışmıyor
desk-daemon-off-detail = Arka plan hizmeti çalışmıyor: hiçbir şey otomatik olarak yapılmıyor.
desk-daemon-start = Başlat
desk-daemon-job = { $job }, { $time } başladı, başlatan: { $origin }
desk-origin-schedule = zamanlama
desk-origin-cli = komut satırı
desk-origin-desktop = bu uygulama
desk-until = { $time } saatine kadar
desk-until-resumed = siz sürdürene kadar
desk-next-cycle = sonraki kontrol { $time }
desk-pause-hour = Bir saat duraklat
desk-pause-hour-detail = Bir saat otomatik iş yok; sonra kendiliğinden devam eder.
desk-pause-forever-detail = Siz sürdürene kadar otomatik iş yok.
desk-paused-for = { $minutes ->
    [one] Otomatik iş { $minutes } dakika duraklatıldı.
   *[other] Otomatik iş { $minutes } dakika duraklatıldı.
}
desk-service = Oturumla başlat
desk-service-running = Oturumunuz tarafından başlatıldı
desk-service-installed = Oturumunuzla başlar
desk-service-not-installed = Oturumunuzla başlamaz
desk-service-unavailable = Burada hizmet yöneticisi yok
desk-service-install = Oturumumla başlat
desk-service-uninstall = Oturumumla artık başlatma

desk-job-scan = Taranıyor
desk-job-plan = Plan hazırlanıyor
desk-job-optimize = İyileştiriliyor
desk-job-fix-access = Klasörler size geri veriliyor
desk-job-restore = Geri yükleniyor
desk-job-repair = Onarılıyor
desk-job-verify = Doğrulanıyor
desk-job-compact = Alan geri veriliyor
desk-job-compact-failed = Alan geri verilemedi
desk-job-trim = TRIM çalışıyor
desk-job-docker = Docker analiz ediliyor
desk-job-docker-cleanup = Docker temizleniyor
desk-job-docker-cache-prune = Derleme önbelleği küçültülüyor
desk-job-scan-failed = Tarama başarısız oldu
desk-job-plan-failed = Plan hazırlanamadı
desk-job-optimize-failed = İyileştirme başarısız oldu
desk-job-fix-access-failed = Klasörler geri verilemedi
desk-job-restore-failed = Geri yükleme başarısız oldu
desk-job-repair-failed = Onarım başarısız oldu
desk-job-verify-failed = Doğrulama başarısız oldu
desk-job-trim-failed = TRIM çalıştırılmadı
desk-job-docker-failed = Docker analiz edilemedi
desk-job-docker-cleanup-failed = Docker temizliği başarısız oldu
desk-job-docker-cache-prune-failed = Derleme önbelleği küçültülemedi
desk-job-paused = Güvenli bir noktada duraklatıldı
desk-cancelling = Sonraki güvenli noktada duruluyor…
desk-files-scanned = { $count ->
    [one] { $count } dosya incelendi
   *[other] { $count } dosya incelendi
}
desk-files-processed = { $count ->
    [one] { $count } dosya işlendi
   *[other] { $count } dosya işlendi
}
desk-rate = { $size }/sn
desk-saved-so-far = Şimdiye kadar { $size } kazanıldı
desk-errors = { $count ->
    [one] { $count } hata
   *[other] { $count } hata
}

desk-scan-done = Tarama tamamlandı
desk-scan-partial = Tarama erken durduruldu: kısmi veri
desk-scan-done-detail = { $projects ->
    [one] { $projects } proje, { $size } bağımlılık, derleme ve önbellek, { $time } içinde.
   *[other] { $projects } proje, { $size } bağımlılık, derleme ve önbellek, { $time } içinde.
}
desk-optimize-done = İyileştirme tamamlandı
desk-optimize-partial = İyileştirme hatalarla bitti
desk-optimize-done-detail = { $failed ->
    [0] { $saved } kazanıldı ve { $freed } boşaltıldı, diskte ölçüldü, { $time } içinde.
    [one] { $saved } kazanıldı ve { $freed } boşaltıldı, diskte ölçüldü, { $time } içinde. { $failed } işlem başarısız oldu; hiçbir şey kaybolmadı.
   *[other] { $saved } kazanıldı ve { $freed } boşaltıldı, diskte ölçüldü, { $time } içinde. { $failed } işlem başarısız oldu; hiçbir şey kaybolmadı.
}
desk-optimize-saved-detail = { $failed ->
    [0] { $saved } kazanıldı, diskte ölçüldü, { $time } içinde.
    [one] { $saved } kazanıldı, diskte ölçüldü, { $time } içinde. { $failed } işlem başarısız oldu; hiçbir şey kaybolmadı.
   *[other] { $saved } kazanıldı, diskte ölçüldü, { $time } içinde. { $failed } işlem başarısız oldu; hiçbir şey kaybolmadı.
}
desk-restore-done = { $count ->
    [one] { $count } klasör geri yüklendi
   *[other] { $count } klasör geri yüklendi
}
desk-repair-done = { $count ->
    [one] { $count } klasör kontrol edildi ve sunuluyor
   *[other] { $count } klasör kontrol edildi ve sunuluyor
}
desk-verify-ok = { $count ->
    [one] { $count } klasör doğrulandı: her blok eşleşiyor
   *[other] { $count } klasör doğrulandı: her blok eşleşiyor
}
desk-verify-damaged = Hasar bulundu
desk-cancelled = Durduruldu
desk-cancelled-detail = Güvenli bir noktada durduruldu. Her şey, devam eden adımdan önceki gibi.
desk-docker-cleaned = { $count ->
    [one] { $count } Docker kaynağı kaldırıldı, { $size } boşaltıldı (ölçüldü)
   *[other] { $count } Docker kaynağı kaldırıldı, { $size } boşaltıldı (ölçüldü)
}
desk-docker-refused = { $count ->
    [one] { $count } öğe tutuldu: Docker reddetti veya kullanıma girdi.
   *[other] { $count } öğe tutuldu: Docker reddetti veya kullanıma girdiler.
}
desk-docker-cache-pruned = Derleme önbelleği küçültüldü: { $size } boşaltıldı (ölçüldü)
desk-notice-scanned = Tarama tamamlandı: hiçbir şey silmeden yaklaşık { $size } kazanılabilir.
desk-notice-update = Slimmy { $version } mevcut.

desk-scan = Tara
desk-scan-detail = Klasörlerinize yeniden bakın. Yalnızca okur; hiçbir şeyi değiştirmez.
desk-scan-my-computer = Bilgisayarımı tara
desk-review-title = Planı incele
desk-tune-title = İsrafı kaynağında önleyin
desk-tune-detail = Araçlarınızın baştan yer kaplanmasını önleyen ayarları. Her biri aracın dosyasında tek bir satırı değiştirir ve geri alınabilir.
desk-tune-apply = Uygula
desk-tune-undo = Geri al
desk-tune-applied = Ayar uygulandı.
desk-tune-undone = Ayar eski haline getirildi.
desk-tune-is-applied = Slimmy tarafından uygulandı.
desk-review-detail = Henüz hiçbir şey değişmedi. Slimmy'nin neler yapabileceğini seçin, listeyi kontrol edin, sonra iyileştirin.
desk-review-and-optimize = İncele ve optimize et
desk-ready-title =
    { $count ->
    [one] { $count } klasörde ≈ { $size } kazanılabilir
    *[other] { $count } klasörde ≈ { $size } kazanılabilir
    }
desk-review-step-allow = Slimmy'nin yapabilecekleri
desk-review-step-allow-detail = Son adımdan önce hiçbir şey değişmez.
desk-review-step-folders = Klasörler
desk-review-step-folders-detail = Sıkıştırılsa da paylaşılsa da her dosya yerinde kalır ve her biri geri alınabilir.
desk-review-step-deletions = Silmeler
desk-review-step-deletions-detail = Yalnızca işaretledikleriniz silinir. Yeniden oluşturulabilir, geri alınamaz.
desk-review-step-confirm = Onayla
desk-review-step-confirm-detail = Klasörlerin nasıl taşınacağı ve her diskin ne kazanacağı.
desk-plan-preparing = Plan son taramadan hazırlanıyor.
desk-last-scan = Son tarama { $time }
desk-no-scan-yet = Henüz tarama yok
desk-first-scan = Nelerin kazanılabileceğini görün
desk-first-scan-detail = Tarama yalnızca okur: bağımlılıkları, derlemeleri ve önbellekleri ölçer ve sıkıştırma ile paylaşımın ne kadar kazandıracağını tahmin eder.
desk-rule-warnings = { $count ->
    [0] Tüm kurallar yüklendi
    [one] { $count } kural dosyası okunamadı; «slimmy config rules» komutuna bakın.
   *[other] { $count } kural dosyası okunamadı; «slimmy config rules» komutuna bakın.
}

desk-stat-storage = Depolama
desk-stat-free = { $size } boş
desk-stat-managed = Slimmy tarafından yönetilen
desk-stat-managed-detail = { $count ->
    [one] { $size } içeren { $count } klasör
   *[other] { $size } içeren { $count } klasör
}
desk-stat-saved = Zaman içinde toplam
desk-stat-gain = Şu anki kazanç
desk-stat-loss = Şu anki kayıp
desk-stat-gain-detail = { $size } kadarı geri verilebilir
desk-stat-saved-detail = sıkıştırma { $compression }, paylaşım { $dedup }, ölçüldü
desk-stat-freed = Silinerek boşaltılan
desk-stat-freed-detail = silmeyi seçtiğiniz yeniden üretilebilir içerik
desk-stat-remaining = Hâlâ kazanılabilir
desk-stat-remaining-detail = son taramadan tahmin edildi
desk-stat-sizes = Diskteki boyut
desk-stat-sizes-detail = { $logical } içerik
desk-stat-projects = Projeler
desk-stat-projects-detail = { $count } iyileştirildi

desk-chart-title = Zaman içinde alan
desk-chart-label = Zaman içinde kazanılan ve boşaltılan alan, ölçüldü: toplam { $size }
desk-chart-empty = Eğri ilk iyileştirmelerden sonra görünür.
desk-ecosystems-title = Ekosisteme göre
desk-ecosystems-legend = Diskte · kazanılabilir (tahmin)
desk-ecosystems-empty = Alanın nereye gittiğini görmek için bir tarama yapın.
desk-health-title = Depolama durumu
desk-health-nothing = Henüz yönetilen bir şey yok
desk-health-ok = { $count ->
    [one] { $count } klasör normal sunuluyor
   *[other] { $count } klasör normal sunuluyor
}
desk-health-problems = { $count ->
    [one] { $count } klasör ilgi gerektiriyor
   *[other] { $count } klasör ilgi gerektiriyor
}
desk-native-compression = Dosya sistemi sıkıştırması
desk-repair = Onar
desk-repair-detail = Yarıda kalan işlemleri tamamlar veya geri alır ve her yönetilen klasörü yeniden sunar.
desk-recent-title = Son etkinlik

desk-allow-compression = Sıkıştır
desk-allow-compression-detail = Dosyalar yerinde kalır ve aynı şekilde okunur; daha az yer kaplar. Geri alınabilir.
desk-allow-dedup = Aynı dosyaları paylaştır
desk-allow-dedup-detail = Aynı dosyalar alanı paylaşır ve bağımsız kalır. Geri alınabilir.
desk-allow-cleanup = Yeniden üretilebilir içeriği sil
desk-allow-cleanup-detail = Yalnızca araçlarınızın yeniden oluşturduğu içerik (bağımlılıklar, derlemeler). Geri alınamaz; tek tek seçilir.
desk-category-compression = { $count ->
    [one] Sıkıştırma · { $count } klasör
   *[other] Sıkıştırma · { $count } klasör
}
desk-category-dedup = { $count ->
    [one] Paylaşım · { $count } grup
   *[other] Paylaşım · { $count } grup
}
desk-category-cleanup = { $count ->
    [one] Silme · { $count } klasör
   *[other] Silme · { $count } klasör
}
desk-category-docker = { $count ->
    [one] Docker · { $count } işlem
   *[other] Docker · { $count } işlem
}
desk-category-not-allowed = Yukarıda izin verilmedi: dokunulmadan kalırlar.
desk-allow-docker = Kullanılmayan Docker verilerini kaldır
desk-allow-docker-detail = Hiçbir şeyin kullanmadığı imajlar, durmuş kapsayıcılar ve derleme önbelleği. Birimlere asla dokunulmaz. Tek tek seçilir.
desk-category-access = { $count ->
    [one] Erişim · { $count } klasör
   *[other] Erişim · { $count } klasör
}
desk-cleanup-summary = { $count ->
    [one] { $count } klasör ({ $size }) silinecek.
   *[other] { $count } klasör ({ $size }) silinecek.
}
desk-nothing-selected = Hiçbir şey seçili değil: yapılacakları aşağıdaki planda işaretleyin.
desk-undo = Geri alınabilir: { $value }
desk-irreversible = Geri alınamaz
desk-no-plan = Henüz plan yok
desk-no-plan-detail = Bir tarama yapın veya sonuncusundan bir önizleme hazırlayın.
desk-plan-empty-detail = Bulunan her şey zaten iyileştirilmiş, kullanımda, korumalı veya uğraşmaya değmeyecek kadar küçük.
desk-plan-total = { $count ->
    [one] { $count } işlem, yaklaşık { $size }
   *[other] { $count } işlem, yaklaşık { $size }
}
desk-optimize-now = Şimdi iyileştir
desk-optimize-amount = İyileştir ≈ { $size }
desk-optimize-project = Şimdi iyileştir
desk-optimize-project-detail = Bu projede hiçbir şey silmeden yer kazandıranları seçer; onayı panoda verirsiniz. Otomatik denetim bunu proje sakinleşince yapardı.
desk-fix-access-hint = Bu klasörün bir kısmı başka bir kullanıcıya, genellikle bir Docker kapsayıcısı oluşturduğu için root'a ait. Bunu önlemek için kapsayıcıyı kendi kullanıcınızla çalıştırın (Compose'da user: "$UID:$GID").
desk-fix-access-detail = Sizi bu klasörün yeniden sahibi yapar. Sistem yönetici parolasını sorar; Slimmy onu asla görmez.
desk-fix-all = Tümünü geri ver ({ $count })
desk-fix-all-detail = Taşınamayan tüm klasörleri tek seferde size geri verir. Sistem yönetici parolasını en fazla bir kez ve yalnızca bir kısmı başka bir kullanıcıya aitse sorar.
desk-fixed =
    { $count ->
    [one] { $count } klasör yeniden sizin
    *[other] { $count } klasör yeniden sizin
    }
desk-fixed-password =
    { $count ->
    [one] { $count } tanesi yönetici parolası gerektirdi; diğerlerinin yalnızca yeniden açılması gerekiyordu.
    *[other] { $count } tanesi yönetici parolası gerektirdi; diğerlerinin yalnızca yeniden açılması gerekiyordu.
    }
desk-optimize-them = Şimdi optimize et

desk-projects-empty = Henüz proje yok
desk-projects-subtitle = { $count ->
    [one] { $time } taramasında { $count } proje bulundu
   *[other] { $time } taramasında { $count } proje bulundu
}
desk-filter-all = Tümü
desk-filter-optimized = İyileştirilmiş
desk-filter-savable = Kazanılabilir
desk-filter-protected = Korumalı
desk-sort-size = Boyut
desk-sort-savings = Kazanç
desk-sort-name = Ad
desk-sort-activity = Etkinlik
desk-state-protected = korumalı
desk-state-optimized = iyileştirilmiş
desk-state-approved = henüz iyileştirilmedi
desk-no-match = Eşleşen proje yok
desk-no-match-detail = Aramayı veya filtreyi değiştirin.
desk-logical = { $size } içerik
desk-before-after = Önce → sonra
desk-saved-measured = { $size } kazanıldı, ölçüldü
desk-directories = Klasörler
desk-approve = Otomasyon için onayla
desk-unapprove = Otomasyondan çıkar
desk-approve-detail = Arka plan hizmeti burada dosyaları sıkıştırıp paylaştırabilir, asla silemez.
desk-protect = Asla dokunma
desk-unprotect = Yeniden izin ver
desk-protect-detail = Slimmy bu klasörde hiçbir şeyi asla değiştirmez.
desk-restore-confirm-title = { $path } geri yüklensin mi?
desk-restore-confirm-body = Tamamen aynı dosyalarla yeniden normal bir klasör olur. Taşıma sırasında kısa süre kullanılamaz ve diskte kendi boyutu kadar boş alan gerektirir.
desk-tech-target = Kural { $rule } · { $ecosystem } · yeniden üretilebilir: { $regenerable } · içerik { $logical } · paylaşılan { $shared } · { $files } dosya · kanıt { $evidence }
desk-tech-project = Git: { $git } · worktree: { $worktree } · monorepo: { $monorepo } · manifestler: { $manifests }
desk-tech-managed = { $location } içinde depolanıyor · { $codec } seviye { $level } · { $files } dosya · { $created } tarihinden beri

desk-docker-off = Docker desteği kapalı
desk-docker-subtitle = İmajlar, konteynerler, birimler ve derleme önbelleği; temizliğe kadar salt okunur.
desk-docker-analyze = Docker'ı analiz et
desk-docker-analyze-title = Docker'ın kullandığı alanı analiz et
desk-docker-analyze-detail = Slimmy, Docker'ın neleri tuttuğunu ve onları neyin kullandığını okur. Onayınız olmadan hiçbir şey kaldırılmaz, birimler ise asla.
desk-docker-failed = Docker okunamadı
desk-docker-header = Docker { $version } · bağlam { $context } · okundu { $time }
desk-docker-tab-overview = Genel bakış
desk-docker-tab-images = İmajlar
desk-docker-tab-containers = Konteynerler
desk-docker-tab-volumes = Birimler
desk-docker-tab-build-cache = Derleme önbelleği
desk-docker-tab-builders = Builder'lar
desk-docker-tab-policies = Saklama
desk-docker-tab-protected = Korumalı
desk-docker-tab-cleanup = Temizlik önizlemesi
desk-docker-images-detail = { $count } imaj, { $unused } yalnızca kullanılmayanlarda
desk-docker-containers-detail = { $count } konteyner, { $stopped } durdurulmuş
desk-docker-volumes-detail = { $count } birim, { $unused } kullanılmıyor
desk-docker-cache-detail = { $size } kullanımda
desk-docker-engine = Motor
desk-docker-kind = Tür
desk-docker-desktop = Docker Desktop
desk-docker-rootless = Root'suz Docker
desk-docker-engine-kind = Docker Engine
desk-storage-driver = Depolama sürücüsü
desk-root-dir = Veri klasörü
desk-log-driver = Günlük sürücüsü
desk-endpoint = Uç nokta
desk-exclusive = Yalnızca kendine ait
desk-writable = Yazılan
desk-compose = Compose projesi
desk-current = Geçerli
desk-configured = yapılandırıldı
desk-not-configured = yok
desk-buildx-missing = Docker Buildx kurulu değil: builder'lar listelenemiyor.
desk-docker-cache-prune = Derleme önbelleğini küçült
desk-docker-clean = Temizle
desk-docker-opt-images = Kullanılmayan imajlar
desk-docker-opt-containers = Durdurulmuş konteynerler
desk-docker-opt-networks = Kullanılmayan ağlar
desk-docker-opt-build-cache = Bütçeyi aşan veya sınırdan eski derleme önbelleği
desk-cfg-docker-image-min-age-hours = Şundan yeni imajları tut
desk-cfg-docker-keep-versions-per-repository = Depo başına tutulan sürüm
desk-cfg-docker-build-cache-budget-bytes = Derleme önbelleği bütçesi
desk-cfg-docker-build-cache-min-age-hours = Şundan yeni derleme önbelleğini tut
desk-cfg-docker-prune-stopped-containers = Durdurulmuş konteynerleri kaldır
desk-cfg-docker-prune-unused-networks = Kullanılmayan ağları kaldır

desk-storage-subtitle = Diskler, dosya sistemlerinin yapabildikleri ve Slimmy'nin yönettiği her klasör.
desk-volume-usage = { $total } alanın { $used } kadarı kullanılıyor · { $free } boş
desk-read-only = salt okunur
desk-removable = çıkarılabilir
desk-network = ağ
desk-cap-compression = sıkıştırma
desk-cap-reflink = copy-on-write
desk-cap-fuse = FUSE
desk-cap-sparse = seyrek dosyalar
desk-cap-dedupe-range = extent paylaşımı
desk-cap-hardlinks = sabit bağlantılar
desk-cap-per-directory = klasör başına sıkıştırma
desk-backends = Yöntemler
desk-stability-validated = hazır
desk-stability-experimental = deneysel
desk-stability-unavailable = burada yok
desk-backend-reason-not-btrfs = Btrfs dosya sistemi değil
desk-backend-reason-volume-not-writable = salt okunur veya uzak
desk-backend-reason-dataset-wide-setting = tüm dataset'i etkileyen bir ayar, size bırakıldı
desk-backend-reason-not-ntfs = Windows'ta NTFS birimi değil
desk-backend-reason-linux-only = yalnızca Linux
desk-backend-reason-fuse-not-available = FUSE kullanılamıyor
desk-backend-reason-native-compression-preferred = dosya sistemi kendisi sıkıştırıyor
desk-backend-reason-no-atomic-extent-sharing = güvenli extent paylaşımı yok
desk-backend-reason-no-copy-on-write = copy-on-write yok
desk-no-volumes = Disk bulunamadı
desk-no-volumes-detail = Slimmy bağlı dosya sistemlerini listeleyemedi.
desk-managed-title = Yönetilen klasörler
desk-disks-title = Disk sağlığı
desk-trim-now = TRIM’i şimdi çalıştır
desk-content = İçerik
desk-verify = Doğrula
desk-compact = Sıkıştırıp düzenle
desk-compact-detail = Silinen ve yeniden yazılan dosyaların depolarda hâlâ kapladığı alanı geri verir. Hiçbir dosya değişmez, klasörler kullanılabilir kalır.
desk-compact-done = { $size } geri verildi
desk-compact-nothing = Geri vermeye değer bir şey yok
desk-rewritten-detail = Sıkıştırma orada az kazandırır ve diski yıpratır. Geri yüklenince, otomatik iyileştirmenin dokunmadığı sıradan bir klasör olur.
desk-left-alone = Dokunulmayan klasörler
desk-restore-all = Tümünü geri yükle
desk-restore-all-body = Her yönetilen klasör yeniden normal bir klasör olur. Her biri diskte kendi boyutu kadar boş alan gerektirir; kullanımdaki klasörler atlanır.
desk-fuse-missing = FUSE kullanılamıyor: sıkıştırılmış klasörler bu bilgisayarda sunulamaz.

desk-activity-subtitle = Devam edenler, planlananlar ve ölçülmüş her sonuç.
desk-export-csv = CSV olarak dışa aktar
desk-now-title = Şimdi
desk-no-job = Bu uygulamada devam eden bir şey yok.
desk-scheduled = Planlanan
desk-last-cycle = Son otomatik kontrol
desk-interrupted-title = Yarıda kalan işlemler
desk-interrupted-detail = Bir şey durduğunda bu klasörler taşınıyordu. Veriler güvende; onarım her işlemi tamamlar veya geri alır.
desk-history-all = Tümü
desk-history-done = Tamamlandı
desk-history-failed = Başarısız
desk-history-cancelled = Durduruldu
desk-failures = { $total } işlemden { $count } başarısız
desk-diagnostics = Tanılama
desk-config-file = Yapılandırma dosyası
desk-data-dir = Veriler
desk-rules-dir = Kurallar
desk-rules = Kurallar
desk-fuse = FUSE
desk-open-logs = Günlük klasörünü aç
desk-open-data = Veri klasörünü aç
desk-logs-journal = Oturum arka plan hizmetini başlattığında günlüğü sistem journal'ındadır (journalctl --user -u slimmy).
desk-log-tail = Günlüğün son satırları

desk-settings-subtitle = Değişiklikler hemen uygulanır ve arka plan hizmetine iletilir.
desk-settings-general = Genel
desk-settings-automation = Otomasyon
desk-settings-locations = Taranan konumlar
desk-settings-exclusions = Hariç tutulanlar
desk-settings-backends = Depolama yöntemleri
desk-settings-compression = Sıkıştırma
desk-settings-dedup = Tekilleştirme
desk-settings-docker = Docker
desk-settings-performance = Performans
desk-settings-notifications = Bildirimler
desk-settings-appearance = Görünüm
desk-settings-language = Dil
desk-settings-privacy = Gizlilik
desk-settings-updates = Güncellemeler
desk-settings-advanced = Gelişmiş
desk-settings-recovery = Kurtarma
desk-settings-general-detail = Otomatik işi arka plan hizmeti yapar; bu uygulama yalnızca gösterir ve ona komut verir. Uygulamayı kapatmak onu asla durdurmaz.
desk-settings-automation-detail = Otomatik iş yalnızca dosyaları sıkıştırır ve paylaştırır, yalnızca onaylı klasörlerde, ve asla bir şey silmez.
desk-settings-locations-detail = Taramaların projeleri ve önbellekleri aradığı yerler.
desk-settings-exclusions-detail = Korumalı klasörler asla değiştirilmez. Desenler yolları taramalardan tamamen gizler.
desk-settings-backends-detail = Slimmy'nin nasıl sıkıştırdığı dosya sistemine bağlıdır. Hazır yöntemler uçtan uca testlerle doğrulanmıştır; deneysel olanları siz etkinleştirmelisiniz.
desk-settings-compression-detail = Yüksek seviyeler daha çok kazandırır ve yazarken daha çok CPU harcar. Okuma her seviyede hızlı kalır.
desk-settings-performance-detail = Bilgisayar meşgulken, pildeyken veya belleği azken otomatik iş geri çekilir.
desk-settings-language-detail = Arayüz hemen değişir. «Otomatik» sistemi izler.
desk-settings-advanced-detail = Bunların hepsi yapılandırma dosyasında ve «slimmy config» ile de bulunur.
desk-settings-recovery-detail = Bir şeyler ters giderse (çökme, dolu disk), bu işlemler her yönetilen klasörü bilinen bir duruma getirir.
desk-show-onboarding = Karşılama rehberini yeniden göster
desk-scan-roots = Taranacak klasörler
desk-exclude-patterns = Taramalardan hariç tutulan desenler
desk-experimental-warning = Deneysel yöntemler gerçek iş yüklerinde henüz kanıtlanmadı. Önemli olanların kopyasını tutun.
desk-see-storage = Her diskin yöntemlerini gör
desk-codec-zstd = Zstandard (dengeli)
desk-codec-lz4 = LZ4 (en hızlı)
desk-codec-none = Yok
desk-theme-auto = Sistemle aynı
desk-theme-light = Açık
desk-theme-dark = Koyu
desk-language-auto = Otomatik
desk-privacy-title = Telemetri yok
desk-privacy-detail = Slimmy hakkınızda hiçbir şey toplamaz ve göndermez. Tek ağ isteği, siz istediğinizde veya açtığınızda yapılan güncelleme denetimidir.
desk-settings-updates-detail = Slimmy yeni sürümleri yalnızca siz istediğinizde ya da aşağıda açarsanız günde bir kez arar. GitHub'dan sürüm listesini ister ve bu bilgisayar hakkında hiçbir şey göndermez.
desk-cfg-updates-check-automatically = Yeni sürümleri otomatik olarak ara
desk-cfg-updates-check-automatically-detail = Uygulama açıkken günde bir kez.
desk-cfg-updates-channel = Sunulan sürümler
desk-update-channel-auto = Önerilen
desk-update-channel-stable = Yalnızca kararlı
desk-update-channel-pre-release = Ön sürümler de
desk-update-installed-version = Yüklü sürüm
desk-update-check = Şimdi denetle
desk-update-checking = Denetleniyor…
desk-update-last-checked = Son denetim: { $date }
desk-update-install = { $version } sürümünü yükle
desk-update-installing = { $version } yükleniyor…
desk-update-restart = Slimmy { $version } yüklendi. Kullanmak için uygulamayı yeniden başlatın.
desk-update-open-page = İndirme sayfasını aç
desk-update-copy-command = Komutu kopyala
desk-update-copied = Komut kopyalandı.
desk-update-failed = Güncelleme başarısız oldu: { $reason }
desk-clear-history = Geçmişi temizle
desk-open-config = Yapılandırma dosyasını aç
desk-open-rules = Kurallar klasörünü aç
desk-cli-hint = Her ayar komut satırından da kullanılabilir: «slimmy config set anahtar değer».
desk-rescue-title = Slimmy'nin kendisi başlamazsa
desk-rescue-detail = Bağımsız «slimmy-rescue» aracı bir depoyu doğrudan okur ve dosyalarını çıkarır; daemon, veritabanı veya FUSE gerekmez.
desk-tray-unavailable = Bu oturumda bildirim alanı simgesi yok
desk-tray-unavailable-detail = Bu masaüstü bildirim alanı simgelerini göstermiyor. GNOME'da AppIndicator uzantısı bunları ekler; Slimmy onu sizin yerinize asla kurmaz. Pencereyi kapatmak uygulamayı kapatır; arka plan hizmeti devam eder.

desk-cfg-automation-enabled = Otomatik iyileştirme
desk-cfg-automation-enabled-detail = Bilgisayar boştayken onaylı klasörlerde dosyaları sıkıştır ve paylaştır.
desk-cfg-automation-compress = Sıkıştır
desk-cfg-automation-dedup = Aynı dosyaları paylaştır
desk-cfg-automation-adopt-cold = Yalnızca uzun süredir kullanılmayan klasörleri taşı
desk-cfg-automation-adopt-cold-detail = Açık: yalnızca uzun süredir (varsayılan olarak 30 gün) değişmeyen klasörler sıkıştırılmış bir depoya taşınır. Kapalı: birkaç saattir değişmeyenler de taşınır. Kullanımdaki bir klasör asla taşınmaz ve hepsi aynı yerde kalır.
desk-cfg-automation-scan-interval-minutes = Kontrol sıklığı
desk-cfg-automation-disk-pressure-percent = Boş alan şunun altına düşünce uyar
desk-cfg-automation-act-on-disk-pressure = Disk neredeyse dolduğunda daha erken davran
desk-cfg-automation-act-on-disk-pressure-detail = Yukarıdaki eşiğin altında, 15 dakikadır kullanılmayan klasörler beklemeden sıkıştırılır ve hizmet her yarım saatte bir kontrol eder. Kullanımdaki klasörlere asla dokunulmaz.
desk-cfg-automation-compact = Alanı kendiliğinden geri ver
desk-cfg-automation-compact-detail = Silinen ve yeniden yazılan dosyalar sıkıştırılmış depolarda hâlâ yer kaplar. Slimmy, yeterince biriktiğinde bu alanı geri verir; otomatik iyileştirme kapalıyken bile. Klasörler kullanılabilir kalır.
desk-cfg-automation-managed-quota-bytes = Slimmy'nin yönettiği en fazla alan
desk-cfg-scan-estimate-compression = Taramalarda sıkıştırmayı tahmin et
desk-cfg-scan-estimate-compression-detail = Kazancı tahmin etmek için dosya örnekleri okur. Daha yavaş taramalar, daha iyi tahminler.
desk-cfg-scan-hot-window-secs = Şu süreden yakın değiştiyse kullanımda say
desk-cfg-scan-cold-after-secs = Şu süreden sonra etkin değil say
desk-cfg-compression-experimental-backends = Deneysel yöntemlere izin ver
desk-cfg-compression-experimental-backends-detail = Örneğin Btrfs sıkıştırması ve copy-on-write paylaşımı.
desk-cfg-compression-codec = Yöntem
desk-cfg-compression-level-hot = Etkin projeler için seviye
desk-cfg-compression-level-warm = Yeni projeler için seviye
desk-cfg-compression-level-cold = Etkin olmayan projeler için seviye
desk-cfg-compression-min-gain-percent = Kazanç şundan azsa atla
desk-cfg-compression-block-size-kib = Blok boyutu
desk-cfg-compression-cache-mib = Okuma önbelleği
desk-cfg-dedup-enabled = Aynı dosyaları paylaştır
desk-cfg-dedup-min-file-size = Şundan küçük dosyaları yok say
desk-cfg-docker-enabled = Docker desteği
desk-cfg-docker-enabled-detail = Docker'ı analiz et ve temizlik öner. Kapalıyken Slimmy Docker ile asla iletişim kurmaz.
desk-cfg-performance-workers = Paralel işler
desk-cfg-performance-pause-above-load-percent = İşlemci şunun üzerinde meşgulken duraklat
desk-cfg-performance-pause-on-battery = Pildeyken duraklat
desk-cfg-performance-min-available-memory-mib = Boş bellek şunun altına düşünce duraklat
desk-cfg-notifications-enabled = Bildirimler
desk-cfg-notifications-on-completion = Bir işlem bittiğinde
desk-cfg-notifications-on-error = Bir şey başarısız olduğunda
desk-cfg-notifications-on-disk-pressure = Bir disk neredeyse dolduğunda
desk-cfg-notifications-on-disk-wear = Bir disk çok hızlı aşındığında
desk-cfg-notifications-on-cycle-start = Otomatik bir denetim başladığında
desk-cfg-appearance-theme = Tema
desk-cfg-appearance-text-scale = Metin boyutu
desk-cfg-appearance-reduce-motion = Hareketi azalt
desk-cfg-appearance-reduce-motion-detail = Animasyon yok.
desk-cfg-appearance-tray-icon = Bildirim alanı simgesi
desk-cfg-appearance-tray-icon-detail = Bildirim alanından Slimmy'ye hızlı erişim. Bir sonraki başlatmada geçerli olur.
desk-cfg-appearance-show-technical-details = Teknik ayrıntıları göster
desk-cfg-appearance-show-technical-details-detail = Bir sorunu anlamak veya bildirmek için yararlı kurallar, codec'ler, tanımlayıcılar ve yollar.

desk-onb-step = Adım { $step } / { $total }
desk-onb-0-title = Slimmy'ye hoş geldiniz
desk-onb-0-body = Slimmy, bağımlılıkların, derlemelerin ve önbelleklerin kapladığı disk alanını projelerinizi bozmadan geri kazanır.
desk-onb-point-compress-title = Her şeyi yerinde sıkıştırır
desk-onb-point-compress-body = Klasörler aynı yerde kalır ve aynı şekilde okunur; yalnızca daha az yer kaplarlar.
desk-onb-point-dedup-title = Aynı dosyaları bir kez saklar
desk-onb-point-dedup-body = Aynı dosyanın kopyaları alanı paylaşır ve bağımsız kalır.
desk-onb-point-undo-title = Her şey geri alınabilir
desk-onb-point-undo-body = Herhangi bir klasörü istediğiniz an normal klasör olarak geri yükleyin. Silme asla otomatik değildir.
desk-onb-point-safe-title = Siz olmadan hiçbir şey değişmez
desk-onb-point-safe-body = Önce planı görürsünüz. Slimmy yalnızca onayladığınız klasörlerde işlem yapar.
desk-onb-1-title = Dilinizi seçin
desk-onb-1-body = Daha sonra ayarlardan değiştirebilirsiniz.
desk-onb-2-title = Diskleriniz
desk-onb-2-body = Slimmy her dosya sisteminin neler yapabildiğini kontrol etti. Ayrıntıları anlamanız gerekmez.
desk-onb-volume-ok = Sıkıştırabilir ({ $method })
desk-onb-volume-native = Dosya sistemi sıkıştırabilir
desk-onb-volume-none = Yalnızca analiz
desk-onb-3-title = Geri kazanılacak alanı arayın
desk-onb-3-body = Tarama yalnızca okur. Birkaç saniye ile birkaç dakika arası sürer.
desk-onb-scan-note = Tarama hiçbir şeyi değiştirmez. İstediğiniz an durdurabilirsiniz.
desk-onb-4-title = Taranıyor…
desk-onb-4-body = Bu sayılar doğrudan devam eden taramadan geliyor.
desk-onb-5-title = Neler kazanılabilir
desk-onb-5-body = Dosyalarınızdan alınan örneklerle tahmin edildi. Gerçek kazanç sonradan ölçülür.
desk-onb-found = Bulunan
desk-onb-regenerable = Yeniden üretilebilir
desk-onb-regenerable-detail = araçlarınız tarafından silinip yeniden oluşturulabilir, yalnızca siz isterseniz
desk-onb-docker = Docker
desk-onb-docker-detail = hiçbir şeyin kullanmadığı imajlar, kapsayıcılar ve derleme önbelleği
desk-onb-6-title = Neler bulundu
desk-onb-6-body = İçerik türleri ve geldikleri ekosistemler.
desk-onb-kinds = İçerik türleri
desk-onb-7-title = Slimmy neler yapabilir?
desk-onb-7-body = Sıkıştırma ve paylaşım geri alınabilir. Siz açmadıkça silme kapalı kalır.
desk-onb-allowed-note = Bu seçimleri istediğiniz zaman değiştirebilirsiniz.
desk-onb-8-title = Plan
desk-onb-8-body = Her satır ne olacağını, nedenini, ne kadar kazandıracağını ve geri alınıp alınamayacağını söyler. Olduğu gibi kalmasını istediklerinizin işaretini kaldırın.
desk-onb-9-title = Hazır
desk-onb-9-body = Slimmy şimdi seçilen işlemleri her seferinde bir klasör olmak üzere yürütecek.
desk-onb-optimize-note = Kullanımdaki klasörler atlanır ve sonraya bırakılır. Duraklatabilir veya güvenli bir noktada durdurabilirsiniz.
desk-onb-10-title = İyileştiriliyor…
desk-onb-10-body = Her klasör kendi deposuna taşınır ve her dosya, orijinali kaldırılmadan önce orada doğrulanır. Dosyalarınız asla risk altında değildir.
desk-onb-11-title = Sonuçlar
desk-onb-11-body = Her işlemden önce ve sonra diskte ölçüldü.
desk-onb-12-title = Otomatik olarak hafif kalın
desk-onb-12-body = Arka plan hizmeti bunu bilgisayar boştayken, yalnızca onayladığınız klasörlerde sizin için yapabilir.
desk-onb-automation = Otomatik iyileştirme
desk-onb-automation-detail = Bilgisayar boştayken çalışır; pildeyken veya meşgulken durur.
desk-onb-compress = Sıkıştır
desk-onb-compress-detail = Geri alınabilir.
desk-onb-dedup = Aynı dosyaları paylaştır
desk-onb-dedup-detail = Geri alınabilir.
desk-onb-no-folders = Proje klasörü bulunamadı. Klasörleri daha sonra ayarlardan ekleyin.
desk-onb-cleanup-never = Otomatik iş asla bir şey silmez.

desk-tray-open = Slimmy'yi aç
desk-tray-saved = Kazanılan: { $size }
desk-tray-scan = Şimdi tara
desk-tray-pause-job = İşlemi duraklat
desk-tray-resume-job = İşlemi sürdür
desk-tray-quit = Slimmy'den çık (arka plan hizmeti devam eder)

## Pencere, seçim, klasör taşıma, kapatma

desk-window-minimize = Simge durumuna küçült
desk-window-maximize = Ekranı kapla
desk-window-restore = Geri yükle
desk-window-close = Kapat
desk-onb-scan-roots-note = Yalnızca bu klasörler incelenir. Daha hızlı bir tarama için projelerinizin bulunduğu klasörleri tutun.
desk-select-all = Tümünü seç ({ $count })
desk-select-all-detail = { $selected } seçildi. Silmeler aşağıdaki kendi listelerinde seçilir.
desk-category-selected = { $selected } seçildi · ≈ { $size }
desk-recommended = Önerilen
desk-migration-title = Klasörler depolarına nasıl taşınsın?
desk-migration-copy = Önce kopyala
desk-migration-copy-detail = Her klasör bütünüyle kopyalanır ve doğrulanır, sonra geçiş yapılır. Geçişe kadar kullanılabilir kalır.
desk-migration-copy-needs = En fazla { $needs } boş alan gerekir; şu anda { $free } boş.
desk-migration-copy-impossible = Burada mümkün değil: { $needs } boş alan gerekirdi, yalnızca { $free } boş.
desk-migration-in-place = Alan tasarrufu
desk-migration-in-place-detail = Dosyalar küçük partiler hâlinde taşınır, her parti orijinalleri silinmeden önce doğrulanır: alan ilerledikçe boşalır. Her klasör taşınırken kullanılamaz.
desk-migration-in-place-needs = Yaklaşık { $needs } boş alan gerekir. İptal, geçerli klasör bitince etkili olur.
desk-migration-reserve = Mod ne olursa olsun Slimmy diskte her zaman { $reserve } boş bırakır.
desk-migration-choice-auto = Otomatik
desk-migration-choice-copy = Önce kopyala
desk-migration-choice-in-place = Alan tasarrufu
desk-cfg-compression-migration = Klasörlerin depolara taşınması
desk-cfg-compression-migration-detail = Otomatik yer kazandırır: dosyalar küçük, doğrulanmış gruplar halinde taşınır, disk hiç dolmaz. Önce kopyala tüm depo için boş alan ister, ama her klasör taşınırken kullanılabilir kalır.
desk-cfg-appearance-keep-running = Pencere kapatıldığında çalışmaya devam et
desk-cfg-appearance-keep-running-detail = Burada başlatılan bir işlem sürer ve sistem tepsisi simgesi kalır. Menüsünden çıkın. Kapalı: pencereyi kapatmak Slimmy'den çıkar.
desk-quit-busy = Slimmy çalışırken çıkılsın mı?
desk-quit-busy-detail = İşlem bir sonraki güvenli noktada durur, ardından Slimmy kapanır. Biten kısım yapılmış kalır, hiçbir şey yarım kalmaz.
desk-quit = Çık
desk-notice-continuing = Slimmy işlemi arka planda bitirip kapanacak. Takip etmek için yeniden açın.

## Disk rings

desk-disk-effect-title = Disk { $disk }
desk-disk-effect-usage = Kullanılan: { $before } → { $after }
desk-disk-effect-estimated = { $total } içinden ≈ { $size } geri kazanılabilir (tahmin)
desk-disk-effect-measured = { $total } içinden { $size } geri kazanıldı (ölçülen)
desk-disk-effect-share = diskin
desk-disk-effect-label = { $disk }: diskin { $share } kadarı, kullanım { $before } → { $after }

## Updates offered

desk-onb-updates = Yeni sürüm çıktığında bana haber ver
desk-onb-updates-detail = Slimmy günde bir kez GitHub'a en son sürüm numarasını sorar. Sizinle ilgili hiçbir şey gönderilmez ve sizsiz hiçbir şey kurulmaz.
desk-restart = Şimdi yeniden başlat
desk-update-how = Nasıl güncellenir
desk-update-later = Daha sonra

detached-none = Bağlantısı kesilmiş depo yok.
detached-entry = { $path } — { $state } · { $size } (depo: { $store })
detached-member = slimmy-rescue için depo üyesi: { $member }
detached-identity = Özgün bağlama noktası { $path } konumunda bulundu.
detached-candidate = Olası bağlama noktası: { $path }. Bağlamadan önce yolu kontrol edin.
detached-trash-path = Çöp kutusunda { $path } konumunda bulundu.
detached-discard-hint = Kalıcı olarak sil: slimmy projects discard { $path }
detached-restore-hint = Dosyalarını başka bir klasöre geri getir: slimmy projects restore { $path } --to <NEW>
detached-aside-hint = Oradakini yeniden adlandır ve depolanan dosyaları yeniden sun: slimmy repair { $path }
detached-recreated = { $path } o zamandan beri yeniden oluşturuldu. Slimmy’nin sakladığı eski bir kopyadır ve { $size } yer kaplar.
detached-unfinished = Bu klasörün alınması yarıda kaldı ve hiç tamamlanmadı: kopyada dosyalarının yalnızca bir kısmı olabilir.
detached-original = Özgün klasörün geri kalanı { $path } konumunda tutuluyor.
detached-relocate-confirm = { $from } deposu { $to } konumuna bağlansın mı?
detached-relocated = Depo { $path } konumunda kullanılabilir.
detached-discard-confirm = Slimmy’nin sakladığı { $path } kopyası ({ $size }) kalıcı olarak silinsin mi? Bu işlem geri alınamaz.
detached-discard-kept = Şu anda { $path } konumunda bulunan klasöre dokunulmaz.
detached-discarded = { $path } deposu silindi.
detached-repair-hint = Engellenen depoları ve kurtarma seçeneklerini görmek için “slimmy projects detached” komutunu çalıştırın.
detached-stale = bağlama işlemi yanıt vermiyor
detached-interrupted = işlem kesintiye uğradı
detached-trashed = çöp kutusunda
detached-missing = yol bulunamadı
detached-unavailable = yol kullanılamıyor
detached-offline = bağlantı kesildi
detached-occupied = sonradan yeniden oluşturuldu
help-projects-detached = Bağlantısı kesilmiş depoları ve olası yeni bağlama noktalarını bul
help-projects-relocate = Bağlantısı kesilmiş bir depoyu yeni bir bağlama noktasına bağla
help-projects-discard = Kaybolan veya yeniden oluşturulan bir klasörün eski kopyasını kalıcı olarak sil
detached-discard-terminal = Bu silme işlemini etkileşimli bir terminalde onaylayın.

guided-search = Taşınan bağlama noktalarının aranacağı klasör (atlamak için Enter):
guided-review = Kalan depolar ayrı ayrı incelensin mi?
guided-actions = { $path } için işlem (numara, atlamak için Enter):
guided-relocate-bulk = Depolar yukarıda gösterilen yollara bağlansın mı?
guided-title = Bağlantısı kesilmiş depolar
guided-find = Başka bir klasörde ara
guided-relocate = Bağla
guided-relocate-many = Önerilen yolları bağla
guided-choose = Hedef seç
guided-restore-elsewhere = Başka bir klasöre geri yükle
guided-set-aside = Oradakini yeniden adlandır ve depolanan dosyaları yeniden sun
guided-set-aside-confirm = Şu anda { $path } konumunda bulunan, hemen yanında “.set-aside” eklenerek yeniden adlandırılır. Hiçbir şey silinmez.
guided-set-aside-done = { $path } yeniden kullanılabilir. Orada bulunan artık { $aside } konumunda.
guided-new-path = Hedef yol
guided-discard = Kalıcı olarak sil
guided-discard-selected = Seçilenleri sil
guided-select-discard = Kalıcı silme için seç
guided-discard-preview = Aşağıdaki yolların depolanan dosyaları kalıcı olarak silinsin mi? Bu işlem geri alınamaz.
    { $paths }
guided-export = Bir kopya dışa aktar
guided-exported = Kopya { $path } konumuna aktarıldı.
