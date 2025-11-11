pub mod api;
pub mod blockchain;
pub mod watcher;
pub mod amm_structures;
pub mod clmm_structures;

#[cfg(test)]
mod tests;

// Ré-exporter les types principaux pour faciliter l'utilisation
pub use api::{RaydiumApiClient, PoolInfo, MintInfo, DayStats};
pub use blockchain::{BlockchainClient, PoolInfoOnchain, PoolType};
pub use watcher::{PoolWatcher, PoolSnapshot, PriceChange};
pub use amm_structures::{AmmInfo, Fees, OutPutData};
pub use clmm_structures::ClmmPoolState;
