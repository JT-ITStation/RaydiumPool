// Script pour trouver les vrais offsets dans les données CLMM
use solana_sdk::pubkey::Pubkey;
use std::str::FromStr;

fn main() {
    // Les Pubkeys qu'on cherche
    let sol_mint = Pubkey::from_str("So11111111111111111111111111111111111111112").unwrap();
    let usdc_mint = Pubkey::from_str("EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v").unwrap();
    let vault_0 = Pubkey::from_str("4ct7br2vTPzfdmY3S5HLtTxcGSBfn6pnw98hsS6v359A").unwrap();
    let vault_1 = Pubkey::from_str("5it83u57VRrVgc51oNV19TTmAJuffPx5GtGwQr7gQNUo").unwrap();
    
    println!("SOL mint bytes: {:?}", sol_mint.to_bytes());
    println!("USDC mint bytes: {:?}", usdc_mint.to_bytes());
    println!("Vault 0 bytes: {:?}", vault_0.to_bytes());
    println!("Vault 1 bytes: {:?}", vault_1.to_bytes());
    
    // Raw data (base64 décodé)
    // Chercher manuellement les offsets...
}
