use soroban_sdk::{Address, Env};

use crate::errors::Error;
use crate::types::{AspirantProfile, DataKey, Handshake, ScoutPass};

// ── Admin / config ────────────────────────────────────────────────────────────

pub fn set_admin(env: &Env, admin: &Address) {
    env.storage().instance().set(&DataKey::Admin, admin);
}

pub fn get_admin(env: &Env) -> Result<Address, Error> {
    env.storage()
        .instance()
        .get(&DataKey::Admin)
        .ok_or(Error::NotInitialized)
}

pub fn is_initialized(env: &Env) -> bool {
    env.storage().instance().has(&DataKey::Admin)
}

pub fn set_usdc_token(env: &Env, token: &Address) {
    env.storage().instance().set(&DataKey::UsdcToken, token);
}

pub fn get_usdc_token(env: &Env) -> Result<Address, Error> {
    env.storage()
        .instance()
        .get(&DataKey::UsdcToken)
        .ok_or(Error::NotInitialized)
}

pub fn set_hive_token(env: &Env, token: &Address) {
    env.storage().instance().set(&DataKey::HiveToken, token);
}

pub fn get_hive_token(env: &Env) -> Result<Address, Error> {
    env.storage()
        .instance()
        .get(&DataKey::HiveToken)
        .ok_or(Error::NotInitialized)
}

pub fn set_contact_fee_bps(env: &Env, bps: u32) {
    env.storage().instance().set(&DataKey::ContactFeeBps, &bps);
}

pub fn get_contact_fee_bps(env: &Env) -> u32 {
    env.storage()
        .instance()
        .get(&DataKey::ContactFeeBps)
        .unwrap_or(0u32)
}

pub fn get_accumulated_fees(env: &Env) -> i128 {
    env.storage()
        .instance()
        .get(&DataKey::AccumulatedFees)
        .unwrap_or(0i128)
}

pub fn add_accumulated_fees(env: &Env, amount: i128) {
    let current = get_accumulated_fees(env);
    env.storage()
        .instance()
        .set(&DataKey::AccumulatedFees, &(current + amount));
}

pub fn clear_accumulated_fees(env: &Env) {
    env.storage()
        .instance()
        .set(&DataKey::AccumulatedFees, &0i128);
}

// ── Profiles ──────────────────────────────────────────────────────────────────

pub fn save_profile(env: &Env, profile: &AspirantProfile) {
    env.storage()
        .persistent()
        .set(&DataKey::Profile(profile.player_address.clone()), profile);
}

pub fn get_profile(env: &Env, player: &Address) -> Result<AspirantProfile, Error> {
    env.storage()
        .persistent()
        .get(&DataKey::Profile(player.clone()))
        .ok_or(Error::ProfileNotFound)
}

pub fn has_profile(env: &Env, player: &Address) -> bool {
    env.storage()
        .persistent()
        .has(&DataKey::Profile(player.clone()))
}

// ── Scout passes ──────────────────────────────────────────────────────────────

pub fn save_scout_pass(env: &Env, pass: &ScoutPass) {
    env.storage()
        .persistent()
        .set(&DataKey::ScoutPass(pass.scout_address.clone()), pass);
}

pub fn get_scout_pass(env: &Env, scout: &Address) -> Result<ScoutPass, Error> {
    env.storage()
        .persistent()
        .get(&DataKey::ScoutPass(scout.clone()))
        .ok_or(Error::ScoutPassNotFound)
}

pub fn has_scout_pass(env: &Env, scout: &Address) -> bool {
    env.storage()
        .persistent()
        .has(&DataKey::ScoutPass(scout.clone()))
}

// ── Handshakes ────────────────────────────────────────────────────────────────

pub fn save_handshake(env: &Env, handshake: &Handshake) {
    env.storage().persistent().set(
        &DataKey::Handshake(handshake.scout.clone(), handshake.player.clone()),
        handshake,
    );
}

pub fn get_handshake(env: &Env, scout: &Address, player: &Address) -> Result<Handshake, Error> {
    env.storage()
        .persistent()
        .get(&DataKey::Handshake(scout.clone(), player.clone()))
        .ok_or(Error::HandshakeNotFound)
}

pub fn has_handshake(env: &Env, scout: &Address, player: &Address) -> bool {
    env.storage()
        .persistent()
        .has(&DataKey::Handshake(scout.clone(), player.clone()))
}
