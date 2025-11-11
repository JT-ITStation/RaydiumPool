use anyhow::Result;
use reqwest::Client;
use serde::{Deserialize, Serialize};

// API V3 Raydium
const RAYDIUM_API_BASE: &str = "https://api-v3.raydium.io";

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PoolInfo {
    pub id: String,
    #[serde(rename = "mintA")]
    pub mint_a: MintInfo,
    #[serde(rename = "mintB")]
    pub mint_b: MintInfo,
    #[serde(rename = "price")]
    pub price: Option<f64>,
    #[serde(rename = "tvl")]
    pub tvl: Option<f64>,
    #[serde(rename = "day")]
    pub day_stats: Option<DayStats>,
    #[serde(rename = "type")]
    pub pool_type: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct MintInfo {
    pub address: String,
    pub symbol: Option<String>,
    pub name: Option<String>,
    pub decimals: u8,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct DayStats {
    pub volume: Option<f64>,
    pub volumeFee: Option<f64>,
}

#[derive(Debug, Deserialize)]
pub struct PoolsResponse {
    pub success: bool,
    pub data: Vec<PoolInfo>,
}

#[derive(Debug, Deserialize)]
pub struct SinglePoolResponse {
    pub success: bool,
    pub data: PoolInfo,
}

pub struct RaydiumApiClient {
    client: Client,
}

impl RaydiumApiClient {
    pub fn new() -> Self {
        Self {
            client: Client::builder()
                .timeout(std::time::Duration::from_secs(30))
                .build()
                .unwrap(),
        }
    }

    /// Récupère les informations d'une pool spécifique par son ID
    pub async fn get_pool_by_id(&self, pool_id: &str) -> Result<PoolInfo> {
        let url = format!("{}/pools/info/ids?ids={}", RAYDIUM_API_BASE, pool_id);
        
        println!("🔍 Requête API: {}", url);
        
        let response = self.client
            .get(&url)
            .send()
            .await?;

        let status = response.status();
        println!("📡 Status: {}", status);

        if !status.is_success() {
            let error_text = response.text().await?;
            return Err(anyhow::anyhow!(
                "Erreur API: {} - {}",
                status,
                error_text
            ));
        }

        let response_text = response.text().await?;
        println!("📦 Réponse brute: {}", &response_text[..response_text.len().min(500)]);

        let data: PoolsResponse = serde_json::from_str(&response_text)?;
        
        if !data.success {
            return Err(anyhow::anyhow!("API a retourné success: false"));
        }

        data.data
            .into_iter()
            .next()
            .ok_or_else(|| anyhow::anyhow!("Pool non trouvée"))
    }

    /// Récupère plusieurs pools par leurs IDs
    pub async fn get_pools_by_ids(&self, pool_ids: &[&str]) -> Result<Vec<PoolInfo>> {
        let ids = pool_ids.join(",");
        let url = format!("{}/pools/info/ids?ids={}", RAYDIUM_API_BASE, ids);
        
        println!("🔍 Requête API: {}", url);
        
        let response = self.client
            .get(&url)
            .send()
            .await?;

        let status = response.status();
        println!("📡 Status: {}", status);

        if !status.is_success() {
            let error_text = response.text().await?;
            return Err(anyhow::anyhow!(
                "Erreur API: {} - {}",
                status,
                error_text
            ));
        }

        let data: PoolsResponse = response.json().await?;
        
        if !data.success {
            return Err(anyhow::anyhow!("API a retourné success: false"));
        }

        Ok(data.data)
    }

    /// Récupère les informations d'une pool par adresse de mint
    pub async fn get_pools_by_mint(&self, mint_address: &str) -> Result<Vec<PoolInfo>> {
        let url = format!("{}/pools/info/mint?mint1={}", RAYDIUM_API_BASE, mint_address);
        
        println!("🔍 Requête API: {}", url);
        
        let response = self.client
            .get(&url)
            .send()
            .await?;

        let status = response.status();
        println!("📡 Status: {}", status);

        if !status.is_success() {
            let error_text = response.text().await?;
            return Err(anyhow::anyhow!(
                "Erreur API: {} - {}",
                status,
                error_text
            ));
        }

        let data: PoolsResponse = response.json().await?;
        
        if !data.success {
            return Err(anyhow::anyhow!("API a retourné success: false"));
        }

        Ok(data.data)
    }

    /// Liste les pools principales (top liquidité)
    /// Note: L'API V3 ne semble pas avoir d'endpoint "list" global
    /// On utilise des pools connues comme exemples
    pub async fn get_top_pools(&self) -> Result<Vec<PoolInfo>> {
        // Quelques pools majeures connues
        let major_pools = vec![
            "58oQChx4yWmvKdwLLZzBi4ChoCc2fqCUWBkwMihLYQo2", // SOL/USDC
            "7XawhbbxtsRcQA8KTkHT9f9nc6d69UwqCDh6U5EEbEmX", // SOL/USDT
            "AVs9TA4nWDzfPJE9gGVNJMVhcQy3V9PGazuz33BfG2RA", // RAY/USDC
        ];

        self.get_pools_by_ids(&major_pools).await
    }
}

impl Default for RaydiumApiClient {
    fn default() -> Self {
        Self::new()
    }
}
