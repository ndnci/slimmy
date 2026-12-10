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
notice-action-failed = Un'ottimizzazione automatica non è riuscita. Non è andato perso nulla; consulta il registro delle attività.
notice-mount-failed = Impossibile montare { $path }. I dati sono al sicuro; esegui «slimmy repair».
notice-disk-pressure = { $path } è quasi pieno: restano { $size }.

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

status-saved = Risparmiato finora: { $size }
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
action-docker-remove = Rimuovere risorse Docker
action-docker-build-cache-prune = Svuotare la cache di build di Docker
action-restore = Ripristinare
risk-low = basso
risk-medium = medio
risk-high = alto
reversibility-reversible = sì
reversibility-content-preserving = sì, contenuto intatto
reversibility-requires-downtime = sì, breve pausa
reversibility-irreversible = no

reason-active = in uso in questo momento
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
reason-unsupported = non supportato su questo file system
reason-compressible-content = contenuto comprimibile
reason-unused-regenerable = rigenerabile e inutilizzata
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
phase-optimize-verify = Verifica
phase-optimize-switch = Commutazione
phase-optimize-cleanup = Completamento
phase-restore-prepare = Preparazione
phase-restore-export = Ripristino
phase-restore-verify = Verifica
phase-restore-switch = Commutazione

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
repair-rolled-back = operazione interrotta annullata
repair-completed = operazione interrotta completata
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
help-repair = Completare o annullare le operazioni interrotte e ripristinare le cartelle gestite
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
rescue-verify-ok = Ogni blocco di { $files } è stato letto e corrisponde al suo checksum ({ $size }).
