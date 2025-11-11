use crate::blockchain::{BlockchainClient, PoolInfoOnchain};
use anyhow::Result;
use chrono::Local;
use colored::*;
use std::time::Duration;
use tokio::time::sleep;

#[derive(Debug, Clone)]
pub struct PoolSnapshot {
    pub timestamp: String,
    pub pool_info: PoolInfoOnchain,
    pub price: f64,
}

#[derive(Debug)]
pub struct PriceChange {
    pub old_price: f64,
    pub new_price: f64,
    pub change_percent: f64,
}

pub struct PoolWatcher {
    blockchain_client: BlockchainClient,
    pool_address: String,
    interval_seconds: u64,
    previous_snapshot: Option<PoolSnapshot>,
}

impl PoolWatcher {
    pub fn new(rpc_url: &str, pool_address: &str, interval_seconds: u64) -> Self {
        Self {
            blockchain_client: BlockchainClient::new(rpc_url),
            pool_address: pool_address.to_string(),
            interval_seconds,
            previous_snapshot: None,
        }
    }

    pub async fn watch(&mut self) -> Result<()> {
        println!("{}", "=".repeat(80).bright_blue());
        println!("{}", format!("🔍 Surveillance: {}", self.pool_address).bright_cyan());
        println!("{}", format!("⏱️  Intervalle: {}s", self.interval_seconds).bright_cyan());
        println!("{}", "=".repeat(80).bright_blue());

        loop {
            if let Err(e) = self.fetch_and_display().await {
                eprintln!("{}", format!("❌ Erreur: {}", e).red());
            }
            sleep(Duration::from_secs(self.interval_seconds)).await;
        }
    }

    async fn fetch_and_display(&mut self) -> Result<()> {
        let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
        let pool_info = self.blockchain_client.get_pool_info_auto(&self.pool_address)?;
        let price = self.blockchain_client.calculate_price(&pool_info);

        let snapshot = PoolSnapshot { timestamp, pool_info, price };

        println!("\n{}", format!("📅 {}", snapshot.timestamp).bright_yellow());
        println!("{} {:?}", "Type:".bright_white(), snapshot.pool_info.pool_type);
        println!("{} {:.8}", "💰 Prix:".bright_white(), snapshot.price);

        if let Some(ref previous) = self.previous_snapshot {
            self.display_changes(previous, &snapshot)?;
        }

        self.previous_snapshot = Some(snapshot);
        Ok(())
    }

    fn display_changes(&self, old: &PoolSnapshot, new: &PoolSnapshot) -> Result<()> {
        let change_percent = if old.price != 0.0 {
            ((new.price - old.price) / old.price) * 100.0
        } else {
            0.0
        };

        let arrow = if change_percent > 0.0 { "📈".green() }
                    else if change_percent < 0.0 { "📉".red() }
                    else { "➡️".white() };

        let change_color = if change_percent > 0.0 {
            format!("{:+.2}%", change_percent).green()
        } else if change_percent < 0.0 {
            format!("{:+.2}%", change_percent).red()
        } else {
            format!("{:+.2}%", change_percent).white()
        };

        println!("{} {}", arrow, change_color);
        Ok(())
    }
}

pub async fn watch_pool_simple(rpc_url: &str, pool_address: &str, interval: u64) -> Result<()> {
    let client = BlockchainClient::new(rpc_url);
    let mut last_price: Option<f64> = None;

    println!("{}", format!("🔍 Surveillance de {}", pool_address).bright_cyan());

    loop {
        match client.get_pool_info_auto(pool_address) {
            Ok(pool_info) => {
                let price = client.calculate_price(&pool_info);
                let timestamp = Local::now().format("%H:%M:%S");

                let price_display = if let Some(last) = last_price {
                    if price > last { format!("{:.8} 📈", price).green() }
                    else if price < last { format!("{:.8} 📉", price).red() }
                    else { format!("{:.8} ➡️", price).white() }
                } else {
                    format!("{:.8}", price).white()
                };

                println!("[{}] {}", timestamp, price_display);
                last_price = Some(price);
            }
            Err(e) => eprintln!("{}", format!("❌ Erreur: {}", e).red()),
        }

        sleep(Duration::from_secs(interval)).await;
    }
}
