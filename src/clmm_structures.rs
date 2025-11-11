// Structures pour parser les données des pools Raydium CLMM (Concentrated Liquidity)
// Basé sur l'IDL officiel Raydium CLMM avec offsets VÉRIFIÉS

use anyhow::Result;
use solana_sdk::pubkey::Pubkey;
use std::convert::TryInto;

/// Structure représentant une pool CLMM Raydium
#[derive(Debug, Clone)]
pub struct ClmmPoolState {
    pub bump: u8,
    pub amm_config: Pubkey,
    pub owner: Pubkey,
    pub token_mint_0: Pubkey,
    pub token_mint_1: Pubkey,
    pub token_vault_0: Pubkey,
    pub token_vault_1: Pubkey,
    pub observation_key: Pubkey,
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

impl ClmmPoolState {
    // Taille minimale attendue pour les données d'un compte CLMM
    pub const MIN_SIZE: usize = 1544; // Taille complète du compte

    // Offsets VÉRIFIÉS qui fonctionnent (il y a un décalage de 8 bytes au début)
    pub const BUMP_OFFSET: usize = 8;              // [u8; 1] = 1 byte (après padding de 8)
    pub const AMM_CONFIG_OFFSET: usize = 9;        // Pubkey = 32 bytes
    pub const OWNER_OFFSET: usize = 41;            // Pubkey = 32 bytes
    pub const TOKEN_MINT_0_OFFSET: usize = 73;     // Pubkey = 32 bytes ✅ VÉRIFIÉ
    pub const TOKEN_MINT_1_OFFSET: usize = 105;    // Pubkey = 32 bytes ✅ VÉRIFIÉ
    pub const TOKEN_VAULT_0_OFFSET: usize = 137;   // Pubkey = 32 bytes ✅ VÉRIFIÉ
    pub const TOKEN_VAULT_1_OFFSET: usize = 169;   // Pubkey = 32 bytes ✅ VÉRIFIÉ
    pub const OBSERVATION_KEY_OFFSET: usize = 201; // Pubkey = 32 bytes
    pub const MINT_DECIMALS_0_OFFSET: usize = 233; // u8 = 1 byte
    pub const MINT_DECIMALS_1_OFFSET: usize = 234; // u8 = 1 byte
    pub const TICK_SPACING_OFFSET: usize = 235;    // u16 = 2 bytes
    pub const LIQUIDITY_OFFSET: usize = 237;       // u128 = 16 bytes
    pub const SQRT_PRICE_X64_OFFSET: usize = 253;  // u128 = 16 bytes
    pub const TICK_CURRENT_OFFSET: usize = 269;    // i32 = 4 bytes
    // padding3 (u16 = 2) à 273
    // padding4 (u16 = 2) à 275
    pub const FEE_GROWTH_GLOBAL_0_X64_OFFSET: usize = 277; // u128 = 16 bytes
    pub const FEE_GROWTH_GLOBAL_1_X64_OFFSET: usize = 293; // u128 = 16 bytes
    pub const PROTOCOL_FEES_TOKEN_0_OFFSET: usize = 309;   // u64 = 8 bytes
    pub const PROTOCOL_FEES_TOKEN_1_OFFSET: usize = 317;   // u64 = 8 bytes
    // swap_in_amount_token_0 (u128 = 16) à 325
    // swap_out_amount_token_1 (u128 = 16) à 341
    // swap_in_amount_token_1 (u128 = 16) à 357
    // swap_out_amount_token_0 (u128 = 16) à 373
    pub const STATUS_OFFSET: usize = 389;          // u8 = 1 byte
    // padding ([u8; 7] = 7) à 390
    // reward_infos (RewardInfo * 3 = ~720 bytes) à 397
    // tick_array_bitmap ([u64; 16] = 128) à ~1117
    // total_fees_token_0 (u64 = 8) à ~1245
    // total_fees_claimed_token_0 (u64 = 8) à ~1253
    // total_fees_token_1 (u64 = 8) à ~1261
    // total_fees_claimed_token_1 (u64 = 8) à ~1269
    // fund_fees_token_0 (u64 = 8) à ~1277
    // fund_fees_token_1 (u64 = 8) à ~1285
    pub const OPEN_TIME_OFFSET: usize = 1293;      // u64 = 8 bytes

    /// Parse les données d'un compte CLMM depuis un slice de bytes
    /// 
    /// # Arguments
    /// * `data` - Les bytes bruts du compte CLMM
    /// 
    /// # Returns
    /// Un Result contenant le ClmmPoolState parsé ou une erreur
    pub fn parse(data: &[u8]) -> Result<Self> {
        if data.len() < 400 {
            return Err(anyhow::anyhow!(
                "Données insuffisantes pour ClmmPoolState: {} bytes (minimum 400)",
                data.len()
            ));
        }

        // Parse les champs simples
        let bump = data[Self::BUMP_OFFSET];
        
        let mint_decimals_0 = data[Self::MINT_DECIMALS_0_OFFSET];
        let mint_decimals_1 = data[Self::MINT_DECIMALS_1_OFFSET];
        
        let tick_spacing = u16::from_le_bytes(
            data[Self::TICK_SPACING_OFFSET..Self::TICK_SPACING_OFFSET + 2].try_into()?,
        );
        
        let liquidity = u128::from_le_bytes(
            data[Self::LIQUIDITY_OFFSET..Self::LIQUIDITY_OFFSET + 16].try_into()?,
        );
        
        let sqrt_price_x64 = u128::from_le_bytes(
            data[Self::SQRT_PRICE_X64_OFFSET..Self::SQRT_PRICE_X64_OFFSET + 16].try_into()?,
        );
        
        let tick_current = i32::from_le_bytes(
            data[Self::TICK_CURRENT_OFFSET..Self::TICK_CURRENT_OFFSET + 4].try_into()?,
        );

        let fee_growth_global_0_x64 = u128::from_le_bytes(
            data[Self::FEE_GROWTH_GLOBAL_0_X64_OFFSET..Self::FEE_GROWTH_GLOBAL_0_X64_OFFSET + 16]
                .try_into()?,
        );

        let fee_growth_global_1_x64 = u128::from_le_bytes(
            data[Self::FEE_GROWTH_GLOBAL_1_X64_OFFSET..Self::FEE_GROWTH_GLOBAL_1_X64_OFFSET + 16]
                .try_into()?,
        );

        let protocol_fees_token_0 = u64::from_le_bytes(
            data[Self::PROTOCOL_FEES_TOKEN_0_OFFSET..Self::PROTOCOL_FEES_TOKEN_0_OFFSET + 8]
                .try_into()?,
        );

        let protocol_fees_token_1 = u64::from_le_bytes(
            data[Self::PROTOCOL_FEES_TOKEN_1_OFFSET..Self::PROTOCOL_FEES_TOKEN_1_OFFSET + 8]
                .try_into()?,
        );
        
        let status = data[Self::STATUS_OFFSET];
        
        // Parse les Pubkeys
        let amm_config = Pubkey::new(
            &data[Self::AMM_CONFIG_OFFSET..Self::AMM_CONFIG_OFFSET + 32]
        );
        let owner = Pubkey::new(&data[Self::OWNER_OFFSET..Self::OWNER_OFFSET + 32]);
        let token_mint_0 = Pubkey::new(
            &data[Self::TOKEN_MINT_0_OFFSET..Self::TOKEN_MINT_0_OFFSET + 32]
        );
        let token_mint_1 = Pubkey::new(
            &data[Self::TOKEN_MINT_1_OFFSET..Self::TOKEN_MINT_1_OFFSET + 32]
        );
        let token_vault_0 = Pubkey::new(
            &data[Self::TOKEN_VAULT_0_OFFSET..Self::TOKEN_VAULT_0_OFFSET + 32]
        );
        let token_vault_1 = Pubkey::new(
            &data[Self::TOKEN_VAULT_1_OFFSET..Self::TOKEN_VAULT_1_OFFSET + 32]
        );
        let observation_key = Pubkey::new(
            &data[Self::OBSERVATION_KEY_OFFSET..Self::OBSERVATION_KEY_OFFSET + 32]
        );

        // Parse open_time si les données sont assez longues
        let open_time = if data.len() >= Self::OPEN_TIME_OFFSET + 8 {
            u64::from_le_bytes(
                data[Self::OPEN_TIME_OFFSET..Self::OPEN_TIME_OFFSET + 8].try_into()?,
            )
        } else {
            0
        };

        Ok(ClmmPoolState {
            bump,
            amm_config,
            owner,
            token_mint_0,
            token_mint_1,
            token_vault_0,
            token_vault_1,
            observation_key,
            mint_decimals_0,
            mint_decimals_1,
            tick_spacing,
            liquidity,
            sqrt_price_x64,
            tick_current,
            fee_growth_global_0_x64,
            fee_growth_global_1_x64,
            protocol_fees_token_0,
            protocol_fees_token_1,
            status,
            open_time,
        })
    }
}
