// Test simple pour vérifier le parsing des structures AMM
// Compile avec: rustc --edition 2021 test_amm_parse.rs

use std::convert::TryInto;

// Structure Fees simplifiée pour test
#[derive(Debug)]
struct Fees {
    min_separate_numerator: u64,
}

impl Fees {
    const SIZE: usize = 64;
    
    fn parse(data: &[u8]) -> Result<Self, String> {
        if data.len() < Self::SIZE {
            return Err("Données insuffisantes".to_string());
        }
        
        let min_separate_numerator = u64::from_le_bytes(
            data[0..8].try_into().map_err(|e| format!("Erreur: {:?}", e))?
        );
        
        Ok(Fees { min_separate_numerator })
    }
}

fn main() {
    // Créer des données de test (64 bytes de zéros)
    let test_data = vec![0u8; 64];
    
    match Fees::parse(&test_data) {
        Ok(fees) => println!("✅ Parsing OK! min_separate_numerator = {}", fees.min_separate_numerator),
        Err(e) => println!("❌ Erreur: {}", e),
    }
}
