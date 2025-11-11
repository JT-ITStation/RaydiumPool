// Structures pour parser les données des pools Raydium AMM V4
// Basé sur l'IDL officiel Raydium

use anyhow::Result;
use solana_sdk::pubkey::Pubkey;
use std::convert::TryInto;

/// Structure représentant les frais d'une pool AMM
#[derive(Debug, Clone)]
pub struct Fees {
    pub min_separate_numerator: u64,
    pub min_separate_denominator: u64,
    pub trade_fee_numerator: u64,
    pub trade_fee_denominator: u64,
    pub pnl_numerator: u64,
    pub pnl_denominator: u64,
    pub swap_fee_numerator: u64,
    pub swap_fee_denominator: u64,
}

impl Fees {
    // Taille totale de la structure Fees en bytes
    pub const SIZE: usize = 64; // 8 * u64

    // Offsets pour chaque champ dans la structure Fees
    const MIN_SEPARATE_NUMERATOR_OFFSET: usize = 0;
    const MIN_SEPARATE_DENOMINATOR_OFFSET: usize = 8;
    const TRADE_FEE_NUMERATOR_OFFSET: usize = 16;
    const TRADE_FEE_DENOMINATOR_OFFSET: usize = 24;
    const PNL_NUMERATOR_OFFSET: usize = 32;
    const PNL_DENOMINATOR_OFFSET: usize = 40;
    const SWAP_FEE_NUMERATOR_OFFSET: usize = 48;
    const SWAP_FEE_DENOMINATOR_OFFSET: usize = 56;

    /// Parse les données Fees depuis un slice de bytes
    pub fn parse(data: &[u8]) -> Result<Self> {
        if data.len() < Self::SIZE {
            return Err(anyhow::anyhow!("Données insuffisantes pour Fees"));
        }

        Ok(Fees {
            min_separate_numerator: u64::from_le_bytes(
                data[Self::MIN_SEPARATE_NUMERATOR_OFFSET..Self::MIN_SEPARATE_NUMERATOR_OFFSET + 8]
                    .try_into()?,
            ),
            min_separate_denominator: u64::from_le_bytes(
                data[Self::MIN_SEPARATE_DENOMINATOR_OFFSET..Self::MIN_SEPARATE_DENOMINATOR_OFFSET + 8]
                    .try_into()?,
            ),
            trade_fee_numerator: u64::from_le_bytes(
                data[Self::TRADE_FEE_NUMERATOR_OFFSET..Self::TRADE_FEE_NUMERATOR_OFFSET + 8]
                    .try_into()?,
            ),
            trade_fee_denominator: u64::from_le_bytes(
                data[Self::TRADE_FEE_DENOMINATOR_OFFSET..Self::TRADE_FEE_DENOMINATOR_OFFSET + 8]
                    .try_into()?,
            ),
            pnl_numerator: u64::from_le_bytes(
                data[Self::PNL_NUMERATOR_OFFSET..Self::PNL_NUMERATOR_OFFSET + 8]
                    .try_into()?,
            ),
            pnl_denominator: u64::from_le_bytes(
                data[Self::PNL_DENOMINATOR_OFFSET..Self::PNL_DENOMINATOR_OFFSET + 8]
                    .try_into()?,
            ),
            swap_fee_numerator: u64::from_le_bytes(
                data[Self::SWAP_FEE_NUMERATOR_OFFSET..Self::SWAP_FEE_NUMERATOR_OFFSET + 8]
                    .try_into()?,
            ),
            swap_fee_denominator: u64::from_le_bytes(
                data[Self::SWAP_FEE_DENOMINATOR_OFFSET..Self::SWAP_FEE_DENOMINATOR_OFFSET + 8]
                    .try_into()?,
            ),
        })
    }
}

/// Structure contenant les données de sortie d'une pool AMM
#[derive(Debug, Clone)]
pub struct OutPutData {
    pub need_take_pnl_coin: u64,
    pub need_take_pnl_pc: u64,
    pub total_pnl_pc: u64,
    pub total_pnl_coin: u64,
    pub pool_open_time: u64,
    pub punish_pc_amount: u64,
    pub punish_coin_amount: u64,
    pub orderbook_to_init_time: u64,
    pub swap_coin_in_amount: u128,
    pub swap_pc_out_amount: u128,
    pub swap_take_pc_fee: u64,
    pub swap_pc_in_amount: u128,
    pub swap_coin_out_amount: u128,
    pub swap_take_coin_fee: u64,
}

impl OutPutData {
    // Taille totale de la structure OutPutData en bytes
    pub const SIZE: usize = 144; // 8*u64 + 4*u128 + 2*u64 = 64 + 64 + 16 = 144

    // Offsets pour chaque champ
    const NEED_TAKE_PNL_COIN_OFFSET: usize = 0;
    const NEED_TAKE_PNL_PC_OFFSET: usize = 8;
    const TOTAL_PNL_PC_OFFSET: usize = 16;
    const TOTAL_PNL_COIN_OFFSET: usize = 24;
    const POOL_OPEN_TIME_OFFSET: usize = 32;
    const PUNISH_PC_AMOUNT_OFFSET: usize = 40;
    const PUNISH_COIN_AMOUNT_OFFSET: usize = 48;
    const ORDERBOOK_TO_INIT_TIME_OFFSET: usize = 56;
    const SWAP_COIN_IN_AMOUNT_OFFSET: usize = 64;
    const SWAP_PC_OUT_AMOUNT_OFFSET: usize = 80;
    const SWAP_TAKE_PC_FEE_OFFSET: usize = 96;
    const SWAP_PC_IN_AMOUNT_OFFSET: usize = 104;
    const SWAP_COIN_OUT_AMOUNT_OFFSET: usize = 120;
    const SWAP_TAKE_COIN_FEE_OFFSET: usize = 136;

    /// Parse les données OutPutData depuis un slice de bytes
    pub fn parse(data: &[u8]) -> Result<Self> {
        if data.len() < Self::SIZE {
            return Err(anyhow::anyhow!("Données insuffisantes pour OutPutData"));
        }

        Ok(OutPutData {
            need_take_pnl_coin: u64::from_le_bytes(
                data[Self::NEED_TAKE_PNL_COIN_OFFSET..Self::NEED_TAKE_PNL_COIN_OFFSET + 8]
                    .try_into()?,
            ),
            need_take_pnl_pc: u64::from_le_bytes(
                data[Self::NEED_TAKE_PNL_PC_OFFSET..Self::NEED_TAKE_PNL_PC_OFFSET + 8]
                    .try_into()?,
            ),
            total_pnl_pc: u64::from_le_bytes(
                data[Self::TOTAL_PNL_PC_OFFSET..Self::TOTAL_PNL_PC_OFFSET + 8].try_into()?,
            ),
            total_pnl_coin: u64::from_le_bytes(
                data[Self::TOTAL_PNL_COIN_OFFSET..Self::TOTAL_PNL_COIN_OFFSET + 8].try_into()?,
            ),
            pool_open_time: u64::from_le_bytes(
                data[Self::POOL_OPEN_TIME_OFFSET..Self::POOL_OPEN_TIME_OFFSET + 8].try_into()?,
            ),
            punish_pc_amount: u64::from_le_bytes(
                data[Self::PUNISH_PC_AMOUNT_OFFSET..Self::PUNISH_PC_AMOUNT_OFFSET + 8]
                    .try_into()?,
            ),
            punish_coin_amount: u64::from_le_bytes(
                data[Self::PUNISH_COIN_AMOUNT_OFFSET..Self::PUNISH_COIN_AMOUNT_OFFSET + 8]
                    .try_into()?,
            ),
            orderbook_to_init_time: u64::from_le_bytes(
                data[Self::ORDERBOOK_TO_INIT_TIME_OFFSET..Self::ORDERBOOK_TO_INIT_TIME_OFFSET + 8]
                    .try_into()?,
            ),
            swap_coin_in_amount: u128::from_le_bytes(
                data[Self::SWAP_COIN_IN_AMOUNT_OFFSET..Self::SWAP_COIN_IN_AMOUNT_OFFSET + 16]
                    .try_into()?,
            ),
            swap_pc_out_amount: u128::from_le_bytes(
                data[Self::SWAP_PC_OUT_AMOUNT_OFFSET..Self::SWAP_PC_OUT_AMOUNT_OFFSET + 16]
                    .try_into()?,
            ),
            swap_take_pc_fee: u64::from_le_bytes(
                data[Self::SWAP_TAKE_PC_FEE_OFFSET..Self::SWAP_TAKE_PC_FEE_OFFSET + 8]
                    .try_into()?,
            ),
            swap_pc_in_amount: u128::from_le_bytes(
                data[Self::SWAP_PC_IN_AMOUNT_OFFSET..Self::SWAP_PC_IN_AMOUNT_OFFSET + 16]
                    .try_into()?,
            ),
            swap_coin_out_amount: u128::from_le_bytes(
                data[Self::SWAP_COIN_OUT_AMOUNT_OFFSET..Self::SWAP_COIN_OUT_AMOUNT_OFFSET + 16]
                    .try_into()?,
            ),
            swap_take_coin_fee: u64::from_le_bytes(
                data[Self::SWAP_TAKE_COIN_FEE_OFFSET..Self::SWAP_TAKE_COIN_FEE_OFFSET + 8]
                    .try_into()?,
            ),
        })
    }
}

/// Structure principale représentant une pool Raydium AMM V4
#[derive(Debug, Clone)]
pub struct AmmInfo {
    pub status: u64,
    pub nonce: u64,
    pub order_num: u64,
    pub depth: u64,
    pub coin_decimals: u64,
    pub pc_decimals: u64,
    pub state: u64,
    pub reset_flag: u64,
    pub min_size: u64,
    pub vol_max_cut_ratio: u64,
    pub amount_wave: u64,
    pub coin_lot_size: u64,
    pub pc_lot_size: u64,
    pub min_price_multiplier: u64,
    pub max_price_multiplier: u64,
    pub sys_decimal_value: u64,
    pub fees: Fees,
    pub output: OutPutData,
    pub token_coin: Pubkey,       // Vault pour le coin (base token)
    pub token_pc: Pubkey,          // Vault pour le pc (quote token)
    pub coin_mint: Pubkey,         // Mint address du coin
    pub pc_mint: Pubkey,           // Mint address du pc
    pub lp_mint: Pubkey,           // Mint address du LP token
    pub open_orders: Pubkey,
    pub market: Pubkey,            // Serum market
    pub serum_dex: Pubkey,
    pub target_orders: Pubkey,
    pub withdraw_queue: Pubkey,
    pub token_temp_lp: Pubkey,
    pub amm_owner: Pubkey,
    pub lp_amount: u64,
    pub client_order_id: u64,
}

impl AmmInfo {
    // Taille minimale attendue pour les données d'un compte AMM
    pub const MIN_SIZE: usize = 752;

    // Offsets de tous les champs dans la structure AmmInfo
    pub const STATUS_OFFSET: usize = 0;
    pub const NONCE_OFFSET: usize = 8;
    pub const ORDER_NUM_OFFSET: usize = 16;
    pub const DEPTH_OFFSET: usize = 24;
    pub const COIN_DECIMALS_OFFSET: usize = 32;
    pub const PC_DECIMALS_OFFSET: usize = 40;
    pub const STATE_OFFSET: usize = 48;
    pub const RESET_FLAG_OFFSET: usize = 56;
    pub const MIN_SIZE_OFFSET: usize = 64;
    pub const VOL_MAX_CUT_RATIO_OFFSET: usize = 72;
    pub const AMOUNT_WAVE_OFFSET: usize = 80;
    pub const COIN_LOT_SIZE_OFFSET: usize = 88;
    pub const PC_LOT_SIZE_OFFSET: usize = 96;
    pub const MIN_PRICE_MULTIPLIER_OFFSET: usize = 104;
    pub const MAX_PRICE_MULTIPLIER_OFFSET: usize = 112;
    pub const SYS_DECIMAL_VALUE_OFFSET: usize = 120;
    pub const FEES_OFFSET: usize = 128;
    pub const OUTPUT_DATA_OFFSET: usize = 192; // 128 + 64 (Fees::SIZE)
    pub const TOKEN_COIN_OFFSET: usize = 336; // 192 + 144 (OutPutData::SIZE)
    pub const TOKEN_PC_OFFSET: usize = 368;
    pub const COIN_MINT_OFFSET: usize = 400;
    pub const PC_MINT_OFFSET: usize = 432;
    pub const LP_MINT_OFFSET: usize = 464;
    pub const OPEN_ORDERS_OFFSET: usize = 496;
    pub const MARKET_OFFSET: usize = 528;
    pub const SERUM_DEX_OFFSET: usize = 560;
    pub const TARGET_ORDERS_OFFSET: usize = 592;
    pub const WITHDRAW_QUEUE_OFFSET: usize = 624;
    pub const TOKEN_TEMP_LP_OFFSET: usize = 656;
    pub const AMM_OWNER_OFFSET: usize = 688;
    pub const LP_AMOUNT_OFFSET: usize = 720;
    pub const CLIENT_ORDER_ID_OFFSET: usize = 728;

    /// Parse les données d'un compte AMM depuis un slice de bytes
    /// 
    /// # Arguments
    /// * `data` - Les bytes bruts du compte AMM
    /// 
    /// # Returns
    /// Un Result contenant l'AmmInfo parsée ou une erreur
    pub fn parse(data: &[u8]) -> Result<Self> {
        if data.len() < Self::MIN_SIZE {
            return Err(anyhow::anyhow!(
                "Données insuffisantes pour AmmInfo: {} bytes (minimum {})",
                data.len(),
                Self::MIN_SIZE
            ));
        }

        // Parse les champs u64 simples
        let status = u64::from_le_bytes(
            data[Self::STATUS_OFFSET..Self::STATUS_OFFSET + 8].try_into()?,
        );
        let nonce = u64::from_le_bytes(
            data[Self::NONCE_OFFSET..Self::NONCE_OFFSET + 8].try_into()?,
        );
        let order_num = u64::from_le_bytes(
            data[Self::ORDER_NUM_OFFSET..Self::ORDER_NUM_OFFSET + 8].try_into()?,
        );
        let depth = u64::from_le_bytes(
            data[Self::DEPTH_OFFSET..Self::DEPTH_OFFSET + 8].try_into()?,
        );
        let coin_decimals = u64::from_le_bytes(
            data[Self::COIN_DECIMALS_OFFSET..Self::COIN_DECIMALS_OFFSET + 8].try_into()?,
        );
        let pc_decimals = u64::from_le_bytes(
            data[Self::PC_DECIMALS_OFFSET..Self::PC_DECIMALS_OFFSET + 8].try_into()?,
        );
        let state = u64::from_le_bytes(
            data[Self::STATE_OFFSET..Self::STATE_OFFSET + 8].try_into()?,
        );
        let reset_flag = u64::from_le_bytes(
            data[Self::RESET_FLAG_OFFSET..Self::RESET_FLAG_OFFSET + 8].try_into()?,
        );
        let min_size = u64::from_le_bytes(
            data[Self::MIN_SIZE_OFFSET..Self::MIN_SIZE_OFFSET + 8].try_into()?,
        );
        let vol_max_cut_ratio = u64::from_le_bytes(
            data[Self::VOL_MAX_CUT_RATIO_OFFSET..Self::VOL_MAX_CUT_RATIO_OFFSET + 8].try_into()?,
        );
        let amount_wave = u64::from_le_bytes(
            data[Self::AMOUNT_WAVE_OFFSET..Self::AMOUNT_WAVE_OFFSET + 8].try_into()?,
        );
        let coin_lot_size = u64::from_le_bytes(
            data[Self::COIN_LOT_SIZE_OFFSET..Self::COIN_LOT_SIZE_OFFSET + 8].try_into()?,
        );
        let pc_lot_size = u64::from_le_bytes(
            data[Self::PC_LOT_SIZE_OFFSET..Self::PC_LOT_SIZE_OFFSET + 8].try_into()?,
        );
        let min_price_multiplier = u64::from_le_bytes(
            data[Self::MIN_PRICE_MULTIPLIER_OFFSET..Self::MIN_PRICE_MULTIPLIER_OFFSET + 8]
                .try_into()?,
        );
        let max_price_multiplier = u64::from_le_bytes(
            data[Self::MAX_PRICE_MULTIPLIER_OFFSET..Self::MAX_PRICE_MULTIPLIER_OFFSET + 8]
                .try_into()?,
        );
        let sys_decimal_value = u64::from_le_bytes(
            data[Self::SYS_DECIMAL_VALUE_OFFSET..Self::SYS_DECIMAL_VALUE_OFFSET + 8].try_into()?,
        );

        // Parse les structures imbriquées
        let fees = Fees::parse(&data[Self::FEES_OFFSET..Self::FEES_OFFSET + Fees::SIZE])?;
        let output = OutPutData::parse(
            &data[Self::OUTPUT_DATA_OFFSET..Self::OUTPUT_DATA_OFFSET + OutPutData::SIZE],
        )?;

        // Parse les Pubkeys
        let token_coin = Pubkey::new(&data[Self::TOKEN_COIN_OFFSET..Self::TOKEN_COIN_OFFSET + 32]);
        let token_pc = Pubkey::new(&data[Self::TOKEN_PC_OFFSET..Self::TOKEN_PC_OFFSET + 32]);
        let coin_mint = Pubkey::new(&data[Self::COIN_MINT_OFFSET..Self::COIN_MINT_OFFSET + 32]);
        let pc_mint = Pubkey::new(&data[Self::PC_MINT_OFFSET..Self::PC_MINT_OFFSET + 32]);
        let lp_mint = Pubkey::new(&data[Self::LP_MINT_OFFSET..Self::LP_MINT_OFFSET + 32]);
        let open_orders =
            Pubkey::new(&data[Self::OPEN_ORDERS_OFFSET..Self::OPEN_ORDERS_OFFSET + 32]);
        let market = Pubkey::new(&data[Self::MARKET_OFFSET..Self::MARKET_OFFSET + 32]);
        let serum_dex = Pubkey::new(&data[Self::SERUM_DEX_OFFSET..Self::SERUM_DEX_OFFSET + 32]);
        let target_orders =
            Pubkey::new(&data[Self::TARGET_ORDERS_OFFSET..Self::TARGET_ORDERS_OFFSET + 32]);
        let withdraw_queue =
            Pubkey::new(&data[Self::WITHDRAW_QUEUE_OFFSET..Self::WITHDRAW_QUEUE_OFFSET + 32]);
        let token_temp_lp =
            Pubkey::new(&data[Self::TOKEN_TEMP_LP_OFFSET..Self::TOKEN_TEMP_LP_OFFSET + 32]);
        let amm_owner = Pubkey::new(&data[Self::AMM_OWNER_OFFSET..Self::AMM_OWNER_OFFSET + 32]);

        // Parse les derniers u64
        let lp_amount = u64::from_le_bytes(
            data[Self::LP_AMOUNT_OFFSET..Self::LP_AMOUNT_OFFSET + 8].try_into()?,
        );
        let client_order_id = u64::from_le_bytes(
            data[Self::CLIENT_ORDER_ID_OFFSET..Self::CLIENT_ORDER_ID_OFFSET + 8].try_into()?,
        );

        Ok(AmmInfo {
            status,
            nonce,
            order_num,
            depth,
            coin_decimals,
            pc_decimals,
            state,
            reset_flag,
            min_size,
            vol_max_cut_ratio,
            amount_wave,
            coin_lot_size,
            pc_lot_size,
            min_price_multiplier,
            max_price_multiplier,
            sys_decimal_value,
            fees,
            output,
            token_coin,
            token_pc,
            coin_mint,
            pc_mint,
            lp_mint,
            open_orders,
            market,
            serum_dex,
            target_orders,
            withdraw_queue,
            token_temp_lp,
            amm_owner,
            lp_amount,
            client_order_id,
        })
    }
}
