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
notice-action-failed = Une optimisation automatique a échoué. Rien n'a été perdu ; consultez le journal d'activité.
notice-mount-failed = { $path } n'a pas pu être monté. Ses données sont intactes ; lancez « slimmy repair ».
notice-disk-pressure = { $path } est presque plein : il reste { $size }.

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

status-saved = Gagné jusqu'ici : { $size }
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
action-docker-remove = Retirer des ressources Docker
action-docker-build-cache-prune = Purger le cache de build Docker
action-restore = Restaurer
risk-low = faible
risk-medium = moyen
risk-high = élevé
reversibility-reversible = oui
reversibility-content-preserving = oui, contenu intact
reversibility-requires-downtime = oui, brève pause
reversibility-irreversible = non

reason-active = en cours d'utilisation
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
reason-unsupported = non pris en charge sur ce système de fichiers
reason-compressible-content = contenu compressible
reason-unused-regenerable = régénérable et inutilisé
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
phase-optimize-verify = Vérification
phase-optimize-switch = Bascule
phase-optimize-cleanup = Finalisation
phase-restore-prepare = Préparation
phase-restore-export = Restauration
phase-restore-verify = Vérification
phase-restore-switch = Bascule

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
repair-rolled-back = opération interrompue annulée
repair-completed = opération interrompue terminée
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
help-repair = Terminer ou annuler les opérations interrompues et rétablir les dossiers gérés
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
rescue-verify-ok = Chaque bloc de { $files } a été lu et correspond à sa somme de contrôle ({ $size }).
