# 📡 API Raydium V3 - Documentation Complète

Documentation de l'intégration avec l'API Raydium V3.

## 🌐 Base URL

```
https://api-v3.raydium.io
```

## 📚 Endpoints Implémentés

### 1. 📊 Main - Informations Globales

#### `GET /main/info`

Récupère les statistiques globales de Raydium (TVL + Volume 24h).

**Paramètres** : Aucun

**Réponse** :
```json
{
  "tvl": 1234567890.50,
  "volume24h": 123456789.25
}
```

**Usage Rust** :
```rust
let client = RaydiumApiClient::new();
let info = client.get_main_info().await?;
println!("TVL: ${:.2}M", info.tvl / 1_000_000.0);
println!("Volume 24h: ${:.2}M", info.volume_24h / 1_000_000.0);
```

---

#### `GET /main/chain-time`

Récupère le décalage entre le temps local et le temps de la chaîne.

**Paramètres** : Aucun

**Réponse** :
```json
{
  "offset": 0
}
```

**Usage Rust** :
```rust
let time = client.get_chain_time().await?;
println!("Offset: {}s", time.offset);
```

---

### 2. 🏊 Pools - Informations des Pools

#### `GET /pools/info/list`

Liste les pools avec pagination et tri. **ENDPOINT PRINCIPAL** ⭐

**Paramètres** :
| Paramètre | Type | Requis | Valeurs | Description |
|-----------|------|--------|---------|-------------|
| `poolType` | string | ✅ | `all`, `standard`, `concentrated`, `allFarm`, `concentratedFarm`, `standardFarm` | Type de pool |
| `poolSortField` | string | ✅ | `default`, `liquidity`, `volume24h`, `volume7d`, `volume30d`, `fee24h`, `fee7d`, `fee30d`, `apr24h`, `apr7d`, `apr30d` | Champ de tri |
| `sortType` | string | ✅ | `desc`, `asc` | Ordre de tri |
| `pageSize` | number | ✅ | 1-1000 | Taille de page |
| `page` | number | ✅ | >= 1 | Numéro de page |

**Réponse** :
```json
{
  "id": "uuid",
  "success": true,
  "data": {
    "count": 20,
    "hasNextPage": true,
    "data": [
      {
        "type": "Concentrated",
        "programId": "CAMMCzo5YL8w4VFF8KVHrK22GGUsp5VTaW7grrKgrWqK",
        "id": "UaN1xXESuQ5ipJmHqueeVj8x6abrrwQ6ZyrDru4nWrm",
        "mintA": {
          "address": "So11111111111111111111111111111111111111112",
          "symbol": "SOL",
          "name": "Wrapped SOL",
          "decimals": 9
        },
        "mintB": {
          "address": "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v",
          "symbol": "USDC",
          "name": "USD Coin",
          "decimals": 6
        },
        "price": 123.45,
        "tvl": 64799093.75,
        "feeRate": 0.0001,
        "day": {
          "volume": 47586694.12,
          "volumeFee": 4758.67,
          "apr": 2.68
        }
      }
    ]
  }
}
```

**Usage Rust** :
```rust
// Via helper - Top 20 par TVL
let pools = client.get_top_pools_by_tvl(20).await?;

// Via helper - Top 10 par volume
let pools = client.get_top_pools_by_volume24h(10).await?;

// Direct - Paramètres personnalisés
let pools = client.get_pools_list(
    "concentrated",  // Type
    "apr24h",        // Tri par APR
    "desc",          // Décroissant
    50,              // 50 résultats
    1                // Page 1
).await?;
```

---

#### `GET /pools/info/ids`

Récupère les informations de pools spécifiques par leurs IDs.

**Paramètres** :
| Paramètre | Type | Requis | Description |
|-----------|------|--------|-------------|
| `ids` | string | ✅ | IDs séparés par des virgules |

**Exemple** :
```
/pools/info/ids?ids=POOL_ID_1,POOL_ID_2,POOL_ID_3
```

**Usage Rust** :
```rust
// Une seule pool
let pool = client.get_pool_by_id("58oQChx4yWmvKdwLLZzBi4ChoCc2fqCUWBkwMihLYQo2").await?;

// Plusieurs pools
let pools = client.get_pools_by_ids(&[
    "58oQChx4yWmvKdwLLZzBi4ChoCc2fqCUWBkwMihLYQo2",
    "7XawhbbxtsRcQA8KTkHT9f9nc6d69UwqCDh6U5EEbEmX",
]).await?;
```

---

#### `GET /pools/info/mint`

Récupère toutes les pools contenant un token spécifique.

**Paramètres** :
| Paramètre | Type | Requis | Description |
|-----------|------|--------|-------------|
| `mint1` | string | ✅ | Adresse du token mint |
| `poolType` | string | ❌ | `all`, `standard`, `concentrated` (défaut: `all`) |

**Exemple** :
```
/pools/info/mint?mint1=So11111111111111111111111111111111111111112&poolType=all
```

**Usage Rust** :
```rust
// Toutes les pools contenant SOL
let pools = client.get_pools_by_mint("So11111111111111111111111111111111111111112").await?;

// Seulement pools Standard AMM
let pools = client.get_standard_pools_by_mint("So11111111111111111111111111111111111111112").await?;

// Seulement pools CLMM
let pools = client.get_clmm_pools_by_mint("So11111111111111111111111111111111111111112").await?;
```

---

#### `GET /pools/line/liquidity`

Récupère l'historique de liquidité d'une pool (max 30 jours).

**Paramètres** :
| Paramètre | Type | Requis | Description |
|-----------|------|--------|-------------|
| `id` | string | ✅ | ID de la pool |

**Réponse** :
```json
{
  "count": 720,
  "line": [
    {
      "time": 1699876543,
      "liquidity": 64799093.75
    }
  ]
}
```

**Usage Rust** :
```rust
let history = client.get_pool_liquidity_history("58oQChx4yWmvKdwLLZzBi4ChoCc2fqCUWBkwMihLYQo2").await?;

println!("Points de données: {}", history.count);
for point in history.line.iter().take(10) {
    let datetime = chrono::NaiveDateTime::from_timestamp_opt(point.time, 0);
    println!("{:?}: ${:.2}M", datetime, point.liquidity / 1_000_000.0);
}
```

---

### 3. 💰 Mint - Informations des Tokens

#### `GET /mint/price`

Récupère les prix de plusieurs tokens.

**Paramètres** :
| Paramètre | Type | Requis | Description |
|-----------|------|--------|-------------|
| `mints` | string | ✅ | Adresses des mints séparées par des virgules |

**Exemple** :
```
/mint/price?mints=So11111111111111111111111111111111111111112,EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v
```

**Réponse** :
```json
{
  "So11111111111111111111111111111111111111112": "123.45",
  "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v": "1.00"
}
```

**Usage Rust** :
```rust
// Prix d'un seul token
let price = client.get_mint_price("So11111111111111111111111111111111111111112").await?;
if let Some(p) = price {
    println!("Prix SOL: ${:.2}", p);
}

// Prix de plusieurs tokens
let prices = client.get_mint_prices(&[
    "So11111111111111111111111111111111111111112",  // SOL
    "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v",  // USDC
    "4k3Dyjzvzp8eMZWUXbBCjEvwSkkk59S5iCNLY3QrkX6R",  // RAY
]).await?;

for (mint, price) in prices {
    println!("{}: ${}", mint, price);
}
```

---

## 🎯 Cas d'Usage Courants

### 1. Dashboard de Monitoring

```rust
use raydium_pool_info::api::RaydiumApiClient;

async fn dashboard() -> Result<()> {
    let client = RaydiumApiClient::new();
    
    // Stats globales
    let main_info = client.get_main_info().await?;
    println!("📊 Raydium Stats");
    println!("TVL: ${:.2}M", main_info.tvl / 1_000_000.0);
    println!("Volume 24h: ${:.2}M", main_info.volume_24h / 1_000_000.0);
    
    // Top 10 pools
    let top = client.get_top_pools_by_tvl(10).await?;
    println!("\n🏆 Top 10 Pools:");
    for (i, pool) in top.iter().enumerate() {
        println!("{}. {} / {} - {}", 
            i + 1,
            pool.mint_a.symbol.as_ref().unwrap_or(&"?".to_string()),
            pool.mint_b.symbol.as_ref().unwrap_or(&"?".to_string()),
            format_tvl(pool.tvl.unwrap_or(0.0))
        );
    }
    
    Ok(())
}
```

### 2. Analyse d'un Token

```rust
async fn analyze_token(mint: &str) -> Result<()> {
    let client = RaydiumApiClient::new();
    
    // Prix
    let price = client.get_mint_price(mint).await?;
    println!("Prix: ${:.4}", price.unwrap_or(0.0));
    
    // Toutes les pools
    let pools = client.get_pools_by_mint(mint).await?;
    println!("\n{} pools trouvées", pools.len());
    
    // Pool avec le plus de liquidité
    let best = pools.iter()
        .max_by(|a, b| a.tvl.unwrap_or(0.0).partial_cmp(&b.tvl.unwrap_or(0.0)).unwrap());
    
    if let Some(pool) = best {
        println!("Meilleure pool: {} / {}", 
            pool.mint_a.symbol.as_ref().unwrap_or(&"?".to_string()),
            pool.mint_b.symbol.as_ref().unwrap_or(&"?".to_string())
        );
        println!("TVL: {}", format_tvl(pool.tvl.unwrap_or(0.0)));
    }
    
    Ok(())
}
```

### 3. Comparaison Standard vs CLMM

```rust
async fn compare_pool_types(mint: &str) -> Result<()> {
    let client = RaydiumApiClient::new();
    
    let standard = client.get_standard_pools_by_mint(mint).await?;
    let clmm = client.get_clmm_pools_by_mint(mint).await?;
    
    let standard_tvl: f64 = standard.iter()
        .filter_map(|p| p.tvl)
        .sum();
    
    let clmm_tvl: f64 = clmm.iter()
        .filter_map(|p| p.tvl)
        .sum();
    
    println!("Standard AMM: {} pools, TVL total: {}", 
        standard.len(), format_tvl(standard_tvl));
    println!("CLMM: {} pools, TVL total: {}", 
        clmm.len(), format_tvl(clmm_tvl));
    
    Ok(())
}
```

---

## ⚡ Performance & Limites

### Rate Limits

L'API Raydium V3 n'a pas de rate limit officiel documenté, mais il est recommandé de :
- Ne pas dépasser 10 requêtes/seconde
- Utiliser des délais entre les batches de requêtes
- Mettre en cache les données quand possible

```rust
// Bonne pratique pour les batches
for chunk in pool_ids.chunks(10) {
    let pools = client.get_pools_by_ids(chunk).await?;
    process_pools(&pools);
    
    // Délai entre les batches
    tokio::time::sleep(Duration::from_millis(200)).await;
}
```

### Pagination

Pour récupérer toutes les pools (>1000) :

```rust
async fn get_all_pools(client: &RaydiumApiClient) -> Result<Vec<PoolInfo>> {
    let mut all_pools = Vec::new();
    let page_size = 1000;
    let mut page = 1;
    
    loop {
        let pools = client.get_pools_list(
            "all",
            "liquidity",
            "desc",
            page_size,
            page
        ).await?;
        
        if pools.is_empty() {
            break;
        }
        
        all_pools.extend(pools);
        page += 1;
        
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    
    Ok(all_pools)
}
```

---

## 🔧 Configuration

### Client HTTP

Le client utilise `reqwest` avec un timeout de 30 secondes :

```rust
impl RaydiumApiClient {
    pub fn new() -> Self {
        Self {
            client: Client::builder()
                .timeout(std::time::Duration::from_secs(30))
                .build()
                .unwrap(),
        }
    }
}
```

### Customisation

Pour un timeout différent :

```rust
pub fn with_timeout(timeout_secs: u64) -> Self {
    Self {
        client: Client::builder()
            .timeout(std::time::Duration::from_secs(timeout_secs))
            .build()
            .unwrap(),
    }
}
```

---

## 🐛 Gestion d'Erreurs

Toutes les méthodes retournent `Result<T>` et peuvent échouer pour :

1. **Erreurs réseau** : Timeout, connexion refusée
2. **Erreurs API** : Status HTTP 4xx/5xx
3. **Erreurs de parsing** : JSON invalide
4. **Erreurs métier** : `success: false` dans la réponse

```rust
match client.get_pool_by_id(id).await {
    Ok(pool) => {
        // Traiter le succès
        println!("Pool: {:?}", pool);
    }
    Err(e) => {
        // Gérer l'erreur
        eprintln!("Erreur: {}", e);
        
        // Retry logique possible ici
        tokio::time::sleep(Duration::from_secs(1)).await;
        // Retry...
    }
}
```

---

## 📖 Ressources

- **API Swagger** : https://api-v3.raydium.io/docs
- **Documentation Raydium** : https://docs.raydium.io/
- **GitHub Raydium** : https://github.com/raydium-io

---

Fait avec ❤️ pour la communauté Solana & Raydium
