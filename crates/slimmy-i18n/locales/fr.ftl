# Slimmy — Français.
# Les noms de commandes, d'options et de clés de configuration ne se traduisent pas.

app-name = Slimmy
app-tagline = Plus d'espace disque libre, automatiquement et en toute sécurité.

## Unités

unit-b = o
unit-kib = Kio
unit-mib = Mio
unit-gib = Gio
unit-tib = Tio
unit-pib = Pio
unit-hour = h
unit-minute = min
unit-second = s

## Décomptes

count-files = { $count ->
    [one] { $count } fichier
   *[other] { $count } fichiers
}
count-projects = { $count ->
    [one] { $count } projet
   *[other] { $count } projets
}
count-directories = { $count ->
    [one] { $count } dossier
   *[other] { $count } dossiers
}
count-actions = { $count ->
    [one] { $count } action
   *[other] { $count } actions
}
count-warnings = { $count ->
    [one] { $count } avertissement
   *[other] { $count } avertissements
}

## Notifications

notice-optimized = Slimmy a libéré { $size } dans vos dossiers approuvés.
notice-compacted = Slimmy a rendu { $size } encore occupés par des fichiers supprimés ou réécrits.
notice-rewritten = { $path } est réécrit sans arrêt ({ $size } par jour). Un dossier ordinaire lui conviendrait mieux : Slimmy peut le restaurer.
notice-action-failed = Slimmy n'a pas pu optimiser { $path }. Il est resté tel quel ; le journal d'activité dit pourquoi.
notice-mount-failed = { $path } n'a pas pu être monté. Ses données sont intactes ; lancez « slimmy repair ».
notice-mounts-failed = { $count } dossiers gérés n'ont pas pu être montés. Leurs données sont intactes ; lancez « slimmy repair ».
notice-disk-pressure = { $path } est presque plein : il reste { $size }.
notice-disk-writes = Il s’écrit bien plus que d’habitude sur le disque { $path } : environ { $size } par jour. « slimmy disk » donne les détails.
notice-disk-wear = Le disque { $path } s’use. « slimmy disk » donne les détails.
notice-cycle-failed = Slimmy n'a pas pu terminer l'optimisation. Ce qui n'a pas pu être fait est resté tel quel ; le journal d'activité dit pourquoi.
notice-cycle-started = Slimmy vérifie vos dossiers approuvés.
time-in = dans { $span }
time-ago = il y a { $span }
time-soon = dans un instant
time-just-now = à l'instant

## Mots et libellés courants

label-error = erreur :
label-warning = attention :
word-yes = oui
word-no = non
word-free = libres
confirm-choices = [o/N]
confirm-yes = oui
confirm-needs-yes = Cette commande demande une confirmation. Lancez-la dans un terminal, ou ajoutez --yes après avoir vérifié ce qu'elle fait.
progress-remaining = encore { $time } environ
list-more = { $count ->
    [one] … et { $count } autre
   *[other] … et { $count } autres
}
dry-run-note = Rien n'a été modifié.

## Colonnes

column-action = Action
column-activity = Activité
column-backend = Méthode
column-content = Contenu
column-count = Nombre
column-created = Création
column-date = Date
column-description = Description
column-directory = Dossier
column-driver = Pilote
column-duration = Durée
column-ecosystem = Écosystème
column-estimate = Estimation
column-filesystem = Système de fichiers
column-free = Libre
column-fuse = FUSE
column-gc = Nettoyage automatique
column-id = ID
column-image = Image
column-kind = Type
column-last-used = Dernière utilisation
column-location = Emplacement
column-name = Nom
column-native-compression = Compression native
column-number = N°
column-on-disk = Sur disque
column-outcome = Résultat
column-project = Projet
column-projects = Projets
column-protection = Protégé par
column-ratio = Taux
column-reflink = Copie sur écriture
column-regenerable = Régénérable
column-reversibility = Réversible
column-risk = Risque
column-rule = Règle
column-savable = Gain possible
column-saved = Gagné
column-selected = Sél.
column-source = Origine
column-state = État
column-target = Cible
column-unused = Inutilisé
column-used-by = Utilisé par
column-volume = Volume

## Analyse

scan-title = Analyse
scan-summary = { $projects ->
    [one] { $files } fichiers analysés en { $time }, { $projects } projet trouvé.
   *[other] { $files } fichiers analysés en { $time }, { $projects } projets trouvés.
}
scan-incomplete = L'analyse a été interrompue : ces chiffres sont partiels.
scan-on-disk = Dépendances, résultats de compilation et caches sur disque : { $size }
scan-savable = Gain possible sans rien supprimer : { $size }
scan-savable-detail = compression { $compression }, déduplication { $dedup }
scan-regenerable = Contenu régénérable qui pourrait être supprimé sur demande : { $size }
scan-estimates-note = Ce sont des estimations faites sur des échantillons. Les gains réels sont mesurés après chaque opération.
scan-next-step = Lancez « slimmy optimize --dry-run » pour voir le plan, ou « slimmy optimize » pour l'exécuter.

## État

status-saved = Cumul depuis le début, mesuré à chaque opération : { $size }
status-gain-now = Place gagnée en ce moment : { $size }
status-loss-now = Les magasins prennent { $size } de plus que leurs fichiers
status-unmeasured = { $count ->
    [one] { $count } dossier n’est pas compté : il n’est pas monté, ou une ancienne version de Slimmy l’a monté.
   *[other] { $count } dossiers ne sont pas comptés : ils ne sont pas montés, ou une ancienne version de Slimmy les a montés.
}
status-store-bigger = { $path } prend { $disk } pour { $content } de fichiers
status-waste = Jusqu’à { $size } récupérables
status-compact-hint = `slimmy compact --all` la rend tout de suite ; le service le fait de lui-même quand il y en a assez.
status-rewritten = { $path } est trop réécrit pour un magasin : { $written } par jour pour { $content } de fichiers
status-rewritten-hint = `slimmy projects restore { $path }` en refait un dossier ordinaire, que l’optimisation automatique laissera tranquille.
status-saved-detail = compression { $compression }, déduplication { $dedup }
status-freed-cleanup = libéré en supprimant du contenu régénérable : { $size }
status-managed = { $count ->
    [one] { $count } dossier géré, { $served } disponible
   *[other] { $count } dossiers gérés, { $served } disponibles
}
status-repair-hint = Lancez « slimmy repair » pour les rétablir.
status-automation-off = L'optimisation automatique est désactivée. Activez-la avec « slimmy config set automation.enabled true ».
status-last-scan = Dernière analyse le { $time } : { $size } peuvent encore être gagnés.
status-no-scan = Aucune analyse pour l'instant. Lancez « slimmy scan ».
state-managed = géré
state-excluded = exclu
state-disabled = désactivée
state-mounted = disponible
state-not-mounted = non monté
state-stale = service de montage arrêté
state-obstructed = autre chose occupe ce chemin
state-migrating = opération interrompue
state-native = compressé par le système de fichiers

## Plan et exécution

plan-title = Plan
plan-empty = Rien ne vaut la peine d'être fait pour le moment.
plan-selected = { $count ->
    [one] { $count } action sélectionnée, environ { $size } à gagner.
   *[other] { $count } actions sélectionnées, environ { $size } à gagner.
}
plan-unselected = { $count ->
    [one] { $count } action est proposée sans être sélectionnée ; choisissez-la avec « slimmy apply --only ».
   *[other] { $count } actions sont proposées sans être sélectionnées ; choisissez-les avec « slimmy apply --only ».
}
plan-skipped = { $count ->
    [one] { $count } dossier laissé de côté :
   *[other] { $count } dossiers laissés de côté :
}
plan-next-step = Lancez « slimmy apply » pour exécuter les actions sélectionnées.
apply-title = Résultats
apply-nothing = Rien à faire.
apply-no-plan = aucun plan enregistré ; lancez d'abord « slimmy plan »
apply-unknown-action = le plan ne contient pas d'action numéro { $number }
apply-downtime-note = Chaque dossier est brièvement indisponible pendant son déplacement. Les dossiers en cours d'utilisation sont ignorés.
apply-confirm = { $count ->
    [one] Exécuter { $count } action (environ { $size }) ?
   *[other] Exécuter { $count } actions (environ { $size }) ?
}
apply-saved = { $size } gagnés en { $time }.
apply-measured-note = Les tailles sont mesurées sur le disque avant et après chaque action.
apply-failures = { $count ->
    [one] { $count } action a échoué. Rien n'a été perdu ; « slimmy history » donne les détails.
   *[other] { $count } actions ont échoué. Rien n'a été perdu ; « slimmy history » donne les détails.
}
cleanup-explanation = Supprimer est la seule chose que Slimmy ne peut pas annuler. Seuls vos outils peuvent reconstruire ces dossiers (en réinstallant ou en recompilant).
cleanup-not-asked = Personne n'est là pour choisir les suppressions : aucune n'a été sélectionnée. Pour en faire, lancez « slimmy plan --cleanup », puis « slimmy apply --only » avec leurs numéros.
cleanup-confirm = { $count ->
    [one] Supprimer aussi { $count } dossier régénérable ({ $size }) ?
   *[other] Supprimer aussi { $count } dossiers régénérables ({ $size }) ?
}
outcome-done = fait
outcome-skipped = ignoré
outcome-failed = échec
outcome-cancelled = annulé

action-compress-native = Compresser via le système de fichiers
action-adopt-into-store = Compresser
action-dedup-files = Partager les fichiers identiques
action-clean-directory = Supprimer
action-prune-cache = Élaguer avec son outil
action-clean-variants = Supprimer les anciennes compilations
action-docker-remove = Retirer des ressources Docker
action-docker-build-cache-prune = Purger le cache de build Docker
action-restore = Restaurer
action-compact = Compacter
action-fix-access = Vous rendre les fichiers
risk-low = faible
risk-medium = moyen
risk-high = élevé
reversibility-reversible = oui
reversibility-content-preserving = oui, contenu intact
reversibility-requires-downtime = oui, brève pause
reversibility-irreversible = non

reason-active = en cours d'utilisation
reason-deleted-instead = supprimé à la place
reason-rebuilt-on-next-build = en cours d'utilisation : supprimé, il est reconstruit à la prochaine compilation
reason-unmovable = une partie appartient à un autre utilisateur (souvent un conteneur Docker)
reason-failed-before = a échoué la dernière fois et n'a pas changé depuis
reason-already-managed = déjà géré
reason-changed = modifié depuis l'analyse
reason-disabled = désactivé dans la configuration
reason-experimental-backend = demande une méthode expérimentale (désactivée par défaut)
reason-link-source = d'autres dossiers pointent dedans
reason-no-executor = Docker n'est pas disponible
reason-not-approved = hors des dossiers approuvés
reason-not-worth-it = gain trop faible
reason-protected = exclu par vous
reason-recently-used = utilisé récemment
reason-left-alone = laissé tel quel : trop souvent réécrit pour un magasin
reason-unsupported = non pris en charge sur ce système de fichiers
reason-compressible-content = contenu compressible
reason-unused-regenerable = régénérable et inutilisé
reason-worktree-orphaned = son worktree a été retiré du dépôt : plus rien ne le reconstruira
reason-worktree-branch-deleted = la branche de son worktree a été supprimée, en général après sa fusion
reason-rebuildable-cache = cache d'outil, reconstruit tout seul
reason-tool-prune = seulement ce qui ne sert plus, par l'outil lui-même
reason-superseded-builds = anciennes compilations remplacées par des plus récentes et inutilisées depuis une semaine
estimate-after-run = mesuré après coup
reason-duplicate-content = fichiers identiques

kind-dependencies = dépendances
kind-build-artifacts = résultats de compilation
kind-project-cache = cache du projet
kind-global-cache = cache partagé
kind-toolchain = chaîne d'outils
tier-hot = actif
tier-warm = récent
tier-cold = au repos

ecosystem-rust = Rust
ecosystem-javascript = JavaScript
ecosystem-php = PHP
ecosystem-python = Python
ecosystem-cpp = C et C++
ecosystem-jvm = Java et JVM
ecosystem-go = Go
ecosystem-dotnet = .NET
ecosystem-swift = Swift
ecosystem-zig = Zig
ecosystem-dart = Dart et Flutter
ecosystem-ruby = Ruby
ecosystem-elixir = Elixir
ecosystem-android = Android
ecosystem-docker = Docker

backend-slimstore-fuse = Stockage Slimmy
backend-btrfs-compression = Compression Btrfs
backend-zfs-compression = Compression ZFS
backend-ntfs-compression = Compression NTFS
backend-reflink-dedup = partage par copie sur écriture

phase-scan-volumes = Examen des disques
phase-scan-discover = Recherche des projets
phase-scan-measure = Mesure
phase-scan-estimate = Estimation des gains
phase-scan-duplicates = Recherche des fichiers identiques
phase-scan-done = Analyse terminée
phase-optimize-prepare = Préparation
phase-optimize-import = Compression
phase-optimize-move = Déplacement des fichiers, lot par lot
phase-optimize-verify = Vérification
phase-optimize-switch = Bascule
phase-optimize-cleanup = Finalisation
phase-restore-prepare = Préparation
phase-restore-export = Restauration
phase-restore-verify = Vérification
phase-restore-switch = Bascule
phase-compact = Compactage
phase-repair-search = Recherche des points de montage déplacés

warning-permission-denied = accès refusé
warning-unreadable = lecture impossible
warning-not-a-directory = n'est pas un dossier
warning-skipped-mount = autre système de fichiers, non parcouru
warning-skipped-other-user = appartient à un autre utilisateur
warning-too-deep = imbrication trop profonde
warning-more-warnings = autres avertissements non listés

## Projets et dossiers gérés

projects-title = Projets
managed-title = Dossiers gérés
managed-none = Slimmy ne gère encore aucun dossier.
projects-approved = Approuvés pour l'optimisation automatique
projects-excluded = Jamais touchés
projects-added = { $path } est approuvé pour l'optimisation automatique.
projects-add-excluded = { $path } est exclu ; retirez-le d'abord de scan.protected
projects-excluded-done = Slimmy ne touchera jamais à rien sous { $path }.
projects-excluded-managed = { $count ->
    [one] { $count } dossier qu'il contient est déjà géré et le reste ; restaurez-le avec « slimmy projects restore ».
   *[other] { $count } dossiers qu'il contient sont déjà gérés et le restent ; restaurez-les avec « slimmy projects restore ».
}
restore-done = { $path } est redevenu un dossier ordinaire ({ $size }, { $time }).
restore-left-alone = L’optimisation automatique le laissera tranquille (automation.skip).
restore-left = { $count ->
    [one] { $count } dossier est encore géré.
   *[other] { $count } dossiers sont encore gérés.
}

## Compression et déduplication

compression-title = Compression
compression-saved = Gagné par compression, mesuré : { $size }
compression-settings = Codec { $codec } ; niveaux : actif { $hot }, récent { $warm }, au repos { $cold }
compression-now = Contenu géré : { $content }, stocké dans { $disk }.
dedup-title = Déduplication
dedup-disabled = La déduplication est désactivée dans la configuration.
dedup-saved = Gagné en partageant les fichiers identiques, mesuré : { $size }
dedup-found = Dernière analyse ({ $time }) : { $files } fichiers identiques dans { $groups } groupes, environ { $size } à partager.
dedup-explanation = Les fichiers identiques partagent leur stockage et restent indépendants : en modifier un ne modifie jamais l'autre.

## Vérification et réparation

compact-offline-note = Un dossier est indisponible un instant pendant le compactage de son stockage. Les dossiers en cours d'utilisation sont ignorés.
compact-done = { $path } : { $size } libérés.
compact-total = Total libéré : { $size }.
update-checking = Recherche d'une nouvelle version…
update-up-to-date = Slimmy { $version } est la dernière version.
update-none-published = Aucune version n'a encore été publiée sur ce canal.
update-available = Slimmy { $version } est disponible (installée : { $current }).
update-notes = Nouveautés : { $url }
update-confirm = Installer Slimmy { $version } maintenant ?
update-installing = Installation de Slimmy { $version }…
update-installed = Slimmy { $version } est installé.
update-daemon-restarted = Le daemon utilise maintenant la nouvelle version. Les dossiers gérés sont restés accessibles tout du long.
update-daemon-restart-failed = Le daemon n'a pas pu être redémarré ({ $reason }). Redémarrez-le avec slimmy daemon stop, puis slimmy daemon start.
update-how-package = Cette copie a été installée depuis un paquet. Mettez-la à jour avec :
update-how-page = Cette copie se met à jour comme elle a été installée. Téléchargez la nouvelle version ici :
update-how-source = Cette copie a été compilée depuis les sources ou copiée à la main. Téléchargez la nouvelle version ici :
update-check-only = Installez-la avec slimmy update.
verify-offline-note = Un dossier est indisponible un instant pendant sa vérification. Les dossiers en cours d'utilisation sont ignorés.
verify-ok = { $path } : intact ({ $blocks } blocs, { $size }).
verify-damaged = { $count ->
    [one] { $path } : { $count } problème trouvé.
   *[other] { $path } : { $count } problèmes trouvés.
}
verify-summary-damaged = { $count ->
    [one] { $count } problème trouvé ; les fichiers listés ci-dessus sont concernés
   *[other] { $count } problèmes trouvés ; les fichiers listés ci-dessus sont concernés
}
repair-nothing = Rien à réparer.
repair-elsewhere = { $path } : aucun dossier géré ici. Ce dossier sert seulement à chercher des points de montage déplacés.
repair-rolled-back = opération interrompue annulée
repair-completed = opération interrompue terminée
repair-returned-incomplete = remis en place, mais des fichiers ont été perdus lors d'un déplacement échoué : réinstallez-le avec son outil
repair-mounted = disponible
repair-not-mounted = montage impossible
repair-stale = le service de montage ne répond pas
repair-failed = échec

## Daemon

daemon-running = Le daemon est en marche (processus { $pid }, depuis le { $since }).
daemon-not-running = Le daemon n'est pas en marche.
daemon-already-running = Le daemon est déjà en marche.
daemon-started = Le daemon est en marche.
daemon-stopped = Le daemon est arrêté.
daemon-stopped-mounts = { $count ->
    [one] { $count } dossier géré reste disponible. Rien ne le surveille tant que le daemon n'est pas relancé.
   *[other] { $count } dossiers gérés restent disponibles. Rien ne les surveille tant que le daemon n'est pas relancé.
}
daemon-stop-timeout = le daemon ne s'est pas arrêté à temps ; il termine peut-être une opération
daemon-executable-missing = le programme slimmyd est introuvable à côté de slimmy et dans le PATH
daemon-installed = Le daemon démarre désormais avec votre session.
daemon-uninstalled = Le daemon ne démarre plus avec votre session.
daemon-uninstall-warning = { $count ->
    [one] { $count } dossier géré a besoin du daemon après un redémarrage. Sans lui, lancez « slimmy repair » pour le rendre disponible.
   *[other] { $count } dossiers gérés ont besoin du daemon après un redémarrage. Sans lui, lancez « slimmy repair » pour les rendre disponibles.
}
daemon-uninstall-confirm = Ne plus démarrer le daemon avec votre session ?
daemon-working = En cours : { $job }
daemon-holding = En attente : { $reason }
daemon-idle = Au repos, surveille les dossiers approuvés.
daemon-idle-manual = Au repos. L'optimisation automatique est désactivée.
daemon-paused = Le travail automatique est en pause jusqu'à « slimmy resume ».
daemon-paused-until = Le travail automatique est en pause jusqu'au { $time }.
daemon-resumed = Le travail automatique reprend.
daemon-next-cycle = Prochaine vérification : { $time }
daemon-disk-pressure = { $path } est presque plein.
pause-mounts-note = Les dossiers gérés restent disponibles pendant la pause.
job-scan = analyse
job-apply = optimisation
job-restore = restauration
job-compact = libération de place
job-automatic = optimisation automatique
holding-paused = en pause
holding-on-battery = sur batterie
holding-busy = l'ordinateur est occupé
holding-low-memory = mémoire insuffisante
service-not-installed = Ne démarre pas avec votre session (« slimmy daemon install »).
service-installed = Configuré pour démarrer avec votre session.
service-running = Démarré par votre session.
service-unavailable = Aucun gestionnaire de services dans cette session ; démarrez-le avec « slimmy daemon start ».
config-reload-failed = Le daemon en marche n'a pas pris la nouvelle configuration ; redémarrez-le.

## Docker

docker-title = Docker { $version } ({ $context })
docker-disabled = La prise en charge de Docker est désactivée (docker.enabled).
docker-not-found = aucun daemon Docker trouvé pour cet utilisateur
docker-images = Images
docker-containers = Conteneurs
docker-volumes = Volumes
docker-networks = Réseaux
docker-build-cache = Cache de build
docker-builders = Builders
docker-anonymous = anonyme
docker-count-resources = { $count ->
    [one] { $count } ressource
   *[other] { $count } ressources
}
docker-volumes-note = Les volumes sont listés pour information. Slimmy n'en supprime jamais un sans que vous le nommiez.
docker-volumes-never = Les volumes ne font jamais partie d'un nettoyage.
docker-coolify = Coolify tourne ici et fait son propre ménage : les images étiquetées, les conteneurs et les réseaux lui sont laissés.
docker-advice-title = Recommandations
docker-cleanup-title = Nettoyage Docker
docker-cleanup-empty = Rien à retirer : tout est utilisé, récent ou protégé.
docker-cleanup-cache = Cache de build pouvant être purgé : environ { $size }
docker-cleanup-estimate = Au plus { $size } seraient libérés (les couches partagées avec des images conservées restent).
docker-cleanup-kept = { $count ->
    [one] { $count } ressource inutilisée est conservée :
   *[other] { $count } ressources inutilisées sont conservées :
}
docker-cleanup-confirm = { $count ->
    [one] Retirer { $count } élément ? C'est irréversible.
   *[other] Retirer { $count } éléments ? C'est irréversible.
}
docker-cleanup-done = { $size } libérés, mesurés.
docker-cache-summary = { $size } dans { $count } enregistrements, dont { $in_use } en cours d'utilisation.
docker-cache-gc-hint = Pour borner le cache durablement, activez le nettoyage automatique de BuildKit : « slimmy docker cache gc --budget 20GB ».
docker-cache-prune-confirm = Purger le cache de build maintenant ? Les prochains builds reconstruiront ce dont ils ont besoin.
docker-gc-needs-budget = indiquez un budget avec --budget (par exemple 20GB) ou réglez docker.build_cache_budget_bytes
docker-gc-desktop = Docker Desktop garde ce réglage dans ses propres préférences (Settings, Docker Engine) ; Slimmy ne le modifie pas
docker-gc-unchanged = Le nettoyage automatique est déjà réglé ainsi.
docker-gc-validated = Vérifié avec dockerd --validate.
docker-gc-not-validated = dockerd n'est pas disponible ici pour vérifier ce fichier.
docker-gc-confirm = Écrire { $path } ?
docker-gc-written = Écrit.
docker-gc-backup = Le fichier précédent est conservé sous { $path }.
docker-gc-restart = Docker lit ce fichier à son démarrage. Slimmy ne redémarre pas Docker : faites-le quand l'arrêt de vos conteneurs est acceptable.
docker-gc-how-to-write = Rien n'a été écrit. Ajoutez --write pour modifier le fichier (une sauvegarde est conservée).
docker-protect-title = Jamais retiré par un nettoyage
docker-protect-labels = Labels
docker-protect-images = Images
docker-protect-compose = Projets Compose
docker-protect-always = Toujours conservés aussi : tout ce qui est utilisé, les images récentes et les versions les plus récentes de chaque dépôt.
docker-protect-remove-what = précisez quoi retirer : --label, --image ou --compose-project
docker-volumes-remove-warning = Un volume contient des données que rien ne peut reconstruire. Ceux-ci seront supprimés si rien ne les utilise ni ne les protège :
docker-volumes-remove-confirm = { $count ->
    [one] Supprimer définitivement { $count } volume ?
   *[other] Supprimer définitivement { $count } volumes ?
}
docker-kind-image = image
docker-kind-container = conteneur
docker-kind-network = réseau
docker-kind-volume = volume
docker-outcome-removed = retiré
docker-outcome-gone = déjà absent
docker-outcome-protected = protégé
docker-outcome-in-use = utilisé
docker-outcome-refused = refusé
docker-outcome-failed = échec
protection-in-use = utilisé
protection-builtin = intégré
protection-label = label
protection-pinned = motif d'image
protection-compose-project = projet Compose
protection-coolify = Coolify
protection-recent = récent
protection-rollback = conservé pour revenir en arrière
advice-coolify-manages-cleanup = Coolify nettoie Docker lui-même ; laissez-le faire et utilisez Slimmy pour le cache de build.
advice-log-rotation = Avec ce pilote de logs, les journaux des conteneurs grossissent sans limite tant que max-size n'est pas réglé.
advice-build-cache-over-budget = Le cache de build dépasse son budget.
advice-build-cache-large = Le cache de build est volumineux ; fixez-lui un budget.
advice-builder-without-gc = Ce builder n'a pas de nettoyage automatique.
advice-large-image = Image volumineuse ; une base plus légère ou un build multi-étapes aiderait.
advice-stopped-containers = Des conteneurs arrêtés contiennent des données.
advice-unused-volumes-review = Des volumes inutilisés contiennent des données ; examinez-les vous-même avec « slimmy docker volumes ».
advice-native-compression-possible = Le stockage de Docker est sur un système de fichiers capable de compresser.
advice-remote-context = Ce contexte est une autre machine : son disque n'est pas celui-ci.

## Historique, configuration, diagnostic

history-title = Historique
history-empty = Rien n'a encore été fait.
history-clear-confirm = Oublier tout l'historique, compteurs de gains compris ?
history-cleared = { $count ->
    [one] { $count } entrée supprimée.
   *[other] { $count } entrées supprimées.
}
rules-builtin = intégrée
rules-user = à vous
doctor-config = Configuration
doctor-rules = Règles de détection
doctor-fuse = FUSE
doctor-mount-helper = Service de montage
doctor-fusermount = fusermount
doctor-state = Base d'état
doctor-volume = Volume
doctor-disk = Disque
doctor-managed = Dossiers gérés
doctor-service = Service
doctor-daemon = Daemon
doctor-docker = Docker
doctor-fuse-missing = indisponible : les stockages compressés ne peuvent pas être servis ici
doctor-helper-missing = le programme slimmy-fs est introuvable à côté de slimmy et dans le PATH
doctor-fusermount-missing = introuvable ; installez le paquet fuse3
doctor-daemon-running = en marche
doctor-healthy = Tout semble en bon état.
doctor-problems = Des problèmes ont été trouvés ; voyez les lignes marquées ✗.

## Benchmark, désinstallation, manuel

benchmark-missing = l'outil slimmy-bench n'est pas installé ; il est fourni avec le dépôt source (cargo build -p slimmy-benchmarks)
uninstall-managed = { $count ->
    [one] Slimmy gère encore { $count } dossier :
   *[other] Slimmy gère encore { $count } dossiers :
}
uninstall-choose = choisissez --restore-all pour en refaire des dossiers ordinaires, ou --leave-managed pour les garder tels quels
uninstall-confirm = Retirer le service de Slimmy et arrêter son daemon ?
uninstall-history-exported = Historique enregistré dans { $path }.
uninstall-restored = { $path } restauré.
uninstall-stopped = La désinstallation s'arrête ici pour que tout reste accessible. Libérez de l'espace ou fermez les programmes qui utilisent ces dossiers, puis réessayez.
uninstall-done = Le service est retiré et le daemon est arrêté.
uninstall-left-managed = { $count ->
    [one] { $count } dossier est encore géré.
   *[other] { $count } dossiers sont encore gérés.
}
uninstall-recovery = Ils restent disponibles jusqu'au prochain redémarrage. Ensuite, « slimmy repair » ou l'outil autonome « slimmy-rescue » permet de les lire ; gardez l'un des deux.
uninstall-data-kept = Les données de Slimmy sont conservées dans { $path } ; elles ne sont jamais supprimées à votre place.
uninstall-packages = Retirez les programmes eux-mêmes avec l'outil qui a servi à les installer.
man-written = { $count ->
    [one] { $count } page écrite dans { $path }.
   *[other] { $count } pages écrites dans { $path }.
}

## Erreurs

error-io = Une opération sur un fichier a échoué.
error-permission-denied = Permission refusée.
error-not-found = Introuvable.
error-no-space = Espace libre insuffisant.
error-config = La configuration n'est pas valide.
error-invalid = Impossible à faire tel que demandé.
error-unsupported = Non pris en charge ici.
error-busy = Quelque chose est en cours d'utilisation.
error-integrity = Un contrôle d'intégrité a échoué.
error-cancelled = Annulé.
error-refused = Refusé par une règle de sécurité.
error-protocol = Le daemon et ce programme ne se comprennent pas.
error-docker = Docker a signalé un problème.
error-db = La base d'état a signalé un problème.
error-daemon-unavailable = Le daemon n'est pas en marche.
error-network = Une requête réseau a échoué.
hint-busy = Fermez les programmes qui l'utilisent, ou attendez la fin de l'opération en cours, puis réessayez.
hint-daemon-unavailable = Démarrez-le avec « slimmy daemon start ».
hint-no-space = Rien n'a été modifié. Libérez de l'espace et réessayez.
hint-protocol = Redémarrez le daemon pour que les deux soient à la même version.
hint-integrity = Cette vérification n'a rien modifié. Restaurez les fichiers concernés depuis leur source.

## Descriptions des commandes

help-scan = Trouver ce qui prend de la place et estimer ce qui peut être gagné, sans rien modifier
help-status = Montrer ce que Slimmy gère, ce qu'il a gagné et ce que fait le daemon
help-optimize = Analyser, montrer le plan, puis l'exécuter après confirmation
help-plan = Construire le plan de la dernière analyse et l'enregistrer pour « slimmy apply »
help-apply = Exécuter le plan enregistré par « slimmy plan »
help-projects = Projets et dossiers : lister, approuver, exclure, restaurer
help-projects-list = Projets de la dernière analyse et dossiers gérés par Slimmy
help-projects-add = Approuver un dossier pour l'optimisation automatique
help-projects-exclude = Ne jamais toucher à rien sous un dossier
help-projects-restore = Refaire des dossiers gérés des dossiers ordinaires
help-compression = Compression transparente
help-compression-status = Montrer l'état actuel et les gains mesurés
help-dedup = Déduplication
help-dedup-status = Montrer l'état actuel et les gains mesurés
help-daemon = Le service d'arrière-plan
help-daemon-start = Démarrer le service d'arrière-plan
help-daemon-stop = L'arrêter ; les dossiers gérés restent disponibles
help-daemon-status = Montrer ce qu'il fait
help-daemon-install = Le démarrer désormais avec votre session
help-daemon-uninstall = Ne plus le démarrer avec votre session
help-pause = Suspendre le travail automatique
help-resume = Laisser le travail automatique reprendre
help-docker = Docker et BuildKit : analyse et nettoyage sélectif
help-docker-scan = Lister images, conteneurs, volumes, réseaux et cache de build avec ce qui protège chacun
help-docker-status = Résumer l'espace utilisé par Docker et les recommandations
help-docker-cleanup = Retirer les images inutilisées et, sur demande, les conteneurs arrêtés et les réseaux inutilisés
help-docker-protect = Montrer ou modifier ce qu'un nettoyage ne retire jamais
help-docker-cache = Cache de build : utilisation, purge et nettoyage automatique de BuildKit
help-docker-cache-status = Montrer le cache de build et les builders
help-docker-cache-prune = Demander à BuildKit de purger son cache maintenant
help-docker-cache-gc = Activer le nettoyage automatique de BuildKit dans le daemon.json de Docker
help-docker-volumes = Lister les volumes ; ne supprimer que ceux nommés explicitement
help-history = Ce qui a été fait, avec les tailles mesurées
help-config = Lire ou modifier la configuration
help-config-show = Afficher toute la configuration
help-config-get = Afficher une valeur
help-config-set = Modifier une valeur ; le résultat est validé avant d'être enregistré
help-config-path = Afficher l'emplacement du fichier de configuration
help-config-rules = Lister les règles de détection, intégrées et les vôtres
help-doctor = Vérifier que cette machine et cette installation sont en bon état
help-verify = Relire chaque bloc stocké et le contrôler
help-compact = Rendre l'espace des données que les dossiers gérés n'utilisent plus
help-update = Chercher une nouvelle version de Slimmy et l'installer
help-repair = Terminer ou annuler les opérations interrompues et rétablir les dossiers gérés
help-tune = Réglages des outils qui évitent d'occuper de l'espace
help-tune-list = Les réglages proposés pour les outils de cette machine, et leur état
help-tune-apply = En appliquer un dans le fichier de configuration de l'outil, en retenant ce qui s'y trouvait
help-tune-undo = Remettre ce qui s'y trouvait avant que Slimmy ne le change
help-disk = L’usure des disques et ce qui s’y écrit chaque jour
help-disk-trim = Signaler dès maintenant aux disques l’espace libéré ; le système demande l’administrateur
tune-title = Réglages des outils
disk-none = Aucun disque local ne peut être examiné ici. Cela ne fonctionne que sous Linux.
disk-volumes = Volumes : { $paths }
disk-trim-supported = TRIM : pris en charge
disk-trim-blocked = TRIM : le disque le prend en charge, mais une couche au-dessus (le chiffrement, le plus souvent) ne le transmet pas
disk-trim-unsupported = TRIM : non pris en charge
disk-wear = Usure : { $percent } de l’endurance prévue déjà consommée
disk-wear-unknown = Usure : inconnue. Le disque ne l’indique pas, ou UDisks manque (version 2.10 ou plus récente pour les disques NVMe).
disk-lifetime-written = Écrit depuis sa mise en service : { $size }
disk-written-per-day = Écrit chaque jour : { $size } en moyenne
disk-written-unknown = Écrit chaque jour : pas encore connu. Le service Slimmy le compte, sur des journées entières.
disk-slimmy-per-day = Les dossiers gérés par Slimmy écrivent environ { $size } par jour, tous disques confondus.
disk-alert-worn = Ce disque a consommé { $percent } de son endurance prévue. Sauvegardez ce qui compte et prévoyez de le remplacer.
disk-alert-wearing-fast = Ce disque s’use vite. Au rythme observé, mois restants avant la fin de son endurance prévue : environ { $months }. C’est une estimation.
disk-alert-unusual-writes = Il s’écrit bien plus que d’habitude : environ { $size } par jour ces 3 derniers jours, contre { $usual } avant.
disk-schedule-on = Le système lance TRIM tout seul, en général une fois par semaine.
disk-schedule-off = Le système ne lance pas TRIM tout seul.
disk-schedule-last = Dernier TRIM : { $when }
disk-trim-password = C’est le système qui lance TRIM et il peut demander le mot de passe administrateur. Slimmy ne le voit jamais.
disk-trim-done = TRIM terminé. Espace signalé aux disques comme libre : { $size }.
disk-trim-hint = { $size } ont été libérés. Pour le signaler au SSD dès maintenant, sans attendre le prochain TRIM du système : slimmy disk trim
tune-empty = Aucun réglage n'est proposé pour les outils de cette machine.
tune-applied = { $id } : appliqué dans { $file }. « slimmy tune undo { $id } » remet ce qui s'y trouvait.
tune-undone = { $id } : { $file } est comme avant.
tune-column-id = Réglage
tune-column-setting = Effet
tune-column-state = État
tune-state-available = non appliqué
tune-state-applied = appliqué par Slimmy
tune-state-already = déjà fait par vous
tune-note = Chaque réglage change une seule clé du fichier de l'outil ; le reste du fichier est conservé.
tuning-rust-dev-line-tables-only = Builds Rust de debug plus légers
tuning-rust-dev-line-tables-only-detail = Les builds de debug gardent les numéros de ligne des backtraces et laissent de côté le reste des informations de debug : les sorties de build sont plus petites. Les débogueurs montrent moins de variables. S'applique à tous les projets, avant leur propre Cargo.toml.
tuning-javascript-yarn-global-cache = Un seul cache Yarn pour tous les projets
tuning-javascript-yarn-global-cache-detail = Yarn 2 et 3 copient chaque paquet dans le .yarn/cache de chaque projet ; ce réglage partage un seul cache. Yarn 4 le fait déjà. Le .yarnrc.yml d'un projet garde le dernier mot.
help-benchmark = Lancer les benchmarks reproductibles (nécessite l'outil slimmy-bench)
help-uninstall = Préparer le retrait de Slimmy sans perdre l'accès à aucune donnée
help-completions = Afficher un script de complétion pour le shell
help-man = Écrire les pages de manuel

## Outil de secours (slimmy-rescue)

rescue-about = Extraire les fichiers d'un stockage Slimmy sans Slimmy, son démon ni sa base de données
rescue-help-find = Lister les stockages de cet utilisateur
rescue-help-info = Décrire un stockage et vérifier que sa structure est lisible
rescue-help-list = Lister les fichiers d'un stockage
rescue-help-verify = Relire chaque bloc et le comparer à sa somme de contrôle, sans rien écrire
rescue-help-extract = Copier les fichiers d'un stockage dans un nouveau dossier vide
rescue-none = Aucun stockage Slimmy trouvé. Emplacements examinés :
rescue-unknown-origin = origine inconnue
rescue-shared = store partagé, { $count ->
    [one] un dossier
   *[other] { $count } dossiers
}
rescue-state-ready = lisible
rescue-state-interrupted = opération interrompue
rescue-state-in-use = en cours d'utilisation
rescue-in-use = Un autre programme a ouvert ce stockage, très probablement pour servir son dossier.
rescue-in-use-hint = Le lire maintenant donne son dernier état enregistré. Démontez d'abord le dossier, ou ajoutez --allow-in-use.
rescue-label-store = Stockage
rescue-label-origin = Appartient à
rescue-label-created = Créé le
rescue-format = Format : { $name } version { $version }, blocs de { $size }
rescue-log = Enregistrements du journal de métadonnées : { $records } (fichiers de journal : { $files })
rescue-log-damaged = Le journal de métadonnées est endommagé dans le fichier { $file } à l'octet { $offset }. Les fichiers sont présentés tels qu'ils étaient juste avant.
rescue-segments = Blocs stockés : { $blocks } (fichiers de segments : { $segments }, { $size } sur le disque)
rescue-torn = Octets illisibles en fin de segments, ignorés (écriture interrompue ou dommage) : { $size }
rescue-segment-error = Le segment { $id } n'a pas pu être lu : { $error }
rescue-contents = Contenu : { $files }, { $dirs }, liens : { $links }, { $size }
rescue-missing = Blocs absents de tous les segments : { $count }. Les fichiers concernés contiendront des zéros à leur place.
rescue-interrupted = Une opération sur ce stockage a été interrompue ({ $operation }). Si Slimmy est encore installé, « slimmy repair » la termine ou l'annule.
rescue-no-space = L'extraction nécessite { $needed }, mais seulement { $free } sont libres sur { $path }.
rescue-extracting = Extraction dans { $path }
rescue-extracted = Extrait : { $files }, { $dirs }, liens : { $links }, { $size } en { $time }.
rescue-damaged = Fichiers endommagés, avec des zéros là où leur contenu n'a pas pu être lu : { $count }
rescue-bad-blocks = blocs illisibles : { $count }
rescue-warnings = Non reproduit à l'identique : { $count }
rescue-store-untouched = Le stockage a seulement été lu ; rien n'y a changé.
rescue-move-hint = Vérifiez le résultat, puis déplacez-le vers { $path } si c'est là qu'il doit aller.
rescue-move-member-hint = Vérifiez { $folder }, puis déplacez-le vers { $path } si c'est là qu'il doit aller.
rescue-verify-ok = Chaque bloc de { $files } a été lu et correspond à sa somme de contrôle ({ $size }).

## Desktop application (slimmy-desktop)

desk-on = Activé
desk-off = Désactivé
desk-loading = Chargement…
desk-loading-detail = Lecture de l'état de Slimmy sur cet ordinateur.
desk-load-failed = Impossible de lire l'état de Slimmy
desk-starting = Démarrage…
desk-saved = Enregistré.
desk-done = Terminé.
desk-dismiss = Fermer
desk-close = Fermer
desk-collapse = Replier
desk-expand = Déplier
desk-notifications = Notifications
desk-action-failed = Cela n'a pas fonctionné
desk-open-activity = Ouvrir l'activité
desk-waiting-daemon = Démarre dès que la vérification automatique est terminée.
desk-cancel = Annuler
desk-continue = Continuer
desk-pause = Pause
desk-resume = Reprendre
desk-retry = Réessayer
desk-refresh = Actualiser
desk-enable = Activer
desk-remove = Retirer
desk-remove-item = Retirer { $item }
desk-add = Ajouter
desk-add-to = Ajouter à : { $list }
desk-browse = Choisir un dossier…
desk-back = Retour
desk-next = Suivant
desk-skip = Passer la configuration
desk-finish = Terminer
desk-get-started = Commencer
desk-none = Aucun
desk-auto = Automatique
desk-never = Jamais
desk-unlimited = Sans limite
desk-available = disponible
desk-unavailable = indisponible
desk-idle = inactif
desk-estimate = estimation
desk-list-empty = Rien pour l'instant.
desk-search = Rechercher un projet
desk-search-placeholder = Nom ou chemin
desk-path = Dossier
desk-path-placeholder = ~/Projets
desk-pattern = Motif
desk-pattern-placeholder = **/vendor/**
desk-docker-protect-input = Label, image ou projet Compose
desk-docker-protect-placeholder = com.example.keep ou postgres:*
desk-filter = Filtre
desk-sort = Trier par
desk-reveal = Afficher dans le gestionnaire de fichiers
desk-see-all = Tout voir
desk-version = Version

desk-nav = Sections
desk-nav-dashboard = Tableau de bord
desk-nav-projects = Projets
desk-nav-docker = Docker
desk-nav-storage = Stockage
desk-nav-activity = Activité
desk-nav-settings = Réglages

desk-daemon = Service d'arrière-plan
desk-daemon-active = Actif
desk-daemon-working = Au travail
desk-daemon-paused = En pause
desk-daemon-holding = En attente
desk-daemon-manual = Automatisation désactivée
desk-daemon-off = Arrêté
desk-daemon-off-detail = Le service d'arrière-plan ne tourne pas : rien ne se fait automatiquement.
desk-daemon-start = Le démarrer
desk-daemon-job = { $job }, lancé { $time } par { $origin }
desk-origin-schedule = la planification
desk-origin-cli = la ligne de commande
desk-origin-desktop = cette application
desk-until = jusqu'à { $time }
desk-until-resumed = jusqu'à ce que vous repreniez
desk-next-cycle = prochaine vérification { $time }
desk-pause-hour = Pause d'une heure
desk-pause-hour-detail = Aucun travail automatique pendant une heure ; il reprend tout seul.
desk-pause-forever-detail = Aucun travail automatique tant que vous ne le reprenez pas.
desk-paused-for = { $minutes ->
    [one] Le travail automatique est en pause pour { $minutes } minute.
   *[other] Le travail automatique est en pause pour { $minutes } minutes.
}
desk-service = Démarrage avec la session
desk-service-running = Démarré par votre session
desk-service-installed = Démarre avec votre session
desk-service-not-installed = Ne démarre pas avec votre session
desk-service-unavailable = Pas de gestionnaire de services ici
desk-service-install = Démarrer avec ma session
desk-service-uninstall = Ne plus démarrer avec ma session

desk-job-scan = Analyse en cours
desk-job-plan = Préparation du plan
desk-job-optimize = Optimisation en cours
desk-job-fix-access = Restitution des dossiers
desk-job-restore = Restauration en cours
desk-job-repair = Réparation en cours
desk-job-verify = Vérification en cours
desk-job-compact = Libération de place
desk-job-compact-failed = La place n’a pas pu être libérée
desk-job-trim = TRIM en cours
desk-job-docker = Analyse de Docker
desk-job-docker-cleanup = Nettoyage de Docker
desk-job-docker-cache-prune = Élagage du cache de build
desk-job-scan-failed = L'analyse a échoué
desk-job-plan-failed = Le plan n'a pas pu être préparé
desk-job-optimize-failed = L'optimisation a échoué
desk-job-fix-access-failed = Les dossiers n'ont pas pu être restitués
desk-job-restore-failed = La restauration a échoué
desk-job-repair-failed = La réparation a échoué
desk-job-verify-failed = La vérification a échoué
desk-job-trim-failed = TRIM n’a pas été lancé
desk-job-docker-failed = Docker n'a pas pu être analysé
desk-job-docker-cleanup-failed = Le nettoyage de Docker a échoué
desk-job-docker-cache-prune-failed = Le cache de build n'a pas pu être élagué
desk-job-paused = En pause à un point sûr
desk-cancelling = Arrêt au prochain point sûr…
desk-files-scanned = { $count ->
    [one] { $count } fichier examiné
   *[other] { $count } fichiers examinés
}
desk-files-processed = { $count ->
    [one] { $count } fichier traité
   *[other] { $count } fichiers traités
}
desk-rate = { $size }/s
desk-saved-so-far = { $size } économisés jusqu'ici
desk-errors = { $count ->
    [one] { $count } erreur
   *[other] { $count } erreurs
}

desk-scan-done = Analyse terminée
desk-scan-partial = Analyse interrompue : chiffres partiels
desk-scan-done-detail = { $projects ->
    [one] { $projects } projet, { $size } de dépendances, builds et caches, en { $time }.
   *[other] { $projects } projets, { $size } de dépendances, builds et caches, en { $time }.
}
desk-optimize-done = Optimisation terminée
desk-optimize-partial = Optimisation terminée avec des échecs
desk-optimize-done-detail = { $failed ->
    [0] { $saved } économisés et { $freed } libérés, mesurés sur le disque, en { $time }.
    [one] { $saved } économisés et { $freed } libérés, mesurés sur le disque, en { $time }. { $failed } action a échoué ; rien n'a été perdu.
   *[other] { $saved } économisés et { $freed } libérés, mesurés sur le disque, en { $time }. { $failed } actions ont échoué ; rien n'a été perdu.
}
desk-optimize-saved-detail = { $failed ->
    [0] { $saved } économisés, mesurés sur le disque, en { $time }.
    [one] { $saved } économisés, mesurés sur le disque, en { $time }. { $failed } action a échoué ; rien n'a été perdu.
   *[other] { $saved } économisés, mesurés sur le disque, en { $time }. { $failed } actions ont échoué ; rien n'a été perdu.
}
desk-restore-done = { $count ->
    [one] { $count } dossier restauré
   *[other] { $count } dossiers restaurés
}
desk-repair-done = { $count ->
    [one] { $count } dossier vérifié et servi
   *[other] { $count } dossiers vérifiés et servis
}
desk-verify-ok = { $count ->
    [one] { $count } dossier vérifié : chaque bloc est conforme
   *[other] { $count } dossiers vérifiés : chaque bloc est conforme
}
desk-verify-damaged = Des dommages ont été trouvés
desk-cancelled = Arrêté
desk-cancelled-detail = Arrêté à un point sûr. Tout est comme avant l'étape en cours.
desk-docker-cleaned = { $count ->
    [one] { $count } ressource Docker supprimée, { $size } libérés (mesuré)
   *[other] { $count } ressources Docker supprimées, { $size } libérés (mesuré)
}
desk-docker-refused = { $count ->
    [one] { $count } a été conservée : Docker a refusé ou elle est devenue utilisée.
   *[other] { $count } ont été conservées : Docker a refusé ou elles sont devenues utilisées.
}
desk-docker-cache-pruned = Cache de build élagué : { $size } libérés (mesuré)
desk-notice-scanned = Analyse terminée : environ { $size } pourraient être économisés sans rien supprimer.
desk-notice-update = Slimmy { $version } est disponible.

desk-scan = Analyser
desk-scan-detail = Examiner à nouveau vos dossiers. Lecture seule ; rien n'est modifié.
desk-scan-my-computer = Analyser mon ordinateur
desk-review-title = Vérifier le plan
desk-tune-title = Éviter le gaspillage à la source
desk-tune-detail = Des réglages de vos outils qui évitent d'occuper de l'espace. Chacun change une seule ligne du fichier de l'outil et peut être annulé.
desk-tune-apply = Appliquer
desk-tune-undo = Annuler
desk-tune-applied = Réglage appliqué.
desk-tune-undone = Réglage remis comme avant.
desk-tune-is-applied = Appliqué par Slimmy.
desk-review-detail = Rien n'a encore changé. Choisissez ce que Slimmy peut faire, vérifiez la liste, puis optimisez.
desk-review-and-optimize = Vérifier et optimiser
desk-ready-title =
    { $count ->
    [one] ≈ { $size } à gagner dans { $count } dossier
    *[other] ≈ { $size } à gagner dans { $count } dossiers
    }
desk-review-step-allow = Ce que Slimmy peut faire
desk-review-step-allow-detail = Rien ne change avant la dernière étape.
desk-review-step-folders = Dossiers
desk-review-step-folders-detail = Compressé ou partagé, chaque fichier reste à sa place, et tout peut être annulé.
desk-review-step-deletions = Suppressions
desk-review-step-deletions-detail = Seul ce que vous cochez est supprimé. Cela se reconstruit, mais ne s'annule pas.
desk-review-step-confirm = Confirmer
desk-review-step-confirm-detail = Comment les dossiers sont déplacés, et ce que chaque disque devrait récupérer.
desk-plan-preparing = Le plan est préparé à partir de la dernière analyse.
desk-last-scan = Dernière analyse { $time }
desk-no-scan-yet = Aucune analyse pour l'instant
desk-first-scan = Découvrir ce qui peut être économisé
desk-first-scan-detail = Une analyse ne fait que lire : elle mesure dépendances, builds et caches, et estime ce que la compression et le partage économiseraient.
desk-rule-warnings = { $count ->
    [0] Toutes les règles sont chargées
    [one] { $count } fichier de règles n'a pas pu être lu ; voir « slimmy config rules ».
   *[other] { $count } fichiers de règles n'ont pas pu être lus ; voir « slimmy config rules ».
}

desk-stat-storage = Stockage
desk-stat-free = { $size } libres
desk-stat-managed = Géré par Slimmy
desk-stat-managed-detail = { $count ->
    [one] { $count } dossier contenant { $size }
   *[other] { $count } dossiers contenant { $size }
}
desk-stat-saved = Cumul depuis le début
desk-stat-gain = Gain actuel
desk-stat-loss = Perte actuelle
desk-stat-gain-detail = jusqu’à { $size } récupérables
desk-stat-saved-detail = compression { $compression }, partage { $dedup }, mesurés
desk-stat-freed = Libéré par suppression
desk-stat-freed-detail = contenu régénérable que vous avez choisi de supprimer
desk-stat-remaining = Encore économisable
desk-stat-remaining-detail = estimé d'après la dernière analyse
desk-stat-sizes = Taille sur le disque
desk-stat-sizes-detail = { $logical } de contenu
desk-stat-projects = Projets
desk-stat-projects-detail = { $count } optimisés

desk-chart-title = Évolution de l'espace
desk-chart-label = Espace économisé et libéré au fil du temps, mesuré : { $size } au total
desk-chart-empty = La courbe apparaît après les premières optimisations.
desk-ecosystems-title = Par écosystème
desk-ecosystems-legend = Sur le disque · économisable (estimation)
desk-ecosystems-empty = Lancez une analyse pour voir où part l'espace.
desk-health-title = Santé du stockage
desk-health-nothing = Rien n'est encore géré
desk-health-ok = { $count ->
    [one] { $count } dossier servi normalement
   *[other] { $count } dossiers servis normalement
}
desk-health-problems = { $count ->
    [one] { $count } dossier demande votre attention
   *[other] { $count } dossiers demandent votre attention
}
desk-native-compression = Compression du système de fichiers
desk-repair = Réparer
desk-repair-detail = Terminer ou annuler les opérations interrompues et servir à nouveau chaque dossier géré.
desk-recent-title = Activité récente

desk-allow-compression = Compresser
desk-allow-compression-detail = Les fichiers restent à leur place et se lisent pareil ; ils prennent moins de place. Réversible.
desk-allow-dedup = Partager les fichiers identiques
desk-allow-dedup-detail = Les fichiers identiques partagent leur stockage et restent indépendants. Réversible.
desk-allow-cleanup = Supprimer le contenu régénérable
desk-allow-cleanup-detail = Uniquement ce que vos outils reconstruisent (dépendances, builds). Irréversible ; choisi un par un.
desk-category-compression = { $count ->
    [one] Compression · { $count } dossier
   *[other] Compression · { $count } dossiers
}
desk-category-dedup = { $count ->
    [one] Partage · { $count } groupe
   *[other] Partage · { $count } groupes
}
desk-category-cleanup = { $count ->
    [one] Suppression · { $count } dossier
   *[other] Suppression · { $count } dossiers
}
desk-category-docker = { $count ->
    [one] Docker · { $count } action
   *[other] Docker · { $count } actions
}
desk-category-not-allowed = Non autorisé ci-dessus : ces éléments restent intacts.
desk-allow-docker = Supprimer les données Docker inutilisées
desk-allow-docker-detail = Images, conteneurs arrêtés et cache de build que rien n'utilise. Les volumes ne sont jamais touchés. Choisis un par un.
desk-category-access = { $count ->
    [one] Accès · { $count } dossier
   *[other] Accès · { $count } dossiers
}
desk-cleanup-summary = { $count ->
    [one] { $count } dossier ({ $size }) sera supprimé.
   *[other] { $count } dossiers ({ $size }) seront supprimés.
}
desk-nothing-selected = Rien n'est sélectionné : cochez ce qu'il faut faire dans le plan ci-dessous.
desk-undo = Annulable : { $value }
desk-irreversible = Irréversible
desk-no-plan = Pas encore de plan
desk-no-plan-detail = Lancez une analyse, ou préparez un aperçu à partir de la dernière.
desk-plan-empty-detail = Tout ce qui a été trouvé est déjà optimisé, utilisé, protégé ou trop petit pour en valoir la peine.
desk-plan-total = { $count ->
    [one] { $count } action, environ { $size }
   *[other] { $count } actions, environ { $size }
}
desk-optimize-now = Optimiser maintenant
desk-optimize-amount = Optimiser ≈ { $size }
desk-optimize-project = Optimiser maintenant
desk-optimize-project-detail = Sélectionne ce qui fait gagner de la place dans ce projet sans rien supprimer, à confirmer sur le tableau de bord. La vérification automatique le ferait une fois le projet au repos.
desk-fix-access-hint = Une partie de ce dossier appartient à un autre utilisateur, en général root parce qu'un conteneur Docker l'a créée. Pour l'éviter, lancez le conteneur avec votre utilisateur (user: "$UID:$GID" dans Compose).
desk-fix-access-detail = Vous rend propriétaire de ce dossier. Le système demande le mot de passe administrateur ; Slimmy ne le voit jamais.
desk-fix-all = Tout restituer ({ $count })
desk-fix-all-detail = Vous restitue d'un coup tous les dossiers qui n'ont pas pu être déplacés. Le système demande le mot de passe administrateur une fois au plus, et seulement si un autre utilisateur en possède une partie.
desk-fixed =
    { $count ->
    [one] { $count } dossier vous appartient de nouveau
    *[other] { $count } dossiers vous appartiennent de nouveau
    }
desk-fixed-password =
    { $count ->
    [one] { $count } a demandé le mot de passe administrateur ; les autres devaient seulement être rouverts.
    *[other] { $count } ont demandé le mot de passe administrateur ; les autres devaient seulement être rouverts.
    }
desk-optimize-them = Les optimiser maintenant

desk-projects-empty = Aucun projet pour l'instant
desk-projects-subtitle = { $count ->
    [one] { $count } projet trouvé par l'analyse du { $time }
   *[other] { $count } projets trouvés par l'analyse du { $time }
}
desk-filter-all = Tous
desk-filter-optimized = Optimisés
desk-filter-savable = Économisables
desk-filter-protected = Protégés
desk-sort-size = Taille
desk-sort-savings = Économies
desk-sort-name = Nom
desk-sort-activity = Activité
desk-state-protected = protégé
desk-state-optimized = optimisé
desk-state-approved = pas encore optimisé
desk-no-match = Aucun projet ne correspond
desk-no-match-detail = Modifiez la recherche ou le filtre.
desk-logical = { $size } de contenu
desk-before-after = Avant → après
desk-saved-measured = { $size } économisés, mesurés
desk-directories = Dossiers
desk-approve = Approuver pour l'automatisation
desk-unapprove = Retirer de l'automatisation
desk-approve-detail = Le service d'arrière-plan pourra compresser et partager des fichiers ici, jamais supprimer.
desk-protect = Ne jamais toucher
desk-unprotect = Autoriser à nouveau
desk-protect-detail = Slimmy ne modifiera jamais rien dans ce dossier.
desk-restore-confirm-title = Restaurer { $path } ?
desk-restore-confirm-body = Il redevient un dossier ordinaire, avec exactement les mêmes fichiers. Il est brièvement indisponible pendant le déplacement et nécessite sa taille complète en espace libre.
desk-tech-target = Règle { $rule } · { $ecosystem } · régénérable : { $regenerable } · contenu { $logical } · partagé { $shared } · { $files } fichiers · indice { $evidence }
desk-tech-project = Git : { $git } · worktree : { $worktree } · monorepo : { $monorepo } · manifestes : { $manifests }
desk-tech-managed = Stocké dans { $location } · { $codec } niveau { $level } · { $files } fichiers · depuis { $created }

desk-docker-off = La prise en charge de Docker est désactivée
desk-docker-subtitle = Images, conteneurs, volumes et cache de build, en lecture seule jusqu'au nettoyage.
desk-docker-analyze = Analyser Docker
desk-docker-analyze-title = Analyser l'espace utilisé par Docker
desk-docker-analyze-detail = Slimmy lit ce que Docker contient et ce qui l'utilise. Rien n'est supprimé sans votre confirmation, et jamais les volumes.
desk-docker-failed = Docker n'a pas pu être lu
desk-docker-header = Docker { $version } · contexte { $context } · lu { $time }
desk-docker-tab-overview = Vue d'ensemble
desk-docker-tab-images = Images
desk-docker-tab-containers = Conteneurs
desk-docker-tab-volumes = Volumes
desk-docker-tab-build-cache = Cache de build
desk-docker-tab-builders = Builders
desk-docker-tab-policies = Rétention
desk-docker-tab-protected = Protégés
desk-docker-tab-cleanup = Aperçu du nettoyage
desk-docker-images-detail = { $count } images, { $unused } uniquement dans les inutilisées
desk-docker-containers-detail = { $count } conteneurs, { $stopped } arrêtés
desk-docker-volumes-detail = { $count } volumes, { $unused } inutilisés
desk-docker-cache-detail = { $size } utilisés
desk-docker-engine = Moteur
desk-docker-kind = Type
desk-docker-desktop = Docker Desktop
desk-docker-rootless = Docker sans root
desk-docker-engine-kind = Docker Engine
desk-storage-driver = Pilote de stockage
desk-root-dir = Dossier de données
desk-log-driver = Pilote de journaux
desk-endpoint = Point d'accès
desk-exclusive = En propre
desk-writable = Écrit
desk-compose = Projet Compose
desk-current = Actuel
desk-configured = configuré
desk-not-configured = aucun
desk-buildx-missing = Docker Buildx n'est pas installé : impossible de lister les builders.
desk-docker-cache-prune = Élaguer le cache de build
desk-docker-clean = Nettoyer
desk-docker-opt-images = Images inutilisées
desk-docker-opt-containers = Conteneurs arrêtés
desk-docker-opt-networks = Réseaux inutilisés
desk-docker-opt-build-cache = Cache de build au-delà du budget ou plus ancien que la limite
desk-cfg-docker-image-min-age-hours = Garder les images plus récentes que
desk-cfg-docker-keep-versions-per-repository = Versions gardées par dépôt
desk-cfg-docker-build-cache-budget-bytes = Budget du cache de build
desk-cfg-docker-build-cache-min-age-hours = Garder le cache de build plus récent que
desk-cfg-docker-prune-stopped-containers = Supprimer les conteneurs arrêtés
desk-cfg-docker-prune-unused-networks = Supprimer les réseaux inutilisés

desk-storage-subtitle = Les disques, ce que leurs systèmes de fichiers savent faire, et chaque dossier géré par Slimmy.
desk-volume-usage = { $used } utilisés sur { $total } · { $free } libres
desk-read-only = lecture seule
desk-removable = amovible
desk-network = réseau
desk-cap-compression = compression
desk-cap-reflink = copie sur écriture
desk-cap-fuse = FUSE
desk-cap-sparse = fichiers creux
desk-cap-dedupe-range = partage d'extents
desk-cap-hardlinks = liens physiques
desk-cap-per-directory = compression par dossier
desk-backends = Méthodes
desk-stability-validated = prête
desk-stability-experimental = expérimentale
desk-stability-unavailable = indisponible ici
desk-backend-reason-not-btrfs = pas un système de fichiers Btrfs
desk-backend-reason-volume-not-writable = en lecture seule ou distant
desk-backend-reason-dataset-wide-setting = réglage de tout le dataset, laissé à votre choix
desk-backend-reason-not-ntfs = pas un volume NTFS sous Windows
desk-backend-reason-linux-only = Linux uniquement
desk-backend-reason-fuse-not-available = FUSE n'est pas disponible
desk-backend-reason-native-compression-preferred = le système de fichiers compresse lui-même
desk-backend-reason-no-atomic-extent-sharing = pas de partage d'extents sûr
desk-backend-reason-no-copy-on-write = pas de copie sur écriture
desk-no-volumes = Aucun disque trouvé
desk-no-volumes-detail = Slimmy n'a pas pu lister les systèmes de fichiers montés.
desk-managed-title = Dossiers gérés
desk-disks-title = Santé des disques
desk-trim-now = Lancer TRIM maintenant
desk-content = Contenu
desk-verify = Vérifier
desk-compact = Compacter
desk-compact-detail = Rend la place que des fichiers supprimés ou réécrits occupent encore dans les magasins. Aucun fichier ne change et les dossiers restent utilisables.
desk-compact-done = { $size } libérés
desk-compact-nothing = Rien d’utile à récupérer
desk-rewritten-detail = La compression y rapporte peu et use le disque. Restauré, il redevient un dossier ordinaire que l’optimisation automatique laisse tranquille.
desk-left-alone = Dossiers laissés tranquilles
desk-restore-all = Tout restaurer
desk-restore-all-body = Chaque dossier géré redevient un dossier ordinaire. Chacun nécessite sa taille complète en espace libre, et les dossiers utilisés sont ignorés.
desk-fuse-missing = FUSE n'est pas disponible : les dossiers compressés ne peuvent pas être servis sur cet ordinateur.

desk-activity-subtitle = Ce qui tourne, ce qui est prévu, et chaque résultat, mesuré.
desk-export-csv = Exporter en CSV
desk-now-title = En ce moment
desk-no-job = Rien ne tourne dans cette application.
desk-scheduled = Prévu
desk-last-cycle = Dernière vérification automatique
desk-interrupted-title = Opérations interrompues
desk-interrupted-detail = Ces dossiers étaient en cours de déplacement quand quelque chose s'est arrêté. Leurs données sont intactes ; la réparation termine ou annule chaque opération.
desk-history-all = Tout
desk-history-done = Terminé
desk-history-failed = Échoué
desk-history-cancelled = Arrêté
desk-failures = { $count } échecs sur { $total } opérations
desk-diagnostics = Diagnostic
desk-config-file = Fichier de configuration
desk-data-dir = Données
desk-rules-dir = Règles
desk-rules = Règles
desk-fuse = FUSE
desk-open-logs = Ouvrir le dossier des journaux
desk-open-data = Ouvrir le dossier des données
desk-logs-journal = Quand le service d'arrière-plan est lancé par votre session, son journal est dans le journal système (journalctl --user -u slimmy).
desk-log-tail = Dernières lignes du journal

desk-settings-subtitle = Les changements s'appliquent immédiatement et parviennent au service d'arrière-plan.
desk-settings-general = Général
desk-settings-automation = Automatisation
desk-settings-locations = Emplacements analysés
desk-settings-exclusions = Exclusions
desk-settings-backends = Méthodes de stockage
desk-settings-compression = Compression
desk-settings-dedup = Déduplication
desk-settings-docker = Docker
desk-settings-performance = Performances
desk-settings-notifications = Notifications
desk-settings-appearance = Apparence
desk-settings-language = Langue
desk-settings-privacy = Confidentialité
desk-settings-updates = Mises à jour
desk-settings-advanced = Avancé
desk-settings-recovery = Récupération
desk-settings-general-detail = Le service d'arrière-plan fait le travail automatique ; cette application ne fait que l'afficher et lui donner des ordres. Fermer l'application ne l'arrête jamais.
desk-settings-automation-detail = Le travail automatique ne fait que compresser et partager des fichiers, uniquement dans les dossiers approuvés, et ne supprime jamais rien.
desk-settings-locations-detail = Où les analyses cherchent les projets et les caches.
desk-settings-exclusions-detail = Les dossiers protégés ne sont jamais modifiés. Les motifs masquent complètement des chemins aux analyses.
desk-settings-backends-detail = La façon de compresser dépend du système de fichiers. Les méthodes prêtes sont couvertes par des tests de bout en bout ; les expérimentales sont à activer vous-même.
desk-settings-compression-detail = Les niveaux élevés économisent plus et coûtent plus de processeur à l'écriture. La lecture reste rapide à tous les niveaux.
desk-settings-performance-detail = Le travail automatique s'efface quand l'ordinateur est occupé, sur batterie ou à court de mémoire.
desk-settings-language-detail = L'interface change immédiatement. « Automatique » suit le système.
desk-settings-advanced-detail = Tout ceci se trouve aussi dans le fichier de configuration et via « slimmy config ».
desk-settings-recovery-detail = En cas de problème (plantage, disque plein), ces actions ramènent chaque dossier géré dans un état connu.
desk-show-onboarding = Revoir le guide de bienvenue
desk-scan-roots = Dossiers à analyser
desk-exclude-patterns = Motifs exclus des analyses
desk-experimental-warning = Les méthodes expérimentales ne sont pas encore éprouvées sur de vraies charges. Gardez des sauvegardes de ce qui compte.
desk-see-storage = Voir les méthodes de chaque disque
desk-codec-zstd = Zstandard (équilibré)
desk-codec-lz4 = LZ4 (le plus rapide)
desk-codec-none = Aucune
desk-theme-auto = Comme le système
desk-theme-light = Clair
desk-theme-dark = Sombre
desk-language-auto = Automatique
desk-privacy-title = Aucune télémétrie
desk-privacy-detail = Slimmy ne collecte rien et n'envoie rien sur vous. Sa seule requête réseau est la recherche de mises à jour, quand vous la demandez ou l'activez.
desk-settings-updates-detail = Slimmy cherche de nouvelles versions seulement quand vous le demandez, ou une fois par jour si vous l'activez ci-dessous. Il demande à GitHub la liste des versions et n'envoie rien sur cet ordinateur.
desk-cfg-updates-check-automatically = Chercher les nouvelles versions automatiquement
desk-cfg-updates-check-automatically-detail = Une fois par jour, tant que l'application est ouverte.
desk-cfg-updates-channel = Versions proposées
desk-update-channel-auto = Recommandé
desk-update-channel-stable = Stables uniquement
desk-update-channel-pre-release = Préversions aussi
desk-update-installed-version = Version installée
desk-update-check = Vérifier maintenant
desk-update-checking = Vérification…
desk-update-last-checked = Dernière vérification : { $date }
desk-update-install = Installer la { $version }
desk-update-installing = Installation de la { $version }…
desk-update-restart = Slimmy { $version } est installé. Redémarrez l'application pour l'utiliser.
desk-update-open-page = Ouvrir la page de téléchargement
desk-update-copy-command = Copier la commande
desk-update-copied = Commande copiée.
desk-update-failed = La mise à jour a échoué : { $reason }
desk-clear-history = Effacer l'historique
desk-open-config = Ouvrir le fichier de configuration
desk-open-rules = Ouvrir le dossier des règles
desk-cli-hint = Chaque réglage est aussi accessible en ligne de commande : « slimmy config set clé valeur ».
desk-rescue-title = Si Slimmy lui-même ne démarre plus
desk-rescue-detail = L'outil autonome « slimmy-rescue » lit directement un stockage et en extrait les fichiers, sans le démon, la base de données ni FUSE.
desk-tray-unavailable = Pas d'icône de notification dans cette session
desk-tray-unavailable-detail = Ce bureau n'affiche pas les icônes de la zone de notification. Sous GNOME, l'extension AppIndicator les ajoute ; Slimmy ne l'installe jamais à votre place. Fermer la fenêtre quitte l'application ; le service d'arrière-plan continue de tourner.

desk-cfg-automation-enabled = Optimisation automatique
desk-cfg-automation-enabled-detail = Compresser et partager des fichiers dans les dossiers approuvés quand l'ordinateur est inactif.
desk-cfg-automation-compress = Compresser
desk-cfg-automation-dedup = Partager les fichiers identiques
desk-cfg-automation-adopt-cold = Ne déplacer que les dossiers inactifs depuis longtemps
desk-cfg-automation-adopt-cold-detail = Activé : seuls les dossiers inchangés depuis longtemps (30 jours par défaut) passent dans un stockage compressé. Désactivé : ceux inchangés depuis quelques heures aussi. Un dossier en cours d'utilisation n'est jamais déplacé, et tous restent au même endroit.
desk-cfg-automation-scan-interval-minutes = Vérifier toutes les
desk-cfg-automation-disk-pressure-percent = Avertir quand l'espace libre passe sous
desk-cfg-automation-act-on-disk-pressure = Agir plus tôt quand un disque est presque plein
desk-cfg-automation-act-on-disk-pressure-detail = Sous le seuil ci-dessus, les dossiers inutilisés depuis 15 minutes sont compressés sans attendre, et le service repasse toutes les demi-heures. Les dossiers en cours d'utilisation ne sont jamais touchés.
desk-cfg-automation-compact = Rendre la place automatiquement
desk-cfg-automation-compact-detail = Les fichiers supprimés ou réécrits occupent encore de la place dans les magasins compressés. Slimmy la rend dès qu’il y en a assez, même si l’optimisation automatique est désactivée. Les dossiers restent utilisables.
desk-cfg-automation-managed-quota-bytes = Espace maximal géré par Slimmy
desk-cfg-scan-estimate-compression = Estimer la compression pendant les analyses
desk-cfg-scan-estimate-compression-detail = Lit des échantillons de fichiers pour estimer les économies. Analyses plus lentes, estimations meilleures.
desk-cfg-scan-hot-window-secs = Considérer comme utilisé si modifié depuis moins de
desk-cfg-scan-cold-after-secs = Considérer comme inactif après
desk-cfg-compression-experimental-backends = Autoriser les méthodes expérimentales
desk-cfg-compression-experimental-backends-detail = Par exemple la compression Btrfs et le partage par copie sur écriture.
desk-cfg-compression-codec = Méthode
desk-cfg-compression-level-hot = Niveau pour les projets actifs
desk-cfg-compression-level-warm = Niveau pour les projets récents
desk-cfg-compression-level-cold = Niveau pour les projets inactifs
desk-cfg-compression-min-gain-percent = Ignorer quand le gain est inférieur à
desk-cfg-compression-block-size-kib = Taille de bloc
desk-cfg-compression-cache-mib = Cache de lecture
desk-cfg-dedup-enabled = Partager les fichiers identiques
desk-cfg-dedup-min-file-size = Ignorer les fichiers de moins de
desk-cfg-docker-enabled = Prise en charge de Docker
desk-cfg-docker-enabled-detail = Analyser Docker et proposer des nettoyages. Désactivé, Slimmy ne contacte jamais Docker.
desk-cfg-performance-workers = Tâches parallèles
desk-cfg-performance-pause-above-load-percent = Pause quand le processeur est occupé à plus de
desk-cfg-performance-pause-on-battery = Pause sur batterie
desk-cfg-performance-min-available-memory-mib = Pause quand la mémoire libre passe sous
desk-cfg-notifications-enabled = Notifications
desk-cfg-notifications-on-completion = Quand une opération se termine
desk-cfg-notifications-on-error = Quand quelque chose échoue
desk-cfg-notifications-on-disk-pressure = Quand un disque est presque plein
desk-cfg-notifications-on-disk-wear = Quand un disque s’use trop vite
desk-cfg-notifications-on-cycle-start = Quand une vérification automatique commence
desk-cfg-appearance-theme = Thème
desk-cfg-appearance-text-scale = Taille du texte
desk-cfg-appearance-reduce-motion = Réduire les animations
desk-cfg-appearance-reduce-motion-detail = Aucune animation.
desk-cfg-appearance-tray-icon = Icône de notification
desk-cfg-appearance-tray-icon-detail = Accès rapide à Slimmy depuis la zone de notification. Prend effet au prochain démarrage.
desk-cfg-appearance-show-technical-details = Afficher les détails techniques
desk-cfg-appearance-show-technical-details-detail = Règles, codecs, identifiants et chemins utiles pour comprendre ou signaler un problème.

desk-onb-step = Étape { $step } sur { $total }
desk-onb-0-title = Bienvenue dans Slimmy
desk-onb-0-body = Slimmy récupère l'espace disque pris par les dépendances, les builds et les caches, sans casser vos projets.
desk-onb-point-compress-title = Compresser sur place
desk-onb-point-compress-body = Les dossiers restent au même endroit et se lisent pareil ; ils prennent juste moins de place.
desk-onb-point-dedup-title = Stocker une seule fois les fichiers identiques
desk-onb-point-dedup-body = Les copies d'un même fichier partagent leur stockage et restent indépendantes.
desk-onb-point-undo-title = Tout est réversible
desk-onb-point-undo-body = Restaurez n'importe quel dossier en dossier ordinaire, à tout moment. La suppression n'est jamais automatique.
desk-onb-point-safe-title = Rien ne change sans vous
desk-onb-point-safe-body = Vous voyez d'abord le plan. Slimmy n'agit que dans les dossiers que vous approuvez.
desk-onb-1-title = Choisissez votre langue
desk-onb-1-body = Vous pourrez la changer plus tard dans les réglages.
desk-onb-2-title = Vos disques
desk-onb-2-body = Slimmy a vérifié ce que chaque système de fichiers sait faire. Inutile d'en comprendre les détails.
desk-onb-volume-ok = Peut compresser ({ $method })
desk-onb-volume-native = Le système de fichiers peut compresser
desk-onb-volume-none = Analyse uniquement
desk-onb-3-title = Chercher de l'espace à récupérer
desk-onb-3-body = L'analyse ne fait que lire. Elle prend de quelques secondes à quelques minutes.
desk-onb-scan-note = Une analyse ne modifie rien. Vous pouvez l'arrêter à tout moment.
desk-onb-4-title = Analyse en cours…
desk-onb-4-body = Ces chiffres viennent directement de l'analyse en train de tourner.
desk-onb-5-title = Ce qui pourrait être économisé
desk-onb-5-body = Estimé à partir d'échantillons de vos fichiers. Les économies réelles sont mesurées ensuite.
desk-onb-found = Trouvé
desk-onb-regenerable = Régénérable
desk-onb-regenerable-detail = pourrait être supprimé puis reconstruit par vos outils, uniquement si vous le demandez
desk-onb-docker = Docker
desk-onb-docker-detail = images, conteneurs et cache de build que rien n'utilise
desk-onb-6-title = Ce qui a été trouvé
desk-onb-6-body = Les types de contenu et les écosystèmes d'où ils viennent.
desk-onb-kinds = Types de contenu
desk-onb-7-title = Qu'est-ce que Slimmy peut faire ?
desk-onb-7-body = La compression et le partage sont réversibles. La suppression reste désactivée sauf si vous l'activez.
desk-onb-allowed-note = Vous pouvez changer ces choix à tout moment.
desk-onb-8-title = Le plan
desk-onb-8-body = Chaque ligne dit ce qui se passerait, pourquoi, combien cela devrait économiser et si c'est réversible. Décochez ce que vous voulez garder tel quel.
desk-onb-9-title = Prêt
desk-onb-9-body = Slimmy va maintenant effectuer les actions sélectionnées, un dossier à la fois.
desk-onb-optimize-note = Les dossiers utilisés sont ignorés et laissés pour plus tard. Vous pouvez mettre en pause ou arrêter à un point sûr.
desk-onb-10-title = Optimisation en cours…
desk-onb-10-body = Chaque dossier passe dans son magasin, et chaque fichier y est vérifié avant que l'original soit retiré. Vos fichiers ne sont jamais en danger.
desk-onb-11-title = Résultats
desk-onb-11-body = Mesurés sur le disque, avant et après chaque action.
desk-onb-12-title = Rester léger automatiquement
desk-onb-12-body = Le service d'arrière-plan peut le faire pour vous quand l'ordinateur est inactif, uniquement dans les dossiers que vous approuvez.
desk-onb-automation = Optimisation automatique
desk-onb-automation-detail = Tourne quand l'ordinateur est inactif, se met en pause sur batterie ou quand il est occupé.
desk-onb-compress = Compresser
desk-onb-compress-detail = Réversible.
desk-onb-dedup = Partager les fichiers identiques
desk-onb-dedup-detail = Réversible.
desk-onb-no-folders = Aucun dossier de projets trouvé. Ajoutez des dossiers plus tard dans les réglages.
desk-onb-cleanup-never = Le travail automatique ne supprime jamais rien.

desk-tray-open = Ouvrir Slimmy
desk-tray-saved = Économisé : { $size }
desk-tray-scan = Analyser maintenant
desk-tray-pause-job = Mettre l'opération en pause
desk-tray-resume-job = Reprendre l'opération
desk-tray-quit = Quitter Slimmy (le service d'arrière-plan continue)

## Fenêtre, sélection, déplacement des dossiers, fermeture

desk-window-minimize = Réduire
desk-window-maximize = Agrandir
desk-window-restore = Restaurer
desk-window-close = Fermer
desk-onb-scan-roots-note = Seuls ces dossiers sont examinés. Gardez ceux où se trouvent vos projets pour un examen plus rapide.
desk-select-all = Tout sélectionner ({ $count })
desk-select-all-detail = { $selected } sélectionnés. Les suppressions se choisissent dans leur propre liste, plus bas.
desk-category-selected = { $selected } sélectionnés · ≈ { $size }
desk-recommended = Recommandé
desk-migration-title = Comment déplacer les dossiers dans leurs magasins ?
desk-migration-copy = Copie d'abord
desk-migration-copy-detail = Chaque dossier est copié en entier et vérifié, puis basculé. Il reste utilisable jusqu'à la bascule.
desk-migration-copy-needs = Demande jusqu'à { $needs } d'espace libre ; { $free } libres actuellement.
desk-migration-copy-impossible = Impossible ici : il faudrait { $needs } d'espace libre, et seuls { $free } sont libres.
desk-migration-in-place = Économe en espace
desk-migration-in-place-detail = Les fichiers sont déplacés par petits lots, chacun vérifié avant que ses originaux soient supprimés : l'espace se libère au fur et à mesure. Chaque dossier est indisponible pendant son déplacement.
desk-migration-in-place-needs = Demande environ { $needs } d'espace libre. Une annulation prend effet une fois le dossier en cours terminé.
desk-migration-reserve = Quel que soit le mode, Slimmy laisse toujours { $reserve } libres sur le disque.
desk-migration-choice-auto = Automatique
desk-migration-choice-copy = Copie d'abord
desk-migration-choice-in-place = Économe en espace
desk-cfg-compression-migration = Déplacement des dossiers dans les magasins
desk-cfg-compression-migration-detail = Automatique économise l'espace : les fichiers passent par petits lots vérifiés, le disque ne se remplit jamais. La copie d'abord demande de la place pour tout le magasin, mais chaque dossier reste utilisable pendant son déplacement.
desk-cfg-appearance-keep-running = Continuer en arrière-plan quand la fenêtre est fermée
desk-cfg-appearance-keep-running-detail = Une opération lancée ici continue, et l'icône reste dans la barre système. Quittez depuis son menu. Désactivé : fermer la fenêtre quitte Slimmy.
desk-quit-busy = Quitter Slimmy pendant qu'il travaille ?
desk-quit-busy-detail = L'opération s'arrête au prochain point sûr, puis Slimmy se ferme. Ce qui est terminé le reste, et rien n'est laissé à moitié.
desk-quit = Quitter
desk-notice-continuing = Slimmy termine l'opération en arrière-plan, puis se ferme. Rouvrez-le pour la suivre.

## Disk rings

desk-disk-effect-title = Disque { $disk }
desk-disk-effect-usage = Utilisé : { $before } → { $after }
desk-disk-effect-estimated = ≈ { $size } sur { $total } à récupérer (estimation)
desk-disk-effect-measured = { $size } sur { $total } récupérés (mesuré)
desk-disk-effect-share = du disque
desk-disk-effect-label = { $disk } : { $share } du disque, occupation de { $before } à { $after }

## Updates offered

desk-onb-updates = Me prévenir quand une nouvelle version sort
desk-onb-updates-detail = Une fois par jour, Slimmy demande à GitHub le numéro de la dernière version. Rien sur vous n'est envoyé, et rien n'est installé sans vous.
desk-restart = Redémarrer maintenant
desk-update-how = Comment mettre à jour
desk-update-later = Plus tard

detached-none = Aucun stockage détaché.
detached-entry = { $path } — { $state } · { $size } (stockage : { $store })
detached-member = Membre du stockage pour slimmy-rescue : { $member }
detached-identity = Point de montage d’origine retrouvé à { $path }.
detached-candidate = Point de montage possible à { $path }. Vérifiez le chemin avant de rattacher le stockage.
detached-trash-path = Élément retrouvé dans la corbeille à { $path }.
detached-discard-hint = La supprimer définitivement : slimmy projects discard { $path }
detached-restore-hint = Remettre ses fichiers dans un autre dossier : slimmy projects restore { $path } --to <NEW>
detached-aside-hint = Renommer ce qui s’y trouve et remettre les fichiers stockés : slimmy repair { $path }
detached-recreated = { $path } a été recréé depuis. Slimmy en garde une ancienne copie, qui prend { $size }.
detached-unfinished = La prise en charge de ce dossier a été interrompue : la copie ne contient peut-être qu’une partie de ses fichiers.
detached-original = Le reste du dossier d’origine est conservé dans { $path }.
detached-relocate-confirm = Rattacher le stockage de { $from } à { $to } ?
detached-relocated = Stockage disponible à { $path }.
detached-discard-confirm = Supprimer définitivement la copie que Slimmy garde de { $path } ({ $size }) ? Cette action est irréversible.
detached-discard-kept = Le dossier qui se trouve maintenant dans { $path } n’est pas touché.
detached-discarded = Stockage de { $path } supprimé.
detached-repair-hint = Utilisez « slimmy projects detached » pour examiner les stockages bloqués et les options de récupération.
detached-stale = le processus de montage ne répond plus
detached-interrupted = opération interrompue
detached-trashed = dans la corbeille
detached-missing = chemin introuvable
detached-unavailable = chemin indisponible
detached-offline = démonté
detached-occupied = recréé depuis
help-projects-detached = Rechercher les stockages détachés et leurs nouveaux points de montage possibles
help-projects-relocate = Rattacher un stockage détaché à un nouveau point de montage
help-projects-discard = Supprimer définitivement l’ancienne copie d’un dossier disparu ou recréé
detached-discard-terminal = Confirmez cette suppression dans un terminal interactif.

guided-search = Dossier où chercher les points de montage déplacés (Entrée pour passer) :
guided-review = Examiner les stockages restants un par un ?
guided-actions = Action pour { $path } (numéro, Entrée pour passer) :
guided-relocate-bulk = Rattacher les stockages aux chemins affichés ci-dessus ?
guided-title = Stockages détachés
guided-find = Chercher dans un autre dossier
guided-relocate = Rattacher
guided-relocate-many = Rattacher les suggestions
guided-choose = Choisir la destination
guided-restore-elsewhere = Restaurer dans un autre dossier
guided-set-aside = Renommer ce qui s’y trouve et remettre les fichiers stockés
guided-set-aside-confirm = Ce qui se trouve maintenant dans { $path } est renommé, juste à côté, avec « .set-aside » en plus. Rien n’est supprimé.
guided-set-aside-done = { $path } est de nouveau disponible. Ce qui s’y trouvait est maintenant dans { $aside }.
guided-new-path = Chemin de destination
guided-discard = Supprimer définitivement
guided-discard-selected = Supprimer la sélection
guided-select-discard = Sélectionner pour suppression définitive
guided-discard-preview = Supprimer définitivement les fichiers stockés pour les chemins ci-dessous ? Cette action est irréversible.
    { $paths }
guided-export = Exporter une copie
guided-exported = Copie exportée vers { $path }.
