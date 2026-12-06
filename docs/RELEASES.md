# Releases natives

## Revue des dépendances natives

La politique `cargo-deny` n'ignore que les avis « non maintenu » sans correctif sûr du
runtime Tauri Linux stable : `proc-macro-error` via les liaisons GTK3, et les crates
`rust-unic` tirées par `urlpattern` dans `tauri-utils`. Depuis la revue du 22 octobre 2026,
elle inclut aussi `zbus_names`, `zvariant` et `zvariant_derive`, fusionnés dans zbus 6 mais
encore requis par zbus 5 dans la version actuelle de keyring et de Tauri. Depuis la revue
du 6 décembre 2026, elle inclut enfin `chrono`, déclaré non maintenu sans faille connue.
Ces exceptions sont réexaminées le 31 mai 2027 ou dès qu'une version stable de ces
dépendances retire ces chaînes.

**Revue du 4 octobre 2026.** Elle a servi à quelque chose, et c'est l'argument pour la
refaire. Deux constats :

- les dix avis des liaisons GTK3 elles-mêmes (`RUSTSEC-2024-0411` à `-0420` : `gtk`,
  `gdk`, `atk`, `gtk-sys`…) ont été **retirés** de la base RustSec le 14 août 2026. Les
  crates sont toujours dans l'arbre, mais plus les avis : `cargo deny` les signalait en
  `advisory-not-detected`, et les garder faisait exactement croire à un contrôle qui
  n'avait plus lieu. Ils sont retirés de `deny.toml` ;
- `rustls` 0.23.43 portait `RUSTSEC-2026-0285` (gravité 5,3), une acceptation de messages
  de handshake TLS 1.3 au mauvais niveau de chiffrement. C'est la pile TLS de **tous** les
  appels sortants — fournisseurs IA et vérification de mise à jour. Un correctif existait
  (0.23.45) : l'avis était donc bloquant par construction, et `cargo deny check` échouait,
  ce qui interdisait toute publication puisque le job `quality` l'exécute.

L'avis `RUSTSEC-2024-0429` (`glib`, *unsound*) reste signalé en avertissement, sans mise à
jour disponible sur la lignée GTK3 ; il n'est pas bloquant et n'a pas à rejoindre la liste.

**Revue du 22 octobre 2026.** La nouvelle base RustSec a signalé quatre avis corrigibles
sur `rustls` 0.23.45 (`RUSTSEC-2026-0346` à `-0349`), un sur `rustls-webpki` 0.103.15
(`RUSTSEC-2026-0382`) et un sur `webpki-roots` 1.0.9 (`RUSTSEC-2026-0381`). Le verrouillage
a été mis à jour vers 0.23.46, 0.103.16 et 1.0.10 respectivement. Trois avis
« non maintenue » (`RUSTSEC-2026-0370` à `-0372`) concernent les anciens crates extraits
de zbus ; RustSec indique qu'aucune mise à jour sûre n'est disponible. Ils restent
nécessaires via zbus 5 dans keyring/Tauri et sont ignorés individuellement jusqu'à leur
migration vers zbus 6.

**Revue du 3 novembre 2026.** `RUSTSEC-2026-0386` (`tokio` 1.53.1, *unsound* :
constructeurs `AsyncFd::new` contraires à l'I/O safety) avait une version corrigée : le
verrouillage passe à `tokio` 1.54.1, ce qui rend `cargo deny check` à nouveau vert. Au
passage, deux crates **yankées** (`async-executor` 1.14.0, `clipboard-win` 5.4.1) passent
en 1.14.1 et 5.4.3, et `quinn-proto` en 0.11.19 (`RUSTSEC-2026-0338`, `-0340`, `-0343`,
remontés par `cargo audit`) : cette crate n'est pas dans le graphe compilé — `cargo tree
-i quinn-proto` n'affiche rien —, mais un verrou propre évite qu'un audit la signale à
chaque lecture. `fs2` et `encoding_rs`, déclarés sans être utilisés par la crate (le vendor
`pdf-extract` déclare lui-même `encoding_rs`), sont retirés.

**Revue du 6 décembre 2026.** `RUSTSEC-2026-0459` vise le SQLite embarqué par
`libsqlite3-sys` jusqu'à la 0.39 : `rusqlite` passe de 0.32 à 0.43 (`libsqlite3-sys` 0.40,
MSRV 1.89, compatible avec la toolchain 1.91 de la CI) et `r2d2_sqlite` de 0.25 à 0.38. La
0.43 ne convertit plus `u64`/`usize` sans la fonctionnalité `fallible_uint`, activée pour
garder le comportement antérieur (valeur hors bornes = erreur, jamais troncature). Le
verrouillage passe aussi à `url` 2.5.9 (`RUSTSEC-2026-0592`), `rustix` 1.1.6
(`RUSTSEC-2026-0486`), `quinn-udp` 0.5.16 (`RUSTSEC-2026-0538`) et `cookie` 0.18.3
(`RUSTSEC-2026-0594`), et `pin-project-lite` quitte la 0.2.17, **yankée**, pour la 0.2.19.
`chrono` (`RUSTSEC-2026-0543`, non maintenu) rejoint la liste : il
est utilisé directement et par l'export ts-rs des dates, et sa migration vers `jiff` ou
`time` touche les DTO et les types générés. Côté JavaScript, `react-router-dom` passe en
7.18.7, les outils de développement `cross-spawn` et `minimatch` (via `typescript-eslint`)
sont remontés, et la copie transitive de `vite` 8.2.2 est dédupliquée sur la 8.3.5 déjà
utilisée ; le site passe à Next.js 16.5.0 (`sharp` 0.35.6). Reste `tar` 7.x,
tiré par le `node-gyp` que Yarn associe à `fsevents` (macOS uniquement) : `node-gyp` n'existe
pas en version compatible avec `tar` 8, qui n'offre plus d'extraction en flux. Ce paquet
n'est pas installé sous Linux et ne sert qu'à recompiler `fsevents`, à partir des en-têtes
Node vérifiés par empreinte. Dependabot (`.github/dependabot.yml`) signale désormais chaque
semaine les montées de Cargo, Yarn, npm (`website/`) et des actions GitHub.

La même revue réexamine le **runtime Ollama** de l'IA locale, épinglé par version et par
empreinte SHA-256 dans `features/ai/infrastructure/managed_ollama/manifest.rs` : `cargo deny`
ne le voit pas, et ses correctifs de sécurité n'arrivent chez l'utilisateur que si la version
épinglée monte. La montée se vérifie en installant un modèle sur chaque plateforme.

À l'échéance, un `cargo deny check` vert ne prouve rien : il le restera tant que la liste
n'aura pas changé. La revue consiste à rejouer le contrôle **sans** la liste d'exceptions,
comparer ce que l'arbre remonte réellement à ce que `deny.toml` déclare, retirer les avis
disparus et traiter ceux qui ont gagné une version corrigée. La commande est en tête de
`deny.toml`. La liste des licences autorisées obéit à la même règle : `cargo deny` signale
par `license-not-encountered` toute entrée que l'arbre ne contient plus, et une entrée
périmée fait croire à un contrôle qui n'a pas lieu.

Les polices embarquées (IBM Plex sous OFL 1.1, Material Symbols sous Apache-2.0) sont des
**assets**, jamais vus par `cargo-deny` : leur attribution vit dans
[`THIRD_PARTY_NOTICES.md`](../THIRD_PARTY_NOTICES.md), comme celle du vendor
`pdf-extract`.

La chaîne PDF, elle, a été corrigée : le vendor `pdf-extract` compile avec `lopdf 0.44`, ce
qui retire `ttf-parser` non maintenu. Une dépendance yanked ou un avis disposant d'une mise à
jour sûre reste bloquant et ne doit pas rejoindre la liste d'exceptions.

## Où sont publiés les binaires

Les releases sont publiées **sur ce dépôt**
([`alexandrebouttierdev/candilog`](https://github.com/alexandrebouttierdev/candilog)),
via le workflow [`.github/workflows/release.yml`](../.github/workflows/release.yml).

Un push sur `master` (jamais sur `dev`) déclenche le build multi-plateforme et crée une
GitHub Release **publique** lorsque le tag `v<version>` n'existe pas encore. Un
`workflow_dispatch` permet aussi un lancement manuel.

Le job `quality` appelle le workflow réutilisable `.github/workflows/quality.yml` — celui
qui contrôle aussi chaque push sur `dev` et chaque pull request. Il exécute d'abord lint,
tests et build frontend, puis formatage, Clippy,
tests Rust, `cargo-deny` et le scénario de bout en bout des documents en mode **synthétique**
(`CANDILOG_E2E=1 CANDILOG_E2E_SYNTHETIC=1`, sans appel au fournisseur IA ni cache : le rejeu
lirait `test-output/`, que le dépôt ne versionne pas). Les jobs de build dépendent explicitement de ce contrôle et ne
peuvent donc produire aucun paquet s'il échoue. Toutes les actions tierces sont référencées
par leur SHA complet ; les droits d'écriture sur le dépôt et l'OIDC sont réservés au seul
job `publish`.

## Plateformes et assets

| Plateforme | Runner CI | Paquets |
|---|---|---|
| macOS (Apple Silicon + Intel) | `macos-latest` (binaire universel) | `.dmg` |
| Windows | `windows-latest` | `.exe` (NSIS) |
| Ubuntu / Debian | `ubuntu-22.04` | `.deb` |
| Fedora / RHEL | même job Ubuntu (bundler Tauri) | `.rpm` |
| Arch Linux | job `arch`, conteneur `archlinux:base-devel` | `.pkg.tar.zst` |

`bundle.targets` (`src-tauri/tauri.conf.json`) énumère exactement ces cibles — `deb`, `rpm`,
`nsis`, `app`, `dmg` — et non `"all"`. Aucun **AppImage** n'est produit : le workflow ne le
publie pas, et `tauri build` sortait en erreur si `linuxdeploy` échouait, ce qui faisait
échouer le job `build` et sauter la publication entière. Une cible non publiée n'a pas à
pouvoir annuler une release.

Tauri ne produit pas de paquet pacman. Le job `arch` reconditionne donc le `.deb` du job
Linux avec [`packaging/arch/PKGBUILD`](../packaging/arch/PKGBUILD) (`makepkg --nodeps`,
sous un utilisateur dédié : `makepkg` refuse de tourner en root). Rien n'est recompilé,
le binaire est celui du `.deb`. Le job vérifie que le paquet porte `LICENSE` et les
licences redistribuées, et ajoute `/usr/share/licenses/candilog/LICENSE`, l'emplacement
attendu par pacman. `publish` attend ce job : une release n'est jamais publiée sans le
paquet Arch.

Chaque paquet embarque `LICENSE`, `NOTICE`, `THIRD_PARTY_NOTICES.md` et, sous
`licenses/`, le texte intégral des licences des composants redistribués : OFL 1.1 des
polices IBM Plex et Apache-2.0 de Material Symbols (`bundle.resources`).
La PolyForm impose de transmettre ses termes et sa mention à qui reçoit une copie du
logiciel ; l'OFL et l'Apache-2.0 exigent en plus que **leur** texte accompagne l'œuvre
redistribuée. Un renvoi vers un chemin du dépôt ne suffit pas : la personne qui installe un
paquet n'a pas le dépôt. La vérification est à l'étape 4 de la procédure de release.

Chaque asset est publié sous deux noms :

- le nom stable `-latest` (`candilog-ubuntu-latest.deb`) : URL immuable pour le site
  (`releases/latest/download/...`) ;
- le nom versionné (`candilog-ubuntu-0.0.1.deb`) : référence immuable pour la mise à jour
  in-app.

Deux assets supplémentaires accompagnent les paquets : `SHA256SUMS`, l'empreinte de tous
les fichiers de la release, et `SHA256SUMS.sig`, sa signature Ed25519 par la clé de
publication (voir « Signature des empreintes »). Ils sont **obligatoires** : l'application
refuse d'ouvrir un installateur si la signature est absente ou invalide, ou si son empreinte
n'y figure pas ou ne correspond pas.

Si le tag `v<version>` existe déjà, la publication est sautée : pousser sans monter la
version ne crée pas de doublon.

## Côté application

Candilog interroge l'API GitHub (`releases/latest` de `candilog`) pour comparer la version
distante à la version locale, choisit l'asset adapté au système (`.deb` ou `.rpm` selon
la famille Linux, `.exe` Windows, `.dmg` macOS), le télécharge dans le dossier
Téléchargements puis le lance avec le programme d'installation par défaut du système.

Sur Arch Linux (et toute distribution hors familles Debian et Red Hat), l'application ne
retient aucun installateur et ouvre la page de la release : un paquet pacman ne s'ouvre
pas d'un double-clic, il s'installe par `sudo pacman -U`.

Le frontend ne désigne ni l'URL ni le nom du fichier : `settings_download_update` ne prend
aucun argument et re-résout l'asset côté Rust. La signature de `SHA256SUMS` est vérifiée
avec la clé publique compilée dans le binaire, le paquet est retenu en mémoire (plafonné à
256 Mio), son empreinte SHA-256 est comparée à celle publiée dans `SHA256SUMS`, et il n'est
écrit sur disque qu'ensuite — sous un nom libre, jamais en écrasant un homonyme déjà présent
dans le dossier Téléchargements.

Les redirections ne sont suivies qu'en HTTPS, vers `github.com` et les hôtes qui servent ses
assets (`objects`, `release-assets` et `github-releases.githubusercontent.com`), trois au
plus. Une version compilée sans `CANDILOG_UPDATE_PUBLIC_KEY` (build local) ne télécharge
aucun installateur : elle renvoie vers la page des versions.

La mise à jour est **assistée, pas automatique** : le téléchargement, l'installation et le
redémarrage restent entre les mains de l'utilisateur. Aucune mise à jour silencieuse n'est
exécutée.

La **disponibilité**, elle, est vérifiée seule à chaque démarrage. La coque appelle
`settings_check_update_on_startup` ; `SettingsService::check_update_on_startup` interroge
l'API GitHub à chaque lancement et ne persiste aucun délai. Une version trouvée ouvre un
dialogue — « Candilog 1.4.0 est disponible » — avec l'action « Voir les mises à jour » ;
l'installation reste un choix explicite de l'utilisateur. Une vérification de démarrage qui
échoue ne remonte rien ; l'écran Mises à jour reste le seul endroit où l'on vérifie sur
demande et où l'erreur s'affiche.

Le contrat de nommage entre le workflow et `updater.rs` est verrouillé par un test
(`les_assets_du_workflow_sont_ceux_que_l_application_attend`) : renommer un asset ici casse
la suite de tests, et non la mise à jour du premier utilisateur.

## Synchronisation cloud

L'étape « Construire Candilog » transmet à la compilation `CANDILOG_GOOGLE_CLIENT_ID` et
`CANDILOG_MICROSOFT_CLIENT_ID` (variables du dépôt, `vars.*`) et
`CANDILOG_GOOGLE_CLIENT_SECRET` (secret du dépôt). Absentes, la version publiée ne propose
que le mode local et le dossier personnalisé. Création des applications OAuth :
`docs/SYNC.md`, « Configurer les applications OAuth ».

## Chaîne de confiance

Quatre garanties distinctes, la signature de code étant en place sur macOS seulement :

| Garantie | État | Ce qu'elle établit |
| --- | --- | --- |
| `SHA256SUMS` | **en place** | Le fichier téléchargé est intact. L'application le vérifie avant d'ouvrir un installateur ; l'utilisateur peut le refaire à la main. |
| `SHA256SUMS.sig` | **en place** | Les empreintes ont été signées par la clé de publication, qui ne vit que dans les secrets du dépôt. L'application refuse un installateur dont les empreintes ne portent pas cette signature. |
| Attestation de provenance Sigstore | **en place** | Le binaire a été construit par ce dépôt, depuis ce commit, par `release.yml`. Vérifiable par `gh attestation verify <fichier> --repo alexandrebouttierdev/candilog`. |
| Signature de code macOS | **en place** | Signé *Developer ID Application* et notarié par Apple : Gatekeeper ouvre le binaire sans intervention. |
| Signature de code Windows | **prête, certificat absent** | Seule reconnue par SmartScreen. Le workflow signe et vérifie dès que `WINDOWS_SIGN_COMMAND` est renseignée (voir ci-dessous). |

L'attestation est produite par `actions/attest-build-provenance` dans le job `publish`, qui
exige les permissions `id-token: write` et `attestations: write`. Elle est **gratuite** et
ne demande aucun secret : le jeton OIDC du workflow suffit. Elle ne fait pas disparaître les
avertissements des systèmes d'exploitation — rien de gratuit ne le fait.

### Signature des empreintes

`SHA256SUMS` est publié par la même release que les installateurs : seul, il ne protège
que le transfert. Quiconque obtiendrait un jeton `contents: write` ou la session GitHub du
mainteneur pourrait remplacer l'installateur **et** son empreinte. La clé publique Ed25519
compilée dans l'application (`CANDILOG_UPDATE_PUBLIC_KEY`, lue par `option_env!` dans
`src-tauri/src/core/updater.rs`) ferme cette voie : sans la clé privée, aucune empreinte
substituée n'est acceptée.

| Nom | Type | Contenu |
| --- | --- | --- |
| `CANDILOG_UPDATE_PUBLIC_KEY` | variable (`vars.*`) | Clé publique brute (32 octets) en base64 |
| `CANDILOG_UPDATE_SIGNING_KEY` | secret | Clé privée Ed25519 au format PEM (PKCS#8) |

Création, une seule fois, sur une machine de confiance :

```bash
openssl genpkey -algorithm ed25519 -out candilog-update.pem
openssl pkey -in candilog-update.pem -pubout -outform DER | tail -c 32 | base64
```

La seconde commande affiche la valeur de `CANDILOG_UPDATE_PUBLIC_KEY` ; le contenu de
`candilog-update.pem` va dans le secret `CANDILOG_UPDATE_SIGNING_KEY`. Conserver une copie
de la clé privée hors ligne (gestionnaire de mots de passe, support chiffré), puis
supprimer le fichier.

Le workflow refuse de construire sans la variable et de publier sans le secret : une
version construite sans clé publique refuserait toutes ses mises à jour. Le job `publish`
vérifie que la clé privée correspond à la variable, signe (`openssl pkeyutl -sign
-rawin`), puis contrôle la signature avant de créer la release. Le format est verrouillé
par deux tests de `updater.rs` (`une_signature_produite_par_openssl_est_acceptee`,
`le_workflow_signe_les_empreintes_sous_le_nom_attendu`).

**Changer de clé** revient à couper la mise à jour in-app des versions déjà installées :
elles ne connaissent que l'ancienne clé publique. Ne la changer qu'en cas de compromission,
et l'annoncer dans les notes de release : les utilisateurs devront télécharger la nouvelle
version depuis la page des versions ou le site.

### Signature de code

**macOS** — en place. Ce n'est pas `tauri-action` qui signe : il se contente de lancer
`tauri build`, et c'est le CLI Tauri qui lit les six secrets du dépôt, importe le
certificat dans un trousseau éphémère, signe le binaire universel et le `.dmg`, puis
notarise et agrafe le `.app`. Le job `build` macOS les exporte ; rien n'est à faire
ailleurs dans le workflow :

- `APPLE_CERTIFICATE` — certificat *Developer ID Application* exporté en `.p12` depuis le
  Trousseau, encodé en base64 sur une seule ligne ;
- `APPLE_CERTIFICATE_PASSWORD` — mot de passe du `.p12` ;
- `APPLE_SIGNING_IDENTITY` — identité exacte du certificat, telle que la nomme
  `security find-identity -v -p codesigning` ;
- `APPLE_API_KEY`, `APPLE_API_ISSUER`, `APPLE_API_KEY_CONTENT` — la notarisation
  s'authentifie par clé API App Store Connect (JWT) : l'identifiant de la clé, l'Issuer
  ID, et le contenu du fichier `.p8` téléchargé une seule fois sur App Store Connect.
  Le mot de passe d'application n'est pas utilisable en CI : Apple le refuse (401)
  depuis les adresses des runners, qu'il ne reconnaît pas comme la session du compte.

Tant que `APPLE_CERTIFICATE` est absent, le build reste **non signé sans échec** : la
garde du workflow n'exporte rien, et le CLI saute la signature quand la variable manque.
Un certificat expiré ou révoqué fait, lui, échouer le build — c'est voulu, une release
ne doit pas sortir « silencieusement non signée » alors qu'elle aurait dû l'être.

**Windows** — le workflow est prêt, le certificat manque. Sans signature Authenticode,
SmartScreen affiche « Windows a protégé votre ordinateur » : c'est l'avertissement que
voient les utilisateurs, et seule une signature reconnue par Windows le fait reculer.

Le CLI Tauri signe l'exécutable puis l'installateur NSIS en appelant
`bundle.windows.signCommand`. Le job Windows le pose par `--config` (pas dans
`tauri.conf.json`, pour ne pas l'imposer aux builds locaux) et le fait pointer sur
[`packaging/windows/sign.ps1`](../packaging/windows/sign.ps1), qui ne connaît aucun
fournisseur : il exécute la commande décrite par le dépôt, puis exige une signature
`Valid` **et horodatée** (`Get-AuthenticodeSignature`). Après le build, une seconde
vérification porte sur les `.exe` qui seront publiés.

| Nom | Type | Rôle |
| --- | --- | --- |
| `WINDOWS_SIGN_COMMAND` | variable | Ligne PowerShell qui signe un fichier, désigné par `{file}`. Absente : build non signé, avec un avertissement dans le journal du workflow. |
| `WINDOWS_SIGN_SETUP` | variable, facultative | Ligne PowerShell exécutée une fois avant le build pour installer l'outil du fournisseur. |
| `WINDOWS_SIGN_SECRET_1` à `_3` | secrets, facultatifs | Identifiants du fournisseur, lus dans la commande par `$env:WINDOWS_SIGN_SECRET_1`… Exposés au seul runner Windows. |

Exemple, pour un certificat conservé dans un coffre Azure Key Vault (HSM) et l'outil
`AzureSignTool` — les options sont à vérifier dans la documentation de l'outil retenu :

```text
WINDOWS_SIGN_SETUP   = dotnet tool install --global AzureSignTool
WINDOWS_SIGN_COMMAND = AzureSignTool sign -kvu https://<coffre>.vault.azure.net -kvc <certificat> -kvt $env:WINDOWS_SIGN_SECRET_1 -kvi $env:WINDOWS_SIGN_SECRET_2 -kvs $env:WINDOWS_SIGN_SECRET_3 -tr http://timestamp.digicert.com -td sha256 -fd sha256 {file}
```

(secret 1 : identifiant du locataire Azure, 2 : identifiant de l'application, 3 : son
secret client.)

Une configuration présente mais défaillante (outil absent, identifiants refusés, signature
non horodatée) fait **échouer** la release, comme un certificat Apple expiré : une version
ne doit pas partir non signée alors qu'elle aurait dû l'être.

Choisir le certificat :

- **Certificat OV d'une autorité commerciale** — la voie réaliste pour un développeur
  individuel en France. Depuis juin 2023, la clé privée doit vivre sur un matériel
  certifié : jeton USB (inutilisable sur un runner GitHub) ou HSM en ligne de l'autorité
  ou d'Azure Key Vault, pilotable en CI.
- **Azure Artifact Signing** (ex-Trusted Signing) — le moins cher, mais d'après les
  réponses de Microsoft Q&A de 2026 l'inscription des particuliers n'est ouverte qu'aux
  États-Unis et au Canada, et celle des organisations est restreinte ; vérifier les
  prérequis de la [FAQ](https://learn.microsoft.com/azure/artifact-signing/faq) avant
  d'y compter.
- **EV** — n'apporte plus de réputation SmartScreen immédiate : Microsoft traite
  désormais tous les certificats de signature de code de la même façon
  ([réputation SmartScreen](https://learn.microsoft.com/windows/apps/package-and-deploy/smartscreen-reputation)).
- **Microsoft Store** — un paquet MSIX publié sur le Store est signé par Microsoft, et
  l'inscription est gratuite pour un particulier depuis septembre 2025. Cela demande un
  paquet MSIX, que le build Tauri actuel ne produit pas, et ne couvre que les
  installations faites depuis le Store.

Même signé, un nouveau binaire peut encore afficher un avertissement le temps que la
réputation de l'éditeur et du fichier se construise au fil des téléchargements ; elle ne
se transfère pas d'un certificat à son renouvellement.

Le jour où la signature Windows est active, mettre à jour dans la même tâche le tableau
ci-dessus, l'encart d'avertissement sous le tableau des téléchargements du `README` et la
ligne « Signature de code » de son tableau des garanties, les notes de release du workflow
et le texte d'accompagnement de l'écran des mises à jour.

## Côté site

Le site (`website/lib/data/plateformes.ts`) pointe directement sur
`…/releases/latest/download/candilog-<plateforme>-latest.<ext>` pour toujours servir la
dernière version publiée.

## Procédure de release

0. Lancer les validations de `docs/CODE_RULES.md` §20 **plus** `yarn tauri build`.
   Le workflow les rejoue avant les builds, mais ce filet de publication ne remplace pas la
   vérification locale. Un `git status --short` doit être vide après `cargo test` (types
   ts-rs à jour).
1. Monter `version` dans `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json` et `package.json`
   (et `Cargo.lock` via `cargo build --manifest-path src-tauri/Cargo.toml`), et ouvrir la
   section correspondante de `CHANGELOG.md`.
2. Pousser sur `master` : le workflow se déclenche automatiquement. Un push sur `dev`
   ne déclenche aucune release.
   Alternative : lancer manuellement **Release** depuis l'onglet Actions.
3. Vérifier la release créée : tag `v<version>`, assets `-latest` et versionnés pour chaque
   plateforme (Arch Linux compris), et présence de `SHA256SUMS` et `SHA256SUMS.sig` — sans
   eux, la mise à jour in-app refusera d'ouvrir l'installateur.
4. Installer au moins un paquet sur une machine propre et vérifier que
   `/usr/lib/Candilog/LICENSE`, `NOTICE`, `THIRD_PARTY_NOTICES.md` et
   `/usr/lib/Candilog/licenses/ibm-plex-OFL-1.1.txt` y figurent.
