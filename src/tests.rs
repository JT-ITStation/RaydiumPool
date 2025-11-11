#[cfg(test)]
mod tests {
    use crate::blockchain::{BlockchainClient, PoolInfoOnchain, PoolType};

    #[test]
    fn test_calculate_price() {
        let pool = PoolInfoOnchain {
            pool_address: "test".to_string(),
            base_mint: "test".to_string(),
            quote_mint: "test".to_string(),
            base_vault: "test".to_string(),
            quote_vault: "test".to_string(),
            base_reserve: 1_000_000,
            quote_reserve: 2_000_000,
            base_decimals: 6,
            quote_decimals: 6,
            lp_mint: "test".to_string(),
            pool_type: PoolType::AmmV4,
        };
        
        let rpc_url = "https://mainnet.helius-rpc.com/?api-key=ba8913f5-64f5-4bae-8b45-f4db7548e156";
        let client = BlockchainClient::new(rpc_url);
        let price = client.calculate_price(&pool);
        
        assert_eq!(price, 2.0);
    }

    #[test]
    fn test_pool_type_serialization() {
        use crate::blockchain::PoolType;
        
        let pool_type = PoolType::AmmV4;
        let json = serde_json::to_string(&pool_type).unwrap();
        assert_eq!(json, r#""AmmV4""#);
    }
}
