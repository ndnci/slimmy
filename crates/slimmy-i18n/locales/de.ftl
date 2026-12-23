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
notice-compacted = Slimmy hat { $size } zurückgegeben, die gelöschte oder neu geschriebene Dateien noch belegten.
notice-rewritten = { $path } wird ständig neu geschrieben ({ $size } am Tag). Ein gewöhnlicher Ordner passt besser: Slimmy kann ihn wiederherstellen.
notice-action-failed = Slimmy konnte { $path } nicht optimieren. Es blieb unverändert; der Grund steht im Aktivitätsprotokoll.
notice-mount-failed = { $path } konnte nicht eingehängt werden. Die Daten sind sicher; führen Sie „slimmy repair“ aus.
notice-mounts-failed = { $count } verwaltete Ordner konnten nicht eingehängt werden. Die Daten sind sicher; führen Sie „slimmy repair“ aus.
notice-disk-pressure = { $path } ist fast voll: noch { $size } frei.
notice-disk-writes = Auf das Laufwerk { $path } wird viel mehr geschrieben als üblich: etwa { $size } pro Tag. „slimmy disk“ zeigt die Einzelheiten.
notice-disk-wear = Das Laufwerk { $path } nutzt sich ab. „slimmy disk“ zeigt die Einzelheiten.
notice-cycle-failed = Slimmy konnte die Optimierung nicht abschließen. Was nicht ging, blieb unverändert; der Grund steht im Aktivitätsprotokoll.
notice-cycle-started = Slimmy prüft Ihre freigegebenen Ordner.
time-in = in { $span }
time-ago = vor { $span }
time-soon = gleich
time-just-now = gerade eben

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

status-saved = Insgesamt über die Zeit, jeweils damals gemessen: { $size }
status-gain-now = Derzeit gesparter Platz: { $size }
status-loss-now = Die Speicher belegen { $size } mehr als ihre Dateien
status-unmeasured = { $count ->
    [one] 1 Ordner ist nicht mitgezählt: Er ist nicht eingehängt oder wurde von einer älteren Slimmy-Version eingehängt.
   *[other] { $count } Ordner sind nicht mitgezählt: Sie sind nicht eingehängt oder wurden von einer älteren Slimmy-Version eingehängt.
}
status-store-bigger = { $path } belegt { $disk } für { $content } an Dateien
status-waste = Bis zu { $size } können zurückgegeben werden
status-compact-hint = `slimmy compact --all` gibt ihn sofort zurück; der Dienst tut es von selbst, sobald es sich lohnt.
status-rewritten = { $path } wird für einen Speicher zu oft neu geschrieben: { $written } am Tag bei { $content } an Dateien
status-rewritten-hint = `slimmy projects restore { $path }` macht ihn wieder zu einem gewöhnlichen Ordner, den die automatische Optimierung dann in Ruhe lässt.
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
cleanup-not-asked = Niemand ist da, um Löschungen auszuwählen, daher wurde keine ausgewählt. Um welche durchzuführen, führen Sie „slimmy plan --cleanup“ und dann „slimmy apply --only“ mit ihren Nummern aus.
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
action-prune-cache = Mit dem eigenen Werkzeug aufräumen
action-clean-variants = Alte Builds löschen
action-docker-remove = Docker-Ressourcen entfernen
action-docker-build-cache-prune = Docker-Build-Cache bereinigen
action-restore = Wiederherstellen
action-compact = Verdichten
action-fix-access = Ihnen die Dateien zurückgeben
risk-low = gering
risk-medium = mittel
risk-high = hoch
reversibility-reversible = ja
reversibility-content-preserving = ja, Inhalt unberührt
reversibility-requires-downtime = ja, kurze Pause
reversibility-irreversible = nein

reason-active = gerade in Benutzung
reason-deleted-instead = stattdessen gelöscht
reason-rebuilt-on-next-build = in Benutzung: gelöscht, wird es beim nächsten Build neu erzeugt
reason-unmovable = ein Teil gehört einem anderen Benutzer (oft einem Docker-Container)
reason-failed-before = letztes Mal fehlgeschlagen und seitdem unverändert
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
reason-left-alone = ausgelassen: wird für einen Speicher zu oft neu geschrieben
reason-unsupported = auf diesem Dateisystem nicht unterstützt
reason-compressible-content = komprimierbarer Inhalt
reason-unused-regenerable = wiederherstellbar und unbenutzt
reason-worktree-orphaned = sein Worktree wurde aus dem Repository entfernt: nichts baut ihn wieder
reason-worktree-branch-deleted = der Branch seines Worktrees wurde gelöscht, meist nach dem Mergen
reason-rebuildable-cache = Werkzeug-Cache, baut sich selbst neu auf
reason-tool-prune = nur Ungenutztes, durch das Werkzeug selbst
reason-superseded-builds = alte Builds, durch neuere ersetzt und seit einer Woche unbenutzt
estimate-after-run = wird danach gemessen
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
phase-optimize-move = Dateien werden stapelweise verschoben
phase-optimize-verify = Prüfen
phase-optimize-switch = Umschalten
phase-optimize-cleanup = Abschließen
phase-restore-prepare = Vorbereiten
phase-restore-export = Wiederherstellen
phase-restore-verify = Prüfen
phase-restore-switch = Umschalten
phase-compact = Verdichten
phase-repair-search = Suche nach verschobenen Einhängepunkten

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
restore-left-alone = Die automatische Optimierung lässt ihn in Ruhe (automation.skip).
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

compact-offline-note = Ein Verzeichnis ist einen Moment nicht verfügbar, während sein Speicher verdichtet wird. Benutzte Verzeichnisse werden übersprungen.
compact-done = { $path }: { $size } freigegeben.
compact-total = Insgesamt freigegeben: { $size }.
update-checking = Suche nach einer neuen Version…
update-up-to-date = Slimmy { $version } ist die neueste Version.
update-none-published = Auf diesem Kanal wurde noch keine Version veröffentlicht.
update-available = Slimmy { $version } ist verfügbar (installiert: { $current }).
update-notes = Neuerungen: { $url }
update-confirm = Slimmy { $version } jetzt installieren?
update-installing = Slimmy { $version } wird installiert…
update-installed = Slimmy { $version } ist installiert.
update-daemon-restarted = Der Daemon läuft jetzt mit der neuen Version. Verwaltete Verzeichnisse blieben die ganze Zeit erreichbar.
update-daemon-restart-failed = Der Daemon konnte nicht neu gestartet werden ({ $reason }). Starten Sie ihn mit slimmy daemon stop und danach slimmy daemon start neu.
update-how-package = Diese Kopie wurde aus einem Paket installiert. Aktualisieren Sie sie mit:
update-how-page = Diese Kopie wird so aktualisiert, wie sie installiert wurde. Laden Sie die neue Version hier herunter:
update-how-source = Diese Kopie wurde aus dem Quellcode gebaut oder von Hand kopiert. Laden Sie die neue Version hier herunter:
update-check-only = Installieren Sie sie mit slimmy update.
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
repair-elsewhere = { $path }: kein verwalteter Ordner hier. Dieser Ordner wird nur nach verschobenen Einhängepunkten durchsucht.
repair-rolled-back = unterbrochener Vorgang rückgängig gemacht
repair-completed = unterbrochener Vorgang abgeschlossen
repair-returned-incomplete = zurückgelegt, aber einige Dateien gingen bei einer fehlgeschlagenen Verschiebung verloren: mit seinem Werkzeug neu installieren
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
job-compact = Rückgabe von Speicherplatz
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
doctor-disk = Laufwerk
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
error-network = Eine Netzwerkanfrage ist fehlgeschlagen.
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
help-compact = Den Platz von Daten zurückgeben, die verwaltete Verzeichnisse nicht mehr nutzen
help-update = Nach einer neuen Version von Slimmy suchen und sie installieren
help-repair = Unterbrochene Vorgänge abschließen oder rückgängig machen und verwaltete Verzeichnisse wieder bereitstellen
help-tune = Werkzeugeinstellungen, die gar nicht erst Platz belegen
help-tune-list = Die für die Werkzeuge dieses Rechners angebotenen Einstellungen und ihr Zustand
help-tune-apply = Eine in der Konfigurationsdatei des Werkzeugs setzen und den vorherigen Wert merken
help-tune-undo = Den Wert zurücksetzen, der vor Slimmy da war
help-disk = Wie sich die Laufwerke abnutzen und was täglich darauf geschrieben wird
help-disk-trim = Den Laufwerken jetzt melden, welcher Platz frei wurde; das System fragt nach dem Administrator
tune-title = Werkzeugeinstellungen
disk-none = Hier kann kein lokales Laufwerk untersucht werden. Das geht nur unter Linux.
disk-volumes = Volumes: { $paths }
disk-trim-supported = TRIM: unterstützt
disk-trim-blocked = TRIM: Das Laufwerk unterstützt es, aber eine Schicht darüber (meist die Verschlüsselung) gibt es nicht weiter
disk-trim-unsupported = TRIM: nicht unterstützt
disk-wear = Abnutzung: { $percent } der vorgesehenen Lebensdauer verbraucht
disk-wear-unknown = Abnutzung: unbekannt. Das Laufwerk meldet sie nicht, oder UDisks fehlt (ab Version 2.10 für NVMe-Laufwerke).
disk-lifetime-written = Insgesamt geschrieben: { $size }
disk-written-per-day = Täglich geschrieben: durchschnittlich { $size }
disk-written-unknown = Täglich geschrieben: noch nicht bekannt. Der Slimmy-Dienst zählt es über ganze Tage.
disk-slimmy-per-day = Die von Slimmy bereitgestellten Ordner schreiben etwa { $size } pro Tag, auf allen Laufwerken zusammen.
disk-alert-worn = Dieses Laufwerk hat { $percent } seiner vorgesehenen Lebensdauer verbraucht. Sichern Sie Wichtiges und planen Sie den Austausch.
disk-alert-wearing-fast = Dieses Laufwerk nutzt sich schnell ab. Beim bisherigen Tempo verbleibende Monate bis zum Ende der vorgesehenen Lebensdauer: etwa { $months }. Das ist eine Schätzung.
disk-alert-unusual-writes = Es wird viel mehr geschrieben als üblich: etwa { $size } pro Tag in den letzten 3 Tagen, vorher { $usual }.
disk-schedule-on = Das System führt TRIM selbst aus, meist einmal pro Woche.
disk-schedule-off = Das System führt TRIM nicht selbst aus.
disk-schedule-last = Letztes TRIM: { $when }
disk-trim-password = Das System führt TRIM selbst aus und fragt eventuell nach dem Administratorpasswort. Slimmy sieht es nie.
disk-trim-done = TRIM ist fertig. Den Laufwerken als frei gemeldet: { $size }.
disk-trim-hint = { $size } wurden freigegeben. Um es der SSD sofort statt beim nächsten TRIM des Systems zu melden: slimmy disk trim
tune-empty = Für die Werkzeuge dieses Rechners wird keine Einstellung angeboten.
tune-applied = { $id }: in { $file } gesetzt. „slimmy tune undo { $id }“ stellt den vorherigen Wert wieder her.
tune-undone = { $id }: { $file } ist wie vorher.
tune-column-id = Einstellung
tune-column-setting = Wirkung
tune-column-state = Zustand
tune-state-available = nicht gesetzt
tune-state-applied = von Slimmy gesetzt
tune-state-already = bereits von Ihnen gesetzt
tune-note = Jede Einstellung ändert einen einzigen Schlüssel in der Datei des Werkzeugs; der Rest bleibt erhalten.
tuning-rust-dev-line-tables-only = Kleinere Rust-Debug-Builds
tuning-rust-dev-line-tables-only-detail = Debug-Builds behalten die Zeilennummern für Backtraces und lassen die übrigen Debug-Informationen weg, die Build-Ausgabe wird kleiner. Debugger zeigen weniger Variablen. Gilt für jedes Projekt, vor dessen eigener Cargo.toml.
tuning-javascript-yarn-global-cache = Ein Yarn-Cache für alle Projekte
tuning-javascript-yarn-global-cache-detail = Yarn 2 und 3 legen jedes Paket in den .yarn/cache jedes Projekts; dies teilt stattdessen einen Cache. Yarn 4 tut das schon. Die .yarnrc.yml eines Projekts entscheidet weiterhin für dieses.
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
rescue-shared = gemeinsamer Speicher, { $count ->
    [one] ein Ordner
   *[other] { $count } Ordner
}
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
rescue-move-member-hint = Prüfen Sie { $folder } und verschieben Sie es dann nach { $path }, falls es dorthin gehört.
rescue-verify-ok = Jeder Block von { $files } wurde gelesen und stimmte mit seiner Prüfsumme überein ({ $size }).

## Desktop application (slimmy-desktop)

desk-on = An
desk-off = Aus
desk-loading = Wird geladen…
desk-loading-detail = Slimmys Zustand auf diesem Computer wird gelesen.
desk-load-failed = Slimmys Zustand konnte nicht gelesen werden
desk-starting = Wird gestartet…
desk-saved = Gespeichert.
desk-done = Erledigt.
desk-dismiss = Schließen
desk-close = Schließen
desk-collapse = Einklappen
desk-expand = Ausklappen
desk-notifications = Benachrichtigungen
desk-action-failed = Das hat nicht geklappt
desk-open-activity = Aktivität öffnen
desk-waiting-daemon = Startet, sobald die automatische Prüfung fertig ist.
desk-cancel = Abbrechen
desk-continue = Fortsetzen
desk-pause = Pausieren
desk-resume = Fortsetzen
desk-retry = Erneut versuchen
desk-refresh = Aktualisieren
desk-enable = Einschalten
desk-remove = Entfernen
desk-remove-item = { $item } entfernen
desk-add = Hinzufügen
desk-add-to = Zu „{ $list }“ hinzufügen
desk-browse = Ordner wählen…
desk-back = Zurück
desk-next = Weiter
desk-skip = Einrichtung überspringen
desk-finish = Fertig
desk-get-started = Los geht's
desk-none = Keine
desk-auto = Automatisch
desk-never = Nie
desk-unlimited = Unbegrenzt
desk-available = verfügbar
desk-unavailable = nicht verfügbar
desk-idle = untätig
desk-estimate = Schätzung
desk-list-empty = Noch nichts.
desk-search = Projekte suchen
desk-search-placeholder = Name oder Pfad
desk-path = Ordner
desk-path-placeholder = ~/Projekte
desk-pattern = Muster
desk-pattern-placeholder = **/vendor/**
desk-docker-protect-input = Label, Image oder Compose-Projekt
desk-docker-protect-placeholder = com.example.keep oder postgres:*
desk-filter = Filter
desk-sort = Sortieren nach
desk-reveal = Im Dateimanager zeigen
desk-see-all = Alle anzeigen
desk-version = Version

desk-nav = Bereiche
desk-nav-dashboard = Übersicht
desk-nav-projects = Projekte
desk-nav-docker = Docker
desk-nav-storage = Speicher
desk-nav-activity = Aktivität
desk-nav-settings = Einstellungen

desk-daemon = Hintergrunddienst
desk-daemon-active = Aktiv
desk-daemon-working = Arbeitet
desk-daemon-paused = Pausiert
desk-daemon-holding = Wartet
desk-daemon-manual = Automatik aus
desk-daemon-off = Läuft nicht
desk-daemon-off-detail = Der Hintergrunddienst läuft nicht: Nichts geschieht automatisch.
desk-daemon-start = Starten
desk-daemon-job = { $job }, gestartet { $time } durch { $origin }
desk-origin-schedule = den Zeitplan
desk-origin-cli = die Kommandozeile
desk-origin-desktop = diese Anwendung
desk-until = bis { $time }
desk-until-resumed = bis Sie fortsetzen
desk-next-cycle = nächste Prüfung { $time }
desk-pause-hour = Eine Stunde pausieren
desk-pause-hour-detail = Eine Stunde lang keine automatische Arbeit; danach geht es von selbst weiter.
desk-pause-forever-detail = Keine automatische Arbeit, bis Sie sie fortsetzen.
desk-paused-for = { $minutes ->
    [one] Die automatische Arbeit ist für { $minutes } Minute pausiert.
   *[other] Die automatische Arbeit ist für { $minutes } Minuten pausiert.
}
desk-service = Mit der Sitzung starten
desk-service-running = Von Ihrer Sitzung gestartet
desk-service-installed = Startet mit Ihrer Sitzung
desk-service-not-installed = Startet nicht mit Ihrer Sitzung
desk-service-unavailable = Hier gibt es keinen Dienstverwalter
desk-service-install = Mit meiner Sitzung starten
desk-service-uninstall = Nicht mehr mit meiner Sitzung starten

desk-job-scan = Analyse läuft
desk-job-plan = Plan wird erstellt
desk-job-optimize = Optimierung läuft
desk-job-fix-access = Ordner werden zurückgegeben
desk-job-restore = Wiederherstellung läuft
desk-job-repair = Reparatur läuft
desk-job-verify = Prüfung läuft
desk-job-compact = Platz wird zurückgegeben
desk-job-compact-failed = Der Platz konnte nicht zurückgegeben werden
desk-job-trim = TRIM läuft
desk-job-docker = Docker wird analysiert
desk-job-docker-cleanup = Docker wird aufgeräumt
desk-job-docker-cache-prune = Build-Cache wird bereinigt
desk-job-scan-failed = Die Analyse ist fehlgeschlagen
desk-job-plan-failed = Der Plan konnte nicht erstellt werden
desk-job-optimize-failed = Die Optimierung ist fehlgeschlagen
desk-job-fix-access-failed = Die Ordner konnten nicht zurückgegeben werden
desk-job-restore-failed = Die Wiederherstellung ist fehlgeschlagen
desk-job-repair-failed = Die Reparatur ist fehlgeschlagen
desk-job-verify-failed = Die Prüfung ist fehlgeschlagen
desk-job-trim-failed = TRIM wurde nicht ausgeführt
desk-job-docker-failed = Docker konnte nicht analysiert werden
desk-job-docker-cleanup-failed = Das Aufräumen von Docker ist fehlgeschlagen
desk-job-docker-cache-prune-failed = Der Build-Cache konnte nicht bereinigt werden
desk-job-paused = An einem sicheren Punkt pausiert
desk-cancelling = Wird am nächsten sicheren Punkt angehalten…
desk-files-scanned = { $count ->
    [one] { $count } Datei untersucht
   *[other] { $count } Dateien untersucht
}
desk-files-processed = { $count ->
    [one] { $count } Datei verarbeitet
   *[other] { $count } Dateien verarbeitet
}
desk-rate = { $size }/s
desk-saved-so-far = bisher { $size } gespart
desk-errors = { $count ->
    [one] { $count } Fehler
   *[other] { $count } Fehler
}

desk-scan-done = Analyse abgeschlossen
desk-scan-partial = Analyse vorzeitig beendet: Die Zahlen sind unvollständig
desk-scan-done-detail = { $projects ->
    [one] { $projects } Projekt, { $size } an Abhängigkeiten, Builds und Caches, in { $time }.
   *[other] { $projects } Projekte, { $size } an Abhängigkeiten, Builds und Caches, in { $time }.
}
desk-optimize-done = Optimierung abgeschlossen
desk-optimize-partial = Optimierung mit Fehlern beendet
desk-optimize-done-detail = { $failed ->
    [0] { $saved } gespart und { $freed } freigegeben, auf der Platte gemessen, in { $time }.
    [one] { $saved } gespart und { $freed } freigegeben, auf der Platte gemessen, in { $time }. { $failed } Aktion ist fehlgeschlagen; nichts ging verloren.
   *[other] { $saved } gespart und { $freed } freigegeben, auf der Platte gemessen, in { $time }. { $failed } Aktionen sind fehlgeschlagen; nichts ging verloren.
}
desk-optimize-saved-detail = { $failed ->
    [0] { $saved } gespart, auf der Platte gemessen, in { $time }.
    [one] { $saved } gespart, auf der Platte gemessen, in { $time }. { $failed } Aktion ist fehlgeschlagen; nichts ging verloren.
   *[other] { $saved } gespart, auf der Platte gemessen, in { $time }. { $failed } Aktionen sind fehlgeschlagen; nichts ging verloren.
}
desk-restore-done = { $count ->
    [one] { $count } Verzeichnis wiederhergestellt
   *[other] { $count } Verzeichnisse wiederhergestellt
}
desk-repair-done = { $count ->
    [one] { $count } Verzeichnis geprüft und bereitgestellt
   *[other] { $count } Verzeichnisse geprüft und bereitgestellt
}
desk-verify-ok = { $count ->
    [one] { $count } Verzeichnis geprüft: Jeder Block stimmt
   *[other] { $count } Verzeichnisse geprüft: Jeder Block stimmt
}
desk-verify-damaged = Es wurden Schäden gefunden
desk-cancelled = Angehalten
desk-cancelled-detail = An einem sicheren Punkt angehalten. Alles ist wie vor dem laufenden Schritt.
desk-docker-cleaned = { $count ->
    [one] { $count } Docker-Ressource entfernt, { $size } freigegeben (gemessen)
   *[other] { $count } Docker-Ressourcen entfernt, { $size } freigegeben (gemessen)
}
desk-docker-refused = { $count ->
    [one] { $count } blieb erhalten: Docker hat abgelehnt oder sie wurde verwendet.
   *[other] { $count } blieben erhalten: Docker hat abgelehnt oder sie wurden verwendet.
}
desk-docker-cache-pruned = Build-Cache bereinigt: { $size } freigegeben (gemessen)
desk-notice-scanned = Analyse abgeschlossen: etwa { $size } ließen sich sparen, ohne etwas zu löschen.
desk-notice-update = Slimmy { $version } ist verfügbar.

desk-scan = Analysieren
desk-scan-detail = Ihre Ordner erneut untersuchen. Liest nur; ändert nichts.
desk-scan-my-computer = Meinen Computer analysieren
desk-review-title = Plan prüfen
desk-tune-title = Verschwendung an der Quelle vermeiden
desk-tune-detail = Einstellungen Ihrer Werkzeuge, die gar nicht erst Platz belegen. Jede ändert eine einzige Zeile in der Datei des Werkzeugs und lässt sich rückgängig machen.
desk-tune-apply = Anwenden
desk-tune-undo = Rückgängig
desk-tune-applied = Einstellung angewendet.
desk-tune-undone = Einstellung zurückgesetzt.
desk-tune-is-applied = Von Slimmy angewendet.
desk-review-detail = Noch hat sich nichts geändert. Wählen Sie, was Slimmy tun darf, prüfen Sie die Liste und optimieren Sie dann.
desk-review-and-optimize = Prüfen und optimieren
desk-ready-title =
    { $count ->
    [one] ≈ { $size } lassen sich in { $count } Ordner sparen
    *[other] ≈ { $size } lassen sich in { $count } Ordnern sparen
    }
desk-review-step-allow = Was Slimmy tun darf
desk-review-step-allow-detail = Vor dem letzten Schritt ändert sich nichts.
desk-review-step-folders = Ordner
desk-review-step-folders-detail = Komprimiert oder geteilt bleibt jede Datei, wo sie ist, und alles lässt sich rückgängig machen.
desk-review-step-deletions = Löschungen
desk-review-step-deletions-detail = Gelöscht wird nur, was Sie ankreuzen. Es lässt sich neu erzeugen, aber nicht rückgängig machen.
desk-review-step-confirm = Bestätigen
desk-review-step-confirm-detail = Wie die Ordner verschoben werden und was jede Festplatte zurückbekommen sollte.
desk-plan-preparing = Der Plan wird aus dem letzten Scan erstellt.
desk-last-scan = Letzte Analyse { $time }
desk-no-scan-yet = Noch keine Analyse
desk-first-scan = Herausfinden, was sich sparen lässt
desk-first-scan-detail = Eine Analyse liest nur: Sie misst Abhängigkeiten, Builds und Caches und schätzt, was Komprimierung und Teilen sparen würden.
desk-rule-warnings = { $count ->
    [0] Alle Regeln geladen
    [one] { $count } Regeldatei konnte nicht gelesen werden; siehe „slimmy config rules“.
   *[other] { $count } Regeldateien konnten nicht gelesen werden; siehe „slimmy config rules“.
}

desk-stat-storage = Speicher
desk-stat-free = { $size } frei
desk-stat-managed = Von Slimmy verwaltet
desk-stat-managed-detail = { $count ->
    [one] { $count } Verzeichnis mit { $size }
   *[other] { $count } Verzeichnisse mit { $size }
}
desk-stat-saved = Insgesamt über die Zeit
desk-stat-gain = Derzeit gespart
desk-stat-loss = Derzeit verloren
desk-stat-gain-detail = bis zu { $size } können zurückgegeben werden
desk-stat-saved-detail = Komprimierung { $compression }, Teilen { $dedup }, gemessen
desk-stat-freed = Durch Löschen freigegeben
desk-stat-freed-detail = wiederherstellbare Inhalte, die Sie löschen ließen
desk-stat-remaining = Noch einsparbar
desk-stat-remaining-detail = geschätzt aus der letzten Analyse
desk-stat-sizes = Größe auf der Platte
desk-stat-sizes-detail = { $logical } Dateiinhalt
desk-stat-projects = Projekte
desk-stat-projects-detail = { $count } optimiert

desk-chart-title = Speicher im Zeitverlauf
desk-chart-label = Im Zeitverlauf gesparter und freigegebener Speicher, gemessen: { $size } insgesamt
desk-chart-empty = Die Kurve erscheint nach den ersten Optimierungen.
desk-ecosystems-title = Nach Ökosystem
desk-ecosystems-legend = Auf der Platte · einsparbar (Schätzung)
desk-ecosystems-empty = Analysieren Sie, um zu sehen, wohin der Speicher geht.
desk-health-title = Zustand des Speichers
desk-health-nothing = Noch nichts verwaltet
desk-health-ok = { $count ->
    [one] { $count } Verzeichnis wird normal bereitgestellt
   *[other] { $count } Verzeichnisse werden normal bereitgestellt
}
desk-health-problems = { $count ->
    [one] { $count } Verzeichnis braucht Aufmerksamkeit
   *[other] { $count } Verzeichnisse brauchen Aufmerksamkeit
}
desk-native-compression = Dateisystem-Komprimierung
desk-repair = Reparieren
desk-repair-detail = Unterbrochene Vorgänge abschließen oder zurücknehmen und jedes verwaltete Verzeichnis wieder bereitstellen.
desk-recent-title = Letzte Aktivität

desk-allow-compression = Komprimieren
desk-allow-compression-detail = Dateien bleiben, wo sie sind, und lesen sich gleich; sie brauchen weniger Platz. Umkehrbar.
desk-allow-dedup = Identische Dateien teilen
desk-allow-dedup-detail = Identische Dateien teilen sich ihren Speicher und bleiben unabhängig. Umkehrbar.
desk-allow-cleanup = Wiederherstellbare Inhalte löschen
desk-allow-cleanup-detail = Nur was Ihre Werkzeuge neu erzeugen (Abhängigkeiten, Builds). Nicht umkehrbar; einzeln ausgewählt.
desk-category-compression = { $count ->
    [one] Komprimierung · { $count } Verzeichnis
   *[other] Komprimierung · { $count } Verzeichnisse
}
desk-category-dedup = { $count ->
    [one] Teilen · { $count } Gruppe
   *[other] Teilen · { $count } Gruppen
}
desk-category-cleanup = { $count ->
    [one] Löschen · { $count } Verzeichnis
   *[other] Löschen · { $count } Verzeichnisse
}
desk-category-docker = { $count ->
    [one] Docker · { $count } Aktion
   *[other] Docker · { $count } Aktionen
}
desk-category-not-allowed = Oben nicht erlaubt: Diese bleiben unverändert.
desk-allow-docker = Ungenutzte Docker-Daten entfernen
desk-allow-docker-detail = Images, gestoppte Container und Build-Cache, die nichts verwendet. Volumes werden nie angerührt. Einzeln ausgewählt.
desk-category-access = { $count ->
    [one] Zugriff · { $count } Verzeichnis
   *[other] Zugriff · { $count } Verzeichnisse
}
desk-cleanup-summary = { $count ->
    [one] { $count } Verzeichnis ({ $size }) wird gelöscht.
   *[other] { $count } Verzeichnisse ({ $size }) werden gelöscht.
}
desk-nothing-selected = Nichts ausgewählt: Haken Sie im Plan unten an, was geschehen soll.
desk-undo = Rückgängig: { $value }
desk-irreversible = Nicht umkehrbar
desk-no-plan = Noch kein Plan
desk-no-plan-detail = Analysieren Sie oder erstellen Sie eine Vorschau aus der letzten Analyse.
desk-plan-empty-detail = Alles Gefundene ist schon optimiert, in Gebrauch, geschützt oder zu klein, um sich zu lohnen.
desk-plan-total = { $count ->
    [one] { $count } Aktion, etwa { $size }
   *[other] { $count } Aktionen, etwa { $size }
}
desk-optimize-now = Jetzt optimieren
desk-optimize-amount = Optimieren ≈ { $size }
desk-optimize-project = Jetzt optimieren
desk-optimize-project-detail = Wählt aus, was in diesem Projekt Platz spart, ohne etwas zu löschen; bestätigt wird auf der Übersicht. Die automatische Prüfung täte es, sobald das Projekt ruht.
desk-fix-access-hint = Ein Teil dieses Ordners gehört einem anderen Benutzer, meist root, weil ein Docker-Container ihn erzeugt hat. Um das zu vermeiden, starten Sie den Container mit Ihrem Benutzer (user: "$UID:$GID" in Compose).
desk-fix-access-detail = Macht Sie wieder zum Eigentümer dieses Ordners. Das System fragt nach dem Administratorpasswort; Slimmy sieht es nie.
desk-fix-all = Alle zurückgeben ({ $count })
desk-fix-all-detail = Gibt Ihnen alle Ordner, die nicht verschoben werden konnten, auf einmal zurück. Das System fragt höchstens einmal nach dem Administratorpasswort, und nur wenn ein Teil einem anderen Benutzer gehört.
desk-fixed =
    { $count ->
    [one] { $count } Ordner gehört wieder Ihnen
    *[other] { $count } Ordner gehören wieder Ihnen
    }
desk-fixed-password =
    { $count ->
    [one] { $count } brauchte das Administratorpasswort; die anderen mussten nur wieder geöffnet werden.
    *[other] { $count } brauchten das Administratorpasswort; die anderen mussten nur wieder geöffnet werden.
    }
desk-optimize-them = Jetzt optimieren

desk-projects-empty = Noch keine Projekte
desk-projects-subtitle = { $count ->
    [one] { $count } Projekt, gefunden bei der Analyse vom { $time }
   *[other] { $count } Projekte, gefunden bei der Analyse vom { $time }
}
desk-filter-all = Alle
desk-filter-optimized = Optimiert
desk-filter-savable = Einsparbar
desk-filter-protected = Geschützt
desk-sort-size = Größe
desk-sort-savings = Ersparnis
desk-sort-name = Name
desk-sort-activity = Aktivität
desk-state-protected = geschützt
desk-state-optimized = optimiert
desk-state-approved = noch nicht optimiert
desk-no-match = Kein Projekt passt
desk-no-match-detail = Ändern Sie die Suche oder den Filter.
desk-logical = { $size } Inhalt
desk-before-after = Vorher → nachher
desk-saved-measured = { $size } gespart, gemessen
desk-directories = Verzeichnisse
desk-approve = Für die Automatik freigeben
desk-unapprove = Aus der Automatik nehmen
desk-approve-detail = Der Hintergrunddienst darf hier Dateien komprimieren und teilen, niemals löschen.
desk-protect = Nie anfassen
desk-unprotect = Wieder erlauben
desk-protect-detail = Slimmy ändert in diesem Ordner niemals etwas.
desk-restore-confirm-title = { $path } wiederherstellen?
desk-restore-confirm-body = Es wird wieder ein gewöhnliches Verzeichnis mit genau denselben Dateien. Während des Zurückverschiebens ist es kurz nicht verfügbar und braucht seine volle Größe an freiem Platz.
desk-tech-target = Regel { $rule } · { $ecosystem } · wiederherstellbar: { $regenerable } · Inhalt { $logical } · geteilt { $shared } · { $files } Dateien · Hinweis { $evidence }
desk-tech-project = Git: { $git } · Worktree: { $worktree } · Monorepo: { $monorepo } · Manifeste: { $manifests }
desk-tech-managed = Gespeichert in { $location } · { $codec } Stufe { $level } · { $files } Dateien · seit { $created }

desk-docker-off = Docker-Unterstützung ist aus
desk-docker-subtitle = Images, Container, Volumes und Build-Cache, nur gelesen bis zum Aufräumen.
desk-docker-analyze = Docker analysieren
desk-docker-analyze-title = Docker-Platzverbrauch analysieren
desk-docker-analyze-detail = Slimmy liest, was Docker enthält und was es verwendet. Nichts wird ohne Ihre Bestätigung entfernt, Volumes nie.
desk-docker-failed = Docker konnte nicht gelesen werden
desk-docker-header = Docker { $version } · Kontext { $context } · gelesen { $time }
desk-docker-tab-overview = Übersicht
desk-docker-tab-images = Images
desk-docker-tab-containers = Container
desk-docker-tab-volumes = Volumes
desk-docker-tab-build-cache = Build-Cache
desk-docker-tab-builders = Builder
desk-docker-tab-policies = Aufbewahrung
desk-docker-tab-protected = Geschützt
desk-docker-tab-cleanup = Aufräum-Vorschau
desk-docker-images-detail = { $count } Images, { $unused } nur in ungenutzten
desk-docker-containers-detail = { $count } Container, { $stopped } gestoppt
desk-docker-volumes-detail = { $count } Volumes, { $unused } ungenutzt
desk-docker-cache-detail = { $size } in Gebrauch
desk-docker-engine = Engine
desk-docker-kind = Art
desk-docker-desktop = Docker Desktop
desk-docker-rootless = Rootless Docker
desk-docker-engine-kind = Docker Engine
desk-storage-driver = Speichertreiber
desk-root-dir = Datenverzeichnis
desk-log-driver = Log-Treiber
desk-endpoint = Endpunkt
desk-exclusive = Nur eigene
desk-writable = Geschrieben
desk-compose = Compose-Projekt
desk-current = Aktuell
desk-configured = eingerichtet
desk-not-configured = keine
desk-buildx-missing = Docker Buildx ist nicht installiert: Builder können nicht aufgelistet werden.
desk-docker-cache-prune = Build-Cache bereinigen
desk-docker-clean = Aufräumen
desk-docker-opt-images = Ungenutzte Images
desk-docker-opt-containers = Gestoppte Container
desk-docker-opt-networks = Ungenutzte Netzwerke
desk-docker-opt-build-cache = Build-Cache über dem Budget oder älter als die Grenze
desk-cfg-docker-image-min-age-hours = Images behalten, die jünger sind als
desk-cfg-docker-keep-versions-per-repository = Behaltene Versionen pro Repository
desk-cfg-docker-build-cache-budget-bytes = Budget des Build-Caches
desk-cfg-docker-build-cache-min-age-hours = Build-Cache behalten, der jünger ist als
desk-cfg-docker-prune-stopped-containers = Gestoppte Container entfernen
desk-cfg-docker-prune-unused-networks = Ungenutzte Netzwerke entfernen

desk-storage-subtitle = Platten, was ihre Dateisysteme können, und jedes von Slimmy verwaltete Verzeichnis.
desk-volume-usage = { $used } von { $total } belegt · { $free } frei
desk-read-only = schreibgeschützt
desk-removable = wechselbar
desk-network = Netzwerk
desk-cap-compression = Komprimierung
desk-cap-reflink = Copy-on-Write
desk-cap-fuse = FUSE
desk-cap-sparse = Sparse-Dateien
desk-cap-dedupe-range = Extent-Teilung
desk-cap-hardlinks = harte Links
desk-cap-per-directory = Komprimierung pro Ordner
desk-backends = Verfahren
desk-stability-validated = bereit
desk-stability-experimental = experimentell
desk-stability-unavailable = nicht hier
desk-backend-reason-not-btrfs = kein Btrfs-Dateisystem
desk-backend-reason-volume-not-writable = schreibgeschützt oder entfernt
desk-backend-reason-dataset-wide-setting = eine Einstellung für das ganze Dataset, Ihnen überlassen
desk-backend-reason-not-ntfs = kein NTFS-Volume unter Windows
desk-backend-reason-linux-only = nur Linux
desk-backend-reason-fuse-not-available = FUSE ist nicht verfügbar
desk-backend-reason-native-compression-preferred = das Dateisystem komprimiert selbst
desk-backend-reason-no-atomic-extent-sharing = keine sichere Extent-Teilung
desk-backend-reason-no-copy-on-write = kein Copy-on-Write
desk-no-volumes = Keine Platte gefunden
desk-no-volumes-detail = Slimmy konnte die eingehängten Dateisysteme nicht auflisten.
desk-managed-title = Verwaltete Verzeichnisse
desk-disks-title = Zustand der Laufwerke
desk-trim-now = TRIM jetzt ausführen
desk-content = Inhalt
desk-verify = Prüfen
desk-compact = Verdichten
desk-compact-detail = Gibt den Platz zurück, den gelöschte und neu geschriebene Dateien in den Speichern noch belegen. Keine Datei ändert sich, und die Ordner bleiben nutzbar.
desk-compact-done = { $size } zurückgegeben
desk-compact-nothing = Nichts Lohnendes zurückzugeben
desk-rewritten-detail = Komprimierung bringt dort wenig und nutzt den Datenträger ab. Wiederhergestellt wird er ein gewöhnlicher Ordner, den die automatische Optimierung in Ruhe lässt.
desk-left-alone = Ausgelassene Ordner
desk-restore-all = Alles wiederherstellen
desk-restore-all-body = Jedes verwaltete Verzeichnis wird wieder ein gewöhnliches Verzeichnis. Jedes braucht seine volle Größe an freiem Platz; Verzeichnisse in Gebrauch werden übersprungen.
desk-fuse-missing = FUSE ist nicht verfügbar: Komprimierte Verzeichnisse können auf diesem Computer nicht bereitgestellt werden.

desk-activity-subtitle = Was läuft, was geplant ist, und jedes Ergebnis, gemessen.
desk-export-csv = Als CSV exportieren
desk-now-title = Jetzt
desk-no-job = In dieser Anwendung läuft nichts.
desk-scheduled = Geplant
desk-last-cycle = Letzte automatische Prüfung
desk-interrupted-title = Unterbrochene Vorgänge
desk-interrupted-detail = Diese Verzeichnisse wurden gerade verschoben, als etwas abbrach. Ihre Daten sind sicher; die Reparatur schließt jeden Vorgang ab oder nimmt ihn zurück.
desk-history-all = Alle
desk-history-done = Erledigt
desk-history-failed = Fehlgeschlagen
desk-history-cancelled = Angehalten
desk-failures = { $count } von { $total } Vorgängen fehlgeschlagen
desk-diagnostics = Diagnose
desk-config-file = Konfigurationsdatei
desk-data-dir = Daten
desk-rules-dir = Regeln
desk-rules = Regeln
desk-fuse = FUSE
desk-open-logs = Log-Ordner öffnen
desk-open-data = Datenordner öffnen
desk-logs-journal = Wenn Ihre Sitzung den Hintergrunddienst startet, steht sein Log im Systemjournal (journalctl --user -u slimmy).
desk-log-tail = Letzte Log-Zeilen

desk-settings-subtitle = Änderungen gelten sofort und erreichen den Hintergrunddienst.
desk-settings-general = Allgemein
desk-settings-automation = Automatik
desk-settings-locations = Analyse-Orte
desk-settings-exclusions = Ausschlüsse
desk-settings-backends = Speicherverfahren
desk-settings-compression = Komprimierung
desk-settings-dedup = Deduplizierung
desk-settings-docker = Docker
desk-settings-performance = Leistung
desk-settings-notifications = Benachrichtigungen
desk-settings-appearance = Darstellung
desk-settings-language = Sprache
desk-settings-privacy = Datenschutz
desk-settings-updates = Aktualisierungen
desk-settings-advanced = Erweitert
desk-settings-recovery = Wiederherstellung
desk-settings-general-detail = Der Hintergrunddienst erledigt die automatische Arbeit; diese Anwendung zeigt sie nur an und gibt ihm Aufträge. Das Schließen der Anwendung hält ihn nie an.
desk-settings-automation-detail = Die automatische Arbeit komprimiert und teilt nur Dateien, nur in freigegebenen Ordnern, und löscht nie etwas.
desk-settings-locations-detail = Wo Analysen nach Projekten und Caches suchen.
desk-settings-exclusions-detail = Geschützte Ordner werden nie verändert. Muster blenden Pfade ganz aus den Analysen aus.
desk-settings-backends-detail = Wie Slimmy komprimiert, hängt vom Dateisystem ab. Bereite Verfahren sind durch End-to-End-Tests abgedeckt; experimentelle müssen Sie selbst einschalten.
desk-settings-compression-detail = Höhere Stufen sparen mehr und kosten beim Schreiben mehr Rechenzeit. Lesen bleibt auf jeder Stufe schnell.
desk-settings-performance-detail = Die automatische Arbeit tritt zurück, wenn der Computer beschäftigt ist, im Akkubetrieb läuft oder wenig Speicher hat.
desk-settings-language-detail = Die Oberfläche wechselt sofort. „Automatisch“ folgt dem System.
desk-settings-advanced-detail = All das steht auch in der Konfigurationsdatei und ist über „slimmy config“ erreichbar.
desk-settings-recovery-detail = Wenn etwas schiefging (Absturz, volle Platte), bringen diese Aktionen jedes verwaltete Verzeichnis in einen bekannten Zustand zurück.
desk-show-onboarding = Willkommensführung erneut zeigen
desk-scan-roots = Zu analysierende Ordner
desk-exclude-patterns = Von Analysen ausgeschlossene Muster
desk-experimental-warning = Experimentelle Verfahren sind an echten Arbeitslasten noch nicht erprobt. Behalten Sie Sicherungen von Wichtigem.
desk-see-storage = Verfahren jeder Platte anzeigen
desk-codec-zstd = Zstandard (ausgewogen)
desk-codec-lz4 = LZ4 (am schnellsten)
desk-codec-none = Keine
desk-theme-auto = Wie das System
desk-theme-light = Hell
desk-theme-dark = Dunkel
desk-language-auto = Automatisch
desk-privacy-title = Keine Telemetrie
desk-privacy-detail = Slimmy sammelt nichts und sendet nichts über Sie. Seine einzige Netzwerkanfrage ist die Suche nach Aktualisierungen, wenn Sie sie anfordern oder einschalten.
desk-settings-updates-detail = Slimmy sucht nur dann nach neuen Versionen, wenn Sie es verlangen, oder einmal am Tag, wenn Sie das unten einschalten. Es fragt GitHub nach der Liste der Versionen und sendet nichts über diesen Computer.
desk-cfg-updates-check-automatically = Automatisch nach neuen Versionen suchen
desk-cfg-updates-check-automatically-detail = Einmal am Tag, solange die Anwendung geöffnet ist.
desk-cfg-updates-channel = Angebotene Versionen
desk-update-channel-auto = Empfohlen
desk-update-channel-stable = Nur stabile
desk-update-channel-pre-release = Auch Vorabversionen
desk-update-installed-version = Installierte Version
desk-update-check = Jetzt prüfen
desk-update-checking = Wird geprüft…
desk-update-last-checked = Zuletzt geprüft: { $date }
desk-update-install = { $version } installieren
desk-update-installing = { $version } wird installiert…
desk-update-restart = Slimmy { $version } ist installiert. Starten Sie die Anwendung neu, um sie zu verwenden.
desk-update-open-page = Download-Seite öffnen
desk-update-copy-command = Befehl kopieren
desk-update-copied = Befehl kopiert.
desk-update-failed = Die Aktualisierung ist fehlgeschlagen: { $reason }
desk-clear-history = Verlauf löschen
desk-open-config = Konfigurationsdatei öffnen
desk-open-rules = Regelordner öffnen
desk-cli-hint = Jede Einstellung hier gibt es auch auf der Kommandozeile: „slimmy config set Schlüssel Wert“.
desk-rescue-title = Falls Slimmy selbst nicht mehr startet
desk-rescue-detail = Das eigenständige Werkzeug „slimmy-rescue“ liest einen Speicher direkt und extrahiert seine Dateien, ohne Daemon, Datenbank oder FUSE.
desk-tray-unavailable = Kein Symbol im Infobereich in dieser Sitzung
desk-tray-unavailable-detail = Diese Arbeitsumgebung zeigt keine Symbole im Infobereich. Unter GNOME fügt die Erweiterung AppIndicator sie hinzu; Slimmy installiert sie nie für Sie. Das Schließen des Fensters beendet die Anwendung; der Hintergrunddienst läuft weiter.

desk-cfg-automation-enabled = Automatische Optimierung
desk-cfg-automation-enabled-detail = Dateien in freigegebenen Ordnern komprimieren und teilen, wenn der Computer untätig ist.
desk-cfg-automation-compress = Komprimieren
desk-cfg-automation-dedup = Identische Dateien teilen
desk-cfg-automation-adopt-cold = Nur lange ruhende Verzeichnisse verschieben
desk-cfg-automation-adopt-cold-detail = Ein: Nur Verzeichnisse, die lange unverändert sind (standardmäßig 30 Tage), kommen in einen komprimierten Speicher. Aus: auch solche, die seit einigen Stunden unverändert sind. Ein benutztes Verzeichnis wird nie verschoben, und alle bleiben am selben Ort.
desk-cfg-automation-scan-interval-minutes = Prüfen alle
desk-cfg-automation-disk-pressure-percent = Warnen, wenn der freie Platz fällt unter
desk-cfg-automation-act-on-disk-pressure = Früher handeln, wenn ein Datenträger fast voll ist
desk-cfg-automation-act-on-disk-pressure-detail = Unter der obigen Schwelle werden Ordner, die 15 Minuten unberührt blieben, ohne Warten komprimiert, und der Dienst prüft jede halbe Stunde. Ordner in Benutzung werden nie angefasst.
desk-cfg-automation-compact = Speicherplatz automatisch zurückgeben
desk-cfg-automation-compact-detail = Gelöschte und neu geschriebene Dateien belegen in den komprimierten Speichern noch Platz. Slimmy gibt ihn zurück, sobald es sich lohnt, auch wenn die automatische Optimierung aus ist. Die Ordner bleiben nutzbar.
desk-cfg-automation-managed-quota-bytes = Höchstens von Slimmy verwalteter Platz
desk-cfg-scan-estimate-compression = Komprimierung bei Analysen schätzen
desk-cfg-scan-estimate-compression-detail = Liest Stichproben von Dateien, um Einsparungen zu schätzen. Langsamere Analysen, bessere Schätzungen.
desk-cfg-scan-hot-window-secs = Als in Gebrauch gelten, wenn geändert innerhalb von
desk-cfg-scan-cold-after-secs = Als ruhend gelten nach
desk-cfg-compression-experimental-backends = Experimentelle Verfahren erlauben
desk-cfg-compression-experimental-backends-detail = Zum Beispiel Btrfs-Komprimierung und Teilen per Copy-on-Write.
desk-cfg-compression-codec = Verfahren
desk-cfg-compression-level-hot = Stufe für aktive Projekte
desk-cfg-compression-level-warm = Stufe für jüngere Projekte
desk-cfg-compression-level-cold = Stufe für ruhende Projekte
desk-cfg-compression-min-gain-percent = Überspringen bei Gewinn unter
desk-cfg-compression-block-size-kib = Blockgröße
desk-cfg-compression-cache-mib = Lese-Cache
desk-cfg-dedup-enabled = Identische Dateien teilen
desk-cfg-dedup-min-file-size = Dateien ignorieren, die kleiner sind als
desk-cfg-docker-enabled = Docker-Unterstützung
desk-cfg-docker-enabled-detail = Docker analysieren und Aufräumen vorschlagen. Ausgeschaltet kontaktiert Slimmy Docker nie.
desk-cfg-performance-workers = Parallele Arbeiter
desk-cfg-performance-pause-above-load-percent = Pausieren, wenn der Prozessor stärker ausgelastet ist als
desk-cfg-performance-pause-on-battery = Im Akkubetrieb pausieren
desk-cfg-performance-min-available-memory-mib = Pausieren, wenn freier Speicher fällt unter
desk-cfg-notifications-enabled = Benachrichtigungen
desk-cfg-notifications-on-completion = Wenn ein Vorgang endet
desk-cfg-notifications-on-error = Wenn etwas fehlschlägt
desk-cfg-notifications-on-disk-pressure = Wenn eine Platte fast voll ist
desk-cfg-notifications-on-disk-wear = Wenn sich ein Laufwerk zu schnell abnutzt
desk-cfg-notifications-on-cycle-start = Wenn eine automatische Prüfung beginnt
desk-cfg-appearance-theme = Design
desk-cfg-appearance-text-scale = Textgröße
desk-cfg-appearance-reduce-motion = Bewegung reduzieren
desk-cfg-appearance-reduce-motion-detail = Keine Animationen.
desk-cfg-appearance-tray-icon = Symbol im Infobereich
desk-cfg-appearance-tray-icon-detail = Schneller Zugriff auf Slimmy aus dem Infobereich. Wirkt beim nächsten Start.
desk-cfg-appearance-show-technical-details = Technische Details anzeigen
desk-cfg-appearance-show-technical-details-detail = Regeln, Codecs, Kennungen und Pfade, die helfen, ein Problem zu verstehen oder zu melden.

desk-onb-step = Schritt { $step } von { $total }
desk-onb-0-title = Willkommen bei Slimmy
desk-onb-0-body = Slimmy holt Speicherplatz zurück, den Abhängigkeiten, Builds und Caches belegen, ohne Ihre Projekte zu beschädigen.
desk-onb-point-compress-title = Dort komprimieren, wo die Dinge liegen
desk-onb-point-compress-body = Ordner bleiben am selben Ort und lesen sich gleich; sie brauchen nur weniger Platz.
desk-onb-point-dedup-title = Identische Dateien einmal speichern
desk-onb-point-dedup-body = Kopien derselben Datei teilen ihren Speicher und bleiben unabhängig.
desk-onb-point-undo-title = Alles lässt sich rückgängig machen
desk-onb-point-undo-body = Stellen Sie jeden Ordner jederzeit als gewöhnlichen Ordner wieder her. Löschen geschieht nie automatisch.
desk-onb-point-safe-title = Nichts ändert sich ohne Sie
desk-onb-point-safe-body = Sie sehen zuerst den Plan. Slimmy handelt nur in den Ordnern, die Sie freigeben.
desk-onb-1-title = Wählen Sie Ihre Sprache
desk-onb-1-body = Sie können sie später in den Einstellungen ändern.
desk-onb-2-title = Ihre Platten
desk-onb-2-body = Slimmy hat geprüft, was jedes Dateisystem kann. Die Einzelheiten müssen Sie nicht verstehen.
desk-onb-volume-ok = Kann komprimieren ({ $method })
desk-onb-volume-native = Das Dateisystem kann komprimieren
desk-onb-volume-none = Nur Analyse
desk-onb-3-title = Nach einsparbarem Platz suchen
desk-onb-3-body = Die Analyse liest nur. Sie dauert einige Sekunden bis einige Minuten.
desk-onb-scan-note = Eine Analyse ändert nichts. Sie können sie jederzeit anhalten.
desk-onb-4-title = Analyse läuft…
desk-onb-4-body = Diese Zahlen kommen direkt aus der laufenden Analyse.
desk-onb-5-title = Was sich sparen ließe
desk-onb-5-body = Geschätzt aus Stichproben Ihrer Dateien. Echte Einsparungen werden danach gemessen.
desk-onb-found = Gefunden
desk-onb-regenerable = Wiederherstellbar
desk-onb-regenerable-detail = könnte gelöscht und von Ihren Werkzeugen neu erzeugt werden, nur auf Ihren Wunsch
desk-onb-docker = Docker
desk-onb-docker-detail = Images, Container und Build-Cache, die nichts verwendet
desk-onb-6-title = Was gefunden wurde
desk-onb-6-body = Die Arten von Inhalten und die Ökosysteme dahinter.
desk-onb-kinds = Arten von Inhalten
desk-onb-7-title = Was darf Slimmy tun?
desk-onb-7-body = Komprimierung und Teilen sind umkehrbar. Löschen bleibt aus, solange Sie es nicht einschalten.
desk-onb-allowed-note = Sie können diese Auswahl jederzeit ändern.
desk-onb-8-title = Der Plan
desk-onb-8-body = Jede Zeile sagt, was geschähe, warum, wie viel es sparen sollte und ob es umkehrbar ist. Entfernen Sie das Häkchen bei allem, was bleiben soll, wie es ist.
desk-onb-9-title = Bereit
desk-onb-9-body = Slimmy führt jetzt die ausgewählten Aktionen aus, einen Ordner nach dem anderen.
desk-onb-optimize-note = Ordner in Gebrauch werden übersprungen und auf später verschoben. Sie können an einem sicheren Punkt pausieren oder anhalten.
desk-onb-10-title = Optimierung läuft…
desk-onb-10-body = Jeder Ordner kommt in seinen Speicher, und jede Datei wird dort geprüft, bevor das Original entfernt wird. Ihre Dateien sind nie in Gefahr.
desk-onb-11-title = Ergebnisse
desk-onb-11-body = Auf der Platte gemessen, vor und nach jeder Aktion.
desk-onb-12-title = Automatisch schlank bleiben
desk-onb-12-body = Der Hintergrunddienst kann das für Sie erledigen, wenn der Computer untätig ist, nur in den Ordnern, die Sie freigeben.
desk-onb-automation = Automatische Optimierung
desk-onb-automation-detail = Läuft, wenn der Computer untätig ist; pausiert im Akkubetrieb oder wenn er beschäftigt ist.
desk-onb-compress = Komprimieren
desk-onb-compress-detail = Umkehrbar.
desk-onb-dedup = Identische Dateien teilen
desk-onb-dedup-detail = Umkehrbar.
desk-onb-no-folders = Kein Projektordner gefunden. Fügen Sie später Ordner in den Einstellungen hinzu.
desk-onb-cleanup-never = Die automatische Arbeit löscht nie etwas.

desk-tray-open = Slimmy öffnen
desk-tray-saved = Gespart: { $size }
desk-tray-scan = Jetzt analysieren
desk-tray-pause-job = Vorgang pausieren
desk-tray-resume-job = Vorgang fortsetzen
desk-tray-quit = Slimmy beenden (der Hintergrunddienst läuft weiter)

## Fenster, Auswahl, Verschieben von Ordnern, Schließen

desk-window-minimize = Minimieren
desk-window-maximize = Maximieren
desk-window-restore = Wiederherstellen
desk-window-close = Schließen
desk-onb-scan-roots-note = Nur diese Ordner werden untersucht. Behalten Sie die, in denen Ihre Projekte liegen, für eine schnellere Analyse.
desk-select-all = Alle auswählen ({ $count })
desk-select-all-detail = { $selected } ausgewählt. Löschungen wählen Sie in ihrer eigenen Liste weiter unten.
desk-category-selected = { $selected } ausgewählt · ≈ { $size }
desk-recommended = Empfohlen
desk-migration-title = Wie sollen Ordner in ihre Speicher verschoben werden?
desk-migration-copy = Erst kopieren
desk-migration-copy-detail = Jeder Ordner wird vollständig kopiert und geprüft, dann umgeschaltet. Bis zur Umschaltung bleibt er nutzbar.
desk-migration-copy-needs = Benötigt bis zu { $needs } freien Speicher; derzeit sind { $free } frei.
desk-migration-copy-impossible = Hier nicht möglich: Es wären { $needs } freier Speicher nötig, frei sind nur { $free }.
desk-migration-in-place = Platzsparend
desk-migration-in-place-detail = Dateien werden in kleinen Stapeln verschoben, jeder geprüft, bevor seine Originale gelöscht werden: Der Platz wird nach und nach frei. Jeder Ordner ist während des Verschiebens nicht verfügbar.
desk-migration-in-place-needs = Benötigt etwa { $needs } freien Speicher. Ein Abbruch wirkt, sobald der aktuelle Ordner fertig ist.
desk-migration-reserve = In jedem Modus lässt Slimmy immer { $reserve } auf dem Datenträger frei.
desk-migration-choice-auto = Automatisch
desk-migration-choice-copy = Erst kopieren
desk-migration-choice-in-place = Platzsparend
desk-cfg-compression-migration = Verschieben von Ordnern in Speicher
desk-cfg-compression-migration-detail = Automatisch spart Platz: Dateien wandern in kleinen, geprüften Stapeln, die Festplatte läuft nie voll. Erst kopieren braucht Platz für den ganzen Speicher, hält aber jeden Ordner während des Verschiebens nutzbar.
desk-cfg-appearance-keep-running = Weiterlaufen, wenn das Fenster geschlossen wird
desk-cfg-appearance-keep-running-detail = Ein hier gestarteter Vorgang läuft weiter, und das Tray-Symbol bleibt. Beenden über dessen Menü. Aus: Das Schließen des Fensters beendet Slimmy.
desk-quit-busy = Slimmy beenden, während es arbeitet?
desk-quit-busy-detail = Der Vorgang hält am nächsten sicheren Punkt an, dann wird Slimmy beendet. Was fertig ist, bleibt fertig, und nichts bleibt halb erledigt.
desk-quit = Beenden
desk-notice-continuing = Slimmy beendet den Vorgang im Hintergrund und schließt sich dann. Öffnen Sie es erneut, um ihn zu verfolgen.

## Disk rings

desk-disk-effect-title = Datenträger { $disk }
desk-disk-effect-usage = Belegt: { $before } → { $after }
desk-disk-effect-estimated = ≈ { $size } von { $total } zurückzugewinnen (Schätzung)
desk-disk-effect-measured = { $size } von { $total } zurückgewonnen (gemessen)
desk-disk-effect-share = des Datenträgers
desk-disk-effect-label = { $disk }: { $share } des Datenträgers, Belegung von { $before } auf { $after }

## Updates offered

desk-onb-updates = Mich über neue Versionen informieren
desk-onb-updates-detail = Einmal am Tag fragt Slimmy GitHub nach der neuesten Versionsnummer. Nichts über Sie wird gesendet, und nichts wird ohne Sie installiert.
desk-restart = Jetzt neu starten
desk-update-how = So aktualisieren Sie
desk-update-later = Später

detached-none = Keine getrennten Speicher.
detached-entry = { $path } — { $state } · { $size } (Speicher: { $store })
detached-member = Speichermitglied für slimmy-rescue: { $member }
detached-identity = Ursprünglicher Einhängepunkt unter { $path } gefunden.
detached-candidate = Möglicher Einhängepunkt unter { $path }. Prüfen Sie den Pfad vor dem Verbinden.
detached-trash-path = Im Papierkorb unter { $path } gefunden.
detached-discard-hint = Endgültig löschen: slimmy projects discard { $path }
detached-restore-hint = Die Dateien in einem anderen Ordner wiederherstellen: slimmy projects restore { $path } --to <NEW>
detached-aside-hint = Das Vorhandene umbenennen und die gespeicherten Dateien wieder bereitstellen: slimmy repair { $path }
detached-recreated = { $path } wurde seitdem neu angelegt. Slimmy bewahrt eine alte Kopie davon auf, die { $size } belegt.
detached-unfinished = Die Übernahme dieses Ordners wurde unterbrochen und nie beendet: Die Kopie enthält vielleicht nur einen Teil der Dateien.
detached-original = Der Rest des ursprünglichen Ordners liegt in { $path }.
detached-relocate-confirm = Den Speicher von { $from } unter { $to } verbinden?
detached-relocated = Speicher unter { $path } verfügbar.
detached-discard-confirm = Die Kopie, die Slimmy von { $path } aufbewahrt ({ $size }), endgültig löschen? Dies kann nicht rückgängig gemacht werden.
detached-discard-kept = Der Ordner, der jetzt unter { $path } liegt, bleibt unberührt.
detached-discarded = Speicher von { $path } gelöscht.
detached-repair-hint = Mit „slimmy projects detached“ prüfen Sie blockierte Speicher und Wiederherstellungsoptionen.
detached-stale = Einhängeprozess antwortet nicht mehr
detached-interrupted = Vorgang unterbrochen
detached-trashed = im Papierkorb
detached-missing = Pfad fehlt
detached-unavailable = Pfad nicht verfügbar
detached-offline = ausgehängt
detached-occupied = seitdem neu angelegt
help-projects-detached = Getrennte Speicher und mögliche neue Einhängepunkte finden
help-projects-relocate = Einen getrennten Speicher mit einem neuen Einhängepunkt verbinden
help-projects-discard = Die alte Kopie eines verschwundenen oder neu angelegten Ordners endgültig löschen
detached-discard-terminal = Bestätigen Sie den Löschvorgang in einem interaktiven Terminal.

guided-search = Ordner, in dem nach verschobenen Einhängepunkten gesucht wird (Eingabetaste zum Überspringen):
guided-review = Die verbleibenden Speicher einzeln prüfen?
guided-actions = Aktion für { $path } (Nummer, Eingabetaste zum Überspringen):
guided-relocate-bulk = Speicher mit den oben angezeigten Pfaden verbinden?
guided-title = Getrennte Speicher
guided-find = In einem anderen Ordner suchen
guided-relocate = Verbinden
guided-relocate-many = Vorgeschlagene Pfade verbinden
guided-choose = Ziel auswählen
guided-restore-elsewhere = In einem anderen Ordner wiederherstellen
guided-set-aside = Vorhandenes umbenennen und gespeicherte Dateien wieder bereitstellen
guided-set-aside-confirm = Was jetzt unter { $path } liegt, wird daneben mit dem Zusatz „.set-aside“ umbenannt. Nichts wird gelöscht.
guided-set-aside-done = { $path } ist wieder verfügbar. Was dort lag, ist jetzt unter { $aside }.
guided-new-path = Zielpfad
guided-discard = Endgültig löschen
guided-discard-selected = Auswahl löschen
guided-select-discard = Zum endgültigen Löschen auswählen
guided-discard-preview = Gespeicherte Dateien der folgenden Pfade endgültig löschen? Dies kann nicht rückgängig gemacht werden.
    { $paths }
guided-export = Kopie exportieren
guided-exported = Kopie nach { $path } exportiert.
