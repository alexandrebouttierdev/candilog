-- Un total par plateforme : ni adresse IP, ni identifiant, ni date de visite.
CREATE TABLE IF NOT EXISTS telechargements (
  plateforme TEXT PRIMARY KEY,
  total INTEGER NOT NULL DEFAULT 0
);
