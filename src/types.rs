use soroban_sdk::{contracttype, Address, String, Symbol};

#[contracttype]
#[derive(Clone)]
pub struct AspirantProfile {
    pub player_address: Address,
    pub sport: Symbol,
    pub position: Symbol,
    pub age: u32,
    pub video_ipfs_hash: String,
    pub boosted_until: u64, // ledger timestamp; 0 = not boosted
}

#[contracttype]
#[derive(Clone)]
pub struct ScoutPass {
    pub scout_address: Address,
    pub issued_at: u64,
    pub is_active: bool,
}

#[contracttype]
#[derive(Clone)]
pub struct Handshake {
    pub scout: Address,
    pub player: Address,
    pub initiated_at: u64,
}

#[contracttype]
pub enum DataKey {
    Admin,
    UsdcToken,
    HiveToken,
    ContactFeeBps,
    AccumulatedFees,
    Profile(Address),
    ScoutPass(Address),
    Handshake(Address, Address), // (scout, player)
}
