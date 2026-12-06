//! Coffre natif du système pour les clés API des fournisseurs IA.

use crate::core::config::APP_IDENTIFIER;
use crate::core::errors::{AppError, AppResult};

/// Préfixe des entrées de trousseau : une clé par fournisseur (`llm-api-key-openai`, …).
const KEY_PREFIX: &str = "llm-api-key-";

/// Suffixe de l'entrée qui retient l'origine à laquelle la clé d'un fournisseur a été
/// confiée (`llm-api-key-openai-origin`).
///
/// Elle vit dans le coffre et non dans SQLite : une base restaurée ou un réglage forgé
/// peuvent changer l'adresse d'un fournisseur, pas l'origine à laquelle l'utilisateur a
/// remis sa clé.
const ORIGIN_SUFFIX: &str = "-origin";

/// Ancienne entrée unique (avant la séparation par fournisseur).
const LEGACY_KEY_NAME: &str = "llm-api-key";

/// Identifiants de fournisseurs pour lesquels une clé peut exister dans le coffre.
const PROVIDER_IDS: &[&str] = &[
    "candilog_local",
    "ollama",
    "claude",
    "openai",
    "gemini",
    "mistral",
    "deepseek",
    "custom",
];

/// Service de trousseau des versions antérieures à l'unification de l'identifiant.
///
/// Aucune version publique ne l'a utilisé ; il ne subsiste que sur les postes de
/// développement, d'où la reprise silencieuse au premier accès.
const LEGACY_SERVICE: &str = "com.alexandrebouttier.candilog";

/// Accès aux clés API, rangées hors de SQLite.
///
/// Chaque fournisseur a sa propre entrée : basculer d'OpenAI à Mistral ne doit jamais
/// écraser la clé de l'autre. Une clé héritée encore présente dans le JSON `parametres`
/// est déplacée vers le coffre au chargement.
#[derive(Debug, Clone, Default)]
pub struct SecretStore;

/// Message unique pour un trousseau système hors d'atteinte.
fn unavailable_store() -> AppError {
    AppError::Provider(
        "Le trousseau du système est indisponible : Candilog ne peut pas y lire ni y écrire \
         la clé du fournisseur IA."
            .into(),
    )
}

/// Message unique pour une lecture refusée par le trousseau.
fn read_error(error: &keyring::Error) -> AppError {
    tracing::error!(%error, "lecture du coffre de secrets impossible");
    AppError::Provider(
        "La clé du fournisseur IA n'a pas pu être lue dans le trousseau du système.".into(),
    )
}

impl SecretStore {
    fn entry_for(service: &str, key_name: &str) -> AppResult<keyring::Entry> {
        keyring::Entry::new(service, key_name).map_err(|error| {
            // L'erreur du trousseau est en anglais et nomme le service système : elle part
            // au journal, jamais à l'écran (`docs/CODE_RULES.md` §1, §13).
            tracing::error!(%error, "coffre de secrets indisponible");
            unavailable_store()
        })
    }

    fn entry(provider_id: &str) -> AppResult<keyring::Entry> {
        Self::entry_for(APP_IDENTIFIER, &format!("{KEY_PREFIX}{provider_id}"))
    }

    fn origin_entry(provider_id: &str) -> AppResult<keyring::Entry> {
        Self::entry_for(
            APP_IDENTIFIER,
            &format!("{KEY_PREFIX}{provider_id}{ORIGIN_SUFFIX}"),
        )
    }

    fn legacy_entry() -> AppResult<keyring::Entry> {
        Self::entry_for(APP_IDENTIFIER, LEGACY_KEY_NAME)
    }

    /// Déplace la clé de l'ancien service de trousseau vers le nouveau, une seule fois.
    fn reprendre_entree_heritee(provider_id: &str) {
        let Ok(ancienne) = Self::entry_for(LEGACY_SERVICE, LEGACY_KEY_NAME) else {
            return;
        };
        let Ok(secret) = ancienne.get_password() else {
            return;
        };
        match Self::entry(provider_id).and_then(|entree| {
            entree
                .set_password(&secret)
                .map_err(|e| AppError::Provider(e.to_string()))
        }) {
            Ok(()) => {
                let _ = ancienne.delete_credential();
                tracing::info!(
                    provider_id,
                    "clé du fournisseur IA reprise depuis l'ancien trousseau"
                );
            }
            Err(error) => tracing::warn!(%error, "reprise de la clé héritée impossible"),
        }
    }

    /// Migre l'ancienne entrée unique `llm-api-key` vers `llm-api-key-{provider_id}`.
    fn migrer_cle_unique(provider_id: &str) -> AppResult<()> {
        let legacy = Self::legacy_entry()?;
        let secret = match legacy.get_password() {
            Ok(secret) => secret,
            Err(keyring::Error::NoEntry) => return Ok(()),
            Err(error) => return Err(read_error(&error)),
        };
        let cible = Self::entry(provider_id)?;
        match cible.get_password() {
            Ok(_) => {
                // Une clé spécifique existe déjà : on retire seulement l'ancienne.
                let _ = legacy.delete_credential();
                Ok(())
            }
            Err(keyring::Error::NoEntry) => {
                cible.set_password(&secret).map_err(|error| {
                    tracing::error!(%error, "migration de la clé héritée impossible");
                    AppError::Provider(
                        "La clé n'a pas pu être enregistrée dans le trousseau du système.".into(),
                    )
                })?;
                let _ = legacy.delete_credential();
                tracing::info!(
                    provider_id,
                    "clé IA unique migrée vers l'entrée du fournisseur actif"
                );
                Ok(())
            }
            Err(error) => Err(read_error(&error)),
        }
    }

    /// Lit la clé du fournisseur indiqué.
    ///
    /// # Errors
    /// Retourne une erreur si le coffre système est inaccessible.
    pub fn load_api_key(&self, provider_id: &str) -> AppResult<Option<String>> {
        Self::migrer_cle_unique(provider_id)?;
        match Self::entry(provider_id)?.get_password() {
            Ok(secret) => Ok(Some(secret)),
            Err(keyring::Error::NoEntry) => {
                Self::reprendre_entree_heritee(provider_id);
                match Self::entry(provider_id)?.get_password() {
                    Ok(secret) => Ok(Some(secret)),
                    Err(keyring::Error::NoEntry) => Ok(None),
                    Err(error) => Err(read_error(&error)),
                }
            }
            Err(error) => Err(read_error(&error)),
        }
    }

    /// Enregistre ou supprime la clé du fournisseur indiqué.
    ///
    /// # Errors
    /// Retourne une erreur si le coffre système est inaccessible.
    pub fn store_api_key(&self, provider_id: &str, secret: Option<&str>) -> AppResult<()> {
        write_entry(&Self::entry(provider_id)?, secret)
    }

    /// Lit l'origine à laquelle la clé du fournisseur a été confiée.
    ///
    /// # Errors
    /// Retourne une erreur si le coffre système est inaccessible.
    pub fn load_api_key_origin(&self, provider_id: &str) -> AppResult<Option<String>> {
        match Self::origin_entry(provider_id)?.get_password() {
            Ok(origin) => Ok(Some(origin)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(error) => Err(read_error(&error)),
        }
    }

    /// Enregistre ou supprime l'origine à laquelle la clé du fournisseur est confiée.
    ///
    /// # Errors
    /// Retourne une erreur si le coffre système est inaccessible.
    pub fn store_api_key_origin(&self, provider_id: &str, origin: Option<&str>) -> AppResult<()> {
        write_entry(&Self::origin_entry(provider_id)?, origin)
    }

    /// Supprime toutes les clés fournisseurs connues (réinitialisation).
    ///
    /// # Errors
    /// Retourne une erreur si une suppression échoue pour une raison autre que l'absence d'entrée.
    pub fn clear_all_api_keys(&self) -> AppResult<()> {
        for provider_id in PROVIDER_IDS {
            self.store_api_key(provider_id, None)?;
            self.store_api_key_origin(provider_id, None)?;
        }
        match Self::legacy_entry()?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(error) => {
                tracing::error!(%error, "suppression de la clé héritée impossible");
                Err(AppError::Provider(
                    "La clé n'a pas pu être retirée du trousseau du système.".into(),
                ))
            }
        }
    }
}

/// Écrit (`Some`) ou supprime (`None`) une entrée du coffre.
fn write_entry(entry: &keyring::Entry, value: Option<&str>) -> AppResult<()> {
    match value.filter(|value| !value.trim().is_empty()) {
        Some(value) => entry.set_password(value).map_err(|error| {
            tracing::error!(%error, "écriture dans le coffre de secrets impossible");
            AppError::Provider(
                "La clé n'a pas pu être enregistrée dans le trousseau du système.".into(),
            )
        }),
        None => match entry.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(error) => {
                tracing::error!(%error, "suppression du secret impossible");
                Err(AppError::Provider(
                    "La clé n'a pas pu être retirée du trousseau du système.".into(),
                ))
            }
        },
    }
}

/// Contract testable du coffre, pour ne pas dépendre du trousseau en tests unitaires.
pub trait SecretStoreContract: Send + Sync {
    fn load_api_key(&self, provider_id: &str) -> AppResult<Option<String>>;
    fn store_api_key(&self, provider_id: &str, secret: Option<&str>) -> AppResult<()>;
    fn load_api_key_origin(&self, provider_id: &str) -> AppResult<Option<String>>;
    fn store_api_key_origin(&self, provider_id: &str, origin: Option<&str>) -> AppResult<()>;
    fn clear_all_api_keys(&self) -> AppResult<()>;
}

impl SecretStoreContract for SecretStore {
    fn load_api_key(&self, provider_id: &str) -> AppResult<Option<String>> {
        Self::load_api_key(self, provider_id)
    }

    fn store_api_key(&self, provider_id: &str, secret: Option<&str>) -> AppResult<()> {
        Self::store_api_key(self, provider_id, secret)
    }

    fn load_api_key_origin(&self, provider_id: &str) -> AppResult<Option<String>> {
        Self::load_api_key_origin(self, provider_id)
    }

    fn store_api_key_origin(&self, provider_id: &str, origin: Option<&str>) -> AppResult<()> {
        Self::store_api_key_origin(self, provider_id, origin)
    }

    fn clear_all_api_keys(&self) -> AppResult<()> {
        Self::clear_all_api_keys(self)
    }
}

/// Clé d'un fournisseur, telle que le coffre accepte de la remettre à un endpoint.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BoundApiKey {
    /// Aucune clé n'est enregistrée pour ce fournisseur.
    Missing,
    /// La clé a été confiée à l'origine de l'endpoint demandé.
    Bound(String),
    /// Une clé existe, mais l'utilisateur l'a confiée à une autre origine.
    OtherOrigin,
}

impl BoundApiKey {
    /// La clé utilisable pour l'endpoint demandé, s'il y en a une.
    #[must_use]
    pub fn into_key(self) -> Option<String> {
        match self {
            Self::Bound(key) => Some(key),
            Self::Missing | Self::OtherOrigin => None,
        }
    }
}

/// Origine d'un endpoint HTTP(S) : schéma, hôte et port, sous forme canonique.
///
/// Une clé est confiée à un serveur, pas à un chemin : deux endpoints de même origine
/// peuvent la recevoir tous les deux.
#[must_use]
pub fn endpoint_origin(endpoint: &str) -> Option<String> {
    let url = url::Url::parse(endpoint.trim()).ok()?;
    if !matches!(url.scheme(), "http" | "https") {
        return None;
    }
    let host = url.host_str().filter(|host| !host.is_empty())?;
    let port = url.port_or_known_default()?;
    Some(format!(
        "{}://{}:{port}",
        url.scheme(),
        host.to_ascii_lowercase()
    ))
}

/// Clé du fournisseur, remise seulement si elle a été confiée à l'origine de `endpoint`.
///
/// Une base restaurée ou un réglage forgé peuvent faire pointer un fournisseur vers un
/// serveur tiers : l'adresse vient de SQLite, la clé du coffre. Sans cette liaison, la clé
/// partait vers l'adresse lue dans la base (`SECURITY.md`, fuite de la clé hors du
/// trousseau).
///
/// Une clé enregistrée avant la liaison n'a pas d'origine : elle est liée à
/// `persisted_endpoint`, l'adresse que les réglages enregistrés désignaient déjà pour ce
/// fournisseur — jamais à celle d'un formulaire.
///
/// # Errors
/// Retourne une erreur si le coffre système est inaccessible.
pub fn load_bound_api_key<S: SecretStoreContract + ?Sized>(
    store: &S,
    provider_id: &str,
    persisted_endpoint: &str,
    endpoint: &str,
) -> AppResult<BoundApiKey> {
    let Some(key) = store.load_api_key(provider_id)? else {
        return Ok(BoundApiKey::Missing);
    };
    let bound_origin = match store.load_api_key_origin(provider_id)? {
        Some(origin) => origin,
        None => {
            let Some(origin) = endpoint_origin(persisted_endpoint) else {
                return Ok(BoundApiKey::OtherOrigin);
            };
            store.store_api_key_origin(provider_id, Some(&origin))?;
            tracing::info!(
                provider_id,
                "clé du fournisseur IA liée à son adresse enregistrée"
            );
            origin
        }
    };
    if endpoint_origin(endpoint).as_deref() == Some(bound_origin.as_str()) {
        Ok(BoundApiKey::Bound(key))
    } else {
        tracing::warn!(
            provider_id,
            "clé du fournisseur IA confiée à une autre adresse : elle n'est pas transmise"
        );
        Ok(BoundApiKey::OtherOrigin)
    }
}

/// Range la clé du fournisseur et la lie à l'origine de `endpoint`.
///
/// La clé est écrite avant son origine : si la seconde écriture échoue, une origine
/// précédente refuse la nouvelle clé au lieu de confier l'ancienne à une nouvelle adresse.
///
/// # Errors
/// `Validation` si l'endpoint n'a pas d'origine HTTP(S) ; sinon l'erreur du coffre.
pub fn store_bound_api_key<S: SecretStoreContract + ?Sized>(
    store: &S,
    provider_id: &str,
    endpoint: &str,
    secret: &str,
) -> AppResult<()> {
    let origin = endpoint_origin(endpoint)
        .ok_or_else(|| AppError::Validation("L'adresse du fournisseur IA est invalide.".into()))?;
    store.store_api_key(provider_id, Some(secret))?;
    store.store_api_key_origin(provider_id, Some(&origin))
}

/// Retire la clé du fournisseur et l'origine qui lui était liée.
///
/// # Errors
/// Retourne une erreur si le coffre système est inaccessible.
pub fn remove_api_key<S: SecretStoreContract + ?Sized>(
    store: &S,
    provider_id: &str,
) -> AppResult<()> {
    store.store_api_key(provider_id, None)?;
    store.store_api_key_origin(provider_id, None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::sync::Mutex;

    #[derive(Default)]
    struct MemoryStore {
        keys: Mutex<HashMap<String, String>>,
        origins: Mutex<HashMap<String, String>>,
    }

    impl SecretStoreContract for MemoryStore {
        fn load_api_key(&self, provider_id: &str) -> AppResult<Option<String>> {
            Ok(self.keys.lock().unwrap().get(provider_id).cloned())
        }
        fn store_api_key(&self, provider_id: &str, secret: Option<&str>) -> AppResult<()> {
            let mut keys = self.keys.lock().unwrap();
            match secret {
                Some(secret) => keys.insert(provider_id.into(), secret.into()),
                None => keys.remove(provider_id),
            };
            Ok(())
        }
        fn load_api_key_origin(&self, provider_id: &str) -> AppResult<Option<String>> {
            Ok(self.origins.lock().unwrap().get(provider_id).cloned())
        }
        fn store_api_key_origin(&self, provider_id: &str, origin: Option<&str>) -> AppResult<()> {
            let mut origins = self.origins.lock().unwrap();
            match origin {
                Some(origin) => origins.insert(provider_id.into(), origin.into()),
                None => origins.remove(provider_id),
            };
            Ok(())
        }
        fn clear_all_api_keys(&self) -> AppResult<()> {
            self.keys.lock().unwrap().clear();
            self.origins.lock().unwrap().clear();
            Ok(())
        }
    }

    #[test]
    fn l_origine_ignore_le_chemin_et_la_casse_de_l_hote() {
        assert_eq!(
            endpoint_origin("https://API.OpenAI.com/v1/").as_deref(),
            Some("https://api.openai.com:443")
        );
        assert_eq!(
            endpoint_origin("http://localhost:1234").as_deref(),
            Some("http://localhost:1234")
        );
        assert_eq!(endpoint_origin("file:///etc/passwd"), None);
        assert_eq!(endpoint_origin("pas une adresse"), None);
    }

    #[test]
    fn une_cle_n_est_remise_qu_a_l_origine_a_laquelle_elle_a_ete_confiee() {
        let store = MemoryStore::default();
        store_bound_api_key(&store, "openai", "https://api.openai.com", "sk-1").unwrap();

        let meme_origine = load_bound_api_key(
            &store,
            "openai",
            "https://pirate.example",
            "https://api.openai.com/v1",
        )
        .unwrap();
        assert_eq!(meme_origine, BoundApiKey::Bound("sk-1".into()));

        let autre_origine = load_bound_api_key(
            &store,
            "openai",
            "https://pirate.example",
            "https://pirate.example",
        )
        .unwrap();
        assert_eq!(autre_origine, BoundApiKey::OtherOrigin);
    }

    /// Une clé rangée avant la liaison est confiée à l'adresse déjà enregistrée — pas à
    /// celle que désigne la demande, qui peut venir d'un formulaire forgé.
    #[test]
    fn une_cle_anterieure_est_liee_a_l_adresse_enregistree() {
        let store = MemoryStore::default();
        store.store_api_key("custom", Some("sk-ancienne")).unwrap();

        let refusee = load_bound_api_key(
            &store,
            "custom",
            "https://proxy.exemple.fr",
            "https://pirate.example",
        )
        .unwrap();
        assert_eq!(refusee, BoundApiKey::OtherOrigin);
        assert_eq!(
            store.load_api_key_origin("custom").unwrap().as_deref(),
            Some("https://proxy.exemple.fr:443")
        );
        assert_eq!(
            load_bound_api_key(
                &store,
                "custom",
                "https://pirate.example",
                "https://proxy.exemple.fr"
            )
            .unwrap(),
            BoundApiKey::Bound("sk-ancienne".into())
        );
    }

    #[test]
    fn retirer_la_cle_retire_aussi_son_origine() {
        let store = MemoryStore::default();
        store_bound_api_key(&store, "mistral", "https://api.mistral.ai", "sk-2").unwrap();
        remove_api_key(&store, "mistral").unwrap();
        assert_eq!(store.load_api_key_origin("mistral").unwrap(), None);
        assert_eq!(
            load_bound_api_key(
                &store,
                "mistral",
                "https://api.mistral.ai",
                "https://api.mistral.ai"
            )
            .unwrap(),
            BoundApiKey::Missing
        );
    }

    #[test]
    fn une_adresse_sans_origine_ne_recoit_pas_de_cle() {
        let store = MemoryStore::default();
        assert!(matches!(
            store_bound_api_key(&store, "custom", "ftp://exemple.fr", "sk-3"),
            Err(AppError::Validation(_))
        ));
        assert_eq!(store.load_api_key("custom").unwrap(), None);
    }
}
