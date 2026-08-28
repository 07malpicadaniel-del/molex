use reqwest::{Client, header};
use serde::{Deserialize, Serialize};
use crate::models::MolexError;
use std::sync::Arc;

// 1. Estructura que mapea con tu tabla 'hosts'
#[derive(Serialize, Deserialize, uniffi::Record)]
pub struct SavedHost {
    pub name: String,
    pub ip_address: String,
    pub username: String,
}

// 2. El Cliente
#[derive(uniffi::Object)]
pub struct SupabaseDb {
    client: Client,
    base_url: String,
}

#[uniffi::export]
impl SupabaseDb {
    #[uniffi::constructor]
    pub fn new(project_url: String, anon_key: String) -> Result<Arc<Self>, MolexError> {
        let mut headers = header::HeaderMap::new();
        headers.insert("apikey", header::HeaderValue::from_str(&anon_key).unwrap());
        headers.insert("Authorization", header::HeaderValue::from_str(&format!("Bearer {}", anon_key)).unwrap());
        headers.insert("Content-Type", header::HeaderValue::from_static("application/json"));

        let client = Client::builder()
            .default_headers(headers)
            .build()
            .map_err(|e| MolexError::Generic(e.to_string()))?;

        Ok(Arc::new(Self {
            client,
            base_url: project_url,
        }))
    }

    pub fn insert_host(&self, name: String, ip_address: String, username: String) -> Result<(), MolexError> {
        let rt = tokio::runtime::Runtime::new().map_err(|e| MolexError::Generic(e.to_string()))?;
        
        let new_host = SavedHost {
            name,
            ip_address,
            username,
        };

        rt.block_on(async {
            // 🛡️ BLINDAJE: Limpiamos la URL para evitar errores de doble barra (PGRST125)
            let base = self.base_url.trim_end_matches('/');
            let base = base.strip_suffix("/rest/v1").unwrap_or(base);
            let url = format!("{}/rest/v1/hosts", base);
            
            let res = self.client.post(&url)
                .json(&new_host)
                .send()
                .await
                .map_err(|e| MolexError::Generic(e.to_string()))?;

            if !res.status().is_success() {
                let err_text = res.text().await.unwrap_or_default();
                return Err(MolexError::Generic(format!("Error DB: {}", err_text)));
            }

            Ok(())
        })
    }

    pub fn get_hosts(&self) -> Result<Vec<SavedHost>, MolexError> {
        let rt = tokio::runtime::Runtime::new().map_err(|e| MolexError::Generic(e.to_string()))?;

        rt.block_on(async {
            // 🛡️ BLINDAJE: Limpiamos la URL al hacer peticiones GET
            let base = self.base_url.trim_end_matches('/');
            let base = base.strip_suffix("/rest/v1").unwrap_or(base);
            let url = format!("{}/rest/v1/hosts?select=*", base);

            let res = self.client.get(&url)
                .send()
                .await
                .map_err(|e| MolexError::Generic(e.to_string()))?;

            if !res.status().is_success() {
                let err_text = res.text().await.unwrap_or_default();
                return Err(MolexError::Generic(format!("Error DB: {}", err_text)));
            }

            let hosts: Vec<SavedHost> = res.json()
                .await
                .map_err(|e| MolexError::Generic(e.to_string()))?;

            Ok(hosts)
        })
    }
}
