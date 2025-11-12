// Utiliser la library au lieu de redéclarer les modules
use raydium_pool_info::api;
use raydium_pool_info::blockchain;
use raydium_pool_info::watcher;

use anyhow::Result;
use colored::*;
use dotenv::dotenv;
use std::env;

// Fonction helper pour formater la TVL
fn format_tvl(tvl: f64) -> String {
    if tvl >= 1_000_000_000.0 {
        format!("${:.2}B", tvl / 1_000_000_000.0)
    } else if tvl >= 1_000_000.0 {
        format!("${:.2}M", tvl / 1_000_000.0)
    } else if tvl >= 1_000.0 {
        format!("${:.2}K", tvl / 1_000.0)
    } else {
        format!("${:.2}", tvl)
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    dotenv().ok(); // Charge le fichier .env
    let rpc_url = env::var("SOLANA_RPC_URL")
        .unwrap_or_else(|_| "https://api.mainnet-beta.solana.com".to_string());
    println!("{}", "🔗 RPC URL: ".bright_yellow().to_string() + &rpc_url);
    
    if args.len() < 2 {
        print_menu();
        return Ok(());
    }

    match args[1].as_str() {
        "api" => run_api_examples().await?,
        "blockchain" => {
            if args.len() < 3 {
                println!("{}", "❌ Usage: raydium_cli blockchain <pool_address>".red());
                return Ok(());
            }
            run_blockchain_example(&rpc_url, &args[2]).await?;
        }
        "watch" => {
            if args.len() < 3 {
                println!("{}", "❌ Usage: raydium_cli watch <pool_address> [interval]".red());
                return Ok(());
            }
            let interval = if args.len() >= 4 { args[3].parse().unwrap_or(10) } else { 10 };
            watcher::watch_pool_simple(&rpc_url, &args[2], interval).await?;
        }
        "search" => {
            if args.len() < 3 {
                println!("{}", "❌ Usage: raydium_cli search <mint_address>".red());
                return Ok(());
            }
            run_search(&args[2]).await?;
        }
        "top" => run_top_pools().await?,
        "top-real" => {
            let limit = if args.len() >= 3 { args[2].parse().unwrap_or(20) } else { 20 };
            run_top_pools_real(limit).await?;
        }
        "help" => print_menu(),
        _ => {
            println!("{}", format!("❌ Commande inconnue: {}", args[1]).red());
            print_menu();
        }
    }

    Ok(())
}

fn print_menu() {
    println!("{}", "=".repeat(80).bright_blue());
    println!("{}", "🚀 Raydium Pool Info - Menu".bright_cyan().bold());
    println!("{}", "=".repeat(80).bright_blue());
    println!();
    println!("{} {}", "api".bright_green(), "- Exemples API Raydium V3".white());
    println!("{} {}", "blockchain <pool>".bright_green(), "- Info blockchain directe".white());
    println!("{} {}", "watch <pool> [interval]".bright_green(), "- Surveillance temps réel".white());
    println!("{} {}", "search <mint_address>".bright_green(), "- Rechercher pools par mint".white());
    println!("{} {}", "top".bright_green(), "- Top 3 pools majeures (rapide)".white());
    println!("{} {}", "top-real [limit]".bright_green(), "- Top N pools par TVL (rapide et précis)".white());
    println!("{} {}", "help".bright_green(), "- Afficher ce menu".white());
    println!();
    println!("{}", "=".repeat(80).bright_blue());
}

async fn run_api_examples() -> Result<()> {
    use api::RaydiumApiClient;

    println!("{}", "🌐 API Raydium V3".bright_cyan().bold());
    let client = RaydiumApiClient::new();

    println!("\n📊 Test 1: Récupération d'une pool SOL/USDC connue...");
    match client.get_pool_by_id("58oQChx4yWmvKdwLLZzBi4ChoCc2fqCUWBkwMihLYQo2").await {
        Ok(pool) => {
            println!("\n✅ Pool trouvée:");
            println!("  {} {}", "ID:".bright_white(), pool.id);
            println!("  {} {}", "Type:".bright_white(), pool.pool_type.as_ref().unwrap_or(&"N/A".to_string()));
            println!("  {} {} ({})", 
                "Mint A:".bright_white(),
                pool.mint_a.symbol.as_ref().unwrap_or(&"?".to_string()).bright_yellow(), 
                pool.mint_a.address
            );
            println!("  {} {} ({})", 
                "Mint B:".bright_white(),
                pool.mint_b.symbol.as_ref().unwrap_or(&"?".to_string()).bright_yellow(), 
                pool.mint_b.address
            );
            if let Some(tvl) = pool.tvl {
                println!("  {} {}", "TVL:".bright_white(), format_tvl(tvl).bright_green());
            }
            if let Some(price) = pool.price {
                println!("  {} {:.6}", "Prix:".bright_white(), price);
            }
        }
        Err(e) => println!("{}", format!("❌ Erreur: {}", e).red()),
    }

    println!("\n📊 Test 2: Top pools majeures...");
    match client.get_top_pools().await {
        Ok(pools) => {
            for (i, pool) in pools.iter().enumerate() {
                println!("\n  {}. {} / {}", 
                    i + 1,
                    pool.mint_a.symbol.as_ref().unwrap_or(&"?".to_string()).bright_yellow(),
                    pool.mint_b.symbol.as_ref().unwrap_or(&"?".to_string()).bright_yellow()
                );
                println!("     {} {}", "ID:".bright_white(), pool.id);
                if let Some(tvl) = pool.tvl {
                    println!("     {} {}", "TVL:".bright_white(), format_tvl(tvl).bright_green());
                }
            }
        }
        Err(e) => println!("{}", format!("❌ Erreur: {}", e).red()),
    }

    Ok(())
}

async fn run_blockchain_example(rpc_url: &str, pool_address: &str) -> Result<()> {
    use blockchain::BlockchainClient;

    println!("{}", "⛓️  Blockchain".bright_cyan().bold());
    let client = BlockchainClient::new(rpc_url);
    
    match client.get_pool_info_auto(pool_address) {
        Ok(pool) => {
            println!("\n{}", "=".repeat(80).bright_blue());
            println!("{} {}", "✅ Pool Type:".bright_green().bold(), format!("{:?}", pool.pool_type).bright_yellow());
            println!("{}", "=".repeat(80).bright_blue());
            
            // Informations générales
            println!("\n{}", "📊 Informations Générales".bright_cyan().bold());
            println!("  {} {}", "Pool Address:".bright_white(), pool.pool_address);
            println!("  {} {}", "Base Mint:".bright_white(), pool.base_mint);
            println!("  {} {}", "Quote Mint:".bright_white(), pool.quote_mint);
            println!("  {} {}", "LP Mint:".bright_white(), pool.lp_mint);
            
            // Réserves et liquidité
            println!("\n{}", "💰 Réserves & Liquidité".bright_cyan().bold());
            let base_amount = pool.base_reserve as f64 / 10_f64.powi(pool.base_decimals as i32);
            let quote_amount = pool.quote_reserve as f64 / 10_f64.powi(pool.quote_decimals as i32);
            println!("  {} {:.6} (raw: {})", "Base Reserve:".bright_white(), base_amount, pool.base_reserve);
            println!("  {} {:.6} (raw: {})", "Quote Reserve:".bright_white(), quote_amount, pool.quote_reserve);
            println!("  {} {} / {}", "Decimals:".bright_white(), pool.base_decimals, pool.quote_decimals);
            
            if let Some(supply) = pool.lp_supply {
                println!("  {} {}", "LP Supply:".bright_white(), supply);
            }
            
            // Prix
            println!("\n{}", "💵 Prix".bright_cyan().bold());
            let price = client.calculate_price(&pool);
            println!("  {} {:.8}", "Prix actuel:".bright_white(), price.to_string().bright_yellow().bold());
            
            // Informations supplémentaires (AMM only)
            if pool.pool_type == blockchain::PoolType::AmmV4 {
                println!("\n{}", "⚙️  Paramètres AMM".bright_cyan().bold());
                
                if let Some(status) = pool.status {
                    let status_str = match status {
                        0 => "Uninitialized",
                        1 => "Initialized",
                        2 => "Disabled",
                        3 => "WithdrawOnly",
                        4 => "LiquidityOnly",
                        5 => "WaitingForStart",
                        6 => "SwapOnly",
                        7 => "Running",
                        _ => "Unknown",
                    };
                    println!("  {} {} (code: {})", "Status:".bright_white(), status_str.bright_yellow(), status);
                }
                
                if let (Some(num), Some(denom)) = (pool.swap_fee_numerator, pool.swap_fee_denominator) {
                    let fee_pct = (num as f64 / denom as f64) * 100.0;
                    println!("  {} {:.4}% ({}/{})", "Swap Fee:".bright_white(), fee_pct, num, denom);
                }
                
                if let Some(open_time) = pool.open_time {
                    if open_time > 0 {
                        use chrono::{DateTime, Utc};
                        let dt = DateTime::<Utc>::from_timestamp(open_time as i64, 0)
                            .unwrap_or_else(|| Utc::now());
                        println!("  {} {}", "Open Time:".bright_white(), dt.format("%Y-%m-%d %H:%M:%S UTC"));
                    }
                }
            }
            
            println!("\n{}", "=".repeat(80).bright_blue());
        }
        Err(e) => println!("{}", format!("❌ {}", e).red()),
    }

    Ok(())
}

async fn run_search(query: &str) -> Result<()> {
    use api::RaydiumApiClient;

    println!("{}", format!("🔍 Recherche de pools contenant: {}", query).bright_cyan());
    let client = RaydiumApiClient::new();

    // Si c'est une adresse de mint (commence par une lettre et fait ~44 caractères)
    if query.len() > 30 && query.chars().all(|c| c.is_alphanumeric()) {
        println!("📌 Recherche par adresse de mint...");
        match client.get_pools_by_mint(query).await {
            Ok(pools) => {
                println!("\n✅ {} pool(s) trouvée(s):", pools.len());
                for (i, pool) in pools.iter().take(10).enumerate() {
                    println!("\n  {}. {} / {}", 
                        i + 1,
                        pool.mint_a.symbol.as_ref().unwrap_or(&"?".to_string()).bright_yellow(),
                        pool.mint_b.symbol.as_ref().unwrap_or(&"?".to_string()).bright_yellow()
                    );
                    println!("     {} {}", "ID:".bright_white(), pool.id);
                    if let Some(tvl) = pool.tvl {
                        println!("     {} {}", "TVL:".bright_white(), format_tvl(tvl).bright_green());
                    }
                }
            }
            Err(e) => println!("{}", format!("❌ {}", e).red()),
        }
    } else {
        println!("{}", "ℹ️  Pour rechercher, utilisez une adresse de mint token Solana".yellow());
        println!("   {} cargo run -- search So11111111111111111111111111111111111111112", "Exemple:".bright_white());
    }

    Ok(())
}

async fn run_top_pools() -> Result<()> {
    use api::RaydiumApiClient;

    println!("{}", "🏆 Top pools majeures (version rapide)".bright_cyan().bold());
    let client = RaydiumApiClient::new();

    match client.get_top_pools().await {
        Ok(pools) => {
            for (i, pool) in pools.iter().enumerate() {
                println!("\n  #{}. {} / {}", 
                    i + 1,
                    pool.mint_a.symbol.as_ref().unwrap_or(&"?".to_string()).bright_yellow(),
                    pool.mint_b.symbol.as_ref().unwrap_or(&"?".to_string()).bright_yellow()
                );
                println!("      {} {}", "Pool:".bright_white(), pool.id);
                if let Some(tvl) = pool.tvl {
                    println!("      {} {}", "TVL:".bright_white(), format_tvl(tvl).bright_green());
                }
            }
        }
        Err(e) => println!("{}", format!("❌ {}", e).red()),
    }

    Ok(())
}

async fn run_top_pools_real(limit: usize) -> Result<()> {
    use api::RaydiumApiClient;

    println!("{}", format!("🏆 Top {} pools par TVL", limit).bright_cyan().bold());
    
    let client = RaydiumApiClient::new();

    match client.get_top_pools_by_tvl(limit).await {
        Ok(pools) => {
            println!("\n{}", "=".repeat(80).bright_blue());
            for (i, pool) in pools.iter().enumerate() {
                println!("\n  #{}. {} / {}", 
                    i + 1,
                    pool.mint_a.symbol.as_ref().unwrap_or(&"?".to_string()).bright_yellow().bold(),
                    pool.mint_b.symbol.as_ref().unwrap_or(&"?".to_string()).bright_yellow().bold()
                );
                println!("      {} {}", "Pool ID:".bright_white(), pool.id);
                println!("      {} {}", "Type:".bright_white(), pool.pool_type.as_ref().unwrap_or(&"N/A".to_string()));
                if let Some(tvl) = pool.tvl {
                    println!("      {} {}", "TVL:".bright_white(), format_tvl(tvl).bright_green().bold());
                }
                if let Some(price) = pool.price {
                    println!("      {} {:.6}", "Prix:".bright_white(), price);
                }
            }
            println!("\n{}", "=".repeat(80).bright_blue());
        }
        Err(e) => println!("{}", format!("❌ {}", e).red()),
    }

    Ok(())
}
