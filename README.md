# Scouts-Hive-Contract
[![Contract CI](https://github.com/Scouts-Hive/Scouts-Hive-Contract/actions/workflows/contract-ci.yml/badge.svg)](https://github.com/Scouts-Hive/Scouts-Hive-Contract/actions/workflows/contract-ci.yml)

🧠 Soroban (Rust) smart contracts for the Scouts Hive ecosystem, handling decentralized player profile registries, scout verification, and on-chain interactions.

## Overview

Scouts Hive is a hybrid Web3 scouting platform that connects sports aspirants with professional scouts. The smart contracts manage on-chain player profiles, scout verification, and contact handshakes — while heavy media (training and action videos) lives off-chain on IPFS/Arweave, with only content hashes stored on-chain.

## Organisation

Scouts Hive is split across four repositories:

| Repo | Purpose | Primary Language |
|---|---|---|
| `Scouts-Hive-Contract` | Soroban smart contracts — player registry, scout verification, handshakes, payments | Rust |
| `Scouts-Hive-Frontend` | Next.js dashboard for players and scouts; Freighter wallet integration | TypeScript / React |
| `Scouts-Hive-Backend` | Off-chain API, event indexer, IPFS pinning service, notification webhooks | TypeScript / Node.js |
| `Scouts-Hive-Docs` | Architecture docs, API references, deployment guides, ADRs | Markdown |

## Domain Vocabulary

These terms are used consistently across all repos. Never rename them.

| Term | Definition |
|---|---|
| **Aspirant / Player** | A sports talent who registers a profile on-chain |
| **Scout** | A verified professional who browses profiles and initiates contact |
| **Scout Pass** | Soulbound Token (SBT) issued by admin to a verified scout address |
| **Handshake** | On-chain record created when a scout breaks incognito and contacts a player |
| **IPFS Hash** | Content-addressed pointer to a player's video stored on IPFS/Pinata |
| **Contact Fee** | USDC fee paid by a scout when calling `initiate_contact` |
| **Boost** | Player pays to spotlight their profile at the top of sport-specific feeds |
| **Incognito Mode** | Scout reads profiles via read-only queries — no on-chain transaction emitted |

## Features

- **Player Profile Registry**: On-chain storage of player identity, sport, position, age, and IPFS video hash
- **Scout Verification**: Role-based access tiers distinguishing verified Scouts from Aspirants
- **Incognito Browsing**: Scouts can browse profiles without triggering on-chain interactions
- **Contact Handshake**: Cryptographic on-chain handshake when a scout initiates contact with a player
- **Scout Pass (SBT)**: Soulbound token issuance for verified scouts via Soroban
- **Micropayments**: Optional pay-per-contact or subscription fees in USDC or native HIVE token
- **Premium Spotlights**: Players can pay to feature their profile at the top of sport-specific feeds
- **Low-Cost Updates**: Stellar's sub-cent fees ensure players are never priced out of editing their profiles

## Architecture

```mermaid
graph TB
    subgraph Users
        A[Aspirant / Player]
        S[Scout]
        ADM[Admin]
    end

    subgraph Frontend["Frontend (Next.js / TypeScript)"]
        UI[Dashboard UI]
        FW[Freighter Wallet Integration]
    end

    subgraph OffChain["Off-Chain Storage"]
        IPFS[IPFS / Pinata]
        CDN[CDN / AWS S3]
    end

    subgraph Contract["Smart Contracts (Soroban / Rust)"]
        PROF[profile_registry.rs]
        SCOUT[scout_verification.rs]
        HAND[handshake.rs]
        PAY[payments.rs]
    end

    subgraph Stellar["Stellar Network"]
        LEDGER[Ledger]
        USDC[USDC Token Contract]
        HIVE[HIVE Token]
    end

    A -->|upload video| IPFS
    IPFS -->|ipfs_hash| PROF
    A -->|register_profile / update_profile| UI
    S -->|browse profiles| UI
    S -->|initiate_contact| HAND
    ADM -->|issue_scout_pass / manage_fees| UI
    UI --> FW
    FW --> Contract
    PROF --> LEDGER
    SCOUT --> LEDGER
    HAND --> LEDGER
    PAY -->|token.transfer_from| USDC
    PAY -->|token.transfer_from| HIVE
    USDC --> LEDGER
    HIVE --> LEDGER
```

### Core Components

- **profile_registry.rs**: Stores and manages aspirant profiles (sport, position, age, IPFS hash)
- **scout_verification.rs**: Issues and validates Scout Pass SBTs; manages access tiers
- **handshake.rs**: Records cryptographic contact initiations between scouts and players
- **payments.rs**: Handles USDC/HIVE micropayments for contact fees and premium spotlights
- **types.rs**: Shared data structures (`AspirantProfile`, `ScoutPass`, `Handshake`)
- **errors.rs**: Custom error types
- **events.rs**: On-chain event emission for off-chain monitoring
- **test.rs**: Contract test suite

### Storage Model

- **Instance Storage**: Admin, fee configuration, HIVE token address, accumulated fees
- **Persistent Storage**: Player profiles keyed by wallet address, scout verifications, handshake records

### Profile Structure

```rust
#[contracttype]
pub struct AspirantProfile {
    pub player_address: Address,
    pub sport: Symbol,
    pub position: Symbol,
    pub age: u32,
    pub video_ipfs_hash: String, // Pointer to decentralized video storage
    pub boosted_until: u64,      // Ledger timestamp; 0 = not boosted
}
```

## Contract Functions

### Administrative Functions

- `initialize(admin, usdc_token, hive_token, contact_fee_bps)` — One-time contract setup
- `issue_scout_pass(caller, scout)` — Mint a Soulbound Scout Pass to a verified address (admin only)
- `revoke_scout_pass(caller, scout)` — Revoke a scout's verification (admin only)
- `update_contact_fee(caller, fee_bps)` — Update the pay-per-contact fee (admin only)
- `withdraw_fees(caller, to)` — Withdraw accumulated platform fees (admin only)

### Player Functions

- `register_profile(player, sport, position, age, video_ipfs_hash)` — Create a new aspirant profile (player auth required)
- `update_profile(player, video_ipfs_hash)` — Update IPFS video link (player auth required)
- `boost_profile(player, duration_days)` — Pay to spotlight profile in sport feed (player auth + USDC approval required)

### Scout Functions

- `initiate_contact(scout, player)` — Break incognito and record on-chain handshake; triggers contact fee (scout auth + Scout Pass + USDC approval required)

### Query Functions

- `get_profile(player)` — Retrieve a player's profile
- `is_verified_scout(scout)` — Check if an address holds a valid Scout Pass
- `get_handshake(scout, player)` — Retrieve handshake record between a scout and player
- `get_contact_fee_bps()` — Get current contact fee amount
- `get_accumulated_fees()` — Check total platform fees collected

## Cross-Repo Integration

### Contract → Frontend

Generate and commit TypeScript bindings after every contract change:

```bash
stellar contract bindings typescript \
  --contract-id <CONTRACT_ID> \
  --network testnet \
  --output-dir ../Scouts-Hive-Frontend/src/contracts/scouts-hive
```

Bindings land in `src/contracts/scouts-hive/`. Import them like:

```ts
import { Client } from '@/contracts/scouts-hive';
```

Key contract functions the frontend calls:

| UI Action | Contract Function | Auth Required |
|---|---|---|
| Player registers | `register_profile(player, sport, position, age, ipfs_hash)` | Player wallet |
| Player updates video | `update_profile(player, video_ipfs_hash)` | Player wallet |
| Player boosts profile | `boost_profile(player, duration_days)` | Player wallet + USDC approval |
| Scout initiates contact | `initiate_contact(scout, player)` | Scout wallet + USDC approval |
| Admin issues Scout Pass | `issue_scout_pass(caller, scout)` | Admin wallet |
| Read profile (incognito) | `get_profile(player)` | None (read-only) |
| Check scout status | `is_verified_scout(scout)` | None (read-only) |

Frontend environment variables:

```env
NEXT_PUBLIC_CONTRACT_ID=          # deployed contract address
NEXT_PUBLIC_NETWORK=testnet       # testnet | mainnet
NEXT_PUBLIC_RPC_URL=https://soroban-testnet.stellar.org
NEXT_PUBLIC_USDC_TOKEN_ID=        # USDC token contract address
```

### Contract → Backend

The backend listens for contract events via the Stellar SDK and indexes them into the database.

| Contract Event | Backend Handler | Action |
|---|---|---|
| `prof_reg` | `onProfileRegistered` | Index player profile, trigger welcome notification |
| `prof_upd` | `onProfileUpdated` | Refresh cached profile data |
| `pass_iss` | `onScoutPassIssued` | Update scout role in user DB, send confirmation email |
| `pass_rev` | `onScoutPassRevoked` | Downgrade scout role, notify user |
| `contact` | `onContactInitiated` | Notify player of incoming contact, log handshake |
| `boosted` | `onProfileBoosted` | Update feed ranking, set boost expiry job |
| `fees_out` | `onFeesWithdrawn` | Log treasury event |

Backend → IPFS flow:

```
Player uploads video (multipart) → Backend → Pinata API → returns ipfs_hash
                                                              ↓
                                              Frontend calls register_profile(…, ipfs_hash)
```

The backend never writes to the contract directly. It only pins media to IPFS and reacts to contract events off-chain.

Backend environment variables:

```env
CONTRACT_ID=                      # deployed contract address
STELLAR_RPC_URL=https://soroban-testnet.stellar.org
STELLAR_NETWORK_PASSPHRASE=Test SDF Network ; September 2015
PINATA_API_KEY=
PINATA_SECRET_KEY=
DATABASE_URL=                     # PostgreSQL connection string
```

### Frontend → Backend

| Frontend Action | Backend Endpoint | Purpose |
|---|---|---|
| Upload highlight video | `POST /api/media/upload` | Pin to IPFS, return `ipfs_hash` |
| Fetch sport feed | `GET /api/feed?sport=football` | Returns ranked profiles (boost-aware) |
| Get notifications | `GET /api/notifications/:address` | Contact alerts, boost expiry warnings |
| Scout dashboard | `GET /api/scout/:address/contacts` | List all handshakes for a scout |

## Data Flows

### Player Onboarding (End-to-End)

```
1. Player connects Freighter wallet (Frontend)
2. Player uploads video → POST /api/media/upload (Backend → Pinata → ipfs_hash)
3. Frontend calls register_profile(player, sport, position, age, ipfs_hash) (Contract)
4. Contract emits prof_reg event
5. Backend indexes event → stores profile metadata in DB
6. Frontend reads get_profile(player) to confirm on-chain state
```

### Scout Contact (End-to-End)

```
1. Scout browses feed → GET /api/feed (Backend, no on-chain tx)
2. Scout reads get_profile(player) [read-only, no tx]
3. Scout approves USDC spend in Freighter wallet (Frontend)
4. Frontend calls initiate_contact(scout, player) (Contract)
5. Contract deducts contact fee via transfer_from, records Handshake, emits contact event
6. Backend indexes event → notifies player via webhook/email
```

## Shared Type Contracts

These structures must stay in sync across all repos.

### AspirantProfile (Rust → TypeScript)

```ts
// Scouts-Hive-Frontend/src/types/contract.ts
export interface AspirantProfile {
  player_address: string;   // Stellar address
  sport: string;            // e.g. "football"
  position: string;         // e.g. "striker"
  age: number;
  video_ipfs_hash: string;  // e.g. "QmXyz..."
  boosted_until: bigint;    // ledger timestamp; 0 = not boosted
}

export interface Handshake {
  scout: string;
  player: string;
  initiated_at: bigint;     // ledger timestamp
}
```

## Security Features

1. **Authorization Checks**: All state-changing operations require proper wallet authorization
2. **Scout Pass Gating**: `initiate_contact` is restricted to addresses holding a valid SBT
3. **Soulbound Tokens**: Scout Passes are non-transferable, preventing credential resale
4. **Ownership Validation**: Players can only modify their own profiles
5. **Overflow Protection**: Safe arithmetic throughout fee calculations
6. **transfer_from Pattern**: Contact and boost fees use `transfer_from`, requiring explicit USDC approval before the transaction

## Tech Stack

| Component | Technology | Purpose |
|---|---|---|
| Smart Contracts | Soroban (Rust) | Player registry, scout verification, handshakes |
| Frontend | Next.js / TypeScript | UI/UX dashboard for players and scouts |
| Wallet Integration | Freighter Wallet | Stellar browser extension for user auth |
| Video Storage | IPFS / Pinata | Decentralized storage for video highlights |
| Payments | USDC / HIVE Token | Contact fees and premium spotlights |
| Network | Stellar Testnet | Sandbox for development and testing |

## Testing

```bash
cargo test
```

Test coverage includes:

- ✅ Contract initialization
- ✅ Profile registration and updates
- ✅ Scout Pass issuance and revocation
- ✅ Contact handshake with fee deduction
- ✅ Profile boost / spotlight payments
- ✅ Authorization enforcement
- ✅ Error conditions (unverified scout, missing profile, double handshake)
- ✅ Fee calculation accuracy
- ✅ Event emission

## Quick Start

### 1. Install Prerequisites

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup target add wasm32-unknown-unknown

# Install Stellar CLI
cargo install --locked stellar-cli
```

### 2. Build the Contract

```bash
stellar contract build
stellar contract optimize --wasm target/wasm32-unknown-unknown/release/scouts_hive.wasm
```

### 3. Deploy to Testnet

```bash
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/scouts_hive.optimized.wasm \
  --source deployer \
  --network testnet
```

### 4. Initialize

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source deployer \
  --network testnet \
  -- \
  initialize \
  --admin <ADMIN_ADDRESS> \
  --usdc_token <USDC_TOKEN_ADDRESS> \
  --hive_token <HIVE_TOKEN_ADDRESS> \
  --contact_fee_bps 500
```

### 5. Generate TypeScript Bindings

```bash
stellar contract bindings typescript \
  --contract-id <CONTRACT_ID> \
  --network testnet \
  --output-dir ../Scouts-Hive-Frontend/src/contracts/scouts-hive
```

## Interaction Flow

```mermaid
sequenceDiagram
    actor Player
    actor Scout
    participant Contract as Scouts Hive Contract
    participant IPFS
    participant USDC as USDC Token

    rect rgb(235, 245, 255)
        Note over Player,Contract: Player onboarding
        Player->>IPFS: upload highlight video
        IPFS-->>Player: ipfs_hash
        Player->>Contract: register_profile(sport, position, age, ipfs_hash)
        Contract-->>Player: profile stored on-chain
    end

    rect rgb(240, 255, 240)
        Note over Scout,Contract: Scout browsing (incognito — no tx)
        Scout->>Contract: get_profile(player) [read-only]
        Contract-->>Scout: AspirantProfile { video_ipfs_hash }
    end

    rect rgb(255, 245, 235)
        Note over Scout,Contract: Scout breaks incognito
        Scout->>USDC: approve(contract, contact_fee)
        Scout->>Contract: initiate_contact(scout, player)
        Contract->>USDC: transfer_from(scout → contract, fee)
        Contract-->>Scout: handshake recorded
        Contract-->>Player: contact event emitted
    end
```

## Events

| Event Symbol | Trigger |
|---|---|
| `prof_reg` | New aspirant profile created |
| `prof_upd` | Player updates their IPFS video hash |
| `pass_iss` | Admin verifies a new scout |
| `pass_rev` | Admin revokes a scout's verification |
| `contact` | Scout breaks incognito and initiates contact |
| `boosted` | Player pays to spotlight their profile |
| `fees_out` | Admin withdraws accumulated platform fees |

## Error Codes

| Code | Error | Description | Likely UI Message |
|---|---|---|---|
| 1 | `AlreadyInitialized` | Contract has already been initialized | — (admin only) |
| 2 | `NotInitialized` | Contract not yet initialized | "Contract not ready. Contact support." |
| 3 | `ProfileNotFound` | No profile registered for this address | "This player has no registered profile." |
| 4 | `ProfileAlreadyExists` | Address already has a registered profile | "You already have a profile." |
| 5 | `NotVerifiedScout` | Caller does not hold a valid Scout Pass | "Your Scout Pass is inactive." |
| 6 | `ScoutPassAlreadyIssued` | Address already holds a Scout Pass | — (admin only) |
| 7 | `ScoutPassNotFound` | No Scout Pass found for this address | "No Scout Pass found for this address." |
| 8 | `HandshakeAlreadyExists` | Contact already initiated between this scout and player | "You have already contacted this player." |
| 9 | `InvalidAmount` | Fee amount must be greater than 0 | "Amount must be greater than zero." |
| 10 | `InvalidFeeBps` | Fee must be between 0–10000 bps | — (admin only) |
| 11 | `NoFeesToWithdraw` | No accumulated fees available | — (admin only) |
| 12 | `Unauthorized` | Caller is not authorized for this operation | "You are not authorised to perform this action." |
| 13 | `InvalidIpfsHash` | Provided IPFS hash is empty or malformed | "Video hash is missing. Please upload your video first." |
| 14 | `InvalidAge` | Age value is out of acceptable range (14–45) | "Age must be between 14 and 45." |
| 15 | `HandshakeNotFound` | No handshake record found for this scout/player pair | "No contact record found." |

## Deployment Environments

| Environment | Network | Contract ID |
|---|---|---|
| Local | Standalone | set in `.soroban/contract-ids/` |
| Testnet | Stellar Testnet | set in `.env` / CI secrets |
| Mainnet | Stellar Mainnet | TBD |

## Dependencies

```toml
soroban-sdk = "25.3.1"
```

## License

MIT

## Support

- GitHub Issues: [Create an issue](https://github.com/Scouts-Hive/Scouts-Hive-Contract/issues)
- Stellar Discord: https://discord.gg/stellar
- Stellar Docs: https://developers.stellar.org/docs/smart-contracts

## Contributing

Contributions are welcome! Please ensure:

- All tests pass: `cargo test`
- New features include corresponding tests
- Code follows existing project conventions
- Never change a public contract function signature without updating the TypeScript bindings and all frontend call sites
- Never rename a `DataKey` variant — it will corrupt persistent storage on deployed contracts
- Never rename a contract event symbol — the backend event handlers are keyed to these exact strings
- Scout Pass is soulbound — never add a transfer function to `scout_verification.rs`

## Roadmap

- [x] Player profile registry
- [x] Scout Pass (SBT) verification
- [x] On-chain contact handshake
- [x] USDC contact fee via transfer_from
- [ ] HIVE native token launch
- [ ] Multi-sport feed filtering
- [ ] Escrow-based meeting booking
- [ ] Scout reputation scoring
- [ ] Dispute resolution for contested contacts
- [ ] DAO governance for platform fee parameters
