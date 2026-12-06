# Données locales

La base `candilog.sqlite` est résolue par `core::config::AppPaths`. Une release utilise le dossier `fr.candilog.desktop` du répertoire de données de l'OS — `APP_IDENTIFIER`, qui est aussi l'identifiant du paquet (`src-tauri/tauri.conf.json`) et le service de trousseau (`core::secrets`). Un identifiant unique et non trois : la désinstallation, la sauvegarde et le nettoyage manuel se raisonnaient sinon sur trois emplacements que rien ne reliait visiblement au paquet installé, et un test verrouille désormais leur égalité. Une base restée dans l'ancien dossier `com.candilog.desktop` est **déplacée** au premier démarrage, journaux WAL et SHM compris, et jamais si le nouveau dossier a déjà une base. Un binaire debug utilise obligatoirement `src-tauri/.candilog-dev/` (ancré sur `CARGO_MANIFEST_DIR`) afin de ne jamais ouvrir la base utilisateur pendant le développement. Le modèle v1 vit dans `init_schema.sql` ; les fichiers suivants (`002_…`) font évoluer cette lignée via `PRAGMA user_version`. Aucune migration héritée (générations antérieures à v1) n'est conservée.

Les règles de relation restent : entreprise/candidature en `RESTRICT`, candidature/dépendances en `CASCADE`, contact optionnel en `SET NULL`. Les UUID et dates ISO 8601 sont générés en Rust. Les tests n'ouvrent jamais la base utilisateur.

## Modèles d'IA locale

`AppPaths` place l'IA locale Candilog sous le dossier de données résolu par le système,
sans chemin spécifique à un OS : `ai/ollama/runtime/` pour le moteur Ollama vérifié,
`ai/ollama/models/` pour ses modèles (séparés de l'Ollama de l'utilisateur),
`ai/ollama/downloads/` pour les archives en cours de téléchargement — un fichier incomplet
y porte le suffixe `.part` et n'est jamais considéré comme installé — et
`ai/ollama/state/`. Les anciens fichiers `.gguf` de Mistral Local restent sur le disque
mais ne sont plus gérés (`docs/AI.md`).

La configuration (fournisseur, modèle actif, modèles installés, état du moteur et
benchmark horodaté) réutilise le JSON `settings` de SQLite (`managed_ollama`). Il n'existe
pas de deuxième magasin de réglages. Le même JSON porte `searxng_url`, l'instance SearXNG
préférée de la recherche Web (absente par défaut ; revalidée en HTTP(S) à l'enregistrement
et à la lecture, `docs/AI.md`).

## Référentiels métier

Le schéma courant (`PRAGMA user_version = 11`) porte
quatre catalogues **distincts**, semés par `init_schema.sql` puis complétés par les
migrations en `INSERT OR IGNORE` :

| Table | Clé | Rôle |
| --- | --- | --- |
| `sectors` | UUID fixe | secteur d'activité **de l'entreprise** |
| `professional_domains` | code métier (`M18`) | domaine professionnel **du poste** |
| `company_types` | code (`IT_SERVICES_COMPANY`) | nature de l'organisation |
| `contract_types` | code (`MIS`) | type de contrat |

Ces concepts ne sont jamais fusionnés : une banque (`sector`) recrute des informaticiens
(`professional_domain`). La taille (`companies.company_size`) est une cinquième dimension,
indépendante du type — « ESN + PME » et « Association + TPE » doivent rester exprimables.

Les identifiants des secteurs sont figés dans `init_schema.sql` plutôt que générés au
démarrage : une sauvegarde reste ainsi lisible sur une autre installation. Le code métier
sert de clé primaire aux trois autres catalogues — générer un UUID pour une valeur déjà
identifiante n'ajouterait qu'une indirection.

La base est l'unique source de ces listes : ni Rust ni React n'en tient de copie. Les
libellés affichés sont résolus par jointure (`sector_name`, `contract_type_name`,
`professional_domain_name`), jamais dupliqués en colonne — deux sources de vérité que rien
ne garderait d'accord. La migration 10 ajoute le contrat `STAGE` (« Stage ») aussi bien aux
bases existantes qu'aux nouvelles installations.

## Valeurs héritées de l'entreprise

`applications.city`, `applications.address` et `applications.company_type_id` sont des
**surcharges** : `NULL` signifie « hériter de l'entreprise », jamais « vide ». La valeur
effective est calculée en SQL (`coalesce(applications.x, companies.x)`) et exposée sous
`effective_*`. La valeur héritée n'est jamais recopiée dans `applications` : elle se
figerait, et changer l'entreprise de la candidature laisserait derrière elle la ville de la
précédente. Les filtres portent donc eux aussi sur l'expression `coalesce`, faute de quoi
une candidature qui hérite de sa ville échapperait au filtre correspondant.

`company_size` appartient à l'entreprise seule : aucune surcharge n'existe côté
candidature, et le filtre par taille passe par la jointure sur `companies`.

## Tables retirées

`ai_cache`, `llm_calls` et `ats_scores` ne font plus partie du schéma : rien ne les
alimentait ni ne les lisait. Leur en-tête annonçait une « télémétrie locale » que Candilog
n'a jamais eue, ce qu'un dépôt public ne pouvait pas laisser croire. Une base de
développement antérieure les conserve, orphelines et sans usage ; un test vérifie qu'une
base neuve ne les recrée pas.

`app_kv` reste : elle porte l'archive des réglages illisibles (`parametres_corrompus`).

## Référence et canal d'une candidature

`applications.reference_number` porte la référence affichée `CAN-142`. Un déclencheur
(`applications_assign_reference`) attribue à **toute** insertion le numéro suivant — écran, import ou restauration, le dépôt n'a pas à y penser — et un index
unique interdit les doublons. Un numéro supprimé n'est jamais réattribué : « CAN-003 » ne peut
pas désigner deux candidatures dans l'historique de l'utilisateur. Le dernier numéro attribué
est donc retenu dans `app_kv` (`last_application_reference`, migration 5) : un simple
`max + 1` rendrait son numéro à la candidature la plus récente supprimée. Le déclencheur
prend le plus grand du compteur et des numéros présents ; une remise à zéro des données vide
`app_kv` et la numérotation repart de 1. La migration 3 a numéroté les candidatures
existantes dans leur ordre de création.

`applications.channel` (`OFFER`, `COMPANY_SITE`, `NETWORK`, `SPONTANEOUS`) dit par où l'offre
a été trouvée. `application_type` en **découle** (`SPONTANEOUS` → `SPONTANEE`, sinon `OFFRE`) :
le formulaire ne saisit plus que le canal. Le lien de l'offre est requis pour `OFFER`,
facultatif pour le site de l'entreprise et le réseau, interdit pour une démarche spontanée.

La liste lit aussi, par sous-requête, la prochaine relance et le prochain entretien à venir
(`next_follow_up_date`, `next_interview_at`) : ce sont les échéances affichées en pastille.

## Activité d'une relation

`Company.activity` et `Contact.activity` sont calculées par sous-requêtes à chaque lecture,
jamais stockées : candidatures ouvertes (statut autre que `REFUS`) et totales, contacts
rattachés, référence et date d'envoi de la candidature la plus récente. Le filtre
`relation_state` des entreprises (`active`, `watch`, `closed`) et le paramètre `linked` des
contacts reposent sur les mêmes conditions, évaluées avant la pagination.

## Relance faite

`follow_ups.done_at` (migration 4) horodate la relance que l'utilisateur a déclarée envoyée
(« Faire » sur Aujourd'hui) ; `NULL` signifie « encore à faire ». Une relance faite reste
dans l'historique et au calendrier, mais ne compte plus en retard, ne devient plus la
prochaine échéance d'une candidature et sort de l'agenda d'Aujourd'hui
(`analytics_agenda` : relances non faites datées d'ici sept jours, retards compris, et
entretiens des sept prochains jours).

## Vues enregistrées

`saved_views` (migration 6) conserve les filtres nommés de Candidatures affichés dans la
section « Vues » de la navigation. `filter` est l'`ApplicationFilter` tel qu'envoyé au
backend, sérialisé en JSON et rejoué à l'ouverture : une vue ne fige pas de résultats, elle
se recalcule sur les données du moment. `name` est borné à 60 caractères (service Rust et
`CHECK`), `position` fixe l'ordre de la navigation. Dupliquer ajoute « (copie) » au nom. Une
remise à zéro des données vide la table.

## Historique des relations

L'historique d'une entreprise ou d'un contact (inspecteur de Relations) est **lu**, jamais
recopié : `relations_history` réunit, par une requête `UNION ALL`, les candidatures envoyées
(`sent_date`), les changements de statut (`status_history`, hors le statut de création),
les entretiens, les relances faites (`done_at`), les notes et l'ajout de la fiche, du plus
récent au plus ancien, 100 entrées au plus. Pour un contact, un entretien compte s'il y est
nommé ou si sa candidature l'est.

Seules les notes ont leur table : `relation_notes` (migration 7) — `body` de 1 à 2 000
caractères, `noted_on` (`AAAA-MM-JJ`, date du fait et non de la saisie), rattachée à
**exactement** une entreprise ou un contact (`CHECK`), supprimée avec sa fiche
(`ON DELETE CASCADE`). Ce champ est distinct de `companies.notes` / `contacts.notes`, texte
libre de la fiche. Une remise à zéro des données vide la table.

## Synchronisation (migration 9)

`009_sync.sql` ajoute les tables `sync_*` et trois déclencheurs par table synchronisée, sans
modifier aucune table métier. Les déclencheurs n'écrivent dans `sync_outbox` que si
l'ordinateur est rattaché à un espace (drapeau `tracking`) : en mode local, rien n'est
journalisé. La configuration de la synchronisation vit dans `sync_state` — propre à cet
ordinateur — et non dans `settings`. Restaurer une sauvegarde ou remettre les données à zéro
vide ces tables (`core::backup::clear_sync_state`) : l'ordinateur repasse en mode local, et
une remise à zéro ne publie aucune suppression. Détails : `docs/SYNC.md`.

## Index (migration 11)

`011_interviews_contact_index.sql` indexe `interviews.contact_id` : le contrôle de
suppression d'un contact (`count(*) … WHERE contact_id = ?1`), son historique et le
`ON DELETE SET NULL` filtraient sur cette clé étrangère sans index.

## Contraintes portées par le schéma

Le service Rust valide, mais n'est pas la seule barrière : `CHECK` sur `company_size`,
`application_type`, `weekly_work_schedule`, `status`, sur `cover_letters.tone` et
`cover_letters.length`, sur les bornes de `weekly_hours` (`0 < h <= 168`), et sur
l'exclusion d'un `job_url` pour une candidature `SPONTANEE`. Les
clés étrangères vers les référentiels sont réelles — `PRAGMA foreign_keys = ON` est posé
par l'initialiseur de **chaque** connexion du pool.

## Versions des documents

Depuis la migration 8, chaque ligne de `resume_versions` et de `cover_letters` est une
**version** d'un document : `document_id` relie les versions d'un même document
(l'identifiant de sa première), `version_number` les numérote (v1, v2…), `is_current`
désigne celle que la bibliothèque affiche — un index unique partiel en garantit une seule
par document — et `version_note` dit ce qui la distingue (« Première génération »,
« Modifiée dans le générateur », 120 caractères au plus). Chaque document antérieur est
devenu sa propre v1, courante.

Un enregistrement qui porte `revises` (l'identifiant de n'importe quelle version) ajoute la
version suivante du document et la rend courante, en transaction ; sans `revises`, il crée
un nouveau document en v1. Restaurer (`documents_*_restore`) déplace `is_current` sans rien
effacer. Les listes et leurs décomptes ne lisent que les versions courantes ; supprimer un
document supprime toutes ses versions.

## Contenu d'un CV (`resume_versions.content`)

La table `resume_versions` stocke le JSON du CV dans `content`. La liste en lit, par
`json_extract`, le score ATS (`score.total`, ou `profile_score.total` pour une génération
historique) et l'intitulé de l'offre ciblée (`job_offer.title`) : le contenu reste la seule
source, sans colonne dérivée. Un CV de base n'a ni l'un ni l'autre champ : sa ligne n'affiche
ni score ni offre. Trois formes coexistent :

| Forme | Discriminant | Rôle |
| --- | --- | --- |
| CV de base | `kind = "base"` **et** `schema_version = 1` (`kind` testé en premier) | `BaseResume` : document composé depuis le seul profil et sections écartées, sans offre ni score |
| Éditeur autonome | `schema_version = 1` sans `kind` | `ResumeWorkspace` complet : document, offre, analyse, score, propositions |
| Historique | ni l'un ni l'autre champ | Snapshot `ResumeGeneration` (génération IA seule) — encore lisible en bibliothèque |

Une version `kind = "base"` ou `schema_version = 1` est **autonome** : une fois enregistrée,
elle ne dépend plus du profil courant ni d'une génération antérieure. Pour l'éditeur
autonome, le document (`ResumeDocument`), l'offre et les décisions ATS voyagent ensemble
dans le même blob ; un CV de base n'embarque que son document et `excluded_sections`, la
liste des sections du profil que sa composition a écartées. Ce champ porte `#[serde(default)]`
et **aucune migration** ne l'ajoute : un CV de base enregistré avant lui se relit avec une
liste vide. Il existe pour que la réouverture retrouve les interrupteurs tels qu'ils étaient
— sans lui, ils se rallumaient tous et la première recomposition ramenait les sections
retirées.

À l'écriture, `valider_contenu` (`features/documents/application/service.rs`) teste `kind`
avant `schema_version` : un CV de base et un CV ciblé partagent tous deux `schema_version: 1`,
seul `kind` les distingue, et inverser l'ordre ferait retomber un CV de base dans la
désérialisation en `ResumeWorkspace`, qui échoue faute d'offre, d'analyse et de score. La
branche `kind` exige elle aussi `schema_version = 1` : un `kind = "base"` forgé dans une
autre version serait accepté à l'écriture puis déclaré illisible à la lecture. Les
deux formes reconnues sont désérialisées puis leur document passé par `validate_document`
(`features/documents/application/resume_workspace.rs`) : un appel IPC forgé ne peut pas
persister une forme incohérente. Les liens d'identité et de projet doivent être des URL
HTTP(S) absolues ; l'aperçu applique la même restriction avant de créer un lien, y compris
pour un ancien contenu déjà stocké. Un contenu qui n'est ni l'un ni l'autre reste historique,
accepté tel quel pour la lecture et la duplication, **sans migration** : rien ne le relit ni
ne le réécrit sous une forme différente de celle enregistrée ; la conversion d'un historique
en éditeur autonome n'intervient qu'à la première édition ou export via
`documents_resume_prepare`, sans réécriture silencieuse de la bibliothèque.

## Corps d'une lettre

`cover_letters.content` reste une colonne texte, mais porte la mise en forme de l'éditeur
dans un balisage minuscule : `<p>` avec `align="center|right"` et `size="small|large"`,
`<b>` et `<u>` à l'intérieur. La grammaire s'arrête à ce que l'export PDF sait rendre.

Le contenu est ramené à cette forme canonique par `sanitize_letter` **avant** l'écriture :
ce qui n'entre pas dans la grammaire — style d'un collage, balise inconnue — est écarté
sans perdre les mots. Une lettre enregistrée avant l'éditeur n'a aucune balise et reste
lue comme du texte brut, découpée sur les lignes vides.

## Recherche et normalisation

`lower()` de SQLite n'agit que sur l'ASCII : il laisse « É » intact. Les dépôts comparent
donc `search_key(colonne)` au motif produit par `like_contains`, qui applique la même
normalisation (NFD, retrait des marques combinantes, minuscules, espaces compactés).
`search_key` est une fonction scalaire déterministe enregistrée sur **chaque** connexion du
pool par l'initialiseur, à côté de `PRAGMA foreign_keys` ; son implémentation Rust vit dans
`core::utils::text`. Normaliser d'un seul côté rendait « ÉCOLE » introuvable, y compris en
le cherchant par son nom exact.

`profile.data` est un JSON unique (ligne singleton). Outre l'identité (coordonnées, titre,
résumé facultatif, date de naissance et âge facultatifs, disponibilité et contrats
recherchés facultatifs) et les listes d'expériences, compétences, formations, langues,
projets et certifications, le profil porte aussi une liste facultative de **centres
d'intérêts**. Les compétences, projets et certifications acceptent une **description
facultative** (missions, détail ou précision) ; une base antérieure sans ces clés reste
lisible grâce aux défauts Serde.

## Photo de profil

La photo n'est pas stockée en base : `profile.data` ne porte que le **nom** du fichier, et
l'image vit dans `photos/`, sous le dossier de données. Une colonne JSON relue à chaque
ouverture d'écran n'a pas à transporter plusieurs centaines de kilo-octets d'image.

À l'import, `profile::domain::photo` refuse tout ce qui n'est ni JPEG, ni PNG, ni WebP, tout
fichier de plus de 8 Mio, puis réencode l'image en PNG borné à 512 px de côté, **rapport
d'origine conservé**. Le fichier reçoit un nom neuf à chaque enregistrement : réécrire le
même nom laisserait la webview afficher l'image précédente, qu'elle garde en cache.

Le nom n'est **joint au dossier `photos/` qu'après validation** de sa forme canonique
(`photo-<uuid>.png`, `profile::domain::is_valid_photo_file`) : la valeur peut venir d'un lot
de synchronisation ou d'une sauvegarde restaurée, et un `../` ou un chemin absolu y aurait
désigné n'importe quel fichier de l'utilisateur — lu par `profile_photo`, voire supprimé au
remplacement ou au retrait de la photo. Un nom invalide est ignoré et journalisé ; la
synchronisation refuse en plus le lot qui le porte (`docs/SYNC.md`).

Le champ n'est jamais modifié par `profile_save` — le service reprend systématiquement la
valeur enregistrée. Seules `profile_set_photo`, `profile_remove_photo` et `profile_reset` la
changent, et chacune supprime le fichier devenu inutile. La webview n'accède pas au dossier
de données : `profile_photo` lui renvoie une `data:` URL.

`profile_reset` vide la ligne `profile` et cette photo, **et rien d'autre** : candidatures,
entreprises, contacts, entretiens, relances, documents et réglages vivent dans d'autres
tables, qu'aucune requête de cette commande n'atteint.

## Permissions du dossier de données

La base contient l'intégralité des données personnelles : profil, CV générés, coordonnées
des contacts, notes d'entretien. Sur Unix, `AppPaths` force donc `700` sur le dossier de
données et ses sous-dossiers `exports`, `photos` et `ai`, et `600` sur `candilog.sqlite`, ses journaux WAL et
SHM ainsi que `candilog.log` **et ses fichiers tournés** (`candilog.log.1` …) — le `umask`
de session donnerait sinon `755` / `644`, et un journal tourné porte les mêmes lignes que
le courant. Les
permissions sont réappliquées après l'ouverture de la base, le fichier n'existant pas
encore au premier démarrage. Un échec est journalisé sans empêcher le démarrage.

Hors Unix, il n'existe pas d'équivalent portable : sous Windows, la protection repose sur
les ACL héritées du profil utilisateur.

## Sauvegardes

Les sauvegardes doivent utiliser l'API backup SQLite. Le fichier produit est restreint à
`600` avant d'être rempli : il porte les mêmes données que la base. Une restauration ne
travaille jamais directement sur la base active : elle copie d'abord la sauvegarde dans un
fichier candidat unique, y applique les migrations, contrôle l'intégrité SQLite et les clés
étrangères, puis compare chaque table, index, déclencheur et vue requis au schéma canonique
courant. Un simple `PRAGMA user_version` correct et des tables homonymes ne suffisent donc
pas. Une table ou un index en trop est toléré ; un **déclencheur ou une vue** absent du
schéma canonique, ou redéfini, fait refuser la sauvegarde : ils exécuteraient leur SQL à
chaque écriture de l'application. Chaque connexion désactive en outre `trusted_schema` :
les objets d'une base restaurée ne peuvent appeler que des fonctions déclarées sans effet
de bord.

La base active n'est remplacée qu'après cette validation complète. Une copie de secours au
nom unique est conservée jusqu'au contrôle post-restauration ; elle est supprimée après un
succès complet et préservée avec son chemin dans le message d'erreur si un retour arrière a
été nécessaire ou a échoué. Les fichiers candidats et leurs journaux SQLite sont nettoyés
automatiquement.

## Compatibilité des bases

Seule la lignée du schéma courant est prise en charge. Une base ou une sauvegarde d'une
ancienne génération est refusée en lecture seule, avant l'ouverture du pool et donc avant
toute écriture de migration, de journal WAL ou de pragma. Candilog ne la migre et ne la
supprime jamais automatiquement : il faut déplacer ou supprimer manuellement le fichier
signalé avant de relancer l'application.
