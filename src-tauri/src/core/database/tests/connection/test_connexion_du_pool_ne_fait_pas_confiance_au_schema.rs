//! Cas de test isolé.

use super::*;

/// Une sauvegarde restaurée vient d'ailleurs : ses vues et déclencheurs ne doivent pas
/// pouvoir appeler une fonction que l'application n'a pas déclarée sans effet de bord.
#[test]
fn test_connexion_du_pool_ne_fait_pas_confiance_au_schema() {
    let pool = open_pool(None).unwrap();
    let conn = pool.get().unwrap();
    let confiance: i64 = conn
        .query_row("PRAGMA trusted_schema", [], |r| r.get(0))
        .unwrap();
    assert_eq!(confiance, 0);
}
