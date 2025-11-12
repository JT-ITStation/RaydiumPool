use anyhow::Result;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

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

// Structure pour l'endpoint /pools/info/list qui retourne une pagination
#[derive(Debug, Deserialize)]
pub struct PoolsListData {
    pub count: usize,
    pub data: Vec<PoolInfo>,
}

#[derive(Debug, Deserialize)]
pub struct PoolsListResponse {
    pub success: bool,
    pub data: PoolsListData,
}

// Nouvelles structures pour les nouveaux endpoints
#[derive(Debug, Deserialize, Clone)]
pub struct MainInfo {
    pub tvl: f64,
    #[serde(rename = "volume24h")]
    pub volume_24h: f64,
}

#[derive(Debug, Deserialize, Clone)]
pub struct LiquidityHistoryPoint {
    pub time: i64,
    pub liquidity: f64,
}

#[derive(Debug, Deserialize, Clone)]
pub struct LiquidityHistory {
    pub count: usize,
    pub line: Vec<LiquidityHistoryPoint>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct ChainTime {
    pub offset: i64,
}

pub type MintPrices = HashMap<String, String>;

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

    pub async fn get_pool_by_id(&self, pool_id: &str) -> Result<PoolInfo> {
        let url = format!("{}/pools/info/ids?ids={}", RAYDIUM_API_BASE, pool_id);
        println!("🔍 Requête API: {}", url);
        
        let response = self.client.get(&url).send().await?;
        let status = response.status();
        println!("📡 Status: {}", status);

        if !status.is_success() {
            let error_text = response.text().await?;
            return Err(anyhow::anyhow!("Erreur API: {} - {}", status, error_text));
        }

        let response_text = response.text().await?;
        println!("📦 Réponse brute: {}", &response_text[..response_text.len().min(500)]);

        let data: PoolsResponse = serde_json::from_str(&response_text)?;
        
        if !data.success {
            return Err(anyhow::anyhow!("API a retourné success: false"));
        }

        data.data.into_iter().next().ok_or_else(|| anyhow::anyhow!("Pool non trouvée"))
    }

    pub async fn get_pools_by_ids(&self, pool_ids: &[&str]) -> Result<Vec<PoolInfo>> {
        let ids = pool_ids.join(",");
        let url = format!("{}/pools/info/ids?ids={}", RAYDIUM_API_BASE, ids);
        println!("🔍 Requête API: {}", url);
        
        let response = self.client.get(&url).send().await?;
        let status = response.status();
        println!("📡 Status: {}", status);

        if !status.is_success() {
            let error_text = response.text().await?;
            return Err(anyhow::anyhow!("Erreur API: {} - {}", status, error_text));
        }

        let data: PoolsResponse = response.json().await?;
        if !data.success {
            return Err(anyhow::anyhow!("API a retourné success: false"));
        }

        Ok(data.data)
    }

    pub async fn get_pools_by_mint(&self, mint_address: &str) -> Result<Vec<PoolInfo>> {
        let url = format!("{}/pools/info/mint?mint1={}&poolType=all", RAYDIUM_API_BASE, mint_address);
        println!("🔍 Requête API: {}", url);
        
        let response = self.client.get(&url).send().await?;
        let status = response.status();
        println!("📡 Status: {}", status);

        if !status.is_success() {
            let error_text = response.text().await?;
            return Err(anyhow::anyhow!("Erreur API: {} - {}", status, error_text));
        }

        let data: PoolsResponse = response.json().await?;
        if !data.success {
            return Err(anyhow::anyhow!("API a retourné success: false"));
        }

        Ok(data.data)
    }

    pub async fn get_standard_pools_by_mint(&self, mint_address: &str) -> Result<Vec<PoolInfo>> {
        let url = format!("{}/pools/info/mint?mint1={}&poolType=standard", RAYDIUM_API_BASE, mint_address);
        println!("🔍 Requête API: {}", url);
        
        let response = self.client.get(&url).send().await?;
        let status = response.status();
        println!("📡 Status: {}", status);

        if !status.is_success() {
            let error_text = response.text().await?;
            return Err(anyhow::anyhow!("Erreur API: {} - {}", status, error_text));
        }

        let data: PoolsResponse = response.json().await?;
        if !data.success {
            return Err(anyhow::anyhow!("API a retourné success: false"));
        }

        Ok(data.data)
    }

    pub async fn get_clmm_pools_by_mint(&self, mint_address: &str) -> Result<Vec<PoolInfo>> {
        let url = format!("{}/pools/info/mint?mint1={}&poolType=concentrated", RAYDIUM_API_BASE, mint_address);
        println!("🔍 Requête API: {}", url);
        
        let response = self.client.get(&url).send().await?;
        let status = response.status();
        println!("📡 Status: {}", status);

        if !status.is_success() {
            let error_text = response.text().await?;
            return Err(anyhow::anyhow!("Erreur API: {} - {}", status, error_text));
        }

        let data: PoolsResponse = response.json().await?;
        if !data.success {
            return Err(anyhow::anyhow!("API a retourné success: false"));
        }

        Ok(data.data)
    }

    pub async fn get_top_pools(&self) -> Result<Vec<PoolInfo>> {
        let major_pools = vec![
            "58oQChx4yWmvKdwLLZzBi4ChoCc2fqCUWBkwMihLYQo2",
            "7XawhbbxtsRcQA8KTkHT9f9nc6d69UwqCDh6U5EEbEmX",
            "AVs9TA4nWDzfPJE9gGVNJMVhcQy3V9PGazuz33BfG2RA",
        ];
        self.get_pools_by_ids(&major_pools).await
    }

    /// NOUVEL ENDPOINT découvert! /pools/info/list avec pagination et tri
    pub async fn get_pools_list(
        &self, 
        pool_type: &str,
        sort_field: &str,
        sort_type: &str,
        page_size: usize,
        page: usize
    ) -> Result<Vec<PoolInfo>> {
        let url = format!(
            "{}/pools/info/list?poolType={}&poolSortField={}&sortType={}&pageSize={}&page={}",
            RAYDIUM_API_BASE, pool_type, sort_field, sort_type, page_size.min(1000), page
        );
        println!("🔍 Requête API: {}", url);
        
        let response = self.client.get(&url).send().await?;
        let status = response.status();
        println!("📡 Status: {}", status);

        if !status.is_success() {
            let error_text = response.text().await?;
            return Err(anyhow::anyhow!("Erreur API: {} - {}", status, error_text));
        }

        // CHANGEMENT: Utiliser PoolsListResponse au lieu de PoolsResponse
        let response_data: PoolsListResponse = response.json().await?;
        if !response_data.success {
            return Err(anyhow::anyhow!("API a retourné success: false"));
        }

        Ok(response_data.data.data)  // data.data car c'est imbriqué
    }

    pub async fn get_top_pools_by_tvl(&self, limit: usize) -> Result<Vec<PoolInfo>> {
        println!("📥 Récupération des top {} pools par liquidité...", limit);
        self.get_pools_list("all", "liquidity", "desc", limit, 1).await
    }

    pub async fn get_top_pools_by_volume24h(&self, limit: usize) -> Result<Vec<PoolInfo>> {
        println!("📥 Récupération des top {} pools par volume 24h...", limit);
        self.get_pools_list("all", "volume24h", "desc", limit, 1).await
    }

    pub async fn get_top_standard_pools(&self, limit: usize) -> Result<Vec<PoolInfo>> {
        println!("📥 Récupération des top {} pools Standard AMM...", limit);
        self.get_pools_list("standard", "liquidity", "desc", limit, 1).await
    }

    pub async fn get_top_clmm_pools(&self, limit: usize) -> Result<Vec<PoolInfo>> {
        println!("📥 Récupération des top {} pools CLMM...", limit);
        self.get_pools_list("concentrated", "liquidity", "desc", limit, 1).await
    }

    /// Récupère les stats globales de Raydium (TVL + Volume 24h)
    pub async fn get_main_info(&self) -> Result<MainInfo> {
        let url = format!("{}/main/info", RAYDIUM_API_BASE);
        println!("🔍 Requête API: {}", url);
        
        let response = self.client.get(&url).send().await?;
        let status = response.status();
        println!("📡 Status: {}", status);

        if !status.is_success() {
            let error_text = response.text().await?;
            return Err(anyhow::anyhow!("Erreur API: {} - {}", status, error_text));
        }

        let data: MainInfo = response.json().await?;
        Ok(data)
    }

    /// Récupère l'historique de liquidité d'une pool (max 30 jours)
    pub async fn get_pool_liquidity_history(&self, pool_id: &str) -> Result<LiquidityHistory> {
        let url = format!("{}/pools/line/liquidity?id={}", RAYDIUM_API_BASE, pool_id);
        println!("🔍 Requête API: {}", url);
        
        let response = self.client.get(&url).send().await?;
        let status = response.status();
        println!("📡 Status: {}", status);

        if !status.is_success() {
            let error_text = response.text().await?;
            return Err(anyhow::anyhow!("Erreur API: {} - {}", status, error_text));
        }

        let data: LiquidityHistory = response.json().await?;
        Ok(data)
    }

    /// Récupère le temps de la chaîne Solana
    pub async fn get_chain_time(&self) -> Result<ChainTime> {
        let url = format!("{}/main/chain-time", RAYDIUM_API_BASE);
        println!("🔍 Requête API: {}", url);
        
        let response = self.client.get(&url).send().await?;
        let status = response.status();

        if !status.is_success() {
            let error_text = response.text().await?;
            return Err(anyhow::anyhow!("Erreur API: {} - {}", status, error_text));
        }

        let data: ChainTime = response.json().await?;
        Ok(data)
    }

    /// Récupère les prix de plusieurs tokens par leurs mint addresses
    pub async fn get_mint_prices(&self, mint_addresses: &[&str]) -> Result<MintPrices> {
        let mints = mint_addresses.join(",");
        let url = format!("{}/mint/price?mints={}", RAYDIUM_API_BASE, mints);
        println!("🔍 Requête API: {}", url);
        
        let response = self.client.get(&url).send().await?;
        let status = response.status();
        println!("📡 Status: {}", status);

        if !status.is_success() {
            let error_text = response.text().await?;
            return Err(anyhow::anyhow!("Erreur API: {} - {}", status, error_text));
        }

        let data: MintPrices = response.json().await?;
        Ok(data)
    }

    /// Récupère le prix d'un seul token
    pub async fn get_mint_price(&self, mint_address: &str) -> Result<Option<f64>> {
        let prices = self.get_mint_prices(&[mint_address]).await?;
        
        if let Some(price_str) = prices.get(mint_address) {
            match price_str.parse::<f64>() {
                Ok(price) => Ok(Some(price)),
                Err(_) => Ok(None),
            }
        } else {
            Ok(None)
        }
    }
}

impl Default for RaydiumApiClient {
    fn default() -> Self {
        Self::new()
    }
}
