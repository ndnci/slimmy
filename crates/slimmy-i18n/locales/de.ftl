# Slimmy — Deutsch.
# Befehls-, Options- und Konfigurationsnamen werden nicht übersetzt.

app-name = Slimmy
app-tagline = Mehr freier Speicherplatz, automatisch und sicher.

## Einheiten

unit-b = B
unit-kib = KiB
unit-mib = MiB
unit-gib = GiB
unit-tib = TiB
unit-pib = PiB
unit-hour = Std.
unit-minute = Min.
unit-second = s

## Anzahlen

count-files = { $count ->
    [one] { $count } Datei
   *[other] { $count } Dateien
}
count-projects = { $count ->
    [one] { $count } Projekt
   *[other] { $count } Projekte
}
count-directories = { $count ->
    [one] { $count } Verzeichnis
   *[other] { $count } Verzeichnisse
}
count-actions = { $count ->
    [one] { $count } Aktion
   *[other] { $count } Aktionen
}
count-warnings = { $count ->
    [one] { $count } Warnung
   *[other] { $count } Warnungen
}

## Benachrichtigungen

notice-optimized = Slimmy hat in Ihren freigegebenen Ordnern { $size } freigegeben.
notice-action-failed = Eine automatische Optimierung ist fehlgeschlagen. Es ging nichts verloren; Details stehen im Aktivitätsprotokoll.
notice-mount-failed = { $path } konnte nicht eingehängt werden. Die Daten sind sicher; führen Sie „slimmy repair“ aus.
notice-disk-pressure = { $path } ist fast voll: noch { $size } frei.

## Allgemeine Wörter und Bezeichnungen

label-error = Fehler:
label-warning = Warnung:
word-yes = ja
word-no = nein
word-free = frei
confirm-choices = [j/N]
confirm-yes = ja
confirm-needs-yes = Dieser Befehl braucht eine Bestätigung. Führen Sie ihn in einem Terminal aus oder ergänzen Sie --yes, nachdem Sie geprüft haben, was er tut.
progress-remaining = noch etwa { $time }
list-more = { $count ->
    [one] … und { $count } weiteres
   *[other] … und { $count } weitere
}
dry-run-note = Es wurde nichts verändert.

## Tabellenspalten

column-action = Aktion
column-activity = Aktivität
column-backend = Verfahren
column-content = Inhalt
column-count = Anzahl
column-created = Erstellt
column-date = Datum
column-description = Beschreibung
column-directory = Verzeichnis
column-driver = Treiber
column-duration = Dauer
column-ecosystem = Ökosystem
column-estimate = Schätzung
column-filesystem = Dateisystem
column-free = Frei
column-fuse = FUSE
column-gc = Automatische Bereinigung
column-id = ID
column-image = Image
column-kind = Art
column-last-used = Zuletzt benutzt
column-location = Ort
column-name = Name
column-native-compression = Native Kompression
column-number = Nr.
column-on-disk = Belegt
column-outcome = Ergebnis
column-project = Projekt
column-projects = Projekte
column-protection = Geschützt durch
column-ratio = Verhältnis
column-reflink = Copy-on-Write
column-regenerable = Wiederherstellbar
column-reversibility = Umkehrbar
column-risk = Risiko
column-rule = Regel
column-savable = Einsparbar
column-saved = Gespart
column-selected = Ausw.
column-source = Herkunft
column-state = Zustand
column-target = Ziel
column-unused = Unbenutzt
column-used-by = Benutzt von
column-volume = Volume

## Scan

scan-title = Scan
scan-summary = { $projects ->
    [one] { $files } Dateien in { $time } untersucht, { $projects } Projekt gefunden.
   *[other] { $files } Dateien in { $time } untersucht, { $projects } Projekte gefunden.
}
scan-incomplete = Der Scan wurde unterbrochen: Diese Zahlen sind unvollständig.
scan-on-disk = Abhängigkeiten, Build-Ergebnisse und Caches auf der Platte: { $size }
scan-savable = Einsparbar, ohne etwas zu löschen: { $size }
scan-savable-detail = Kompression { $compression }, Deduplizierung { $dedup }
scan-regenerable = Wiederherstellbare Inhalte, die auf Wunsch gelöscht werden könnten: { $size }
scan-estimates-note = Das sind Schätzungen aus Stichproben. Die tatsächliche Ersparnis wird nach jedem Vorgang gemessen.
scan-next-step = Mit „slimmy optimize --dry-run“ sehen Sie den Plan, mit „slimmy optimize“ führen Sie ihn aus.

## Status

status-saved = Bisher gespart: { $size }
status-saved-detail = Kompression { $compression }, Deduplizierung { $dedup }
status-freed-cleanup = durch Löschen wiederherstellbarer Inhalte freigegeben: { $size }
status-managed = { $count ->
    [one] { $count } verwaltetes Verzeichnis, { $served } verfügbar
   *[other] { $count } verwaltete Verzeichnisse, { $served } verfügbar
}
status-repair-hint = Mit „slimmy repair“ stellen Sie sie wieder bereit.
status-automation-off = Die automatische Optimierung ist aus. Schalten Sie sie mit „slimmy config set automation.enabled true“ ein.
status-last-scan = Letzter Scan { $time }: { $size } lassen sich noch einsparen.
status-no-scan = Noch kein Scan. Führen Sie „slimmy scan“ aus.
state-managed = verwaltet
state-excluded = ausgeschlossen
state-disabled = deaktiviert
state-mounted = verfügbar
state-not-mounted = nicht eingehängt
state-stale = Einhängedienst beendet
state-obstructed = etwas anderes liegt an diesem Pfad
state-migrating = unterbrochener Vorgang
state-native = vom Dateisystem komprimiert

## Plan und Ausführung

plan-title = Plan
plan-empty = Im Moment lohnt sich nichts.
plan-selected = { $count ->
    [one] { $count } Aktion ausgewählt, etwa { $size } einsparbar.
   *[other] { $count } Aktionen ausgewählt, etwa { $size } einsparbar.
}
plan-unselected = { $count ->
    [one] { $count } Aktion wird angeboten, ist aber nicht ausgewählt; wählen Sie sie mit „slimmy apply --only“.
   *[other] { $count } Aktionen werden angeboten, sind aber nicht ausgewählt; wählen Sie sie mit „slimmy apply --only“.
}
plan-skipped = { $count ->
    [one] { $count } Verzeichnis ausgelassen:
   *[other] { $count } Verzeichnisse ausgelassen:
}
plan-next-step = Mit „slimmy apply“ führen Sie die ausgewählten Aktionen aus.
apply-title = Ergebnisse
apply-nothing = Nichts zu tun.
apply-no-plan = kein gespeicherter Plan; führen Sie zuerst „slimmy plan“ aus
apply-unknown-action = der Plan enthält keine Aktion Nummer { $number }
apply-downtime-note = Jedes Verzeichnis ist kurz nicht verfügbar, während es verschoben wird. Benutzte Verzeichnisse werden übersprungen.
apply-confirm = { $count ->
    [one] { $count } Aktion ausführen (etwa { $size })?
   *[other] { $count } Aktionen ausführen (etwa { $size })?
}
apply-saved = { $size } in { $time } gespart.
apply-measured-note = Die Größen werden vor und nach jeder Aktion auf der Platte gemessen.
apply-failures = { $count ->
    [one] { $count } Aktion ist fehlgeschlagen. Es ging nichts verloren; „slimmy history“ zeigt die Details.
   *[other] { $count } Aktionen sind fehlgeschlagen. Es ging nichts verloren; „slimmy history“ zeigt die Details.
}
cleanup-explanation = Löschen ist das Einzige, was Slimmy nicht rückgängig machen kann. Nur Ihre Werkzeuge können diese Verzeichnisse neu erzeugen (durch erneutes Installieren oder Bauen).
cleanup-confirm = { $count ->
    [one] Auch { $count } wiederherstellbares Verzeichnis löschen ({ $size })?
   *[other] Auch { $count } wiederherstellbare Verzeichnisse löschen ({ $size })?
}
outcome-done = erledigt
outcome-skipped = übersprungen
outcome-failed = fehlgeschlagen
outcome-cancelled = abgebrochen

action-compress-native = Mit dem Dateisystem komprimieren
action-adopt-into-store = Komprimieren
action-dedup-files = Identische Dateien teilen
action-clean-directory = Löschen
action-docker-remove = Docker-Ressourcen entfernen
action-docker-build-cache-prune = Docker-Build-Cache bereinigen
action-restore = Wiederherstellen
risk-low = gering
risk-medium = mittel
risk-high = hoch
reversibility-reversible = ja
reversibility-content-preserving = ja, Inhalt unberührt
reversibility-requires-downtime = ja, kurze Pause
reversibility-irreversible = nein

reason-active = gerade in Benutzung
reason-already-managed = bereits verwaltet
reason-changed = seit dem Scan verändert
reason-disabled = in der Konfiguration abgeschaltet
reason-experimental-backend = braucht ein experimentelles Verfahren (standardmäßig aus)
reason-link-source = andere Verzeichnisse verweisen hinein
reason-no-executor = Docker ist nicht verfügbar
reason-not-approved = außerhalb der freigegebenen Ordner
reason-not-worth-it = zu wenig einzusparen
reason-protected = von Ihnen ausgeschlossen
reason-recently-used = kürzlich benutzt
reason-unsupported = auf diesem Dateisystem nicht unterstützt
reason-compressible-content = komprimierbarer Inhalt
reason-unused-regenerable = wiederherstellbar und unbenutzt
reason-duplicate-content = identische Dateien

kind-dependencies = Abhängigkeiten
kind-build-artifacts = Build-Ergebnisse
kind-project-cache = Projekt-Cache
kind-global-cache = gemeinsamer Cache
kind-toolchain = Toolchain
tier-hot = aktiv
tier-warm = kürzlich benutzt
tier-cold = ruhend

ecosystem-rust = Rust
ecosystem-javascript = JavaScript
ecosystem-php = PHP
ecosystem-python = Python
ecosystem-cpp = C und C++
ecosystem-jvm = Java und JVM
ecosystem-go = Go
ecosystem-dotnet = .NET
ecosystem-swift = Swift
ecosystem-zig = Zig
ecosystem-dart = Dart und Flutter
ecosystem-ruby = Ruby
ecosystem-elixir = Elixir
ecosystem-android = Android
ecosystem-docker = Docker

backend-slimstore-fuse = Slimmy-Speicher
backend-btrfs-compression = Btrfs-Kompression
backend-zfs-compression = ZFS-Kompression
backend-ntfs-compression = NTFS-Kompression
backend-reflink-dedup = Teilen per Copy-on-Write

phase-scan-volumes = Laufwerke werden geprüft
phase-scan-discover = Projekte werden gesucht
phase-scan-measure = Messen
phase-scan-estimate = Ersparnis wird geschätzt
phase-scan-duplicates = Identische Dateien werden gesucht
phase-scan-done = Scan abgeschlossen
phase-optimize-prepare = Vorbereiten
phase-optimize-import = Komprimieren
phase-optimize-verify = Prüfen
phase-optimize-switch = Umschalten
phase-optimize-cleanup = Abschließen
phase-restore-prepare = Vorbereiten
phase-restore-export = Wiederherstellen
phase-restore-verify = Prüfen
phase-restore-switch = Umschalten

warning-permission-denied = Zugriff verweigert
warning-unreadable = nicht lesbar
warning-not-a-directory = kein Verzeichnis
warning-skipped-mount = anderes Dateisystem, nicht betreten
warning-skipped-other-user = gehört einem anderen Benutzer
warning-too-deep = zu tief verschachtelt
warning-more-warnings = weitere Warnungen nicht aufgeführt

## Projekte und verwaltete Verzeichnisse

projects-title = Projekte
managed-title = Verwaltete Verzeichnisse
managed-none = Slimmy verwaltet noch kein Verzeichnis.
projects-approved = Für die automatische Optimierung freigegeben
projects-excluded = Werden nie angefasst
projects-added = { $path } ist für die automatische Optimierung freigegeben.
projects-add-excluded = { $path } ist ausgeschlossen; entfernen Sie es zuerst aus scan.protected
projects-excluded-done = Slimmy fasst unter { $path } nie etwas an.
projects-excluded-managed = { $count ->
    [one] { $count } Verzeichnis darunter ist bereits verwaltet und bleibt es; stellen Sie es mit „slimmy projects restore“ wieder her.
   *[other] { $count } Verzeichnisse darunter sind bereits verwaltet und bleiben es; stellen Sie sie mit „slimmy projects restore“ wieder her.
}
restore-done = { $path } ist wieder ein gewöhnliches Verzeichnis ({ $size }, { $time }).
restore-left = { $count ->
    [one] { $count } Verzeichnis ist noch verwaltet.
   *[other] { $count } Verzeichnisse sind noch verwaltet.
}

## Kompression und Deduplizierung

compression-title = Kompression
compression-saved = Durch Kompression gespart, gemessen: { $size }
compression-settings = Codec { $codec }; Stufen: aktiv { $hot }, kürzlich benutzt { $warm }, ruhend { $cold }
compression-now = Verwalteter Inhalt: { $content }, gespeichert in { $disk }.
dedup-title = Deduplizierung
dedup-disabled = Die Deduplizierung ist in der Konfiguration abgeschaltet.
dedup-saved = Durch Teilen identischer Dateien gespart, gemessen: { $size }
dedup-found = Letzter Scan ({ $time }): { $files } identische Dateien in { $groups } Gruppen, etwa { $size } teilbar.
dedup-explanation = Identische Dateien teilen sich ihren Speicher und bleiben unabhängig: Eine zu ändern verändert nie die andere.

## Prüfen und Reparieren

verify-offline-note = Ein Verzeichnis ist während der Prüfung einen Moment nicht verfügbar. Benutzte Verzeichnisse werden übersprungen.
verify-ok = { $path }: unversehrt ({ $blocks } Blöcke, { $size }).
verify-damaged = { $count ->
    [one] { $path }: { $count } Problem gefunden.
   *[other] { $path }: { $count } Probleme gefunden.
}
verify-summary-damaged = { $count ->
    [one] { $count } Problem gefunden; die oben aufgeführten Dateien sind betroffen
   *[other] { $count } Probleme gefunden; die oben aufgeführten Dateien sind betroffen
}
repair-nothing = Nichts zu reparieren.
repair-rolled-back = unterbrochener Vorgang rückgängig gemacht
repair-completed = unterbrochener Vorgang abgeschlossen
repair-mounted = verfügbar
repair-not-mounted = konnte nicht eingehängt werden
repair-stale = der Einhängedienst antwortet nicht
repair-failed = fehlgeschlagen

## Daemon

daemon-running = Der Daemon läuft (Prozess { $pid }, seit { $since }).
daemon-not-running = Der Daemon läuft nicht.
daemon-already-running = Der Daemon läuft bereits.
daemon-started = Der Daemon läuft.
daemon-stopped = Der Daemon ist gestoppt.
daemon-stopped-mounts = { $count ->
    [one] { $count } verwaltetes Verzeichnis bleibt verfügbar. Bis der Daemon wieder läuft, überwacht es niemand.
   *[other] { $count } verwaltete Verzeichnisse bleiben verfügbar. Bis der Daemon wieder läuft, überwacht sie niemand.
}
daemon-stop-timeout = der Daemon hat nicht rechtzeitig angehalten; vielleicht beendet er gerade einen Vorgang
daemon-executable-missing = das Programm slimmyd wurde weder neben slimmy noch im PATH gefunden
daemon-installed = Der Daemon startet jetzt mit Ihrer Sitzung.
daemon-uninstalled = Der Daemon startet nicht mehr mit Ihrer Sitzung.
daemon-uninstall-warning = { $count ->
    [one] { $count } verwaltetes Verzeichnis braucht nach einem Neustart den Daemon. Ohne ihn macht „slimmy repair“ es verfügbar.
   *[other] { $count } verwaltete Verzeichnisse brauchen nach einem Neustart den Daemon. Ohne ihn macht „slimmy repair“ sie verfügbar.
}
daemon-uninstall-confirm = Den Daemon nicht mehr mit Ihrer Sitzung starten?
daemon-working = Arbeitet: { $job }
daemon-holding = Wartet: { $reason }
daemon-idle = Im Leerlauf, beobachtet die freigegebenen Ordner.
daemon-idle-manual = Im Leerlauf. Die automatische Optimierung ist aus.
daemon-paused = Automatische Arbeit ist pausiert bis „slimmy resume“.
daemon-paused-until = Automatische Arbeit ist pausiert bis { $time }.
daemon-resumed = Die automatische Arbeit läuft weiter.
daemon-next-cycle = Nächste Prüfung: { $time }
daemon-disk-pressure = { $path } ist fast voll.
pause-mounts-note = Verwaltete Verzeichnisse bleiben während der Pause verfügbar.
job-scan = Scan
job-apply = Optimierung
job-restore = Wiederherstellung
job-automatic = automatische Optimierung
holding-paused = pausiert
holding-on-battery = Akkubetrieb
holding-busy = der Computer ist beschäftigt
holding-low-memory = wenig Arbeitsspeicher
service-not-installed = Startet nicht mit Ihrer Sitzung („slimmy daemon install“).
service-installed = Startet mit Ihrer Sitzung.
service-running = Von Ihrer Sitzung gestartet.
service-unavailable = Kein Dienstmanager in dieser Sitzung; starten Sie ihn mit „slimmy daemon start“.
config-reload-failed = Der laufende Daemon hat die neue Konfiguration nicht übernommen; starten Sie ihn neu.

## Docker

docker-title = Docker { $version } ({ $context })
docker-disabled = Die Docker-Unterstützung ist abgeschaltet (docker.enabled).
docker-not-found = kein Docker-Daemon für diesen Benutzer gefunden
docker-images = Images
docker-containers = Container
docker-volumes = Volumes
docker-networks = Netzwerke
docker-build-cache = Build-Cache
docker-builders = Builder
docker-anonymous = anonym
docker-count-resources = { $count ->
    [one] { $count } Ressource
   *[other] { $count } Ressourcen
}
docker-volumes-note = Volumes werden zur Information aufgeführt. Slimmy entfernt nie eines, das Sie nicht benennen.
docker-volumes-never = Volumes sind nie Teil einer Bereinigung.
docker-coolify = Hier läuft Coolify und räumt selbst auf: getaggte Images, Container und Netzwerke bleiben ihm überlassen.
docker-advice-title = Empfehlungen
docker-cleanup-title = Docker-Bereinigung
docker-cleanup-empty = Nichts zu entfernen: Alles ist in Benutzung, neu oder geschützt.
docker-cleanup-cache = Bereinigbarer Build-Cache: etwa { $size }
docker-cleanup-estimate = Höchstens { $size } würden frei (Schichten, die mit behaltenen Images geteilt sind, bleiben).
docker-cleanup-kept = { $count ->
    [one] { $count } unbenutzte Ressource bleibt erhalten:
   *[other] { $count } unbenutzte Ressourcen bleiben erhalten:
}
docker-cleanup-confirm = { $count ->
    [one] { $count } Element entfernen? Das lässt sich nicht rückgängig machen.
   *[other] { $count } Elemente entfernen? Das lässt sich nicht rückgängig machen.
}
docker-cleanup-done = { $size } freigegeben, gemessen.
docker-cache-summary = { $size } in { $count } Einträgen, { $in_use } in Benutzung.
docker-cache-gc-hint = Um den Cache dauerhaft zu begrenzen, schalten Sie die eigene Bereinigung von BuildKit ein: „slimmy docker cache gc --budget 20GB“.
docker-cache-prune-confirm = Den Build-Cache jetzt bereinigen? Spätere Builds erzeugen neu, was sie brauchen.
docker-gc-needs-budget = geben Sie mit --budget ein Budget an (zum Beispiel 20GB) oder setzen Sie docker.build_cache_budget_bytes
docker-gc-desktop = Docker Desktop führt diese Einstellung in seinen eigenen Einstellungen (Settings, Docker Engine); Slimmy ändert sie nicht
docker-gc-unchanged = Die automatische Bereinigung ist bereits so eingerichtet.
docker-gc-validated = Mit dockerd --validate geprüft.
docker-gc-not-validated = dockerd ist hier nicht verfügbar, um diese Datei zu prüfen.
docker-gc-confirm = { $path } schreiben?
docker-gc-written = Geschrieben.
docker-gc-backup = Die vorherige Datei bleibt als { $path } erhalten.
docker-gc-restart = Docker liest diese Datei beim Start. Slimmy startet Docker nicht neu: Tun Sie es, wenn das Anhalten Ihrer Container vertretbar ist.
docker-gc-how-to-write = Es wurde nichts geschrieben. Mit --write wird die Datei geändert (eine Sicherung bleibt erhalten).
docker-protect-title = Wird von einer Bereinigung nie entfernt
docker-protect-labels = Labels
docker-protect-images = Images
docker-protect-compose = Compose-Projekte
docker-protect-always = Ebenfalls immer behalten: alles in Benutzung, neue Images und die neuesten Versionen jedes Repositorys.
docker-protect-remove-what = geben Sie an, was entfernt werden soll: --label, --image oder --compose-project
docker-volumes-remove-warning = Ein Volume enthält Daten, die nichts neu erzeugen kann. Diese werden gelöscht, wenn nichts sie benutzt oder schützt:
docker-volumes-remove-confirm = { $count ->
    [one] { $count } Volume endgültig löschen?
   *[other] { $count } Volumes endgültig löschen?
}
docker-kind-image = Image
docker-kind-container = Container
docker-kind-network = Netzwerk
docker-kind-volume = Volume
docker-outcome-removed = entfernt
docker-outcome-gone = bereits fort
docker-outcome-protected = geschützt
docker-outcome-in-use = in Benutzung
docker-outcome-refused = abgelehnt
docker-outcome-failed = fehlgeschlagen
protection-in-use = in Benutzung
protection-builtin = eingebaut
protection-label = Label
protection-pinned = Image-Muster
protection-compose-project = Compose-Projekt
protection-coolify = Coolify
protection-recent = neu
protection-rollback = für ein Rollback behalten
advice-coolify-manages-cleanup = Coolify räumt Docker selbst auf; lassen Sie es und nutzen Sie Slimmy für den Build-Cache.
advice-log-rotation = Mit diesem Log-Treiber wachsen Container-Logs unbegrenzt, solange max-size nicht gesetzt ist.
advice-build-cache-over-budget = Der Build-Cache liegt über seinem Budget.
advice-build-cache-large = Der Build-Cache ist groß; legen Sie ein Budget fest.
advice-builder-without-gc = Dieser Builder hat keine automatische Bereinigung.
advice-large-image = Großes Image; ein schlankeres Basis-Image oder ein mehrstufiger Build würde helfen.
advice-stopped-containers = Gestoppte Container halten Daten.
advice-unused-volumes-review = Unbenutzte Volumes halten Daten; prüfen Sie sie selbst mit „slimmy docker volumes“.
advice-native-compression-possible = Dockers Speicher liegt auf einem Dateisystem, das komprimieren kann.
advice-remote-context = Dieser Kontext ist ein anderer Rechner: Seine Platte ist nicht diese.

## Verlauf, Konfiguration, Diagnose

history-title = Verlauf
history-empty = Bisher wurde nichts getan.
history-clear-confirm = Den gesamten Verlauf vergessen, einschließlich der Ersparniszähler?
history-cleared = { $count ->
    [one] { $count } Eintrag entfernt.
   *[other] { $count } Einträge entfernt.
}
rules-builtin = eingebaut
rules-user = eigene
doctor-config = Konfiguration
doctor-rules = Erkennungsregeln
doctor-fuse = FUSE
doctor-mount-helper = Einhängedienst
doctor-fusermount = fusermount
doctor-state = Zustandsdatenbank
doctor-volume = Volume
doctor-managed = Verwaltete Verzeichnisse
doctor-service = Dienst
doctor-daemon = Daemon
doctor-docker = Docker
doctor-fuse-missing = nicht verfügbar: Komprimierte Speicher können hier nicht bereitgestellt werden
doctor-helper-missing = das Programm slimmy-fs wurde weder neben slimmy noch im PATH gefunden
doctor-fusermount-missing = nicht gefunden; installieren Sie das Paket fuse3
doctor-daemon-running = läuft
doctor-healthy = Alles sieht gesund aus.
doctor-problems = Es wurden Probleme gefunden; siehe die mit ✗ markierten Zeilen.

## Benchmark, Deinstallation, Handbuch

benchmark-missing = das Werkzeug slimmy-bench ist nicht installiert; es gehört zum Quell-Repository (cargo build -p slimmy-benchmarks)
uninstall-managed = { $count ->
    [one] Slimmy verwaltet noch { $count } Verzeichnis:
   *[other] Slimmy verwaltet noch { $count } Verzeichnisse:
}
uninstall-choose = wählen Sie --restore-all, um wieder gewöhnliche Verzeichnisse daraus zu machen, oder --leave-managed, um sie zu lassen, wie sie sind
uninstall-confirm = Den Dienst von Slimmy entfernen und seinen Daemon stoppen?
uninstall-history-exported = Verlauf in { $path } gespeichert.
uninstall-restored = { $path } wiederhergestellt.
uninstall-stopped = Die Deinstallation hält hier an, damit alles erreichbar bleibt. Schaffen Sie Platz oder schließen Sie die Programme, die diese Verzeichnisse benutzen, und versuchen Sie es erneut.
uninstall-done = Der Dienst ist entfernt und der Daemon gestoppt.
uninstall-left-managed = { $count ->
    [one] { $count } Verzeichnis ist noch verwaltet.
   *[other] { $count } Verzeichnisse sind noch verwaltet.
}
uninstall-recovery = Sie bleiben bis zum nächsten Neustart verfügbar. Danach liest sie „slimmy repair“ oder das eigenständige Werkzeug „slimmy-rescue“; behalten Sie eines von beiden.
uninstall-data-kept = Slimmys Daten bleiben in { $path }; sie werden nie für Sie gelöscht.
uninstall-packages = Entfernen Sie die Programme selbst mit dem Werkzeug, mit dem Sie sie installiert haben.
man-written = { $count ->
    [one] { $count } Seite nach { $path } geschrieben.
   *[other] { $count } Seiten nach { $path } geschrieben.
}

## Fehler

error-io = Ein Dateivorgang ist fehlgeschlagen.
error-permission-denied = Zugriff verweigert.
error-not-found = Nicht gefunden.
error-no-space = Nicht genug freier Speicherplatz.
error-config = Die Konfiguration ist nicht gültig.
error-invalid = So lässt sich das nicht ausführen.
error-unsupported = Hier nicht unterstützt.
error-busy = Etwas ist in Benutzung.
error-integrity = Eine Integritätsprüfung ist fehlgeschlagen.
error-cancelled = Abgebrochen.
error-refused = Von einer Sicherheitsregel abgelehnt.
error-protocol = Der Daemon und dieses Programm verstehen einander nicht.
error-docker = Docker hat ein Problem gemeldet.
error-db = Die Zustandsdatenbank hat ein Problem gemeldet.
error-daemon-unavailable = Der Daemon läuft nicht.
hint-busy = Schließen Sie die Programme, die es benutzen, oder warten Sie auf den laufenden Vorgang, und versuchen Sie es erneut.
hint-daemon-unavailable = Starten Sie ihn mit „slimmy daemon start“.
hint-no-space = Es wurde nichts verändert. Schaffen Sie Platz und versuchen Sie es erneut.
hint-protocol = Starten Sie den Daemon neu, damit beide dieselbe Version haben.
hint-integrity = Diese Prüfung hat nichts verändert. Stellen Sie die betroffenen Dateien aus ihrer Quelle wieder her.

## Befehlsbeschreibungen

help-scan = Finden, was Platz belegt, und schätzen, was sich einsparen lässt, ohne etwas zu ändern
help-status = Zeigen, was Slimmy verwaltet, was es gespart hat und was der Daemon tut
help-optimize = Scannen, den Plan zeigen und ihn nach Bestätigung ausführen
help-plan = Den Plan des letzten Scans erstellen und für „slimmy apply“ speichern
help-apply = Den von „slimmy plan“ gespeicherten Plan ausführen
help-projects = Projekte und Verzeichnisse: auflisten, freigeben, ausschließen, wiederherstellen
help-projects-list = Projekte des letzten Scans und von Slimmy verwaltete Verzeichnisse
help-projects-add = Einen Ordner für die automatische Optimierung freigeben
help-projects-exclude = Unter einem Ordner nie etwas anfassen
help-projects-restore = Verwaltete Verzeichnisse wieder zu gewöhnlichen machen
help-compression = Transparente Kompression
help-compression-status = Den aktuellen Zustand und die gemessene Ersparnis zeigen
help-dedup = Deduplizierung
help-dedup-status = Den aktuellen Zustand und die gemessene Ersparnis zeigen
help-daemon = Der Hintergrunddienst
help-daemon-start = Den Hintergrunddienst starten
help-daemon-stop = Ihn stoppen; verwaltete Verzeichnisse bleiben verfügbar
help-daemon-status = Zeigen, was er tut
help-daemon-install = Ihn ab jetzt mit Ihrer Sitzung starten
help-daemon-uninstall = Ihn nicht mehr mit Ihrer Sitzung starten
help-pause = Automatische Arbeit anhalten
help-resume = Automatische Arbeit weiterlaufen lassen
help-docker = Docker und BuildKit: Analyse und gezielte Bereinigung
help-docker-scan = Images, Container, Volumes, Netzwerke und Build-Cache auflisten, mit dem jeweiligen Schutz
help-docker-status = Dockers Platzverbrauch und Empfehlungen zusammenfassen
help-docker-cleanup = Unbenutzte Images und auf Wunsch gestoppte Container und unbenutzte Netzwerke entfernen
help-docker-protect = Zeigen oder ändern, was eine Bereinigung nie entfernt
help-docker-cache = Build-Cache: Verbrauch, Bereinigung und BuildKits eigene automatische Bereinigung
help-docker-cache-status = Den Build-Cache und die Builder zeigen
help-docker-cache-prune = BuildKit bitten, seinen Cache jetzt zu bereinigen
help-docker-cache-gc = BuildKits eigene automatische Bereinigung in Dockers daemon.json einschalten
help-docker-volumes = Volumes auflisten; nur ausdrücklich benannte entfernen
help-history = Was getan wurde, mit gemessenen Größen
help-config = Die Konfiguration lesen oder ändern
help-config-show = Die gesamte Konfiguration ausgeben
help-config-get = Einen Wert ausgeben
help-config-set = Einen Wert ändern; das Ergebnis wird vor dem Speichern geprüft
help-config-path = Ausgeben, wo die Konfigurationsdatei liegt
help-config-rules = Die Erkennungsregeln auflisten, eingebaute und eigene
help-doctor = Prüfen, ob dieser Rechner und diese Installation gesund sind
help-verify = Jeden gespeicherten Block zurücklesen und prüfen
help-repair = Unterbrochene Vorgänge abschließen oder rückgängig machen und verwaltete Verzeichnisse wieder bereitstellen
help-benchmark = Die reproduzierbaren Benchmarks ausführen (braucht das Werkzeug slimmy-bench)
help-uninstall = Das Entfernen von Slimmy vorbereiten, ohne den Zugriff auf Daten zu verlieren
help-completions = Ein Skript für die Shell-Vervollständigung ausgeben
help-man = Die Handbuchseiten schreiben

## Rettungswerkzeug (slimmy-rescue)

rescue-about = Dateien aus einem Slimmy-Speicher holen – ohne Slimmy, seinen Dienst oder seine Datenbank
rescue-help-find = Die Speicher dieses Benutzers auflisten
rescue-help-info = Einen Speicher beschreiben und prüfen, ob seine Struktur lesbar ist
rescue-help-list = Die Dateien eines Speichers auflisten
rescue-help-verify = Jeden Block lesen und mit seiner Prüfsumme vergleichen, ohne etwas zu schreiben
rescue-help-extract = Die Dateien eines Speichers in einen neuen, leeren Ordner kopieren
rescue-none = Kein Slimmy-Speicher gefunden. Durchsucht:
rescue-unknown-origin = Herkunft unbekannt
rescue-state-ready = lesbar
rescue-state-interrupted = Vorgang unterbrochen
rescue-state-in-use = in Benutzung
rescue-in-use = Ein anderes Programm hat diesen Speicher geöffnet, vermutlich um sein Verzeichnis bereitzustellen.
rescue-in-use-hint = Jetzt gelesen, liefert er seinen zuletzt gespeicherten Stand. Hängen Sie das Verzeichnis zuerst aus oder geben Sie --allow-in-use an.
rescue-label-store = Speicher
rescue-label-origin = Gehört zu
rescue-label-created = Erstellt
rescue-format = Format: { $name } Version { $version }, Blöcke zu { $size }
rescue-log = Einträge im Metadatenprotokoll: { $records } (Protokolldateien: { $files })
rescue-log-damaged = Das Metadatenprotokoll ist in Protokolldatei { $file } bei Byte { $offset } beschädigt. Die Dateien werden so gezeigt, wie sie kurz davor waren.
rescue-segments = Gespeicherte Blöcke: { $blocks } (Segmentdateien: { $segments }, { $size } auf der Festplatte)
rescue-torn = Unlesbare Bytes am Ende von Segmenten, ignoriert (unterbrochener Schreibvorgang oder Schaden): { $size }
rescue-segment-error = Segment { $id } konnte nicht gelesen werden: { $error }
rescue-contents = Inhalt: { $files }, { $dirs }, Verknüpfungen: { $links }, { $size }
rescue-missing = In keinem Segment vorhandene Blöcke: { $count }. Die betroffenen Dateien enthalten dort Nullen.
rescue-interrupted = Ein Vorgang an diesem Speicher wurde unterbrochen ({ $operation }). Ist Slimmy noch installiert, schließt „slimmy repair“ ihn ab oder macht ihn rückgängig.
rescue-no-space = Das Extrahieren braucht { $needed }, aber auf { $path } sind nur { $free } frei.
rescue-extracting = Extrahiere nach { $path }
rescue-extracted = Extrahiert: { $files }, { $dirs }, Verknüpfungen: { $links }, { $size } in { $time }.
rescue-damaged = Beschädigte Dateien, mit Nullen, wo ihr Inhalt nicht lesbar war: { $count }
rescue-bad-blocks = unlesbare Blöcke: { $count }
rescue-warnings = Nicht exakt nachgebildet: { $count }
rescue-store-untouched = Der Speicher wurde nur gelesen; darin hat sich nichts geändert.
rescue-move-hint = Prüfen Sie das Ergebnis und verschieben Sie es dann nach { $path }, falls es dorthin gehört.
rescue-verify-ok = Jeder Block von { $files } wurde gelesen und stimmte mit seiner Prüfsumme überein ({ $size }).
