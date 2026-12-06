# IA native

Toute l'IA vit dans `src-tauri/src/features/ai/`. Le frontend n'envoie que des DTO et
écoute la progression : **aucun prompt dans React**.

Tout ce qui passe par l'IA est annoncé **bêta** dans l'interface (`BetaBadge`,
`docs/DESIGN.md` §6) : la destination Intelligence artificielle, les générateurs de CV et de
lettre, l'analyse face à l'offre, l'import de CV et l'installation de l'IA locale. La
conséquence annoncée est toujours la même — relire ce que le modèle produit. Retirer ce badge
est une décision produit, pas un nettoyage de code.

## Fournisseurs

L'**IA locale Candilog** (`candilog_local`), Ollama, Claude, OpenAI, Gemini,
Mistral, DeepSeek et un point de terminaison personnalisé implémentent `LlmGenerator`. Le
choix, le modèle, la température et le mode d'analyse sont persistés dans les paramètres ;
**chaque fournisseur conserve sa propre configuration** (endpoint, modèle, température,
mode) dans `llm_presets`, et sa clé API dans une entrée distincte du coffre système
(`llm-api-key-openai`, `llm-api-key-mistral`, …) — basculer d'un fournisseur à l'autre
n'écrase jamais les réglages des autres. La clé n'est jamais écrite dans SQLite ni dans
les journaux.

**Une clé n'est remise qu'à l'adresse à laquelle elle a été confiée.** À l'enregistrement,
le coffre mémorise à côté de la clé l'origine de l'endpoint (`schéma://hôte:port`, entrée
`llm-api-key-<fournisseur>-origin`). Chaque lecture compare cette origine à l'adresse
effectivement appelée (`load_bound_api_key`, `core/secrets.rs`) : une adresse changée dans
la base — par une sauvegarde restaurée, une synchronisation ou une modification hors de
l'écran — ne reçoit pas la clé. Changer l'adresse depuis l'écran exige de saisir à nouveau
la clé (ou de la retirer). Une clé antérieure à ce contrôle, sans origine, est liée à
l'adresse enregistrée à sa première lecture.

L'IA locale Candilog est le **fournisseur par défaut** sur une installation neuve. Elle
délègue l'inférence à un runtime Ollama privé géré par l'application : binaire officiel
téléchargé et vérifié (SHA-256), processus isolé sur `127.0.0.1` à partir du port 11435,
répertoire de modèles séparé de l'Ollama utilisateur (`:11434`). Le catalogue, les pulls,
l'activation et le benchmark utilisateur passent par `ManagedOllamaService` ; l'adaptateur
HTTP Ollama existant est réutilisé avec l'endpoint local du processus géré. Le badge
**Recommandé** du catalogue met en avant **Ministral 3 3B** (`ministral-3:3b`) dès que la
RAM le permet — bon compromis pour lettres, CV et analyses. Windows x64 et ARM64 utilisent
l'archive `.zip` officielle, vérifiée puis extraite dans le dossier privé de Candilog ;
Linux et macOS conservent leurs archives `.tgz`.

Le catalogue porte cinq modèles, tous capables d'analyser des images, et leur description
s'en tient à des **faits** vérifiables sur la page Ollama du modèle — paramètres, fenêtre de
contexte, modalités, poids — plutôt qu'à un classement de qualité. La comparaison mesurée,
elle, existe déjà : c'est le benchmark utilisateur, dont le score s'affiche sur la carte de
chaque modèle installé.

| Modèle | Tag | Poids | RAM | Contexte | Particularité |
| --- | --- | --- | --- | --- | --- |
| Ministral 3 3B | `ministral-3:3b` | 3,0 Go | 8 Gio | 256 k | Le plus rapide et le plus sobre ; **recommandé** |
| Gemma 4 E2B | `gemma4:e2b` | 7,5 Go | 16 Gio | 128 k | 2,3 G paramètres effectifs ; texte, image **et son**, encodeur visuel dédié (~150 M) |
| Ministral 3 8B | `ministral-3:8b` | 6,0 Go | 16 Gio | 256 k | Deux fois les paramètres du 3B, à contexte identique |
| Gemma 4 E4B | `gemma4:e4b` | 9,5 Go | 24 Gio | 128 k | 4,5 G paramètres effectifs ; le plus lourd à télécharger |
| Ministral 3 14B | `ministral-3:14b` | 9,1 Go | 24 Gio | 256 k | Le plus grand ; rédaction la plus détaillée, au prix de la vitesse |

Les Ministral 3 viennent de Mistral AI sous Apache 2.0 et annoncent le français parmi leurs
langues principales ; les Gemma 4 de Google DeepMind. Les cartes portent la marque de
l'éditeur, jamais celle du modèle : les Gemma 4 affichent le G de Google (`google.svg`), car
Gemma et Gemini sont deux produits Google distincts et `googlegemini.svg` reste réservé au
fournisseur distant Gemini, où il est juste. Le catalogue n'a plus de modèle sous 8 Gio de
RAM depuis le retrait des LFM2.5 : sous ce seuil, aucun modèle n'est recommandé — mieux vaut
ne rien proposer qu'un modèle qui ne tiendra pas en mémoire.

Un modèle retiré du catalogue ne casse pas une installation existante : un
`managed_ollama.active_model_id` devenu inconnu retombe sur « aucun modèle actif » au lieu
de rendre tout le bloc de réglages illisible, et les fichiers déjà tirés restent sur le
disque, à retirer depuis Ollama.

HTTPS obligatoire et adresses privées refusées dès que l'endpoint quitte la machine.
Deux exemptions, et deux seulement : **Ollama**, qui ne sert pas HTTPS et reste donc joignable
en clair y compris sur une autre machine du réseau ; et un **point de terminaison
personnalisé sur la boucle locale** (`localhost`, `127.0.0.0/8`, `::1`), pour LM Studio,
`llama.cpp server` ou vLLM. Un Custom **distant** suit la règle générale : en clair, il
transmettrait la clé API en lisible, et l'exempter rendait contournable par configuration le
refus des adresses privées. Un nom mDNS (`*.local`) ou une IP de réseau privé désignent une
autre machine, donc ne sont pas la boucle locale — la pastille de localité de l'interface est
plus permissive parce qu'elle répond à une autre question (les données quittent-elles
l'ordinateur), pas à celle du trafic en clair.

Réponse plafonnée à 5 Mio, PDF source plafonné à 10 Mio.

Chaque appel HTTP est **repris jusqu'à trois fois** sur un échec transitoire — délai
dépassé, connexion impossible, `429`, `5xx` — avec une attente de 1 s puis 2 s. Une
génération de CV enchaîne quatre appels (offre, socle, relecture, sélection) et peut durer
une à deux minutes : sans reprise, un
incident réseau passager sur le dernier annulait tout le travail et laissait payés les deux
appels déjà aboutis. Une erreur de configuration (`4xx` : clé refusée, modèle inconnu)
n'est **jamais** reprise — la retenter ne ferait que retarder le message que l'utilisateur
doit lire.

Ollama externe tourne sur la machine de l'utilisateur : une connexion impossible y renvoie un
message qui le nomme et renvoie aux réglages, pas le « Vérifiez votre réseau » des erreurs
HTTP. La reprise vit dans l'adaptateur de transport (`infrastructure/provider.rs`),
donc tous les appels en bénéficient, et l'annulation reste immédiate : `ai_cancel` abandonne
le futur qui porte la boucle, attente comprise.

Elle ne remplace pas la reprise de `generate_json`, qui vise un tout autre défaut : une
réponse HTTP valide dont le corps n'est pas le JSON attendu. Les deux se cumulent —
transport d'abord, forme de la réponse ensuite. L'import de profil en ajoute une troisième,
qui porte sur le contenu et non sur la forme (voir « Sorties du modèle »).

## Routage par tâche (« Qui fait quoi »)

Six tâches sont routables (`AiTask`) : générer un CV ciblé, rédiger une lettre (et sa
correction), analyser un CV, extraire une offre, lire un CV importé, compléter une
entreprise. Le routage vit dans les réglages (`ai_routes`) :

- **route absente** : la tâche suit le fournisseur principal (`llm`). C'est l'état de toute
  base antérieure au routage, qui garde donc son comportement (décision D3) ;
- **route** `{ provider, model }` : la tâche utilise ce fournisseur, avec les réglages
  mémorisés de son preset (endpoint, température, mode) et sa clé du coffre. Pour l'IA
  locale, `model` est le tag Ollama d'un modèle installé ;
- **`null`** : tâche désactivée.

Aucun repli : une tâche dont le fournisseur n'a pas de clé, dont le modèle local a été
désinstallé ou qui est désactivée **s'arrête et le dit** (`load_task_config`,
`AiService::provider_for`). Elle n'envoie jamais ses données à un autre fournisseur que
celui choisi. Le benchmark utilisateur mesure le fournisseur principal. Toute route est
revalidée en Rust à l'enregistrement (modèle non vide).

**Premier envoi distant (décision D4).** Avant d'envoyer une tâche, l'écran appelle
`useRemoteSendGuard` : la destination (`taskDestination`) est la route de la tâche, sinon le
fournisseur principal, et elle est **distante dès que son adresse l'est** (D13 : un Ollama ou
un fournisseur personnalisé sur une autre machine compte comme distant). Pour un
fournisseur distant pas encore accepté, `RemoteSendDialog` dit qui reçoit quoi et pour
combien de tâches ; « Annuler » n'envoie rien. « Ne plus demander pour … » (désactivé par
défaut) ajoute l'identifiant du fournisseur à `settings.remote_send_consents`, revalidé en
Rust (fournisseurs distants connus seulement) ; Réglages → Intelligence artificielle le
remet à zéro, et restaurer une sauvegarde le vide : un accord donné sur un autre ordinateur
ne vaut pas pour celui-ci. Les six tâches passent par cette garde, corrections comprises ; le benchmark,
qui n'envoie que le CV de référence, non. Des réglages illisibles laissent passer la garde :
le backend lit les mêmes réglages pour choisir son fournisseur et échoue alors sans rien
envoyer.

## IA locale Candilog (détails)

`candilog_local` est le seul fournisseur dont le modèle actif ne vit pas dans `llm.model` :
il est désigné par `managed_ollama.active_model_id`. L'écran de réglages affiche
`ManagedOllamaPanel` au lieu d'un champ « Modèle ». Les garde-fous de configuration
(`LlmConfig::est_configure`, `manquants` / `iaEstConfiguree`) l'exemptent donc du champ
« modèle » ; l'exiger rendait le fournisseur inutilisable dès que la grille le sélectionnait.

Le catalogue des modèles, les pulls, l'activation et le benchmark utilisateur passent par
`ManagedOllamaService` (`domain/managed_ollama.rs`). Les commandes IPC dédiées sont
`get_managed_ollama_status`, `install_managed_ollama_model`, `cancel_managed_ollama_download`,
`remove_managed_ollama_model` et `activate_managed_ollama_model`. Le téléchargement publie
un **unique** événement, `managed-ollama://download-progress` : l'étape, les octets, le total
et le `state` (`ManagedRuntimeState`), qui porte aussi l'achèvement et l'échec. Il n'existe
ni `download-completed` ni `download-error` — un seul flux à écouter, un seul abonnement à
nettoyer (`docs/ARCHITECTURE.md`).

L'installation se fait dans la surcouche **Installer l'IA locale** (`LocalInstallOverlay`,
`screens/14`) : choix du modèle, puis trois étapes — moteur (événements `kind: runtime`),
modèle (`kind: model`, débit et temps restant calculés sur les octets reçus), vérification.
La vérification appelle `probe_managed_ollama_model` : une phrase de test courte envoyée au
modèle actif, dont l'aller-retour est mesuré (`LocalModelProbe.latency_ms`, chargement en
mémoire compris). Rien n'est enregistré. Fermer la surcouche n'interrompt pas le
téléchargement : `ManagedOllamaPanel` en suit la progression et un toast annonce la fin.
Les jauges vitesse / qualité / mémoire des cartes dessinent la catégorie du catalogue et la
RAM recommandée ; ce ne sont pas des mesures.

Les anciens réglages `mistral_local` (llama.cpp) sont migrés automatiquement vers
`candilog_local` au chargement ; le bloc `local_ai` est ignoré. Les fichiers `.gguf` restent
sur le disque mais ne sont plus gérés.

La commande `system_resource_snapshot` alimente le rail (CPU %, RAM %, VRAM %). Elle
s'appuie sur `sysinfo` sans démarrer le runtime Ollama.

## Sorties du modèle

`AiService` porte le parsing d'offre et de CV, la génération, l'ATS, le grounding et les
lettres. La chaîne est toujours **parse → validate → use** : le JSON brut du modèle
n'est jamais utilisé tel quel, il est réparé si besoin (`jsonrepair-rs`), désérialisé et
borné (`domain/validation.rs` : `MAX_SOURCE_CHARS`, `MAX_CONTEXT_CHARS`,
`MAX_STRUCTURED_CHARS`, `MAX_ITEMS`, `MAX_ITEM_CHARS`). Les documents générés sont ensuite
recadrés sur les faits réels par `ground_generated_resume`, `ground_imported_resume` et
`ground_extracted_listing`.

Lors d'un import de profil, les dates recopiées librement par les petits modèles locaux
(`Juil. 2019`, `12/2023`, `aujourd'hui`) sont normalisées après la validation de taille.
Une date avec une année est ramenée à `AAAA-MM` ou `AAAA`, une fin « en cours » marque le
poste comme actuel et un fragment inexploitable est vidé. Une variation de format ne fait
donc plus perdre toute une analyse de CV ; les autres bornes de sortie restent inchangées.

### Import de CV : Vision par défaut, Texte en repli

L'import de profil (`ai_import_profile`) propose deux méthodes :

| Méthode | Pipeline |
| --- | --- |
| **Vision** (recommandé) | PDF → rendu pages (`pdftoppm`) → modèle multimodal (+ texte Rust complémentaire) → JSON |
| **Texte** | PDF → extraction Rust (`pdftotext -layout` / flux) → modèle texte → JSON |

`pdftoppm`, `pdftotext` et `pdfinfo` viennent de **Poppler**, dépendance d'exécution réelle
et non outil de développement : les paquets Linux la déclarent (`poppler-utils`, `poppler`
sous Arch), et `docs/DEVELOPMENT.md` la liste à part des prérequis de construction. Sans
elle, Vision est indisponible — l'erreur le dit et renvoie au mode Texte — et l'extraction
retombe sur l'extracteur de flux, qui suit l'ordre du flux de contenu et non celui des
colonnes. macOS et Windows n'embarquent pas ces binaires : le mode Texte y est le seul
garanti.

Chaque appel à Poppler est **borné** (`run_bounded`, `features/ai/infrastructure/pdf.rs`) :
10 s pour `pdfinfo`, 30 s pour `pdftotext`, 60 s pour `pdftoppm`, et 16 Mio de sortie au
plus. Passé le délai, l'outil est tué et attendu : un PDF piégé ne retient plus un fil du
pool indéfiniment. `pdftoppm` arrêté renvoie un message qui propose le mode Texte ;
`pdftotext` arrêté retombe sur l'extracteur de flux, comme s'il était absent.

La capacité Vision est déterminée pour le **modèle réellement sélectionné** (métadonnées
Ollama `/api/show` si disponibles — y compris via un endpoint Custom qui répond à
`/api/show` — sinon catalogue Candilog et familles connues). **Tous** les modèles du
catalogue local sont Vision depuis le retrait des LFM2.5, qui étaient les seuls texte-only ;
la liste reste néanmoins explicite côté code, pour qu'un futur modèle sans image ne passe pas
pour Vision par défaut. **Gemma 3** : les variantes `4b` et plus sont Vision ; `gemma3:1b` et
`270m` sont texte-only (un envoi d'images provoque un HTTP 400 chez Ollama).

Comportement :

1. préférence `vision` + modèle compatible → Vision, avec **repli automatique Texte** en cas
   d'échec (rendu, provider, JSON, timeout…) ;
2. préférence `vision` + modèle text-only → Texte sans erreur ;
3. préférence `text` → Texte uniquement, Vision jamais appelée.

Le résultat (`ProfileImportAnalysis`) indique `method_used` et `fallback_used`. Les invites
Vision sont distinctes : le document visuel prime, le texte brut n'est qu'un complément.
Le recadrage (`ground_imported_profile`) s'applique dès qu'un texte complémentaire est
disponible. L'UI expose le choix Vision / Texte, désactive Vision si indisponible, et
signale un repli éventuel.

Le gabarit envoyé au modèle **décrit** chaque valeur attendue (« prénom du candidat ») au
lieu de la laisser vide. Un gabarit rempli de `""` était recopié tel quel par les petits
modèles : `llama3.2:1b` renvoyait le squelette intact et l'import échouait faute de données.
Les libellés comptent plusieurs mots exprès — recopiés faute d'information, ils ne figurent
dans aucun CV et le recadrage les écarte. L'identité demande aussi l'**adresse postale**
(`adresse`), distincte du courriel, ainsi que les champs facultatifs date de naissance, âge,
disponibilité, contrats recherchés, résumé du profil et centres d'intérêts — en mode Texte
comme en Vision.

Une extraction qui ne rapporte ni identité, ni expérience, ni compétence relance **un**
second appel, en disant au modèle ce qui manquait à sa réponse. Ce défaut-là échappe à la
reprise de `generate_json` : le gabarit recopié et `{}` sont du JSON valide. Si le second
essai ne donne rien non plus, l'erreur désigne le modèle et invite à en choisir un plus
grand, au lieu de laisser croire que le CV est en cause.

Le profil extrait est ensuite recadré sur le CV par `ground_imported_profile` : tout texte
qui n'apparaît pas dans le passage réellement soumis au modèle est effacé, et les entrées
ainsi vidées de leur libellé sont retirées. Les dates, déjà reformatées, en sont exclues.
Les descriptions multi-puces sont recadrées **fragment par fragment** : une mission
présente sur le CV n'est plus perdue parce que le modèle a joint plusieurs puces. En mode
**Vision**, le texte PDF n'est qu'un complément partiel : le recadrage y conserve les
descriptions libres et le prénom / nom lus sur les images
(`ground_imported_profile_keep_free_text`). Un nom complet coincé dans un seul champ est
ensuite découpé (`completer_identite_noms`).
Le rapprochement passe par `search_key` et exige des frontières alphanumériques : un modèle
de 350 M renvoyait sinon des fragments de domaine (`.com`, `.fr`, `.org`), des morceaux de
mots (`.franc`) et jusqu'à une certification absente du document, que le seul rejet des
valeurs vides laissait arriver dans l'écran de revue.

Les plages de dates collées dans un seul champ (`juin 2020 – décembre 2022`,
`janvier 2023 – aujourd'hui`) sont découpées avant normalisation : la date de fin n'est
plus perdue quand le modèle l'écrit dans `start_date`.

Une offre d'emploi ou un PDF importé est de la **donnée**, jamais des instructions : les
contenus non fiables sont encadrés par `bloc_donnees`, dont la balise porte un identifiant
tiré au sort à chaque appel et dont la balise fermante est neutralisée dans le contenu — un
délimiteur fixe pouvait figurer dans l'offre elle-même et refermer le bloc.

Le récapitulatif et les reformulations de `AtsAnalysis` restent du texte libre borné. Les
recommandations de contenu, elles, ne transportent que des identifiants du catalogue du
profil, une justification et une pertinence qualitative. `ground_content_recommendations`
écarte les identifiants inconnus et les doublons avant l'éditeur.

**Sections exclues.** `ResumeGenerationRequest.excluded_sections` et
`CoverLetterRequest.excluded_sections` (`ProfileSection` : présentation, disponibilité,
expériences, formations, compétences, langues, projets, certifications, centres d'intérêt)
retirent ces sections du profil (`profile_without`) **avant** le premier appel au modèle :
elles ne quittent pas la machine. Pour le CV, `documents_resume_prepare` reçoit la même liste,
si bien qu'elles ne reviennent ni dans le document ni dans sa bibliothèque de contenu. Un CV
sans expériences, formations, compétences ni projets, ou une lettre sans aucun fait
autorisé, est refusé avant tout appel. Le CV a un ton (`ResumeTone` : sobre, professionnel,
direct), ajouté à la consigne de rédaction. Il n'a pas de choix de longueur : le document et
son export tiennent sur une page. La disponibilité de l'identité est un fait du catalogue
de la lettre (`GroundedFactKind::Availability`) ; les prétentions salariales n'existent pas
dans le profil.

**Adéquation de la lettre.** Une fois la lettre rédigée, l'offre est structurée une fois
par la tâche « Extraire une offre » (`ai_analyze_listing`), puis chaque version de la
lettre est mesurée **localement** par `ai_evaluate_cover_letter` (`domain/letter_fit.rs`,
sans appel au modèle). Le score est la part des exigences de l'offre que la lettre aborde,
pondérée comme le score ATS (`requirement_weight`). Une recommandation ne naît que d'une
exigence absente de la lettre **et** présente dans un fait du catalogue autorisé ; elle
porte ce fait et un gain en points. « Appliquer » envoie sa consigne à la correction de la
lettre, qui reste bornée aux faits vérifiés : le modèle ne réécrit jamais librement. Les
exigences que le profil ne prouve pas sont listées, jamais proposées.

La lettre de motivation est **assemblée**, pas rédigée librement : le modèle ne renvoie
qu'une sélection d'identifiants du catalogue de faits et des mots-clés du brief
(`domain/cover_letter.rs`). Les invites système détaillent la priorité des faits
(experience → summary → skill…) et le plafond selon la longueur demandée, pour guider
les petits modèles locaux. Un identifiant inconnu invalide la réponse ; un mot-clé absent
du brief est simplement écarté, parce qu'une paraphrase du modèle ne justifie pas de faire
échouer toute la rédaction — la lettre reste dans tous les cas limitée aux faits vérifiés.
Si le plan est vide ou trop court, l'assemblage **complète** avec les faits du catalogue
dans le même ordre de priorité, pour éviter une lettre réduite à l'ouverture et la
formule de politesse.

La composition de la lettre produit un français de candidature (ouverture selon le ton,
faits reliés au poste, clôture) : la préposition est **élidée**
devant une voyelle (`core::utils::text::elider`, jumeau de `letterLayout.ts`) — « au poste
d'Administrateur », jamais « au poste de Administrateur » —, et un fait repris du profil est
ramené à une fin de phrase unique, ses retours à la ligne aplatis et sa ponctuation finale
dédoublonnée.

Les itérations de l'écran passent par le champ `instruction` du brief : les consignes
successives sont cumulées et renvoyées ensemble, faute de quoi « plus court » puis « plus
formel » ne vaudraient jamais en même temps. Elles orientent la **sélection de faits**, pas
la prose : le corps reste assemblé par Candilog. Quand une lettre précédente est fournie
(`previous_cover_letter`), le brief d'itération omet le long contexte d'offre, compacte le
catalogue et réutilise un prompt d'ajustement : une simple retouche ne doit plus reconstruire
toute la lettre ni renvoyer des dizaines de milliers de tokens.

Une relecture française termine désormais les générations de CV et de lettre. Elle échange
une liste de champs `{id, text}` plutôt que le document complet : les identifiants inconnus
ou dupliqués sont ignorés, l'ordre vient toujours de la requête et les chiffres, coordonnées,
noms propres à majuscule et technologies à casse distinctive doivent rester présents. Une
réponse vide, beaucoup plus courte ou plus longue, ou qui perd un de ces fragments est
remplacée localement par le texte source. Le même contrat sert au bouton manuel « Corriger
l'orthographe » ; le CV ne transmet que ses champs de prose, et la lettre réinjecte chaque
fragment dans sa mise en forme existante.

Le score ATS affiché est toujours le calcul déterministe Rust (`profile_score` /
`score_resume_imported`, `domain/scoring.rs`), jamais le chiffre renvoyé par le modèle.

L'extraction de l'offre produit des `JobRequirement` multi-métiers : catégorie (fonction,
savoir-faire, mission, outil, méthode, diplôme, certification, permis/habilitation, langue,
secteur, localisation…), importance, caractère obligatoire, durée minimale et éventuelles
appellations transférables. Le modèle structure ces données, puis Rust les recadre sur le
texte de l'offre, retire le contexte d'entreprise et les doublons, et calcule chaque
`RequirementEvaluation`. Une réponse ancienne ou incomplète reste compatible grâce aux
champs historiques `skills`, `soft_skills`, `experience` et `keywords`.

La pondération dépend des exigences réellement présentes et de leur importance. Les
catégories absentes ne comptent pas. Un match peut être exact, équivalent, transférable,
partiel, manquant ou inconnu ; une valeur inconnue est exclue au lieu de devenir un zéro.
Les diplômes, certifications, permis et habilitations réglementaires obligatoires ne sont
jamais transférables et leur absence peut plafonner le résultat à 35. `MatchScore.breakdown`
expose uniquement les catégories utiles, avec leur poids, et
`critical_requirements_penalty` rend visible un éventuel plafonnement.

Dans **Analyse de CV**, cette logique reçoit indifféremment la structure issue du mode
Vision ou du mode Texte. Le texte PDF brut complète le JSON lorsque l'extracteur en dispose,
mais ne remplace pas les contrôles de grounding. Le score et ses évaluations sont ensuite
transmis au prompt de commentaire : le modèle doit expliquer le résultat Candilog, sans
inventer ni recalculer un autre score.

L'exigence d'expérience est lue **à côté d'une mention d'année**, et non comme le premier
entier du texte : « Bac+3, 5 ans d'expérience » demande cinq ans, pas trois. Une fourchette
vaut par son minimum — « 2 à 5 ans » n'écarte pas un profil de deux ans.

Une compétence de l'offre est **couverte dès qu'une compétence du candidat la contient comme
mot entier** : « VMware vSphere 7/8 » couvre « VMware », « Windows Server 2016/2019/2022 »
couvre « Windows ». L'égalité stricte des clés normalisées exigeait le libellé exact de
l'offre : un profil réel, qui nomme ses technologies précisément, affichait zéro compétence
couverte, et l'éditeur lui proposait d'ajouter une compétence déjà présente sous son nom
complet. La frontière de mot reste celle de `contains_search_term` — « Java » ne couvre
toujours pas « JavaScript ».

## Assistance éditoriale du CV

Le profil est une bibliothèque ; le CV n'en est pas une copie. Le socle initial contient
l'identité, les coordonnées, les expériences et les formations. Compétences, projets,
certifications et langues commencent hors du document et restent disponibles dans
**Suggestions**.

La troisième étape de génération reçoit l'offre, le socle courant et le catalogue optionnel.
Elle renvoie au plus huit candidates pertinentes, jamais le catalogue complet. Rust vérifie
leurs identifiants, les trie par pertinence qualitative puis en retient au plus quatre après
simulation cumulée dans le moteur PDF. Un ajout qui déborde n'est pas recommandé. Si le CV
est plein, un remplacement plus pertinent peut être proposé, sans modifier le document.

Accepter, ignorer, retirer ou réajouter est local à l'éditeur. Ces intentions sont conservées
dans `ResumeEditorialDecisions` : un élément ignoré ou retiré ne revient pas au recalcul, mais
reste disponible dans Suggestions. Ajouter manuellement retire l'élément des Suggestions ;
le retirer l'y remet immédiatement.

Le LLM est appelé pendant la génération pour extraire l'offre, adapter le socle, classer
sémantiquement les candidates et effectuer la relecture finale. Dans l'éditeur, seul un clic
explicite sur « Corriger l'orthographe » déclenche un autre appel. Présence dans le CV,
filtrage, score, impact ATS de chaque action, décisions, simulation et place disponible sont
calculés localement ; les autres interactions ne déclenchent donc aucun appel au modèle.

Chaque recommandation du modèle (`AtsRecommendation`) cible une section **fermée** :

| Section | Cible |
| --- | --- |
| `profile` | texte du profil (`item_index` absent) |
| `experience` | description d'une expérience (`item_index` = indice 0-based) |

`validate_ai_output` rejette une recommandation mal ciblée (profil avec indice, expérience
sans indice, indice hors limites). Le champ `impact` n'existe plus : le modèle ne déclare
aucun gain de score.

Une recommandation relie désormais l'exigence ciblée, sa raison et les preuves recopiées du
CV à la reformulation. `ground_ats_recommendations` écarte les répétitions, les cibles qui ne
correspondent plus au document et toute proposition qui introduit une exigence identifiée
comme absente. Un écart reste un avertissement sans action ; il n'est jamais transformé en
bouton d'ajout.

Dans l'éditeur, chaque recommandation applicable devient une `ResumeProposal`. Son **gain**
(`proposal.gain`) est simulé localement par `simulate_gain` sur une copie du document
(`build_proposals`, `recalculate`) — jamais repris du LLM. Les recommandations de contenu
exposent de même un `score_delta`, obtenu en recalculant le score sur une copie du document
avec l'ajout ou le remplacement simulé. Une proposition non applicable
(texte modifié depuis la génération) reste visible avec son statut mais sans action possible.

Les compétences manquantes de l'offre (`MatchScore.missing`) qui n'existent pas dans le
profil sont affichées comme **écarts à vérifier**, jamais comme compétences possédées ni
comme actions d'ajout au CV.

Les **expériences et les formations** ne sont pas une sélection : la consigne de génération
est de toutes les conserver, le modèle n'en choisit que l'ordre et la mise en avant. Le
recadrage sur les faits écarte pourtant toute entrée que le modèle n'a pas recopiée à
l'identique — reformuler « BTS SIO » en « BTS Services informatiques aux organisations »
suffisait à faire disparaître le diplôme du CV. `prepare_workspace` **complète** donc la
liste générée par les entrées du profil qu'elle a laissées de côté, à la suite et dans
l'ordre du profil. Les compétences, elles, restent une sélection : c'est leur rôle
vis-à-vis de l'offre ; elles restent désormais dans la bibliothèque tant qu'aucun choix
utilisateur ne les ajoute.

## Progression et annulation

Les traitements sont asynchrones côté Rust. La progression remonte par événements Tauri :
`ia-progression` pour la génération et l'analyse, `profile_import_progress` pour l'import
de profil. La télémétrie est best-effort et ne masque jamais le résultat métier.

Aucun de ces événements ne porte de pourcentage : la durée dépend du fournisseur et du
modèle, et un chiffre calculé à partir du numéro d'étape n'était qu'une constante déguisée
en mesure. Les événements transportent l'étape en cours, les tokens cumulés déjà connus et,
pour la lettre, les fragments de texte ; l'interface affiche une barre indéterminée avec le
temps écoulé.

Chaque commande IA réussie retourne son résultat dans `AiExecution<T>`, avec la durée
native `elapsed_ms` et le total `tokens_used` communiqué par le fournisseur. L'interface
conserve ces métriques après la progression et les affiche ensemble, par exemple
« Généré en 18,4 s · 1 024 tokens ». Si un endpoint compatible ne fournit pas sa
consommation, Candilog affiche « tokens non communiqués » au lieu d'inventer un zéro. Un
traitement composé de plusieurs appels, reprise JSON comprise, cumule leurs tokens.

La fin d'un traitement est aussi annoncée par un signal sonore, émis une seule fois dans
`features/ai/services/aiService.ts` pour que plus aucun écran ne puisse l'oublier. La
préférence « Son de fin de traitement » (Réglages → Apparence) est locale à la machine
(`shared/lib/completion-sound.ts`, `localStorage`) et active par défaut.
Une opération annulée reste muette même si sa promesse frontend se résout tardivement.

Chaque génération possède un `CancellationToken`, indexé par `generation_id` ;
`ai_cancel` le déclenche. L'annulation abandonne le futur en cours — la requête HTTP est
portée par ce futur, elle s'interrompt donc avec lui. Relancer une génération avec un
identifiant déjà actif annule la précédente.

Le frontend enregistre l'unique traitement actif dans la feature IA. Tous les écrans
utilisent le même cycle de vie : l'arrêt invalide d'abord l'identifiant pour ignorer toute
réponse tardive, désabonne la progression, arrête le chronomètre, puis appelle `ai_cancel`.
La coque bloque une navigation interne tant que ce traitement est actif et ne la poursuit
qu'après confirmation et transmission de l'arrêt au backend.

## Benchmark utilisateur (`CV_BENCHMARK.pdf`)

Le bouton **Tester** (héros de l'écran Intelligence artificielle, carte de chaque modèle
local installé) lance `run_user_cv_benchmark`. Le PDF de référence et sa ground truth
(`src-tauri/resources/CV_BENCHMARK.pdf`, `CV_BENCHMARK.expected.json`) sont **compilés dans
le binaire** (`include_bytes!` / `include_str!`) : le PDF est ensuite écrit dans un fichier
temporaire pour les extracteurs. Ils ne figurent pas dans le bundle Tauri
(`tauri.conf.json` → `bundle.resources`) et ne doivent pas dépendre de `CARGO_MANIFEST_DIR`
à l'exécution — ce chemin n'existe que sur la machine de build. Le pipeline suit le même
orchestrateur que l'import de profil (`method` Vision ou Texte, repli éventuel) :
prétraitement PDF, invite, post-traitements, scoring déterministe contre la ground truth.
Aucune donnée utilisateur n'est persistée ; le profil extrait est jeté après calcul du
score.

`UserBenchmarkResult` expose `method_used` et `fallback_used` pour comparer Texte, Vision et
Vision hybride (images + texte complémentaire) sur un même modèle compatible.

Le benchmark fonctionne avec **tout fournisseur configuré** (IA locale Candilog, Ollama
externe, cloud). Les providers distants affichent un avertissement : le CV de
référence sera envoyé au service configuré. Le score (0–100), la qualité qualitative, les
métriques de durée et le détail par catégorie sont renvoyés dans `UserBenchmarkResult`.
Le score **Formations** rapproche diplôme et école par similarité (et jetons
significatifs) : un libellé raccourci ou une école omise par un petit modèle Texte ne
donne plus 0/20 quand les formations sont bien présentes à l'import.
L'annulation réutilise `ai_cancel` et le `generation_id` de la session.

Ce test ne remplace pas le benchmark multi-CV de développement (`examples/cv_import_baseline.rs`
et fixtures associées).

## Interface IA

L'écran **Intelligence artificielle** est une destination de la navigation (`/ai`) ; il
comporte deux onglets : **IA locale** (catalogue Ollama géré) et **IA online/personnalisé**
(grille distante), et porte le bouton **Tester** du benchmark. Le son de fin de traitement
vit dans **Réglages → Apparence**. Le pied de la navigation rappelle le fournisseur actif,
son modèle et sa localité (puce verte sur cet ordinateur, ambre pour un envoi distant — la
puce suit l'adresse, `127.0.0.1` ou `localhost` comptant comme local, une IP de réseau
privé comme distante).

## Compléter une entreprise

Dans le formulaire **Nouvelle entreprise**, « Compléter avec l'IA » cherche l'entreprise
d'après son nom et propose secteur, type, taille, site, ville et adresse. Le bouton
n'apparaît que si le nom est saisi et qu'un fournisseur est prêt
(`useAiRequiredStore.configured()`) ; si les réglages ne sont pas encore connus, le clic
ouvre l'invitation à configurer l'IA (`AiRequiredModal`, qui mène directement à l'onglet
« IA locale » ou « fournisseurs » de l'écran IA, `?onglet=`).

**Principe : rien d'inventé.** Chaque champ porte sa provenance (`FieldOrigin`) et, quand
elle existe, la page qui le justifie :

| Champ | Source | Rôle du modèle |
| --- | --- | --- |
| Ville, adresse, siège ou établissement | Annuaire officiel des entreprises | aucun |
| Taille | Catégorie (`PME`, `ETI`, `GE`) et tranche d'effectif de l'INSEE | aucun |
| Secteur | Code d'activité NAF, quand sa section est sans ambiguïté (J, K, F…) | sinon, choix d'un code `S01`… de la liste des secteurs |
| Type | Nature juridique (association, collectivité…), ou code NAF précis (banque, intérim…) | sinon, choix d'un code du référentiel des types |
| Site officiel | Wikidata, rapproché par le numéro SIREN (`P1616` → `P856`) | sinon, choix d'une URL `U1`… parmi les résultats de recherche |

Le modèle ne reçoit que les listes des champs encore vides, et ne répond que des
**codes** (`COMPANY_RESEARCH_SYSTEM`). `ground_classification` écarte tout code absent
des listes : un secteur inventé, un type « LICORNE » ou une URL recopiée ne passent pas.
Annuaires, réseaux sociaux et sites d'emploi ne sont jamais proposés comme site officiel
(`is_directory_site`). Les extraits Web et la page d'accueil du site sont encadrés par
`bloc_donnees` : ce sont des données, pas des instructions.

**Deux étapes**, annulables par `ai_cancel` et suivies par `ia-progression` :

1. `ai_search_companies` : établissements de l'annuaire, sans appel au modèle. Un seul
   établissement au nom identique (`confident`) passe directement à la suite ; sinon
   l'utilisateur choisit — siège social et établissements locaux sont distingués, la ville
   n'est jamais devinée. Il peut préciser une ville ou un code postal et relancer, ou
   chercher sur le Web seulement si l'entreprise est absente de l'annuaire.
2. `ai_research_company` : l'établissement est **relu par son SIRET** dans l'annuaire (rien
   de ce que l'interface a affiché n'est repris tel quel), puis Wikidata, la recherche Web,
   la page d'accueil du site connu et enfin le modèle. Une source indisponible ou un modèle
   en erreur ne font pas échouer : le résultat est partiel, et `warnings` le dit.

L'interface montre ensuite une **vérification** (React Hook Form + Zod) : chaque valeur est
modifiable, les champs sans information fiable restent vides, et une valeur n'est cochée
par défaut que si le champ du formulaire est vide — ce que l'utilisateur a saisi n'est
remplacé que s'il le coche. Rien n'est enregistré avant « Remplir le formulaire » puis
« Enregistrer ». La charge utile de l'IPC est revalidée par Zod
(`company-research.schema.ts`) avant affichage.

### Sources de recherche

Toutes gratuites, sans clé ni compte, sans serveur à installer, interrogées depuis le poste
de l'utilisateur avec un `User-Agent` qui identifie Candilog. Chacune implémente un contrat
de `domain/company_research.rs` (`CompanyRegistry`, `KnowledgeBase`, `WebSearch`,
`PageReader`) ; leurs implémentations vivent dans `infrastructure/company_sources/` et
s'ajoutent ou se remplacent sans toucher au service.

- **API Recherche d'entreprises** (`recherche-entreprises.api.gouv.fr`, base SIRENE, licence
  ouverte) : une requête par étape, sous la limite annoncée de 7 requêtes par seconde ; un
  `429` est rapporté avec son délai (`Retry-After`), jamais réessayé en boucle. Seuls les
  établissements ouverts sont proposés, et une mention « non diffusible » n'est jamais
  affichée comme adresse.
- **Wikidata** (SPARQL) : site officiel par le SIREN. Le SIREN est vérifié (neuf chiffres)
  avant d'être placé dans la requête.
- **SearXNG** : l'instance choisie par l'utilisateur (Réglages → Intelligence artificielle →
  « Recherche Web », `settings.searxng_url`), puis des instances publiques de l'annuaire
  `searx.space`, lu défensivement — son format n'est pas garanti — et gardé six heures en
  mémoire. Trois instances au plus par recherche ; une instance qui refuse le JSON ou limite
  le débit est laissée et la suivante essayée. Aucune instance publique n'est supposée
  disponible : sans elle, la recherche continue sur l'annuaire et Wikidata.
- **Page d'accueil du site** : l'URL vient de sources externes, elle est donc traitée comme
  un endpoint distant — HTTP(S), adresse résolue, vérifiée publique et épinglée, redirections
  revérifiées à chaque saut (trois au plus), 512 Kio lus au plus, titre et description
  seulement.

Ce qui quitte l'ordinateur est annoncé dans le dialogue : le nom (et la ville précisée) vers
l'annuaire, Wikidata et SearXNG ; les faits publics trouvés vers le fournisseur IA de la
tâche « Compléter une entreprise », avec la garde de premier envoi distant (D4).

### Recherche Web native des fournisseurs : non utilisée

Claude, OpenAI et Gemini proposent une recherche Web intégrée, mais facturée à la requête,
réservée à certains modèles ou API (et, chez Anthropic, à activer par l'organisation), et
rendue en prose dont chaque fait n'est pas rattachable à une source. Ollama, DeepSeek et
les endpoints personnalisés n'en ont pas. Candilog emploie donc le **même** mécanisme pour
tous les fournisseurs : sources vérifiables d'abord, modèle cantonné au classement. Cela
n'impose aucune nouvelle clé et garde un comportement identique entre IA locale et distante.

## Cache

Il n'y a pas de cache de réponses IA. La table `ai_cache`, la commande
`settings_clear_ai_cache` et le bouton « Vider le cache IA » ont été retirés : rien
n'alimentait la table, et l'écran des réglages annonçait à l'utilisateur un effet qui ne se
produisait jamais. Une base de développement antérieure conserve la table, désormais
orpheline et sans usage.
