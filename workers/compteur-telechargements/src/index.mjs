const ORIGINE_SITE = "https://candilog.fr";
const PLATEFORMES = new Set(["windows", "macos", "ubuntu", "fedora", "arch"]);

const INCREMENTER = `
  INSERT INTO telechargements (plateforme, total) VALUES (?1, 1)
  ON CONFLICT (plateforme) DO UPDATE SET total = total + 1
`;

function plateformeDemandee(request) {
  if (request.method !== "POST") return null;
  const segments = new URL(request.url).pathname.split("/").slice(1);
  if (segments.length !== 2 || segments[0] !== "telechargements") return null;
  return PLATEFORMES.has(segments[1]) ? segments[1] : null;
}

export default {
  /** Ajoute 1 au total d'une plateforme. Seul le nom de la plateforme est lu : ni l'adresse
   *  IP ni aucun en-tête identifiant ne sont conservés. La vérification de l'origine écarte
   *  les appels ordinaires venus d'ailleurs, mais un script peut la falsifier : le total
   *  reste un indicateur, pas une preuve. */
  async fetch(request, env) {
    const plateforme = plateformeDemandee(request);
    if (plateforme === null) return new Response(null, { status: 404 });
    if (request.headers.get("Origin") !== ORIGINE_SITE) {
      return new Response(null, { status: 403 });
    }

    await env.DB.prepare(INCREMENTER).bind(plateforme).run();
    return new Response(null, { status: 204 });
  },
};
