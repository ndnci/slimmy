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
notice-action-failed = Otomatik bir iyileştirme başarısız oldu. Hiçbir şey kaybolmadı; etkinlik günlüğüne bakın.
notice-mount-failed = { $path } bağlanamadı. Verileri güvende; “slimmy repair” komutunu çalıştırın.
notice-disk-pressure = { $path } neredeyse dolu: { $size } kaldı.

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

status-saved = Şimdiye kadar kazanılan: { $size }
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
cleanup-confirm = Yeniden üretilebilir { $count } dizin de silinsin mi ({ $size })?
outcome-done = tamamlandı
outcome-skipped = atlandı
outcome-failed = başarısız
outcome-cancelled = iptal edildi

action-compress-native = Dosya sistemiyle sıkıştır
action-adopt-into-store = Sıkıştır
action-dedup-files = Aynı dosyaları paylaştır
action-clean-directory = Sil
action-docker-remove = Docker kaynaklarını kaldır
action-docker-build-cache-prune = Docker derleme önbelleğini temizle
action-restore = Geri yükle
risk-low = düşük
risk-medium = orta
risk-high = yüksek
reversibility-reversible = evet
reversibility-content-preserving = evet, içerik değişmez
reversibility-requires-downtime = evet, kısa bir ara
reversibility-irreversible = hayır

reason-active = şu anda kullanımda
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
reason-unsupported = bu dosya sisteminde desteklenmiyor
reason-compressible-content = sıkıştırılabilir içerik
reason-unused-regenerable = yeniden üretilebilir ve kullanılmıyor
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
phase-optimize-verify = Doğrulanıyor
phase-optimize-switch = Geçiş yapılıyor
phase-optimize-cleanup = Tamamlanıyor
phase-restore-prepare = Hazırlanıyor
phase-restore-export = Geri yükleniyor
phase-restore-verify = Doğrulanıyor
phase-restore-switch = Geçiş yapılıyor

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

verify-offline-note = Bir dizin doğrulanırken bir an kullanılamaz. Kullanımda olan dizinler atlanır.
verify-ok = { $path }: sağlam ({ $blocks } blok, { $size }).
verify-damaged = { $path }: { $count } sorun bulundu.
verify-summary-damaged = { $count } sorun bulundu; yukarıda listelenen dosyalar etkileniyor
repair-nothing = Onarılacak bir şey yok.
repair-rolled-back = yarıda kalan işlem geri alındı
repair-completed = yarıda kalan işlem tamamlandı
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
help-repair = Yarıda kalan işlemleri bitir ya da geri al ve yönetilen dizinleri geri getir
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
rescue-verify-ok = { $files } içindeki her blok okundu ve sağlama toplamıyla eşleşti ({ $size }).
