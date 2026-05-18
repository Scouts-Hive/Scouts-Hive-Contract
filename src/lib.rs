#![no_std]

mod errors;
mod events;
mod handshake;
mod payments;
mod profile_registry;
mod scout_verification;
mod storage;
mod types;

#[cfg(test)]
mod test;

use soroban_sdk::{contract, contractimpl, Address, Env, String, Symbol};

use errors::Error;
use types::{AspirantProfile, Handshake};

#[contract]
pub struct ScoutsHiveContract;

#[contractimpl]
impl ScoutsHiveContract {
    // ── Init ──────────────────────────────────────────────────────────────────

    pub fn initialize(
        env: Env,
        admin: Address,
        usdc_token: Address,
        hive_token: Address,
        contact_fee_bps: u32,
    ) -> Result<(), Error> {
        admin.require_auth();
        if storage::is_initialized(&env) {
            return Err(Error::AlreadyInitialized);
        }
        if contact_fee_bps > 10_000 {
            return Err(Error::InvalidFeeBps);
        }
        storage::set_admin(&env, &admin);
        storage::set_usdc_token(&env, &usdc_token);
        storage::set_hive_token(&env, &hive_token);
        storage::set_contact_fee_bps(&env, contact_fee_bps);
        Ok(())
    }

    // ── Admin ─────────────────────────────────────────────────────────────────

    pub fn issue_scout_pass(env: Env, caller: Address, scout: Address) -> Result<(), Error> {
        scout_verification::issue_scout_pass(&env, caller, scout)
    }

    pub fn revoke_scout_pass(env: Env, caller: Address, scout: Address) -> Result<(), Error> {
        scout_verification::revoke_scout_pass(&env, caller, scout)
    }

    pub fn update_contact_fee(env: Env, caller: Address, fee_bps: u32) -> Result<(), Error> {
        caller.require_auth();
        let admin = storage::get_admin(&env)?;
        if caller != admin {
            return Err(Error::Unauthorized);
        }
        if fee_bps > 10_000 {
            return Err(Error::InvalidFeeBps);
        }
        storage::set_contact_fee_bps(&env, fee_bps);
        Ok(())
    }

    pub fn withdraw_fees(env: Env, caller: Address, to: Address) -> Result<(), Error> {
        payments::withdraw_fees(&env, caller, to)
    }

    // ── Player ────────────────────────────────────────────────────────────────

    pub fn register_profile(
        env: Env,
        player: Address,
        sport: Symbol,
        position: Symbol,
        age: u32,
        video_ipfs_hash: String,
    ) -> Result<(), Error> {
        profile_registry::register_profile(&env, player, sport, position, age, video_ipfs_hash)
    }

    pub fn update_profile(
        env: Env,
        player: Address,
        video_ipfs_hash: String,
    ) -> Result<(), Error> {
        profile_registry::update_profile(&env, player, video_ipfs_hash)
    }

    pub fn boost_profile(env: Env, player: Address, duration_days: u32) -> Result<(), Error> {
        payments::boost_profile(&env, player, duration_days)
    }

    // ── Scout ─────────────────────────────────────────────────────────────────

    pub fn initiate_contact(env: Env, scout: Address, player: Address) -> Result<(), Error> {
        handshake::initiate_contact(&env, scout, player)
    }

    // ── Queries ───────────────────────────────────────────────────────────────

    pub fn get_profile(env: Env, player: Address) -> Result<AspirantProfile, Error> {
        profile_registry::get_profile(&env, player)
    }

    pub fn is_verified_scout(env: Env, scout: Address) -> bool {
        scout_verification::is_verified_scout(&env, scout)
    }

    pub fn get_handshake(env: Env, scout: Address, player: Address) -> Result<Handshake, Error> {
        handshake::get_handshake(&env, scout, player)
    }

    pub fn get_contact_fee_bps(env: Env) -> u32 {
        storage::get_contact_fee_bps(&env)
    }

    pub fn get_accumulated_fees(env: Env) -> i128 {
        storage::get_accumulated_fees(&env)
    }
}
