use crate::amm_structures::AmmInfo;
use crate::clmm_structures::ClmmPoolState;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use solana_client::rpc_client::RpcClient;
use solana_sdk::{commitment_config::CommitmentConfig, pubkey::Pubkey};
use std::str::FromStr;
use std::fs::File;
use std::io::Write;


// Raydium AMM Program ID
pub const RAYDIUM_AMM_V4: &str = "675kPX9MHTjS2zt1qfr1NYHuzeLXfQM9H24wFSUt1Mp8";

// Raydium CLMM Program ID
pub const RAYDIUM_CLMM: &str = "CAMMCzo5YL8w4VFF8KVHrK22GGUsp5VTaW7grrKgrWqK";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClmmPoolInfo {
    pub bump: u8,
    pub amm_config: String,
    pub owner: String,
    pub token_mint_0: String,
    pub token_mint_1: String,
    pub token_vault_0: String,
    pub token_vault_1: String,
    pub observation_key: String,
    pub mint_decimals_0: u8,
    pub mint_decimals_1: u8,
    pub tick_spacing: u16,
    pub liquidity: u128,
    pub sqrt_price_x64: u128,
    pub tick_current: i32,
    pub fee_growth_global_0_x64: u128,
    pub fee_growth_global_1_x64: u128,
    pub protocol_fees_token_0: u64,
    pub protocol_fees_token_1: u64,
    pub status: u8,
    pub open_time: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PoolInfoOnchain {
    pub pool_address: String,
    pub base_mint: String,
    pub quote_mint: String,
    pub base_vault: String,
    pub quote_vault: String,
    pub base_reserve: u64,
    pub quote_reserve: u64,
    pub base_decimals: u8,
    pub quote_decimals: u8,
    pub lp_mint: String,
    pub pool_type: PoolType,
    // Nouvelles informations enrichies
    pub lp_supply: Option<u64>,
    pub open_time: Option<u64>,
    pub status: Option<u64>,
    pub swap_fee_numerator: Option<u64>,
    pub swap_fee_denominator: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum PoolType {
    AmmV4,
    Clmm,
}

pub struct BlockchainClient {
    rpc_client: RpcClient,
}

impl BlockchainClient {
    pub fn new(rpc_url: &str) -> Self {
        Self {
            rpc_client: RpcClient::new_with_commitment(
                rpc_url.to_string(),
                CommitmentConfig::confirmed(),
            ),
        }
    }

    /// Récupère les informations d'une pool AMM V4 en utilisant le parser basé sur l'IDL
    pub fn get_amm_pool_info(&self, pool_address: &str) -> Result<PoolInfoOnchain> {
        let pool_pubkey = Pubkey::from_str(pool_address)?;
        let account = self.rpc_client.get_account(&pool_pubkey)?;

        // Vérifier que le owner est bien le programme Raydium AMM V4
        let raydium_program = Pubkey::from_str(RAYDIUM_AMM_V4)?;
        if account.owner != raydium_program {
            return Err(anyhow::anyhow!("Not a Raydium AMM V4 pool"));
        }

        // Parser les données avec la structure basée sur l'IDL
        let amm_info = AmmInfo::parse(&account.data)?;

        // Récupérer les balances des vaults
        let coin_reserve = self.get_token_account_balance(&amm_info.token_coin)?;
        let pc_reserve = self.get_token_account_balance(&amm_info.token_pc)?;

        // Récupérer la supply du LP token
        let lp_supply = self.get_mint_info(&amm_info.lp_mint).ok().map(|(_, supply)| supply);

        Ok(PoolInfoOnchain {
            pool_address: pool_address.to_string(),
            base_mint: amm_info.coin_mint.to_string(),
            quote_mint: amm_info.pc_mint.to_string(),
            base_vault: amm_info.token_coin.to_string(),
            quote_vault: amm_info.token_pc.to_string(),
            base_reserve: coin_reserve,
            quote_reserve: pc_reserve,
            base_decimals: amm_info.coin_decimals as u8,
            quote_decimals: amm_info.pc_decimals as u8,
            lp_mint: amm_info.lp_mint.to_string(),
            pool_type: PoolType::AmmV4,
            lp_supply,
            open_time: Some(amm_info.output.pool_open_time),
            status: Some(amm_info.status),
            swap_fee_numerator: Some(amm_info.fees.swap_fee_numerator),
            swap_fee_denominator: Some(amm_info.fees.swap_fee_denominator),
        })
    }

    /// Récupère le balance d'un token account
    pub fn get_token_account_balance(&self, token_account: &Pubkey) -> Result<u64> {
        let account = self.rpc_client.get_account(token_account)?;
        
        if account.data.len() < 72 {
            return Err(anyhow::anyhow!("Invalid token account"));
        }

        let amount_bytes: [u8; 8] = account.data[64..72].try_into()?;
        Ok(u64::from_le_bytes(amount_bytes))
    }

    /// Vérifie si une pool est CLMM
    pub fn is_clmm_pool(&self, pool_address: &str) -> Result<bool> {
        // 1. Parse la Pubkey de la pool
        let pool_pubkey = Pubkey::from_str(pool_address)
            .map_err(|e| anyhow::anyhow!("Invalid pool address: {}", e))?;
        // 2. Récupère le compte
        let account = self.rpc_client.get_account(&pool_pubkey)
            .map_err(|e| anyhow::anyhow!("Failed to fetch account: {}", e))?;
        // 3. Parse la Pubkey du programme CLMM
        let clmm_program = Pubkey::from_str(RAYDIUM_CLMM)
            .map_err(|e| anyhow::anyhow!("Invalid CLMM program ID: {}", e))?;
        // 4. Compare les owners
        Ok(account.owner == clmm_program)
    }

    /// Détection automatique du type de pool
    pub fn get_pool_info_auto(&self, pool_address: &str) -> Result<PoolInfoOnchain> {
        if self.is_clmm_pool(pool_address)? {
            self.get_clmm_pool_info(pool_address)
        } else {
            self.get_amm_pool_info(pool_address)
        }
    }

    /// Sauvegarde les informations d'une pool CLMM dans un fichier JSON
    /// Utilise la structure ClmmPoolInfo pour sérialiser toutes les données brutes
    pub fn get_and_save_clmm_pool_info(&self, pool_address: &str, output_file: &str) -> Result<()> {
        let pool_pubkey = Pubkey::from_str(pool_address)
            .map_err(|e| anyhow::anyhow!("Invalid pool address: {}", e))?;

        let account = self.rpc_client.get_account(&pool_pubkey)
            .map_err(|e| anyhow::anyhow!("Failed to fetch account: {}", e))?;

        let clmm_program = Pubkey::from_str(RAYDIUM_CLMM)
            .map_err(|e| anyhow::anyhow!("Invalid CLMM program ID: {}", e))?;

        if account.owner != clmm_program {
            return Err(anyhow::anyhow!("Not a CLMM pool"));
        }

        // Parse avec la lib externe
        let clmm_state = ClmmPoolState::parse(&account.data)?;

        // Conversion vers ClmmPoolInfo pour sérialisation JSON
        let clmm_pool_info = ClmmPoolInfo {
            bump: clmm_state.bump,
            amm_config: clmm_state.amm_config.to_string(),
            owner: clmm_state.owner.to_string(),
            token_mint_0: clmm_state.token_mint_0.to_string(),
            token_mint_1: clmm_state.token_mint_1.to_string(),
            token_vault_0: clmm_state.token_vault_0.to_string(),
            token_vault_1: clmm_state.token_vault_1.to_string(),
            observation_key: clmm_state.observation_key.to_string(),
            mint_decimals_0: clmm_state.mint_decimals_0,
            mint_decimals_1: clmm_state.mint_decimals_1,
            tick_spacing: clmm_state.tick_spacing,
            liquidity: clmm_state.liquidity,
            sqrt_price_x64: clmm_state.sqrt_price_x64,
            tick_current: clmm_state.tick_current,
            fee_growth_global_0_x64: clmm_state.fee_growth_global_0_x64,
            fee_growth_global_1_x64: clmm_state.fee_growth_global_1_x64,
            protocol_fees_token_0: clmm_state.protocol_fees_token_0,
            protocol_fees_token_1: clmm_state.protocol_fees_token_1,
            status: clmm_state.status,
            open_time: clmm_state.open_time,
        };

        let json_data = serde_json::to_string_pretty(&clmm_pool_info)
            .map_err(|e| anyhow::anyhow!("Failed to serialize to JSON: {}", e))?;

        let mut file = File::create(output_file)
            .map_err(|e| anyhow::anyhow!("Failed to create file: {}", e))?;

        file.write_all(json_data.as_bytes())
            .map_err(|e| anyhow::anyhow!("Failed to write to file: {}", e))?;

        Ok(())
    }
    
    /// Récupère les infos d'une pool CLMM en utilisant le parser basé sur l'IDL (lib externe)
    pub fn get_clmm_pool_info(&self, pool_address: &str) -> Result<PoolInfoOnchain> {
        let pool_pubkey = Pubkey::from_str(pool_address)?;
        let account = self.rpc_client.get_account(&pool_pubkey)?;

        // Vérifier que le owner est bien le programme CLMM
        let clmm_program = Pubkey::from_str(RAYDIUM_CLMM)?;
        if account.owner != clmm_program {
            return Err(anyhow::anyhow!("Not a CLMM pool"));
        }

        // Sauvegarder les données complètes dans un fichier JSON (optionnel mais utile pour debug)
        let _ = self.get_and_save_clmm_pool_info(pool_address, "clmm_pool_info.json");

        // Parser les données avec la structure basée sur l'IDL (lib externe)
        let clmm_state = ClmmPoolState::parse(&account.data)?;

        // Récupérer les balances des vaults directement depuis la structure parsée
        let reserve_0 = self.get_token_account_balance(&clmm_state.token_vault_0)?;
        let reserve_1 = self.get_token_account_balance(&clmm_state.token_vault_1)?;

        // Les decimals sont déjà dans la structure
        let decimals_0 = clmm_state.mint_decimals_0;
        let decimals_1 = clmm_state.mint_decimals_1;

        Ok(PoolInfoOnchain {
            pool_address: pool_address.to_string(),
            base_mint: clmm_state.token_mint_0.to_string(),
            quote_mint: clmm_state.token_mint_1.to_string(),
            base_vault: clmm_state.token_vault_0.to_string(),
            quote_vault: clmm_state.token_vault_1.to_string(),
            base_reserve: reserve_0,
            quote_reserve: reserve_1,
            base_decimals: decimals_0,
            quote_decimals: decimals_1,
            lp_mint: "N/A for CLMM".to_string(),
            pool_type: PoolType::Clmm,
            lp_supply: None,
            open_time: Some(clmm_state.open_time),
            status: Some(clmm_state.status as u64),
            swap_fee_numerator: None, // Nécessite de lire le AmmConfig
            swap_fee_denominator: None,
        })
    }

    /// Récupère les infos d'un mint
    pub fn get_mint_info(&self, mint: &Pubkey) -> Result<(u8, u64)> {
        let account = self.rpc_client.get_account(mint)?;
        
        if account.data.len() < 82 {
            return Err(anyhow::anyhow!("Invalid mint"));
        }

        let decimals = account.data[44];
        let supply_bytes: [u8; 8] = account.data[36..44].try_into()?;
        let supply = u64::from_le_bytes(supply_bytes);

        Ok((decimals, supply))
    }

    /// Calcule le prix
    pub fn calculate_price(&self, pool: &PoolInfoOnchain) -> f64 {
        if pool.base_reserve == 0 {
            return 0.0;
        }

        let base_adjusted = pool.base_reserve as f64 / 10_f64.powi(pool.base_decimals as i32);
        let quote_adjusted = pool.quote_reserve as f64 / 10_f64.powi(pool.quote_decimals as i32);

        quote_adjusted / base_adjusted
    }
}
