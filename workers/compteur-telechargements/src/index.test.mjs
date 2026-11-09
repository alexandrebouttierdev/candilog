import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { DatabaseSync } from "node:sqlite";
import { beforeEach, test } from "node:test";

import worker from "./index.mjs";

const ORIGINE_SITE = "https://candilog.fr";
const SCHEMA = readFileSync(new URL("../schema.sql", import.meta.url), "utf8");

let base;

/** Reproduit la partie de l'API D1 utilisée par le Worker, sur un vrai SQLite. */
function d1(sqlite) {
  return {
    prepare: (sql) => ({
      bind: (...valeurs) => ({
        run: async () => sqlite.prepare(sql).run(...valeurs),
      }),
    }),
  };
}

function signaler(chemin, { methode = "POST", origine = ORIGINE_SITE } = {}) {
  const headers = origine === null ? {} : { Origin: origine };
  return worker.fetch(new Request(`https://compteur.test${chemin}`, { method: methode, headers }), {
    DB: d1(base),
  });
}

function totaux() {
  return base.prepare("SELECT plateforme, total FROM telechargements ORDER BY plateforme").all();
}

beforeEach(() => {
  base = new DatabaseSync(":memory:");
  base.exec(SCHEMA);
});

test("un signal valide crée le compteur de la plateforme", async () => {
  const reponse = await signaler("/telechargements/macos");

  assert.equal(reponse.status, 204);
  assert.deepEqual(
    totaux().map((ligne) => ({ ...ligne })),
    [{ plateforme: "macos", total: 1 }],
  );
});

test("les signaux suivants incrémentent chaque plateforme séparément", async () => {
  await signaler("/telechargements/macos");
  await signaler("/telechargements/macos");
  await signaler("/telechargements/windows");

  assert.deepEqual(
    totaux().map((ligne) => ({ ...ligne })),
    [
      { plateforme: "macos", total: 2 },
      { plateforme: "windows", total: 1 },
    ],
  );
});

test("toutes les plateformes du site sont acceptées", async () => {
  for (const plateforme of ["windows", "macos", "ubuntu", "fedora", "arch"]) {
    const reponse = await signaler(`/telechargements/${plateforme}`);
    assert.equal(reponse.status, 204, plateforme);
  }
});

test("une plateforme inconnue est refusée sans rien écrire", async () => {
  const reponse = await signaler("/telechargements/solaris");

  assert.equal(reponse.status, 404);
  assert.equal(totaux().length, 0);
});

test("un chemin qui déborde de la route est refusé", async () => {
  const reponse = await signaler("/telechargements/macos/plus");

  assert.equal(reponse.status, 404);
  assert.equal(totaux().length, 0);
});

test("une autre méthode que POST est refusée", async () => {
  const reponse = await signaler("/telechargements/macos", { methode: "GET" });

  assert.equal(reponse.status, 404);
  assert.equal(totaux().length, 0);
});

test("une origine étrangère au site est refusée", async () => {
  const reponse = await signaler("/telechargements/macos", { origine: "https://exemple.fr" });

  assert.equal(reponse.status, 403);
  assert.equal(totaux().length, 0);
});

test("une requête sans origine est refusée", async () => {
  const reponse = await signaler("/telechargements/macos", { origine: null });

  assert.equal(reponse.status, 403);
  assert.equal(totaux().length, 0);
});
