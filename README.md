# 🚀 Raydium Pool Info

Programme Rust complet pour récupérer et surveiller les informations des pools de liquidité Raydium sur Solana.

## ✨ Fonctionnalités

### 🎯 Core Features
- ✅ **API Raydium V3** : Intégration complète avec tous les endpoints
- ✅ **Top Pools** : Classement par TVL/Volume avec pagination
- ✅ **Recherche Avancée** : Par mint, pool ID, type (Standard/CLMM)
- ✅ **Blockchain Direct** : Parsing on-chain avec décodage natif
- ✅ **Mode Watch** : Surveillance en temps réel avec WebSocket
- ✅ **Support CLMM** : Pools Concentrated Liquidity (Raydium V3)
- ✅ **Stats Globales** : TVL et volume 24h de tout Raydium
- ✅ **Historique** : Liquidité sur 30 jours
- ✅ **Prix Tokens** : Récupération des prix en temps réel

## 🛠️ Installation

### Prérequis
- Rust 1.70+ ([installer](https://rustup.rs/))
- Solana CLI (optionnel, pour les tests)

### Compilation

```bash
# Clone le projet
git clone <your-repo>
cd RaydiumPoolInfo

# Build en mode release (optimisé)
cargo build --release

# Ou juste pour tester
cargo build
```

## 🚀 Utilisation

### Menu Principal

```bash
cargo run -- help
```

### Commandes Disponibles

#### 📊 API - Exemples et tests
```bash
cargo run -- api
# Teste l'API Raydium avec des exemples de pools connues
```

#### 🔍 Search - Rechercher des pools
```bash
# Par adresse de mint token
cargo run -- search So11111111111111111111111111111111111111112

# Exemples de mints populaires:
# SOL:  So11111111111111111111111111111111111111112
# USDC: EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v
# RAY:  4k3Dyjzvzp8eMZWUXbBCjEvwSkkk59S5iCNLY3QrkX6R
```

#### 🏆 Top - Top pools par TVL
```bash
# Version rapide (3 pools majeures hardcodées)
cargo run -- top

# Version complète avec tri dynamique (1-1000 pools)
cargo run -- top-real 20
cargo run -- top-real 50
cargo run -- top-real 100
```

#### ⛓️ Blockchain - Analyse on-chain directe
```bash
# Analyse une pool spécifique
cargo run -- blockchain 58oQChx4yWmvKdwLLZzBi4ChoCc2fqCUWBkwMihLYQo2

# Détecte automatiquement le type (AMM V4 ou CLMM)
# Affiche: réserves, prix, fees, status, etc.
```

#### 👁️ Watch - Surveillance temps réel
```bash
# Surveille une pool toutes les 10 secondes (défaut)
cargo run -- watch 58oQChx4yWmvKdwLLZzBi4ChoCc2fqCUWBkwMihLYQo2

# Avec intervalle personnalisé (5 secondes)
cargo run -- watch 58oQChx4yWmvKdwLLZzBi4ChoCc2fqCUWBkwMihLYQo2 5
```

### Configuration

Créer un fichier `.env` à la racine :

```env
# RPC Solana (optionnel, utilise un RPC public par défaut)
SOLANA_RPC_URL=https://api.mainnet-beta.solana.com

# Pour de meilleures performances, utilise un RPC premium:
# SOLANA_RPC_URL=https://mainnet.helius-rpc.com/?api-key=YOUR_KEY
```

## 📊 Exemples de Pools Populaires

```bash
# SOL/USDC (CLMM) - Pool la plus liquide
58oQChx4yWmvKdwLLZzBi4ChoCc2fqCUWBkwMihLYQo2

# SOL/USDT (CLMM)
7XawhbbxtsRcQA8KTkHT9f9nc6d69UwqCDh6U5EEbEmX

# RAY/WSOL (Standard AMM)
AVs9TA4nWDzfPJE9gGVNJMVhcQy3V9PGazuz33BfG2RA

# USDC/USDT (Stablecoin)
AS5MV3ear4NZPMWXbCsEz3AdbCaXEnq4ChdaWsvLgkcM
```

## 🎨 Features Détaillées

### API Raydium V3

Le client API supporte tous les endpoints majeurs :

```rust
// Stats globales
get_main_info() -> TVL + Volume 24h de tout Raydium

// Top pools avec tri
get_top_pools_by_tvl(limit) -> Top N pools par liquidité
get_top_pools_by_volume24h(limit) -> Top N pools par volume
get_top_standard_pools(limit) -> Top N pools AMM standard
get_top_clmm_pools(limit) -> Top N pools CLMM

// Recherche
get_pools_by_mint(address) -> Toutes les pools d'un token
get_pool_by_id(id) -> Info d'une pool spécifique

// Historique
get_pool_liquidity_history(id) -> 30 jours d'historique TVL

// Prix
get_mint_price(address) -> Prix d'un token
get_mint_prices(addresses) -> Prix de plusieurs tokens
```

### Affichage

Toutes les valeurs sont formatées automatiquement :
- **TVL** : `$64.80M`, `$1.23B`, `$456.78K`
- **Prix** : Précision à 6 décimales
- **Timestamps** : Format UTC lisible
- **Couleurs** : Pour une meilleure lisibilité

## 📖 Architecture

```
RaydiumPoolInfo/
├── src/
│   ├── main.rs           # CLI et commandes
│   ├── lib.rs            # Exports publics
│   ├── api.rs            # Client API Raydium V3
│   ├── blockchain.rs     # Parsing on-chain
│   └── watcher.rs        # Surveillance temps réel
├── Cargo.toml            # Dépendances
└── README.md             # Cette doc
```

### Dépendances Principales

- `solana-sdk` - Interaction avec la blockchain Solana
- `solana-client` - Client RPC
- `anchor-lang` - Parsing des comptes Anchor
- `reqwest` - Client HTTP pour l'API
- `serde` - Sérialisation/Désérialisation JSON
- `tokio` - Runtime async
- `colored` - Couleurs dans le terminal

## 🔧 Développement

### Tests

```bash
# Tous les tests
cargo test

# Tests spécifiques
cargo test api
cargo test blockchain
```

### Build Optimisé

```bash
# Version release (beaucoup plus rapide)
cargo build --release

# Utilisation
./target/release/raydium_cli top-real 50
```

### Profiling

```bash
# Avec cargo-flamegraph (à installer)
cargo flamegraph -- top-real 100
```

## 🚀 Prochaines Étapes

- [ ] Interface web React
- [ ] Calcul d'APR/APY automatique
- [ ] Comparaison historique
- [ ] API complète: farms, IDO, staking
- [ ] WebSocket server pour streaming
- [ ] Alertes (Discord/Telegram/Email)

- [ ] Bot de trading (proof of concept) another one bite the dust...

## 📚 Ressources

- **Raydium Docs** : https://docs.raydium.io/
- **Raydium API V3** : https://api-v3.raydium.io/docs
- **Solana Docs** : https://docs.solana.com/
- **Anchor** : https://www.anchor-lang.com/

## 🤝 Contribution

Les contributions sont les bienvenues ! N'hésite pas à :
1. Fork le projet
2. Créer une branche (`git checkout -b feature/AmazingFeature`)
3. Commit (`git commit -m 'Add AmazingFeature'`)
4. Push (`git push origin feature/AmazingFeature`)
5. Ouvrir une Pull Request

## 📄 Licence

MIT License - Utilise comme tu veux !

## 💡 Tips & Astuces

### Performance
- Utilise un RPC premium (Helius, QuickNode) pour de meilleures perfs
- Le mode `top-real` est maintenant très rapide grâce à l'API V3
- Pour le watch en production, utilise un intervalle de 5-10s minimum

### Debugging
- Active les logs détaillés : `RUST_LOG=debug cargo run -- ...`
- Les requêtes API sont loggées automatiquement
- Vérifie le statut de ta connexion RPC

### Exemples Avancés

```bash
# Top 100 pools + redirection vers fichier
cargo run --release -- top-real 100 > pools.txt

# Watch avec logs
RUST_LOG=info cargo run -- watch POOL_ID 5

# Analyse batch de plusieurs pools
for pool in POOL1 POOL2 POOL3; do
    cargo run -- blockchain $pool
done
```

---

Fait avec ❤️ pour la communauté Solana & Raydium
