# Slimmy — Italiano.
# I nomi di comandi, opzioni e chiavi di configurazione non si traducono.

app-name = Slimmy
app-tagline = Più spazio libero su disco, in modo automatico e sicuro.

## Unità

unit-b = B
unit-kib = KiB
unit-mib = MiB
unit-gib = GiB
unit-tib = TiB
unit-pib = PiB
unit-hour = h
unit-minute = min
unit-second = s

## Conteggi

count-files = { $count ->
    [one] { $count } file
   *[other] { $count } file
}
count-projects = { $count ->
    [one] { $count } progetto
   *[other] { $count } progetti
}
count-directories = { $count ->
    [one] { $count } cartella
   *[other] { $count } cartelle
}
count-actions = { $count ->
    [one] { $count } azione
   *[other] { $count } azioni
}
count-warnings = { $count ->
    [one] { $count } avviso
   *[other] { $count } avvisi
}

## Notifiche

notice-optimized = Slimmy ha liberato { $size } nelle cartelle approvate.
notice-compacted = Slimmy ha restituito { $size } ancora occupati da file eliminati o riscritti.
notice-rewritten = { $path } viene riscritta di continuo ({ $size } al giorno). Una cartella normale sarebbe più adatta: Slimmy può ripristinarla.
notice-action-failed = Slimmy non è riuscito a ottimizzare { $path }. È rimasto com'era; il registro delle attività spiega perché.
notice-mount-failed = Impossibile montare { $path }. I dati sono al sicuro; esegui «slimmy repair».
notice-mounts-failed = Impossibile montare { $count } cartelle gestite. I dati sono al sicuro; esegui «slimmy repair».
notice-disk-pressure = { $path } è quasi pieno: restano { $size }.
notice-disk-writes = Sul disco { $path } si scrive molto più del solito: circa { $size } al giorno. «slimmy disk» mostra i dettagli.
notice-disk-wear = Il disco { $path } si sta usurando. «slimmy disk» mostra i dettagli.
notice-cycle-failed = Slimmy non è riuscito a completare l'ottimizzazione. Ciò che non si è potuto fare è rimasto com'era; il registro delle attività spiega perché.
notice-cycle-started = Slimmy sta controllando le cartelle approvate.
time-in = tra { $span }
time-ago = { $span } fa
time-soon = tra un attimo
time-just-now = proprio ora

## Parole ed etichette comuni

label-error = errore:
label-warning = attenzione:
word-yes = sì
word-no = no
word-free = liberi
confirm-choices = [s/N]
confirm-yes = sì
confirm-needs-yes = Questo comando richiede una conferma. Eseguilo in un terminale, oppure aggiungi --yes dopo aver verificato che cosa fa.
progress-remaining = ancora { $time } circa
list-more = { $count ->
    [one] … e { $count } altro
   *[other] … e altri { $count }
}
dry-run-note = Non è stato modificato nulla.

## Colonne

column-action = Azione
column-activity = Attività
column-backend = Metodo
column-content = Contenuto
column-count = Numero
column-created = Creazione
column-date = Data
column-description = Descrizione
column-directory = Cartella
column-driver = Driver
column-duration = Durata
column-ecosystem = Ecosistema
column-estimate = Stima
column-filesystem = File system
column-free = Libero
column-fuse = FUSE
column-gc = Pulizia automatica
column-id = ID
column-image = Immagine
column-kind = Tipo
column-last-used = Ultimo uso
column-location = Posizione
column-name = Nome
column-native-compression = Compressione nativa
column-number = N.
column-on-disk = Su disco
column-outcome = Esito
column-project = Progetto
column-projects = Progetti
column-protection = Protetto da
column-ratio = Rapporto
column-reflink = Copy-on-write
column-regenerable = Rigenerabile
column-reversibility = Reversibile
column-risk = Rischio
column-rule = Regola
column-savable = Risparmio possibile
column-saved = Risparmiato
column-selected = Sel.
column-source = Origine
column-state = Stato
column-target = Destinazione
column-unused = Inutilizzato
column-used-by = Usato da
column-volume = Volume

## Scansione

scan-title = Scansione
scan-summary = { $projects ->
    [one] { $files } file analizzati in { $time }, { $projects } progetto trovato.
   *[other] { $files } file analizzati in { $time }, { $projects } progetti trovati.
}
scan-incomplete = La scansione è stata interrotta: questi numeri sono parziali.
scan-on-disk = Dipendenze, risultati di compilazione e cache su disco: { $size }
scan-savable = Risparmio possibile senza eliminare nulla: { $size }
scan-savable-detail = compressione { $compression }, deduplicazione { $dedup }
scan-regenerable = Contenuto rigenerabile che si potrebbe eliminare su richiesta: { $size }
scan-estimates-note = Sono stime basate su campioni. Il risparmio reale viene misurato dopo ogni operazione.
scan-next-step = Esegui «slimmy optimize --dry-run» per vedere il piano, o «slimmy optimize» per eseguirlo.

## Stato

status-saved = Totale nel tempo, misurato a ogni operazione: { $size }
status-gain-now = Spazio risparmiato in questo momento: { $size }
status-loss-now = Gli archivi occupano { $size } in più dei loro file
status-unmeasured = { $count ->
    [one] 1 cartella non è conteggiata: non è montata, o l’ha montata una versione precedente di Slimmy.
   *[other] { $count } cartelle non sono conteggiate: non sono montate, o le ha montate una versione precedente di Slimmy.
}
status-store-bigger = { $path } occupa { $disk } per { $content } di file
status-waste = Si possono recuperare fino a { $size }
status-compact-hint = `slimmy compact --all` lo restituisce subito; il servizio lo fa da solo quando ce n’è abbastanza.
status-rewritten = { $path } è riscritta troppo per un archivio: { $written } al giorno per { $content } di file
status-rewritten-hint = `slimmy projects restore { $path }` la fa tornare una cartella normale, che l’ottimizzazione automatica lascerà stare.
status-saved-detail = compressione { $compression }, deduplicazione { $dedup }
status-freed-cleanup = liberato eliminando contenuto rigenerabile: { $size }
status-managed = { $count ->
    [one] { $count } cartella gestita, { $served } disponibile
   *[other] { $count } cartelle gestite, { $served } disponibili
}
status-repair-hint = Esegui «slimmy repair» per ripristinarle.
status-automation-off = L'ottimizzazione automatica è disattivata. Attivala con «slimmy config set automation.enabled true».
status-last-scan = Ultima scansione { $time }: si possono ancora risparmiare { $size }.
status-no-scan = Nessuna scansione finora. Esegui «slimmy scan».
state-managed = gestita
state-excluded = esclusa
state-disabled = disattivata
state-mounted = disponibile
state-not-mounted = non montata
state-stale = servizio di montaggio fermo
state-obstructed = qualcos'altro occupa questo percorso
state-migrating = operazione interrotta
state-native = compressa dal file system

## Piano ed esecuzione

plan-title = Piano
plan-empty = Al momento non c'è nulla che valga la pena fare.
plan-selected = { $count ->
    [one] { $count } azione selezionata, circa { $size } da risparmiare.
   *[other] { $count } azioni selezionate, circa { $size } da risparmiare.
}
plan-unselected = { $count ->
    [one] { $count } azione è proposta ma non selezionata; sceglila con «slimmy apply --only».
   *[other] { $count } azioni sono proposte ma non selezionate; sceglile con «slimmy apply --only».
}
plan-skipped = { $count ->
    [one] { $count } cartella tralasciata:
   *[other] { $count } cartelle tralasciate:
}
plan-next-step = Esegui «slimmy apply» per eseguire le azioni selezionate.
apply-title = Risultati
apply-nothing = Niente da fare.
apply-no-plan = nessun piano salvato; esegui prima «slimmy plan»
apply-unknown-action = il piano non contiene l'azione numero { $number }
apply-downtime-note = Ogni cartella non è disponibile per un attimo mentre viene spostata. Le cartelle in uso vengono saltate.
apply-confirm = { $count ->
    [one] Eseguire { $count } azione (circa { $size })?
   *[other] Eseguire { $count } azioni (circa { $size })?
}
apply-saved = { $size } risparmiati in { $time }.
apply-measured-note = Le dimensioni sono misurate su disco prima e dopo ogni azione.
apply-failures = { $count ->
    [one] { $count } azione non è riuscita. Non è andato perso nulla; «slimmy history» riporta i dettagli.
   *[other] { $count } azioni non sono riuscite. Non è andato perso nulla; «slimmy history» riporta i dettagli.
}
cleanup-explanation = Eliminare è l'unica cosa che Slimmy non può annullare. Solo i tuoi strumenti possono ricostruire queste cartelle (reinstallando o ricompilando).
cleanup-not-asked = Nessuno è presente per scegliere le eliminazioni, quindi non ne è stata selezionata nessuna. Per farle, esegui «slimmy plan --cleanup», poi «slimmy apply --only» con i loro numeri.
cleanup-confirm = { $count ->
    [one] Eliminare anche { $count } cartella rigenerabile ({ $size })?
   *[other] Eliminare anche { $count } cartelle rigenerabili ({ $size })?
}
outcome-done = fatto
outcome-skipped = saltato
outcome-failed = non riuscito
outcome-cancelled = annullato

action-compress-native = Comprimere con il file system
action-adopt-into-store = Comprimere
action-dedup-files = Condividere i file identici
action-clean-directory = Eliminare
action-prune-cache = Sfoltire con il suo strumento
action-clean-variants = Eliminare le vecchie build
action-docker-remove = Rimuovere risorse Docker
action-docker-build-cache-prune = Svuotare la cache di build di Docker
action-restore = Ripristinare
action-compact = Compattare
action-fix-access = Restituirti i file
risk-low = basso
risk-medium = medio
risk-high = alto
reversibility-reversible = sì
reversibility-content-preserving = sì, contenuto intatto
reversibility-requires-downtime = sì, breve pausa
reversibility-irreversible = no

reason-active = in uso in questo momento
reason-deleted-instead = eliminato invece
reason-rebuilt-on-next-build = in uso: se eliminato, viene ricostruito dalla prossima compilazione
reason-unmovable = una parte appartiene a un altro utente (spesso un container Docker)
reason-failed-before = non riuscito l'ultima volta e da allora invariato
reason-already-managed = già gestita
reason-changed = modificata dopo la scansione
reason-disabled = disattivato nella configurazione
reason-experimental-backend = richiede un metodo sperimentale (disattivato per impostazione predefinita)
reason-link-source = altre cartelle puntano al suo interno
reason-no-executor = Docker non è disponibile
reason-not-approved = fuori dalle cartelle approvate
reason-not-worth-it = risparmio troppo piccolo
reason-protected = esclusa da te
reason-recently-used = usata di recente
reason-left-alone = lasciata così: riscritta troppo spesso per un archivio
reason-unsupported = non supportato su questo file system
reason-compressible-content = contenuto comprimibile
reason-unused-regenerable = rigenerabile e inutilizzata
reason-worktree-orphaned = il suo worktree è stato rimosso dal repository: niente lo ricompilerà
reason-worktree-branch-deleted = il branch del suo worktree è stato eliminato, di solito dopo il merge
reason-rebuildable-cache = cache dello strumento, si ricostruisce da sola
reason-tool-prune = solo ciò che non serve più, dallo strumento stesso
reason-superseded-builds = vecchie build sostituite da altre più recenti e inutilizzate da una settimana
estimate-after-run = misurato dopo
reason-duplicate-content = file identici

kind-dependencies = dipendenze
kind-build-artifacts = risultati di compilazione
kind-project-cache = cache del progetto
kind-global-cache = cache condivisa
kind-toolchain = toolchain
tier-hot = attivo
tier-warm = recente
tier-cold = a riposo

ecosystem-rust = Rust
ecosystem-javascript = JavaScript
ecosystem-php = PHP
ecosystem-python = Python
ecosystem-cpp = C e C++
ecosystem-jvm = Java e JVM
ecosystem-go = Go
ecosystem-dotnet = .NET
ecosystem-swift = Swift
ecosystem-zig = Zig
ecosystem-dart = Dart e Flutter
ecosystem-ruby = Ruby
ecosystem-elixir = Elixir
ecosystem-android = Android
ecosystem-docker = Docker

backend-slimstore-fuse = Archivio Slimmy
backend-btrfs-compression = Compressione Btrfs
backend-zfs-compression = Compressione ZFS
backend-ntfs-compression = Compressione NTFS
backend-reflink-dedup = condivisione copy-on-write

phase-scan-volumes = Esame dei dischi
phase-scan-discover = Ricerca dei progetti
phase-scan-measure = Misurazione
phase-scan-estimate = Stima del risparmio
phase-scan-duplicates = Ricerca dei file identici
phase-scan-done = Scansione terminata
phase-optimize-prepare = Preparazione
phase-optimize-import = Compressione
phase-optimize-move = Spostamento dei file a blocchi
phase-optimize-verify = Verifica
phase-optimize-switch = Commutazione
phase-optimize-cleanup = Completamento
phase-restore-prepare = Preparazione
phase-restore-export = Ripristino
phase-restore-verify = Verifica
phase-restore-switch = Commutazione
phase-compact = Compattazione
phase-repair-search = Ricerca dei punti di montaggio spostati

warning-permission-denied = accesso negato
warning-unreadable = impossibile leggere
warning-not-a-directory = non è una cartella
warning-skipped-mount = altro file system, non esplorato
warning-skipped-other-user = appartiene a un altro utente
warning-too-deep = annidamento troppo profondo
warning-more-warnings = altri avvisi non elencati

## Progetti e cartelle gestite

projects-title = Progetti
managed-title = Cartelle gestite
managed-none = Slimmy non gestisce ancora nessuna cartella.
projects-approved = Approvate per l'ottimizzazione automatica
projects-excluded = Mai toccate
projects-added = { $path } è approvata per l'ottimizzazione automatica.
projects-add-excluded = { $path } è esclusa; rimuovila prima da scan.protected
projects-excluded-done = Slimmy non toccherà mai nulla sotto { $path }.
projects-excluded-managed = { $count ->
    [one] { $count } cartella al suo interno è già gestita e lo resta; ripristinala con «slimmy projects restore».
   *[other] { $count } cartelle al suo interno sono già gestite e lo restano; ripristinale con «slimmy projects restore».
}
restore-done = { $path } è di nuovo una cartella normale ({ $size }, { $time }).
restore-left-alone = L’ottimizzazione automatica la lascerà stare (automation.skip).
restore-left = { $count ->
    [one] { $count } cartella è ancora gestita.
   *[other] { $count } cartelle sono ancora gestite.
}

## Compressione e deduplicazione

compression-title = Compressione
compression-saved = Risparmiato con la compressione, misurato: { $size }
compression-settings = Codec { $codec }; livelli: attivo { $hot }, recente { $warm }, a riposo { $cold }
compression-now = Contenuto gestito: { $content }, archiviato in { $disk }.
dedup-title = Deduplicazione
dedup-disabled = La deduplicazione è disattivata nella configurazione.
dedup-saved = Risparmiato condividendo i file identici, misurato: { $size }
dedup-found = Ultima scansione ({ $time }): { $files } file identici in { $groups } gruppi, circa { $size } da condividere.
dedup-explanation = I file identici condividono lo spazio e restano indipendenti: modificarne uno non modifica mai l'altro.

## Verifica e riparazione

compact-offline-note = Una cartella non è disponibile per un attimo mentre il suo archivio viene compattato. Le cartelle in uso vengono saltate.
compact-done = { $path }: { $size } recuperati.
compact-total = Totale recuperato: { $size }.
update-checking = Ricerca di una nuova versione…
update-up-to-date = Slimmy { $version } è l'ultima versione.
update-none-published = Su questo canale non è ancora stata pubblicata nessuna versione.
update-available = Slimmy { $version } è disponibile (installata: { $current }).
update-notes = Novità: { $url }
update-confirm = Installare Slimmy { $version } adesso?
update-installing = Installazione di Slimmy { $version }…
update-installed = Slimmy { $version } è installato.
update-daemon-restarted = Il daemon usa ora la nuova versione. Le cartelle gestite sono rimaste accessibili per tutto il tempo.
update-daemon-restart-failed = Impossibile riavviare il daemon ({ $reason }). Riavvialo con slimmy daemon stop e poi slimmy daemon start.
update-how-package = Questa copia è stata installata da un pacchetto. Aggiornala con:
update-how-page = Questa copia si aggiorna come è stata installata. Scarica la nuova versione da:
update-how-source = Questa copia è stata compilata dai sorgenti o copiata a mano. Scarica la nuova versione da:
update-check-only = Installala con slimmy update.
verify-offline-note = Una cartella non è disponibile per un attimo durante la verifica. Le cartelle in uso vengono saltate.
verify-ok = { $path }: integra ({ $blocks } blocchi, { $size }).
verify-damaged = { $count ->
    [one] { $path }: { $count } problema trovato.
   *[other] { $path }: { $count } problemi trovati.
}
verify-summary-damaged = { $count ->
    [one] { $count } problema trovato; sono interessati i file elencati sopra
   *[other] { $count } problemi trovati; sono interessati i file elencati sopra
}
repair-nothing = Niente da riparare.
repair-elsewhere = { $path }: nessuna cartella gestita qui. Questa cartella serve solo a cercare punti di montaggio spostati.
repair-rolled-back = operazione interrotta annullata
repair-completed = operazione interrotta completata
repair-returned-incomplete = rimesso al suo posto, ma alcuni file sono andati persi in uno spostamento non riuscito: reinstallalo con il suo strumento
repair-mounted = disponibile
repair-not-mounted = impossibile montare
repair-stale = il servizio di montaggio non risponde
repair-failed = non riuscito

## Daemon

daemon-running = Il daemon è in esecuzione (processo { $pid }, dal { $since }).
daemon-not-running = Il daemon non è in esecuzione.
daemon-already-running = Il daemon è già in esecuzione.
daemon-started = Il daemon è in esecuzione.
daemon-stopped = Il daemon è fermo.
daemon-stopped-mounts = { $count ->
    [one] { $count } cartella gestita resta disponibile. Nessuno la sorveglia finché il daemon non riparte.
   *[other] { $count } cartelle gestite restano disponibili. Nessuno le sorveglia finché il daemon non riparte.
}
daemon-stop-timeout = il daemon non si è fermato in tempo; forse sta terminando un'operazione
daemon-executable-missing = il programma slimmyd non è stato trovato accanto a slimmy né nel PATH
daemon-installed = Il daemon ora si avvia con la tua sessione.
daemon-uninstalled = Il daemon non si avvia più con la tua sessione.
daemon-uninstall-warning = { $count ->
    [one] { $count } cartella gestita ha bisogno del daemon dopo un riavvio. Senza, esegui «slimmy repair» per renderla disponibile.
   *[other] { $count } cartelle gestite hanno bisogno del daemon dopo un riavvio. Senza, esegui «slimmy repair» per renderle disponibili.
}
daemon-uninstall-confirm = Smettere di avviare il daemon con la tua sessione?
daemon-working = Al lavoro: { $job }
daemon-holding = In attesa: { $reason }
daemon-idle = A riposo, sorveglia le cartelle approvate.
daemon-idle-manual = A riposo. L'ottimizzazione automatica è disattivata.
daemon-paused = Il lavoro automatico è in pausa fino a «slimmy resume».
daemon-paused-until = Il lavoro automatico è in pausa fino al { $time }.
daemon-resumed = Il lavoro automatico riprende.
daemon-next-cycle = Prossimo controllo: { $time }
daemon-disk-pressure = { $path } è quasi pieno.
pause-mounts-note = Le cartelle gestite restano disponibili durante la pausa.
job-scan = scansione
job-apply = ottimizzazione
job-restore = ripristino
job-compact = restituzione dello spazio
job-automatic = ottimizzazione automatica
holding-paused = in pausa
holding-on-battery = a batteria
holding-busy = il computer è occupato
holding-low-memory = poca memoria
service-not-installed = Non si avvia con la tua sessione («slimmy daemon install»).
service-installed = Impostato per avviarsi con la tua sessione.
service-running = Avviato dalla tua sessione.
service-unavailable = Nessun gestore di servizi in questa sessione; avvialo con «slimmy daemon start».
config-reload-failed = Il daemon in esecuzione non ha recepito la nuova configurazione; riavvialo.

## Docker

docker-title = Docker { $version } ({ $context })
docker-disabled = Il supporto a Docker è disattivato (docker.enabled).
docker-not-found = nessun daemon Docker trovato per questo utente
docker-images = Immagini
docker-containers = Container
docker-volumes = Volumi
docker-networks = Reti
docker-build-cache = Cache di build
docker-builders = Builder
docker-anonymous = anonimo
docker-count-resources = { $count ->
    [one] { $count } risorsa
   *[other] { $count } risorse
}
docker-volumes-note = I volumi sono elencati a titolo informativo. Slimmy non ne rimuove mai uno se non lo indichi per nome.
docker-volumes-never = I volumi non fanno mai parte di una pulizia.
docker-coolify = Qui gira Coolify, che fa pulizia da sé: immagini con tag, container e reti sono lasciati a lui.
docker-advice-title = Raccomandazioni
docker-cleanup-title = Pulizia di Docker
docker-cleanup-empty = Niente da rimuovere: tutto è in uso, recente o protetto.
docker-cleanup-cache = Cache di build che si può svuotare: circa { $size }
docker-cleanup-estimate = Si libererebbero al massimo { $size } (i livelli condivisi con le immagini conservate restano).
docker-cleanup-kept = { $count ->
    [one] { $count } risorsa inutilizzata viene conservata:
   *[other] { $count } risorse inutilizzate vengono conservate:
}
docker-cleanup-confirm = { $count ->
    [one] Rimuovere { $count } elemento? Non si può annullare.
   *[other] Rimuovere { $count } elementi? Non si può annullare.
}
docker-cleanup-done = { $size } liberati, misurati.
docker-cache-summary = { $size } in { $count } record, { $in_use } in uso.
docker-cache-gc-hint = Per tenere la cache sotto controllo in modo permanente, attiva la pulizia automatica di BuildKit: «slimmy docker cache gc --budget 20GB».
docker-cache-prune-confirm = Svuotare ora la cache di build? Le build successive ricostruiranno ciò che serve.
docker-gc-needs-budget = indica un budget con --budget (per esempio 20GB) oppure imposta docker.build_cache_budget_bytes
docker-gc-desktop = Docker Desktop conserva questa impostazione nelle proprie preferenze (Settings, Docker Engine); Slimmy non la modifica
docker-gc-unchanged = La pulizia automatica è già impostata così.
docker-gc-validated = Verificato con dockerd --validate.
docker-gc-not-validated = dockerd non è disponibile qui per verificare questo file.
docker-gc-confirm = Scrivere { $path }?
docker-gc-written = Scritto.
docker-gc-backup = Il file precedente è conservato come { $path }.
docker-gc-restart = Docker legge questo file all'avvio. Slimmy non riavvia Docker: fallo quando fermare i tuoi container è accettabile.
docker-gc-how-to-write = Non è stato scritto nulla. Aggiungi --write per modificare il file (viene conservata una copia).
docker-protect-title = Mai rimosso da una pulizia
docker-protect-labels = Etichette
docker-protect-images = Immagini
docker-protect-compose = Progetti Compose
docker-protect-always = Sempre conservati anche: tutto ciò che è in uso, le immagini recenti e le versioni più nuove di ogni repository.
docker-protect-remove-what = indica che cosa rimuovere: --label, --image o --compose-project
docker-volumes-remove-warning = Un volume contiene dati che nulla può ricostruire. Questi saranno eliminati se nulla li usa o li protegge:
docker-volumes-remove-confirm = { $count ->
    [one] Eliminare definitivamente { $count } volume?
   *[other] Eliminare definitivamente { $count } volumi?
}
docker-kind-image = immagine
docker-kind-container = container
docker-kind-network = rete
docker-kind-volume = volume
docker-outcome-removed = rimosso
docker-outcome-gone = già assente
docker-outcome-protected = protetto
docker-outcome-in-use = in uso
docker-outcome-refused = rifiutato
docker-outcome-failed = non riuscito
protection-in-use = in uso
protection-builtin = predefinito
protection-label = etichetta
protection-pinned = modello di immagine
protection-compose-project = progetto Compose
protection-coolify = Coolify
protection-recent = recente
protection-rollback = conservata per tornare indietro
advice-coolify-manages-cleanup = Coolify pulisce Docker da sé; lascialo fare e usa Slimmy per la cache di build.
advice-log-rotation = Con questo driver di log, i log dei container crescono senza limite finché non si imposta max-size.
advice-build-cache-over-budget = La cache di build supera il suo budget.
advice-build-cache-large = La cache di build è grande; imposta un budget.
advice-builder-without-gc = Questo builder non ha la pulizia automatica.
advice-large-image = Immagine grande; una base più leggera o una build multi-stage aiuterebbe.
advice-stopped-containers = Container fermi contengono dati.
advice-unused-volumes-review = Volumi inutilizzati contengono dati; esaminali tu con «slimmy docker volumes».
advice-native-compression-possible = Lo spazio di Docker è su un file system capace di comprimere.
advice-remote-context = Questo contesto è un'altra macchina: il suo disco non è questo.

## Cronologia, configurazione, diagnosi

history-title = Cronologia
history-empty = Non è ancora stato fatto nulla.
history-clear-confirm = Dimenticare tutta la cronologia, contatori del risparmio compresi?
history-cleared = { $count ->
    [one] { $count } voce rimossa.
   *[other] { $count } voci rimosse.
}
rules-builtin = predefinita
rules-user = tua
doctor-config = Configurazione
doctor-rules = Regole di rilevamento
doctor-fuse = FUSE
doctor-mount-helper = Servizio di montaggio
doctor-fusermount = fusermount
doctor-state = Database di stato
doctor-volume = Volume
doctor-disk = Disco
doctor-managed = Cartelle gestite
doctor-service = Servizio
doctor-daemon = Daemon
doctor-docker = Docker
doctor-fuse-missing = non disponibile: qui non si possono servire archivi compressi
doctor-helper-missing = il programma slimmy-fs non è stato trovato accanto a slimmy né nel PATH
doctor-fusermount-missing = non trovato; installa il pacchetto fuse3
doctor-daemon-running = in esecuzione
doctor-healthy = Tutto sembra in buono stato.
doctor-problems = Sono stati trovati problemi; vedi le righe contrassegnate da ✗.

## Benchmark, disinstallazione, manuale

benchmark-missing = lo strumento slimmy-bench non è installato; è fornito con il repository dei sorgenti (cargo build -p slimmy-benchmarks)
uninstall-managed = { $count ->
    [one] Slimmy gestisce ancora { $count } cartella:
   *[other] Slimmy gestisce ancora { $count } cartelle:
}
uninstall-choose = scegli --restore-all per farle tornare cartelle normali, oppure --leave-managed per lasciarle come sono
uninstall-confirm = Rimuovere il servizio di Slimmy e fermare il suo daemon?
uninstall-history-exported = Cronologia salvata in { $path }.
uninstall-restored = { $path } ripristinata.
uninstall-stopped = La disinstallazione si ferma qui perché tutto resti raggiungibile. Libera spazio o chiudi i programmi che usano queste cartelle, poi riprova.
uninstall-done = Il servizio è stato rimosso e il daemon è fermo.
uninstall-left-managed = { $count ->
    [one] { $count } cartella è ancora gestita.
   *[other] { $count } cartelle sono ancora gestite.
}
uninstall-recovery = Restano disponibili fino al prossimo riavvio. Dopo, le legge «slimmy repair» o lo strumento autonomo «slimmy-rescue»; conserva uno dei due.
uninstall-data-kept = I dati di Slimmy restano in { $path }; non vengono mai eliminati al posto tuo.
uninstall-packages = Rimuovi i programmi con lo strumento con cui li hai installati.
man-written = { $count ->
    [one] { $count } pagina scritta in { $path }.
   *[other] { $count } pagine scritte in { $path }.
}

## Errori

error-io = Un'operazione su file non è riuscita.
error-permission-denied = Permesso negato.
error-not-found = Non trovato.
error-no-space = Spazio libero insufficiente.
error-config = La configurazione non è valida.
error-invalid = Non si può fare come richiesto.
error-unsupported = Non supportato qui.
error-busy = Qualcosa è in uso.
error-integrity = Un controllo di integrità non è riuscito.
error-cancelled = Annullato.
error-refused = Rifiutato da una regola di sicurezza.
error-protocol = Il daemon e questo programma non si capiscono.
error-docker = Docker ha segnalato un problema.
error-db = Il database di stato ha segnalato un problema.
error-daemon-unavailable = Il daemon non è in esecuzione.
error-network = Una richiesta di rete non è riuscita.
hint-busy = Chiudi i programmi che lo usano, o attendi la fine dell'operazione in corso, poi riprova.
hint-daemon-unavailable = Avvialo con «slimmy daemon start».
hint-no-space = Non è stato modificato nulla. Libera spazio e riprova.
hint-protocol = Riavvia il daemon perché entrambi abbiano la stessa versione.
hint-integrity = Questo controllo non ha modificato nulla. Ripristina i file interessati dalla loro origine.

## Descrizioni dei comandi

help-scan = Trovare che cosa occupa spazio e stimare quanto si può risparmiare, senza modificare nulla
help-status = Mostrare che cosa gestisce Slimmy, quanto ha risparmiato e che cosa fa il daemon
help-optimize = Analizzare, mostrare il piano ed eseguirlo dopo conferma
help-plan = Creare il piano dell'ultima scansione e salvarlo per «slimmy apply»
help-apply = Eseguire il piano salvato da «slimmy plan»
help-projects = Progetti e cartelle: elencare, approvare, escludere, ripristinare
help-projects-list = Progetti dell'ultima scansione e cartelle gestite da Slimmy
help-projects-add = Approvare una cartella per l'ottimizzazione automatica
help-projects-exclude = Non toccare mai nulla sotto una cartella
help-projects-restore = Far tornare le cartelle gestite cartelle normali
help-compression = Compressione trasparente
help-compression-status = Mostrare lo stato attuale e il risparmio misurato
help-dedup = Deduplicazione
help-dedup-status = Mostrare lo stato attuale e il risparmio misurato
help-daemon = Il servizio in background
help-daemon-start = Avviare il servizio in background
help-daemon-stop = Fermarlo; le cartelle gestite restano disponibili
help-daemon-status = Mostrare che cosa sta facendo
help-daemon-install = Avviarlo d'ora in poi con la tua sessione
help-daemon-uninstall = Smettere di avviarlo con la tua sessione
help-pause = Sospendere il lavoro automatico
help-resume = Lasciar riprendere il lavoro automatico
help-docker = Docker e BuildKit: analisi e pulizia selettiva
help-docker-scan = Elencare immagini, container, volumi, reti e cache di build con ciò che protegge ciascuno
help-docker-status = Riassumere lo spazio usato da Docker e le raccomandazioni
help-docker-cleanup = Rimuovere le immagini inutilizzate e, su richiesta, i container fermi e le reti inutilizzate
help-docker-protect = Mostrare o modificare ciò che una pulizia non rimuove mai
help-docker-cache = Cache di build: uso, svuotamento e pulizia automatica di BuildKit
help-docker-cache-status = Mostrare la cache di build e i builder
help-docker-cache-prune = Chiedere a BuildKit di svuotare ora la sua cache
help-docker-cache-gc = Attivare la pulizia automatica di BuildKit nel daemon.json di Docker
help-docker-volumes = Elencare i volumi; rimuovere solo quelli indicati esplicitamente
help-history = Che cosa è stato fatto, con le dimensioni misurate
help-config = Leggere o modificare la configurazione
help-config-show = Stampare tutta la configurazione
help-config-get = Stampare un valore
help-config-set = Modificare un valore; il risultato è convalidato prima di essere salvato
help-config-path = Stampare dove si trova il file di configurazione
help-config-rules = Elencare le regole di rilevamento, predefinite e tue
help-doctor = Verificare che questa macchina e questa installazione siano in buono stato
help-verify = Rileggere ogni blocco archiviato e controllarlo
help-compact = Recupera lo spazio dei dati che le cartelle gestite non usano più
help-update = Cercare una nuova versione di Slimmy e installarla
help-repair = Completare o annullare le operazioni interrotte e ripristinare le cartelle gestite
help-tune = Impostazioni degli strumenti che evitano di occupare spazio
help-tune-list = Le impostazioni proposte per gli strumenti di questo computer e il loro stato
help-tune-apply = Applicarne una nel file di configurazione dello strumento, ricordando cosa c'era
help-tune-undo = Rimettere ciò che c'era prima che Slimmy la cambiasse
help-disk = L’usura dei dischi e quanto vi si scrive ogni giorno
help-disk-trim = Segnalare subito ai dischi lo spazio liberato; il sistema chiede l’amministratore
tune-title = Impostazioni degli strumenti
disk-none = Qui non è possibile esaminare alcun disco locale. Funziona solo su Linux.
disk-volumes = Volumi: { $paths }
disk-trim-supported = TRIM: supportato
disk-trim-blocked = TRIM: il disco lo supporta, ma un livello superiore (quasi sempre la cifratura) non lo trasmette
disk-trim-unsupported = TRIM: non supportato
disk-wear = Usura: { $percent } della resistenza prevista già consumata
disk-wear-unknown = Usura: sconosciuta. Il disco non la indica oppure manca UDisks (versione 2.10 o successiva per i dischi NVMe).
disk-lifetime-written = Scritti in tutta la sua vita: { $size }
disk-written-per-day = Scritti ogni giorno: { $size } in media
disk-written-unknown = Scritti ogni giorno: non ancora noto. Il servizio Slimmy li conta su giornate intere.
disk-slimmy-per-day = Le cartelle servite da Slimmy scrivono circa { $size } al giorno, su tutti i dischi insieme.
disk-alert-worn = Questo disco ha consumato { $percent } della resistenza prevista. Fai un backup di ciò che conta e prevedi di sostituirlo.
disk-alert-wearing-fast = Questo disco si usura in fretta. Al ritmo osservato, mesi rimasti alla fine della resistenza prevista: circa { $months }. È una stima.
disk-alert-unusual-writes = Si scrive molto più del solito: circa { $size } al giorno negli ultimi 3 giorni, contro { $usual } prima.
disk-schedule-on = Il sistema esegue TRIM da solo, di solito una volta alla settimana.
disk-schedule-off = Il sistema non esegue TRIM da solo.
disk-schedule-last = Ultimo TRIM: { $when }
disk-trim-password = È il sistema a eseguire TRIM e può chiedere la password di amministratore. Slimmy non la vede mai.
disk-trim-done = TRIM completato. Spazio segnalato ai dischi come libero: { $size }.
disk-trim-hint = Sono stati liberati { $size }. Per segnalarlo subito all’SSD, senza aspettare il prossimo TRIM del sistema: slimmy disk trim
tune-empty = Nessuna impostazione proposta per gli strumenti di questo computer.
tune-applied = { $id }: applicata in { $file }. «slimmy tune undo { $id }» rimette ciò che c'era.
tune-undone = { $id }: { $file } è come prima.
tune-column-id = Impostazione
tune-column-setting = Effetto
tune-column-state = Stato
tune-state-available = non applicata
tune-state-applied = applicata da Slimmy
tune-state-already = già applicata da te
tune-note = Ogni impostazione cambia una sola chiave del file dello strumento; il resto del file resta com'è.
tuning-rust-dev-line-tables-only = Build di debug Rust più leggere
tuning-rust-dev-line-tables-only-detail = Le build di debug mantengono i numeri di riga dei backtrace e tralasciano il resto delle informazioni di debug: l'output è più piccolo. I debugger mostrano meno variabili. Vale per ogni progetto, prima del suo Cargo.toml.
tuning-javascript-yarn-global-cache = Una sola cache Yarn per tutti i progetti
tuning-javascript-yarn-global-cache-detail = Yarn 2 e 3 copiano ogni pacchetto nella .yarn/cache di ogni progetto; questa impostazione condivide una sola cache. Yarn 4 lo fa già. Il .yarnrc.yml di un progetto decide ancora per esso.
help-benchmark = Eseguire i benchmark riproducibili (richiede lo strumento slimmy-bench)
help-uninstall = Preparare la rimozione di Slimmy senza perdere l'accesso ad alcun dato
help-completions = Stampare uno script di completamento per la shell
help-man = Scrivere le pagine di manuale

## Strumento di recupero (slimmy-rescue)

rescue-about = Estrarre i file da un archivio Slimmy senza Slimmy, il suo servizio o il suo database
rescue-help-find = Elencare gli archivi di questo utente
rescue-help-info = Descrivere un archivio e controllare che la sua struttura sia leggibile
rescue-help-list = Elencare i file di un archivio
rescue-help-verify = Leggere ogni blocco e confrontarlo con il suo checksum, senza scrivere nulla
rescue-help-extract = Copiare i file di un archivio in una cartella nuova e vuota
rescue-none = Nessun archivio Slimmy trovato. Posizioni esaminate:
rescue-unknown-origin = origine sconosciuta
rescue-shared = archivio condiviso, { $count ->
    [one] una cartella
   *[other] { $count } cartelle
}
rescue-state-ready = leggibile
rescue-state-interrupted = operazione interrotta
rescue-state-in-use = in uso
rescue-in-use = Un altro programma ha aperto questo archivio, probabilmente per servire la sua cartella.
rescue-in-use-hint = Leggerlo ora restituisce l'ultimo stato salvato. Smontare prima la cartella oppure aggiungere --allow-in-use.
rescue-label-store = Archivio
rescue-label-origin = Appartiene a
rescue-label-created = Creato
rescue-format = Formato: { $name } versione { $version }, blocchi da { $size }
rescue-log = Record del registro dei metadati: { $records } (file di registro: { $files })
rescue-log-damaged = Il registro dei metadati è danneggiato nel file { $file } al byte { $offset }. I file sono mostrati com'erano subito prima.
rescue-segments = Blocchi memorizzati: { $blocks } (file di segmento: { $segments }, { $size } su disco)
rescue-torn = Byte illeggibili alla fine dei segmenti, ignorati (scrittura interrotta o danno): { $size }
rescue-segment-error = Impossibile leggere il segmento { $id }: { $error }
rescue-contents = Contenuto: { $files }, { $dirs }, collegamenti: { $links }, { $size }
rescue-missing = Blocchi assenti da tutti i segmenti: { $count }. I file interessati conterranno zeri al loro posto.
rescue-interrupted = Un'operazione su questo archivio è stata interrotta ({ $operation }). Se Slimmy è ancora installato, "slimmy repair" la completa o la annulla.
rescue-no-space = L'estrazione richiede { $needed }, ma su { $path } sono liberi solo { $free }.
rescue-extracting = Estrazione in { $path }
rescue-extracted = Estratti: { $files }, { $dirs }, collegamenti: { $links }, { $size } in { $time }.
rescue-damaged = File danneggiati, con zeri dove il contenuto non era leggibile: { $count }
rescue-bad-blocks = blocchi illeggibili: { $count }
rescue-warnings = Non riprodotto esattamente: { $count }
rescue-store-untouched = L'archivio è stato solo letto; non è cambiato nulla.
rescue-move-hint = Controllare il risultato, poi spostarlo in { $path } se è lì che deve stare.
rescue-move-member-hint = Controllare { $folder }, poi spostarlo in { $path } se è lì che deve stare.
rescue-verify-ok = Ogni blocco di { $files } è stato letto e corrisponde al suo checksum ({ $size }).

## Desktop application (slimmy-desktop)

desk-on = Attivo
desk-off = Disattivo
desk-loading = Caricamento…
desk-loading-detail = Lettura dello stato di Slimmy su questo computer.
desk-load-failed = Impossibile leggere lo stato di Slimmy
desk-starting = Avvio…
desk-saved = Salvato.
desk-done = Fatto.
desk-dismiss = Chiudi
desk-close = Chiudi
desk-collapse = Comprimi
desk-expand = Espandi
desk-notifications = Notifiche
desk-action-failed = Non ha funzionato
desk-open-activity = Apri l'attività
desk-waiting-daemon = Parte appena il controllo automatico è finito.
desk-cancel = Annulla
desk-continue = Continua
desk-pause = Pausa
desk-resume = Riprendi
desk-retry = Riprova
desk-refresh = Aggiorna
desk-enable = Attiva
desk-remove = Rimuovi
desk-remove-item = Rimuovi { $item }
desk-add = Aggiungi
desk-add-to = Aggiungi a { $list }
desk-browse = Scegli una cartella…
desk-back = Indietro
desk-next = Avanti
desk-skip = Salta la configurazione
desk-finish = Fine
desk-get-started = Inizia
desk-none = Nessuno
desk-auto = Automatico
desk-never = Mai
desk-unlimited = Nessun limite
desk-available = disponibile
desk-unavailable = non disponibile
desk-idle = inattivo
desk-estimate = stima
desk-list-empty = Ancora niente.
desk-search = Cerca progetti
desk-search-placeholder = Nome o percorso
desk-path = Cartella
desk-path-placeholder = ~/Progetti
desk-pattern = Modello
desk-pattern-placeholder = **/vendor/**
desk-docker-protect-input = Etichetta, immagine o progetto Compose
desk-docker-protect-placeholder = com.example.keep o postgres:*
desk-filter = Filtro
desk-sort = Ordina per
desk-reveal = Mostra nel gestore file
desk-see-all = Vedi tutto
desk-version = Versione

desk-nav = Sezioni
desk-nav-dashboard = Panoramica
desk-nav-projects = Progetti
desk-nav-docker = Docker
desk-nav-storage = Archiviazione
desk-nav-activity = Attività
desk-nav-settings = Impostazioni

desk-daemon = Servizio in background
desk-daemon-active = Attivo
desk-daemon-working = Al lavoro
desk-daemon-paused = In pausa
desk-daemon-holding = In attesa
desk-daemon-manual = Automazione disattiva
desk-daemon-off = Non in esecuzione
desk-daemon-off-detail = Il servizio in background non è in esecuzione: non accade nulla automaticamente.
desk-daemon-start = Avvialo
desk-daemon-job = { $job }, avviato { $time } da { $origin }
desk-origin-schedule = la pianificazione
desk-origin-cli = la riga di comando
desk-origin-desktop = questa applicazione
desk-until = fino a { $time }
desk-until-resumed = finché non riprendi
desk-next-cycle = prossimo controllo { $time }
desk-pause-hour = Pausa di un'ora
desk-pause-hour-detail = Nessun lavoro automatico per un'ora; poi riprende da solo.
desk-pause-forever-detail = Nessun lavoro automatico finché non lo riprendi.
desk-paused-for = { $minutes ->
    [one] Il lavoro automatico è in pausa per { $minutes } minuto.
   *[other] Il lavoro automatico è in pausa per { $minutes } minuti.
}
desk-service = Avvio con la sessione
desk-service-running = Avviato dalla tua sessione
desk-service-installed = Si avvia con la tua sessione
desk-service-not-installed = Non si avvia con la tua sessione
desk-service-unavailable = Nessun gestore di servizi qui
desk-service-install = Avvia con la mia sessione
desk-service-uninstall = Non avviare più con la mia sessione

desk-job-scan = Analisi in corso
desk-job-plan = Preparazione del piano
desk-job-optimize = Ottimizzazione in corso
desk-job-fix-access = Restituzione delle cartelle
desk-job-restore = Ripristino in corso
desk-job-repair = Riparazione in corso
desk-job-verify = Verifica in corso
desk-job-compact = Restituzione dello spazio
desk-job-compact-failed = Non è stato possibile restituire lo spazio
desk-job-trim = TRIM in corso
desk-job-docker = Analisi di Docker
desk-job-docker-cleanup = Pulizia di Docker
desk-job-docker-cache-prune = Sfoltimento della cache di build
desk-job-scan-failed = L'analisi non è riuscita
desk-job-plan-failed = Impossibile preparare il piano
desk-job-optimize-failed = L'ottimizzazione non è riuscita
desk-job-fix-access-failed = Non è stato possibile restituire le cartelle
desk-job-restore-failed = Il ripristino non è riuscito
desk-job-repair-failed = La riparazione non è riuscita
desk-job-verify-failed = La verifica non è riuscita
desk-job-trim-failed = TRIM non è stato eseguito
desk-job-docker-failed = Impossibile analizzare Docker
desk-job-docker-cleanup-failed = La pulizia di Docker non è riuscita
desk-job-docker-cache-prune-failed = Impossibile sfoltire la cache di build
desk-job-paused = In pausa in un punto sicuro
desk-cancelling = Arresto al prossimo punto sicuro…
desk-files-scanned = { $count ->
    [one] { $count } file esaminato
   *[other] { $count } file esaminati
}
desk-files-processed = { $count ->
    [one] { $count } file elaborato
   *[other] { $count } file elaborati
}
desk-rate = { $size }/s
desk-saved-so-far = { $size } risparmiati finora
desk-errors = { $count ->
    [one] { $count } errore
   *[other] { $count } errori
}

desk-scan-done = Analisi completata
desk-scan-partial = Analisi interrotta prima: dati parziali
desk-scan-done-detail = { $projects ->
    [one] { $projects } progetto, { $size } di dipendenze, build e cache, in { $time }.
   *[other] { $projects } progetti, { $size } di dipendenze, build e cache, in { $time }.
}
desk-optimize-done = Ottimizzazione completata
desk-optimize-partial = Ottimizzazione terminata con errori
desk-optimize-done-detail = { $failed ->
    [0] { $saved } risparmiati e { $freed } liberati, misurati su disco, in { $time }.
    [one] { $saved } risparmiati e { $freed } liberati, misurati su disco, in { $time }. { $failed } azione non è riuscita; non si è perso nulla.
   *[other] { $saved } risparmiati e { $freed } liberati, misurati su disco, in { $time }. { $failed } azioni non sono riuscite; non si è perso nulla.
}
desk-optimize-saved-detail = { $failed ->
    [0] { $saved } risparmiati, misurati su disco, in { $time }.
    [one] { $saved } risparmiati, misurati su disco, in { $time }. { $failed } azione non è riuscita; non si è perso nulla.
   *[other] { $saved } risparmiati, misurati su disco, in { $time }. { $failed } azioni non sono riuscite; non si è perso nulla.
}
desk-restore-done = { $count ->
    [one] { $count } cartella ripristinata
   *[other] { $count } cartelle ripristinate
}
desk-repair-done = { $count ->
    [one] { $count } cartella controllata e servita
   *[other] { $count } cartelle controllate e servite
}
desk-verify-ok = { $count ->
    [one] { $count } cartella verificata: ogni blocco corrisponde
   *[other] { $count } cartelle verificate: ogni blocco corrisponde
}
desk-verify-damaged = Sono stati trovati danni
desk-cancelled = Interrotto
desk-cancelled-detail = Interrotto in un punto sicuro. Tutto è com'era prima del passaggio in corso.
desk-docker-cleaned = { $count ->
    [one] { $count } risorsa Docker rimossa, { $size } liberati (misurati)
   *[other] { $count } risorse Docker rimosse, { $size } liberati (misurati)
}
desk-docker-refused = { $count ->
    [one] { $count } è stata mantenuta: Docker ha rifiutato o è diventata in uso.
   *[other] { $count } sono state mantenute: Docker ha rifiutato o sono diventate in uso.
}
desk-docker-cache-pruned = Cache di build sfoltita: { $size } liberati (misurati)
desk-notice-scanned = Analisi completata: circa { $size } potrebbero essere risparmiati senza eliminare nulla.
desk-notice-update = Slimmy { $version } è disponibile.

desk-scan = Analizza
desk-scan-detail = Riesamina le tue cartelle. Legge soltanto; non cambia nulla.
desk-scan-my-computer = Analizza il mio computer
desk-review-title = Rivedi il piano
desk-tune-title = Evitare lo spreco alla fonte
desk-tune-detail = Impostazioni dei tuoi strumenti che evitano di occupare spazio. Ognuna cambia una sola riga del file dello strumento e si può annullare.
desk-tune-apply = Applica
desk-tune-undo = Annulla
desk-tune-applied = Impostazione applicata.
desk-tune-undone = Impostazione rimessa com'era.
desk-tune-is-applied = Applicata da Slimmy.
desk-review-detail = Non è ancora cambiato nulla. Scegli cosa può fare Slimmy, controlla l'elenco, poi ottimizza.
desk-review-and-optimize = Rivedi e ottimizza
desk-ready-title =
    { $count ->
    [one] ≈ { $size } da risparmiare in { $count } cartella
    *[other] ≈ { $size } da risparmiare in { $count } cartelle
    }
desk-review-step-allow = Cosa può fare Slimmy
desk-review-step-allow-detail = Nulla cambia prima dell'ultimo passo.
desk-review-step-folders = Cartelle
desk-review-step-folders-detail = Compresso o condiviso, ogni file resta dov'è, e tutto si può annullare.
desk-review-step-deletions = Eliminazioni
desk-review-step-deletions-detail = Si elimina solo ciò che spunti. Si può rigenerare, non annullare.
desk-review-step-confirm = Conferma
desk-review-step-confirm-detail = Come si spostano le cartelle e cosa dovrebbe recuperare ogni disco.
desk-plan-preparing = Il piano viene preparato dall'ultima analisi.
desk-last-scan = Ultima analisi { $time }
desk-no-scan-yet = Nessuna analisi finora
desk-first-scan = Scopri cosa si può risparmiare
desk-first-scan-detail = Un'analisi si limita a leggere: misura dipendenze, build e cache e stima quanto farebbero risparmiare compressione e condivisione.
desk-rule-warnings = { $count ->
    [0] Tutte le regole caricate
    [one] Impossibile leggere { $count } file di regole; vedi «slimmy config rules».
   *[other] Impossibile leggere { $count } file di regole; vedi «slimmy config rules».
}

desk-stat-storage = Archiviazione
desk-stat-free = { $size } liberi
desk-stat-managed = Gestito da Slimmy
desk-stat-managed-detail = { $count ->
    [one] { $count } cartella con { $size }
   *[other] { $count } cartelle con { $size }
}
desk-stat-saved = Totale nel tempo
desk-stat-gain = Risparmio attuale
desk-stat-loss = Perdita attuale
desk-stat-gain-detail = fino a { $size } recuperabili
desk-stat-saved-detail = compressione { $compression }, condivisione { $dedup }, misurati
desk-stat-freed = Liberato eliminando
desk-stat-freed-detail = contenuto rigenerabile che hai scelto di eliminare
desk-stat-remaining = Ancora risparmiabile
desk-stat-remaining-detail = stimato dall'ultima analisi
desk-stat-sizes = Dimensione su disco
desk-stat-sizes-detail = { $logical } di contenuto
desk-stat-projects = Progetti
desk-stat-projects-detail = { $count } ottimizzati

desk-chart-title = Spazio nel tempo
desk-chart-label = Spazio risparmiato e liberato nel tempo, misurato: { $size } in totale
desk-chart-empty = La curva compare dopo le prime ottimizzazioni.
desk-ecosystems-title = Per ecosistema
desk-ecosystems-legend = Su disco · risparmiabile (stima)
desk-ecosystems-empty = Esegui un'analisi per vedere dove va lo spazio.
desk-health-title = Stato dell'archiviazione
desk-health-nothing = Ancora nulla di gestito
desk-health-ok = { $count ->
    [one] { $count } cartella servita normalmente
   *[other] { $count } cartelle servite normalmente
}
desk-health-problems = { $count ->
    [one] { $count } cartella richiede attenzione
   *[other] { $count } cartelle richiedono attenzione
}
desk-native-compression = Compressione del file system
desk-repair = Ripara
desk-repair-detail = Completa o annulla le operazioni interrotte e servi di nuovo ogni cartella gestita.
desk-recent-title = Attività recente

desk-allow-compression = Comprimi
desk-allow-compression-detail = I file restano dove sono e si leggono allo stesso modo; occupano meno spazio. Reversibile.
desk-allow-dedup = Condividi i file identici
desk-allow-dedup-detail = I file identici condividono lo spazio e restano indipendenti. Reversibile.
desk-allow-cleanup = Elimina contenuto rigenerabile
desk-allow-cleanup-detail = Solo ciò che i tuoi strumenti ricostruiscono (dipendenze, build). Irreversibile; scelto uno per uno.
desk-category-compression = { $count ->
    [one] Compressione · { $count } cartella
   *[other] Compressione · { $count } cartelle
}
desk-category-dedup = { $count ->
    [one] Condivisione · { $count } gruppo
   *[other] Condivisione · { $count } gruppi
}
desk-category-cleanup = { $count ->
    [one] Eliminazione · { $count } cartella
   *[other] Eliminazione · { $count } cartelle
}
desk-category-docker = { $count ->
    [one] Docker · { $count } azione
   *[other] Docker · { $count } azioni
}
desk-category-not-allowed = Non consentito sopra: restano intatti.
desk-allow-docker = Rimuovere i dati Docker inutilizzati
desk-allow-docker-detail = Immagini, container fermi e cache di build che nulla usa. I volumi non vengono mai toccati. Scelti uno per uno.
desk-category-access = { $count ->
    [one] Accesso · { $count } cartella
   *[other] Accesso · { $count } cartelle
}
desk-cleanup-summary = { $count ->
    [one] { $count } cartella ({ $size }) verrà eliminata.
   *[other] { $count } cartelle ({ $size }) verranno eliminate.
}
desk-nothing-selected = Non è selezionato nulla: spunta nel piano qui sotto ciò che va fatto.
desk-undo = Annullabile: { $value }
desk-irreversible = Irreversibile
desk-no-plan = Ancora nessun piano
desk-no-plan-detail = Esegui un'analisi o prepara un'anteprima dall'ultima.
desk-plan-empty-detail = Tutto ciò che è stato trovato è già ottimizzato, in uso, protetto o troppo piccolo per valerne la pena.
desk-plan-total = { $count ->
    [one] { $count } azione, circa { $size }
   *[other] { $count } azioni, circa { $size }
}
desk-optimize-now = Ottimizza ora
desk-optimize-amount = Ottimizza ≈ { $size }
desk-optimize-project = Ottimizza ora
desk-optimize-project-detail = Seleziona ciò che fa risparmiare spazio in questo progetto senza eliminare nulla, da confermare nella panoramica. Il controllo automatico lo farebbe quando il progetto è inattivo.
desk-fix-access-hint = Parte di questa cartella appartiene a un altro utente, di solito root perché l'ha creata un container Docker. Per evitarlo, avvia il container con il tuo utente (user: "$UID:$GID" in Compose).
desk-fix-access-detail = Ti rende di nuovo proprietario di questa cartella. Il sistema chiede la password di amministratore; Slimmy non la vede mai.
desk-fix-all = Restituisci tutto ({ $count })
desk-fix-all-detail = Ti restituisce in una volta tutte le cartelle che non è stato possibile spostare. Il sistema chiede la password di amministratore al massimo una volta, e solo se un altro utente ne possiede una parte.
desk-fixed =
    { $count ->
    [one] { $count } cartella è di nuovo tua
    *[other] { $count } cartelle sono di nuovo tue
    }
desk-fixed-password =
    { $count ->
    [one] { $count } ha richiesto la password di amministratore; le altre andavano solo riaperte.
    *[other] { $count } hanno richiesto la password di amministratore; le altre andavano solo riaperte.
    }
desk-optimize-them = Ottimizzale ora

desk-projects-empty = Ancora nessun progetto
desk-projects-subtitle = { $count ->
    [one] { $count } progetto trovato dall'analisi del { $time }
   *[other] { $count } progetti trovati dall'analisi del { $time }
}
desk-filter-all = Tutti
desk-filter-optimized = Ottimizzati
desk-filter-savable = Risparmiabili
desk-filter-protected = Protetti
desk-sort-size = Dimensione
desk-sort-savings = Risparmio
desk-sort-name = Nome
desk-sort-activity = Attività
desk-state-protected = protetto
desk-state-optimized = ottimizzato
desk-state-approved = non ancora ottimizzato
desk-no-match = Nessun progetto corrisponde
desk-no-match-detail = Cambia la ricerca o il filtro.
desk-logical = { $size } di contenuto
desk-before-after = Prima → dopo
desk-saved-measured = { $size } risparmiati, misurati
desk-directories = Cartelle
desk-approve = Approva per l'automazione
desk-unapprove = Togli dall'automazione
desk-approve-detail = Il servizio in background potrà comprimere e condividere file qui, mai eliminare.
desk-protect = Non toccare mai
desk-unprotect = Consenti di nuovo
desk-protect-detail = Slimmy non cambierà mai nulla in questa cartella.
desk-restore-confirm-title = Ripristinare { $path }?
desk-restore-confirm-body = Torna a essere una cartella normale, con esattamente gli stessi file. Resta brevemente non disponibile durante lo spostamento e richiede tutta la sua dimensione libera su disco.
desk-tech-target = Regola { $rule } · { $ecosystem } · rigenerabile: { $regenerable } · contenuto { $logical } · condiviso { $shared } · { $files } file · indizio { $evidence }
desk-tech-project = Git: { $git } · worktree: { $worktree } · monorepo: { $monorepo } · manifest: { $manifests }
desk-tech-managed = Archiviato in { $location } · { $codec } livello { $level } · { $files } file · dal { $created }

desk-docker-off = Il supporto Docker è disattivato
desk-docker-subtitle = Immagini, container, volumi e cache di build, in sola lettura fino alla pulizia.
desk-docker-analyze = Analizza Docker
desk-docker-analyze-title = Analizza lo spazio usato da Docker
desk-docker-analyze-detail = Slimmy legge cosa contiene Docker e cosa lo usa. Nulla viene rimosso senza la tua conferma, e i volumi mai.
desk-docker-failed = Impossibile leggere Docker
desk-docker-header = Docker { $version } · contesto { $context } · letto { $time }
desk-docker-tab-overview = Panoramica
desk-docker-tab-images = Immagini
desk-docker-tab-containers = Container
desk-docker-tab-volumes = Volumi
desk-docker-tab-build-cache = Cache di build
desk-docker-tab-builders = Builder
desk-docker-tab-policies = Conservazione
desk-docker-tab-protected = Protetti
desk-docker-tab-cleanup = Anteprima della pulizia
desk-docker-images-detail = { $count } immagini, { $unused } solo in quelle inutilizzate
desk-docker-containers-detail = { $count } container, { $stopped } fermati
desk-docker-volumes-detail = { $count } volumi, { $unused } inutilizzati
desk-docker-cache-detail = { $size } in uso
desk-docker-engine = Motore
desk-docker-kind = Tipo
desk-docker-desktop = Docker Desktop
desk-docker-rootless = Docker senza root
desk-docker-engine-kind = Docker Engine
desk-storage-driver = Driver di archiviazione
desk-root-dir = Cartella dei dati
desk-log-driver = Driver dei log
desk-endpoint = Endpoint
desk-exclusive = Solo propria
desk-writable = Scritto
desk-compose = Progetto Compose
desk-current = Attuale
desk-configured = configurato
desk-not-configured = nessuno
desk-buildx-missing = Docker Buildx non è installato: impossibile elencare i builder.
desk-docker-cache-prune = Sfoltisci la cache di build
desk-docker-clean = Pulisci
desk-docker-opt-images = Immagini inutilizzate
desk-docker-opt-containers = Container fermati
desk-docker-opt-networks = Reti inutilizzate
desk-docker-opt-build-cache = Cache di build oltre il budget o più vecchia del limite
desk-cfg-docker-image-min-age-hours = Mantieni le immagini più recenti di
desk-cfg-docker-keep-versions-per-repository = Versioni mantenute per repository
desk-cfg-docker-build-cache-budget-bytes = Budget della cache di build
desk-cfg-docker-build-cache-min-age-hours = Mantieni la cache di build più recente di
desk-cfg-docker-prune-stopped-containers = Rimuovi i container fermati
desk-cfg-docker-prune-unused-networks = Rimuovi le reti inutilizzate

desk-storage-subtitle = I dischi, cosa sanno fare i loro file system e ogni cartella gestita da Slimmy.
desk-volume-usage = { $used } usati su { $total } · { $free } liberi
desk-read-only = sola lettura
desk-removable = rimovibile
desk-network = rete
desk-cap-compression = compressione
desk-cap-reflink = copy-on-write
desk-cap-fuse = FUSE
desk-cap-sparse = file sparsi
desk-cap-dedupe-range = condivisione di extent
desk-cap-hardlinks = collegamenti fisici
desk-cap-per-directory = compressione per cartella
desk-backends = Metodi
desk-stability-validated = pronto
desk-stability-experimental = sperimentale
desk-stability-unavailable = non qui
desk-backend-reason-not-btrfs = non è un file system Btrfs
desk-backend-reason-volume-not-writable = sola lettura o remoto
desk-backend-reason-dataset-wide-setting = un'impostazione dell'intero dataset, lasciata a te
desk-backend-reason-not-ntfs = non è un volume NTFS su Windows
desk-backend-reason-linux-only = solo Linux
desk-backend-reason-fuse-not-available = FUSE non è disponibile
desk-backend-reason-native-compression-preferred = il file system comprime da sé
desk-backend-reason-no-atomic-extent-sharing = nessuna condivisione sicura di extent
desk-backend-reason-no-copy-on-write = nessun copy-on-write
desk-no-volumes = Nessun disco trovato
desk-no-volumes-detail = Slimmy non è riuscito a elencare i file system montati.
desk-managed-title = Cartelle gestite
desk-disks-title = Stato dei dischi
desk-trim-now = Esegui TRIM ora
desk-content = Contenuto
desk-verify = Verifica
desk-compact = Compatta
desk-compact-detail = Restituisce lo spazio che i file eliminati o riscritti occupano ancora negli archivi. Nessun file cambia e le cartelle restano utilizzabili.
desk-compact-done = { $size } recuperati
desk-compact-nothing = Niente che valga la pena recuperare
desk-rewritten-detail = La compressione lì rende poco e usura il disco. Ripristinata, torna una cartella normale che l’ottimizzazione automatica lascia stare.
desk-left-alone = Cartelle lasciate stare
desk-restore-all = Ripristina tutto
desk-restore-all-body = Ogni cartella gestita torna a essere una cartella normale. Ognuna richiede tutta la sua dimensione libera su disco; le cartelle in uso vengono saltate.
desk-fuse-missing = FUSE non è disponibile: le cartelle compresse non possono essere servite su questo computer.

desk-activity-subtitle = Cosa è in corso, cosa è previsto e ogni risultato, misurato.
desk-export-csv = Esporta CSV
desk-now-title = Adesso
desk-no-job = Non c'è nulla in corso in questa applicazione.
desk-scheduled = Previsto
desk-last-cycle = Ultimo controllo automatico
desk-interrupted-title = Operazioni interrotte
desk-interrupted-detail = Queste cartelle erano in fase di spostamento quando qualcosa si è fermato. I dati sono al sicuro; la riparazione completa o annulla ogni operazione.
desk-history-all = Tutto
desk-history-done = Completato
desk-history-failed = Non riuscito
desk-history-cancelled = Interrotto
desk-failures = { $count } non riuscite su { $total } operazioni
desk-diagnostics = Diagnostica
desk-config-file = File di configurazione
desk-data-dir = Dati
desk-rules-dir = Regole
desk-rules = Regole
desk-fuse = FUSE
desk-open-logs = Apri la cartella dei log
desk-open-data = Apri la cartella dei dati
desk-logs-journal = Quando la sessione avvia il servizio in background, il suo log è nel journal di sistema (journalctl --user -u slimmy).
desk-log-tail = Ultime righe del log

desk-settings-subtitle = Le modifiche si applicano subito e raggiungono il servizio in background.
desk-settings-general = Generale
desk-settings-automation = Automazione
desk-settings-locations = Percorsi analizzati
desk-settings-exclusions = Esclusioni
desk-settings-backends = Metodi di archiviazione
desk-settings-compression = Compressione
desk-settings-dedup = Deduplicazione
desk-settings-docker = Docker
desk-settings-performance = Prestazioni
desk-settings-notifications = Notifiche
desk-settings-appearance = Aspetto
desk-settings-language = Lingua
desk-settings-privacy = Privacy
desk-settings-updates = Aggiornamenti
desk-settings-advanced = Avanzate
desk-settings-recovery = Ripristino
desk-settings-general-detail = Il servizio in background svolge il lavoro automatico; questa applicazione si limita a mostrarlo e a dargli ordini. Chiudere l'applicazione non lo ferma mai.
desk-settings-automation-detail = Il lavoro automatico comprime e condivide solo file, solo nelle cartelle approvate, e non elimina mai nulla.
desk-settings-locations-detail = Dove le analisi cercano progetti e cache.
desk-settings-exclusions-detail = Le cartelle protette non vengono mai modificate. I modelli nascondono del tutto i percorsi alle analisi.
desk-settings-backends-detail = Come Slimmy comprime dipende dal file system. I metodi pronti sono coperti da test end-to-end; quelli sperimentali vanno attivati da te.
desk-settings-compression-detail = Livelli più alti risparmiano di più e costano più CPU in scrittura. La lettura resta veloce a ogni livello.
desk-settings-performance-detail = Il lavoro automatico si fa da parte quando il computer è occupato, a batteria o con poca memoria.
desk-settings-language-detail = L'interfaccia cambia subito. «Automatico» segue il sistema.
desk-settings-advanced-detail = Tutto questo è anche nel file di configurazione e tramite «slimmy config».
desk-settings-recovery-detail = Se qualcosa è andato storto (un crash, un disco pieno), queste azioni riportano ogni cartella gestita a uno stato noto.
desk-show-onboarding = Rivedi la guida di benvenuto
desk-scan-roots = Cartelle da analizzare
desk-exclude-patterns = Modelli esclusi dalle analisi
desk-experimental-warning = I metodi sperimentali non sono ancora collaudati su carichi reali. Conserva copie di ciò che conta.
desk-see-storage = Vedi i metodi di ogni disco
desk-codec-zstd = Zstandard (bilanciato)
desk-codec-lz4 = LZ4 (il più veloce)
desk-codec-none = Nessuno
desk-theme-auto = Come il sistema
desk-theme-light = Chiaro
desk-theme-dark = Scuro
desk-language-auto = Automatica
desk-privacy-title = Nessuna telemetria
desk-privacy-detail = Slimmy non raccoglie nulla e non invia nulla su di te. La sua unica richiesta di rete è la ricerca di aggiornamenti, quando la chiedi o la attivi.
desk-settings-updates-detail = Slimmy cerca nuove versioni solo quando lo chiedi, oppure una volta al giorno se lo attivi qui sotto. Chiede a GitHub l'elenco delle versioni e non invia nulla su questo computer.
desk-cfg-updates-check-automatically = Cercare nuove versioni automaticamente
desk-cfg-updates-check-automatically-detail = Una volta al giorno, finché l'applicazione è aperta.
desk-cfg-updates-channel = Versioni proposte
desk-update-channel-auto = Consigliato
desk-update-channel-stable = Solo stabili
desk-update-channel-pre-release = Anche preversioni
desk-update-installed-version = Versione installata
desk-update-check = Controlla ora
desk-update-checking = Controllo in corso…
desk-update-last-checked = Ultimo controllo: { $date }
desk-update-install = Installa la { $version }
desk-update-installing = Installazione della { $version }…
desk-update-restart = Slimmy { $version } è installato. Riavvia l'applicazione per usarlo.
desk-update-open-page = Apri la pagina di download
desk-update-copy-command = Copia il comando
desk-update-copied = Comando copiato.
desk-update-failed = L'aggiornamento non è riuscito: { $reason }
desk-clear-history = Cancella la cronologia
desk-open-config = Apri il file di configurazione
desk-open-rules = Apri la cartella delle regole
desk-cli-hint = Ogni impostazione è disponibile anche dalla riga di comando: «slimmy config set chiave valore».
desk-rescue-title = Se Slimmy stesso non si avvia
desk-rescue-detail = Lo strumento autonomo «slimmy-rescue» legge direttamente un archivio ed estrae i suoi file, senza demone, database o FUSE.
desk-tray-unavailable = Nessuna icona nell'area di notifica in questa sessione
desk-tray-unavailable-detail = Questo desktop non mostra icone nell'area di notifica. Su GNOME le aggiunge l'estensione AppIndicator; Slimmy non la installa mai al posto tuo. Chiudere la finestra chiude l'applicazione; il servizio in background continua.

desk-cfg-automation-enabled = Ottimizzazione automatica
desk-cfg-automation-enabled-detail = Comprimi e condividi file nelle cartelle approvate quando il computer è inattivo.
desk-cfg-automation-compress = Comprimi
desk-cfg-automation-dedup = Condividi i file identici
desk-cfg-automation-adopt-cold = Sposta solo le cartelle inattive da tempo
desk-cfg-automation-adopt-cold-detail = Attivo: solo le cartelle non modificate da molto tempo (30 giorni per impostazione predefinita) passano in un archivio compresso. Disattivo: anche quelle non modificate da qualche ora. Una cartella in uso non viene mai spostata, e tutte restano nello stesso posto.
desk-cfg-automation-scan-interval-minutes = Controlla ogni
desk-cfg-automation-disk-pressure-percent = Avvisa quando lo spazio libero scende sotto
desk-cfg-automation-act-on-disk-pressure = Agire prima quando un disco è quasi pieno
desk-cfg-automation-act-on-disk-pressure-detail = Sotto la soglia indicata sopra, le cartelle inutilizzate da 15 minuti vengono compresse senza attendere e il servizio controlla ogni mezz'ora. Le cartelle in uso non vengono mai toccate.
desk-cfg-automation-compact = Restituire lo spazio automaticamente
desk-cfg-automation-compact-detail = I file eliminati o riscritti occupano ancora spazio negli archivi compressi. Slimmy lo restituisce quando ce n’è abbastanza, anche con l’ottimizzazione automatica disattivata. Le cartelle restano utilizzabili.
desk-cfg-automation-managed-quota-bytes = Spazio massimo gestito da Slimmy
desk-cfg-scan-estimate-compression = Stima la compressione durante le analisi
desk-cfg-scan-estimate-compression-detail = Legge campioni di file per stimare il risparmio. Analisi più lente, stime migliori.
desk-cfg-scan-hot-window-secs = Considera in uso se modificato da meno di
desk-cfg-scan-cold-after-secs = Considera inattivo dopo
desk-cfg-compression-experimental-backends = Consenti metodi sperimentali
desk-cfg-compression-experimental-backends-detail = Ad esempio la compressione Btrfs e la condivisione copy-on-write.
desk-cfg-compression-codec = Metodo
desk-cfg-compression-level-hot = Livello per progetti attivi
desk-cfg-compression-level-warm = Livello per progetti recenti
desk-cfg-compression-level-cold = Livello per progetti inattivi
desk-cfg-compression-min-gain-percent = Salta se il guadagno è inferiore a
desk-cfg-compression-block-size-kib = Dimensione del blocco
desk-cfg-compression-cache-mib = Cache di lettura
desk-cfg-dedup-enabled = Condividi i file identici
desk-cfg-dedup-min-file-size = Ignora i file più piccoli di
desk-cfg-docker-enabled = Supporto Docker
desk-cfg-docker-enabled-detail = Analizza Docker e proponi pulizie. Se disattivato, Slimmy non contatta mai Docker.
desk-cfg-performance-workers = Lavori in parallelo
desk-cfg-performance-pause-above-load-percent = Pausa quando il processore è occupato oltre
desk-cfg-performance-pause-on-battery = Pausa a batteria
desk-cfg-performance-min-available-memory-mib = Pausa quando la memoria libera scende sotto
desk-cfg-notifications-enabled = Notifiche
desk-cfg-notifications-on-completion = Quando un'operazione termina
desk-cfg-notifications-on-error = Quando qualcosa non riesce
desk-cfg-notifications-on-disk-pressure = Quando un disco è quasi pieno
desk-cfg-notifications-on-disk-wear = Quando un disco si usura troppo in fretta
desk-cfg-notifications-on-cycle-start = Quando inizia un controllo automatico
desk-cfg-appearance-theme = Tema
desk-cfg-appearance-text-scale = Dimensione del testo
desk-cfg-appearance-reduce-motion = Riduci il movimento
desk-cfg-appearance-reduce-motion-detail = Nessuna animazione.
desk-cfg-appearance-tray-icon = Icona nell'area di notifica
desk-cfg-appearance-tray-icon-detail = Accesso rapido a Slimmy dall'area di notifica. Ha effetto al prossimo avvio.
desk-cfg-appearance-show-technical-details = Mostra dettagli tecnici
desk-cfg-appearance-show-technical-details-detail = Regole, codec, identificatori e percorsi utili per capire o segnalare un problema.

desk-onb-step = Passo { $step } di { $total }
desk-onb-0-title = Benvenuto in Slimmy
desk-onb-0-body = Slimmy recupera lo spazio su disco occupato da dipendenze, build e cache, senza rompere i tuoi progetti.
desk-onb-point-compress-title = Comprimere dove stanno le cose
desk-onb-point-compress-body = Le cartelle restano nello stesso posto e si leggono allo stesso modo; occupano solo meno spazio.
desk-onb-point-dedup-title = Archiviare una sola volta i file identici
desk-onb-point-dedup-body = Le copie dello stesso file condividono lo spazio e restano indipendenti.
desk-onb-point-undo-title = Tutto si può annullare
desk-onb-point-undo-body = Ripristina qualsiasi cartella come cartella normale in qualsiasi momento. L'eliminazione non è mai automatica.
desk-onb-point-safe-title = Nulla cambia senza di te
desk-onb-point-safe-body = Prima vedi il piano. Slimmy agisce solo nelle cartelle che approvi.
desk-onb-1-title = Scegli la lingua
desk-onb-1-body = Potrai cambiarla più tardi nelle impostazioni.
desk-onb-2-title = I tuoi dischi
desk-onb-2-body = Slimmy ha verificato cosa sa fare ogni file system. Non serve capirne i dettagli.
desk-onb-volume-ok = Può comprimere ({ $method })
desk-onb-volume-native = Il file system può comprimere
desk-onb-volume-none = Solo analisi
desk-onb-3-title = Cerca spazio da recuperare
desk-onb-3-body = L'analisi si limita a leggere. Richiede da pochi secondi a qualche minuto.
desk-onb-scan-note = Un'analisi non cambia nulla. Puoi fermarla in qualsiasi momento.
desk-onb-4-title = Analisi in corso…
desk-onb-4-body = Questi numeri arrivano direttamente dall'analisi in corso.
desk-onb-5-title = Cosa si potrebbe risparmiare
desk-onb-5-body = Stimato da campioni dei tuoi file. Il risparmio reale viene misurato dopo.
desk-onb-found = Trovato
desk-onb-regenerable = Rigenerabile
desk-onb-regenerable-detail = potrebbe essere eliminato e ricostruito dai tuoi strumenti, solo se lo chiedi
desk-onb-docker = Docker
desk-onb-docker-detail = immagini, container e cache di build che nulla usa
desk-onb-6-title = Cosa è stato trovato
desk-onb-6-body = I tipi di contenuto e gli ecosistemi da cui provengono.
desk-onb-kinds = Tipi di contenuto
desk-onb-7-title = Cosa può fare Slimmy?
desk-onb-7-body = Compressione e condivisione sono reversibili. L'eliminazione resta disattivata a meno che tu non la attivi.
desk-onb-allowed-note = Puoi cambiare queste scelte in qualsiasi momento.
desk-onb-8-title = Il piano
desk-onb-8-body = Ogni riga dice cosa accadrebbe, perché, quanto dovrebbe far risparmiare e se si può annullare. Deseleziona ciò che vuoi lasciare com'è.
desk-onb-9-title = Pronto
desk-onb-9-body = Slimmy eseguirà ora le azioni selezionate, una cartella alla volta.
desk-onb-optimize-note = Le cartelle in uso vengono saltate e lasciate per dopo. Puoi mettere in pausa o fermarti in un punto sicuro.
desk-onb-10-title = Ottimizzazione in corso…
desk-onb-10-body = Ogni cartella passa nel suo archivio, e ogni file vi viene verificato prima che l'originale sia rimosso. I tuoi file non sono mai a rischio.
desk-onb-11-title = Risultati
desk-onb-11-body = Misurati su disco, prima e dopo ogni azione.
desk-onb-12-title = Restare leggeri automaticamente
desk-onb-12-body = Il servizio in background può farlo per te quando il computer è inattivo, solo nelle cartelle che approvi.
desk-onb-automation = Ottimizzazione automatica
desk-onb-automation-detail = Lavora quando il computer è inattivo; si ferma a batteria o quando è occupato.
desk-onb-compress = Comprimi
desk-onb-compress-detail = Reversibile.
desk-onb-dedup = Condividi i file identici
desk-onb-dedup-detail = Reversibile.
desk-onb-no-folders = Nessuna cartella di progetti trovata. Aggiungi cartelle più tardi nelle impostazioni.
desk-onb-cleanup-never = Il lavoro automatico non elimina mai nulla.

desk-tray-open = Apri Slimmy
desk-tray-saved = Risparmiato: { $size }
desk-tray-scan = Analizza ora
desk-tray-pause-job = Metti in pausa l'operazione
desk-tray-resume-job = Riprendi l'operazione
desk-tray-quit = Esci da Slimmy (il servizio in background continua)

## Finestra, selezione, spostamento delle cartelle, chiusura

desk-window-minimize = Riduci a icona
desk-window-maximize = Ingrandisci
desk-window-restore = Ripristina
desk-window-close = Chiudi
desk-onb-scan-roots-note = Vengono esaminate solo queste cartelle. Tieni quelle in cui si trovano i tuoi progetti per un'analisi più rapida.
desk-select-all = Seleziona tutto ({ $count })
desk-select-all-detail = { $selected } selezionate. Le eliminazioni si scelgono nel loro elenco, più in basso.
desk-category-selected = { $selected } selezionate · ≈ { $size }
desk-recommended = Consigliato
desk-migration-title = Come spostare le cartelle nei loro archivi?
desk-migration-copy = Prima copia
desk-migration-copy-detail = Ogni cartella viene copiata per intero e verificata, poi scambiata. Resta utilizzabile fino allo scambio.
desk-migration-copy-needs = Richiede fino a { $needs } di spazio libero; ora ne sono liberi { $free }.
desk-migration-copy-impossible = Non possibile qui: servirebbero { $needs } di spazio libero, e ne sono liberi solo { $free }.
desk-migration-in-place = Risparmio di spazio
desk-migration-in-place-detail = I file vengono spostati a piccoli blocchi, ciascuno verificato prima di eliminarne gli originali: lo spazio si libera man mano. Ogni cartella non è disponibile mentre viene spostata.
desk-migration-in-place-needs = Richiede circa { $needs } di spazio libero. L'annullamento ha effetto quando la cartella in corso è terminata.
desk-migration-reserve = Qualunque sia la modalità, Slimmy lascia sempre { $reserve } liberi sul disco.
desk-migration-choice-auto = Automatico
desk-migration-choice-copy = Prima copia
desk-migration-choice-in-place = Risparmio di spazio
desk-cfg-compression-migration = Spostamento delle cartelle negli archivi
desk-cfg-compression-migration-detail = Automatico risparmia spazio: i file si spostano in piccoli lotti verificati, così il disco non si riempie mai. Prima copia richiede spazio libero per tutto l'archivio, ma ogni cartella resta utilizzabile durante lo spostamento.
desk-cfg-appearance-keep-running = Continua in background quando la finestra è chiusa
desk-cfg-appearance-keep-running-detail = Un'operazione avviata qui prosegue, e l'icona nell'area di notifica resta. Esci dal suo menu. Disattivato: chiudere la finestra chiude Slimmy.
desk-quit-busy = Uscire da Slimmy mentre lavora?
desk-quit-busy-detail = L'operazione si ferma al prossimo punto sicuro, poi Slimmy si chiude. Ciò che è terminato resta fatto, e nulla resta a metà.
desk-quit = Esci
desk-notice-continuing = Slimmy termina l'operazione in background, poi si chiude. Riaprilo per seguirla.

## Disk rings

desk-disk-effect-title = Disco { $disk }
desk-disk-effect-usage = Occupato: { $before } → { $after }
desk-disk-effect-estimated = ≈ { $size } su { $total } da recuperare (stima)
desk-disk-effect-measured = { $size } su { $total } recuperati (misurato)
desk-disk-effect-share = del disco
desk-disk-effect-label = { $disk }: { $share } del disco, occupazione da { $before } a { $after }

## Updates offered

desk-onb-updates = Avvisami quando esce una nuova versione
desk-onb-updates-detail = Una volta al giorno Slimmy chiede a GitHub il numero dell'ultima versione. Non viene inviato nulla su di te e nulla viene installato senza di te.
desk-restart = Riavvia ora
desk-update-how = Come aggiornare
desk-update-later = Più tardi

detached-none = Nessun archivio scollegato.
detached-entry = { $path } — { $state } · { $size } (archivio: { $store })
detached-member = Membro dell’archivio per slimmy-rescue: { $member }
detached-identity = Punto di montaggio originale trovato in { $path }.
detached-candidate = Possibile punto di montaggio in { $path }. Verifica il percorso prima di collegarlo.
detached-trash-path = Trovato nel cestino in { $path }.
detached-discard-hint = Eliminarla definitivamente: slimmy projects discard { $path }
detached-restore-hint = Riportare i suoi file in un’altra cartella: slimmy projects restore { $path } --to <NEW>
detached-aside-hint = Rinominare ciò che c’è e servire di nuovo i file archiviati: slimmy repair { $path }
detached-recreated = { $path } è stata ricreata nel frattempo. Slimmy ne conserva una vecchia copia, che occupa { $size }.
detached-unfinished = La presa in carico di questa cartella è stata interrotta e mai completata: la copia può contenere solo una parte dei file.
detached-original = Il resto della cartella originale è conservato in { $path }.
detached-relocate-confirm = Collegare l’archivio di { $from } a { $to }?
detached-relocated = Archivio disponibile in { $path }.
detached-discard-confirm = Eliminare definitivamente la copia che Slimmy conserva di { $path } ({ $size })? L’azione è irreversibile.
detached-discard-kept = La cartella che ora si trova in { $path } non viene toccata.
detached-discarded = Archivio di { $path } eliminato.
detached-repair-hint = Esegui «slimmy projects detached» per esaminare gli archivi bloccati e le opzioni di recupero.
detached-stale = il processo di montaggio non risponde più
detached-interrupted = operazione interrotta
detached-trashed = nel cestino
detached-missing = percorso mancante
detached-unavailable = percorso non disponibile
detached-offline = non montato
detached-occupied = ricreata nel frattempo
help-projects-detached = Cerca gli archivi scollegati e i possibili nuovi punti di montaggio
help-projects-relocate = Collega un archivio scollegato a un nuovo punto di montaggio
help-projects-discard = Eliminare definitivamente la vecchia copia di una cartella scomparsa o ricreata
detached-discard-terminal = Conferma l’eliminazione in un terminale interattivo.

guided-search = Cartella in cui cercare punti di montaggio spostati (Invio per saltare):
guided-review = Esaminare singolarmente gli archivi rimanenti?
guided-actions = Azione per { $path } (numero, Invio per saltare):
guided-relocate-bulk = Collegare gli archivi ai percorsi mostrati sopra?
guided-title = Archivi scollegati
guided-find = Cerca in un’altra cartella
guided-relocate = Collega
guided-relocate-many = Collega i suggerimenti
guided-choose = Scegli destinazione
guided-restore-elsewhere = Ripristina in un’altra cartella
guided-set-aside = Rinomina ciò che c’è e servi di nuovo i file archiviati
guided-set-aside-confirm = Ciò che ora si trova in { $path } viene rinominato, lì accanto, aggiungendo «.set-aside». Non viene eliminato nulla.
guided-set-aside-done = { $path } è di nuovo disponibile. Ciò che c’era si trova ora in { $aside }.
guided-new-path = Percorso di destinazione
guided-discard = Elimina definitivamente
guided-discard-selected = Elimina selezionati
guided-select-discard = Seleziona per l’eliminazione definitiva
guided-discard-preview = Eliminare definitivamente i file archiviati dei percorsi indicati sotto? L’azione è irreversibile.
    { $paths }
guided-export = Esporta una copia
guided-exported = Copia esportata in { $path }.
