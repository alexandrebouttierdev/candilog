import type { Plateforme } from "@/lib/data/plateformes";

/* Inlinée au build (`pages.yml`). Absente, par exemple en local, le site n'envoie rien. */
const URL_COMPTEUR = process.env.NEXT_PUBLIC_COMPTEUR_URL;
const CLE_DEJA_COMPTE = "candilog-telechargement-compte";

/** Signale un téléchargement au compteur, une seule fois par navigateur.
 *  Voir `workers/compteur-telechargements/README.md`. */
export function signalerTelechargement(plateforme: Plateforme["cle"]): void {
  if (!URL_COMPTEUR) return;

  try {
    if (localStorage.getItem(CLE_DEJA_COMPTE) !== null) return;
    if (navigator.sendBeacon(`${URL_COMPTEUR}/telechargements/${plateforme}`)) {
      localStorage.setItem(CLE_DEJA_COMPTE, "1");
    }
  } catch {
    // Stockage bloqué par le navigateur : sans lui, impossible de garantir un compte
    // unique. On ne compte pas, et le lien de téléchargement reste suivi normalement.
  }
}
