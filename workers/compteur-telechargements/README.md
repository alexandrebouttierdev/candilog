# Compteur de téléchargements

Cloudflare Worker qui compte les téléchargements uniques lancés depuis candilog.fr. Le site
étant un export statique sur GitHub Pages, ce compteur ne peut pas y vivre.

## Fonctionnement

1. Au premier clic d'un navigateur sur un lien de téléchargement, le site envoie
   `POST /telechargements/<plateforme>` et note dans `localStorage` que ce navigateur est
   compté (`website/lib/compteurTelechargements.ts`).
2. Le Worker ajoute 1 au total de la plateforme, dans une base D1. Il ne conserve ni adresse
   IP, ni identifiant, ni date.
3. Le lien va toujours directement sur GitHub : une panne du compteur ne bloque aucun
   téléchargement.

Plateformes acceptées : `windows`, `macos`, `ubuntu`, `fedora`, `arch`. Toute nouvelle clé
de `website/lib/data/plateformes.ts` doit être ajoutée dans `src/index.mjs`.

## Ce que mesure le total

Un navigateur compte une fois, pour la première plateforme choisie. Ne sont pas comptés les
téléchargements faits directement depuis GitHub, les mises à jour intégrées à l'application,
ni les navigateurs qui bloquent le stockage local ou l'appel au compteur. Deux navigateurs
comptent pour deux, et vider les données du site fait recompter.

## Tests

Sans dépendance, depuis ce dossier :

```bash
node --test src/index.test.mjs
```

## Déploiement

Depuis ce dossier, avec un compte Cloudflare :

```bash
npx wrangler login
```

```bash
npx wrangler d1 create candilog-compteur
```

Reporter l'identifiant affiché dans `database_id` de `wrangler.jsonc`, puis :

```bash
npx wrangler d1 execute candilog-compteur --remote --file=schema.sql
```

```bash
npx wrangler deploy
```

Déclarer l'adresse affichée (sans `/` final) dans le dépôt GitHub :

```bash
gh variable set COMPTEUR_URL --repo alexandrebouttierdev/candilog --body "https://candilog-compteur.<sous-domaine>.workers.dev"
```

Le workflow `pages.yml` la lit au build : relancer **Déployer le site sur GitHub Pages**
pour activer le compteur. Sans cette variable, le site n'envoie rien.

## Lire les totaux

```bash
npx wrangler d1 execute candilog-compteur --remote --command "SELECT plateforme, total FROM telechargements ORDER BY total DESC"
```

```bash
npx wrangler d1 execute candilog-compteur --remote --command "SELECT SUM(total) AS uniques FROM telechargements"
```
