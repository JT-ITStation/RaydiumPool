# 🚀 Raydium Pool Info

Programme Rust complet pour récupérer et surveiller les informations des pools de liquidité Raydium sur Solana.

## ✨ Fonctionnalités

- ✅ **API Raydium** : Récupération via l'API officielle
- ✅ **Blockchain Direct** : Parsing on-chain avec Anchor
- ✅ **Mode Watch** : Surveillance en temps réel
- ✅ **Support CLMM** : Pools Concentrated Liquidity
- ✅ **Recherche** : Par nom/symbole
- ✅ **WebSocket** : Streaming temps réel (en développement)
- ⏳ **WebApp React** : Interface graphique (en développement)

## 🛠️ Installation

### Prérequis
- Rust 1.70+ ([installer](https://rustup.rs/))
- Node.js 18+ (pour la webapp)

### Compilation

```bash
# Dans WSL
cd /mnt/d/ITSTATION/RUST/RaydiumPoolInfo
cargo build --release
```

## 🚀 Utilisation

### CLI

```bash
# Afficher l'aide
cargo run --bin raydium_cli help

# Rechercher des pools
cargo run --bin raydium_cli search "SOL/USDC"

# Analyser une pool
cargo run --bin raydium_cli blockchain 6UmmUiYoBjSrhakAobJw8BvkmJtDVxaeBtbt7rxWo1mg

# Surveiller en temps réel (intervalle 5s)
cargo run --bin raydium_cli watch 6UmmUiYoBjSrhakAobJw8BvkmJtDVxaeBtbt7rxWo1mg 5

# Top 20 pools
cargo run --bin raydium_cli top 20
```

### Configuration

Copie `.env.example` vers `.env` et configure :

```bash
cp .env.example .env
```

Édite `.env` :
```env
SOLANA_RPC_URL=https://api.mainnet-beta.solana.com
# Ou utilise un RPC premium pour de meilleures perfs
```

## 📊 Exemples de Pools

```bash
# RAY/USDC
6UmmUiYoBjSrhakAobJw8BvkmJtDVxaeBtbt7rxWo1mg

# SOL/USDC  
58oQChx4yWmvKdwLLZzBi4ChoCc2fqCUWBkwMihLYQo2

# RAY/SOL
AVs9TA4nWDzfPJE9gGVNJMVhcQy3V9PGazuz33BfG2RA
```

## 🎯 Prochaines Étapes

- [ ] Compléter le serveur WebSocket
- [ ] Créer la webapp React
- [ ] Ajouter les IDL CLMM officiels
- [ ] Dashboard temps réel
- [ ] Alertes par email/Discord

## 📚 Documentation

- **API Raydium** : https://docs.raydium.io/
- **Solana** : https://docs.solana.com/
- **Anchor** : https://www.anchor-lang.com/

## 📄 Licence

MIT
