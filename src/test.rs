#![cfg(test)]

use soroban_sdk::{
    symbol_short,
    testutils::Address as _,
    Address, Env, String,
};

use crate::{errors::Error, ScoutsHiveContract, ScoutsHiveContractClient};

// ── Helpers ───────────────────────────────────────────────────────────────────

fn setup() -> (Env, Address, Address, Address, Address) {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let usdc = env.register_stellar_asset_contract_v2(admin.clone()).address();
    let hive = env.register_stellar_asset_contract_v2(admin.clone()).address();
    let contract_id = env.register(ScoutsHiveContract, ());

    ScoutsHiveContractClient::new(&env, &contract_id)
        .initialize(&admin, &usdc, &hive, &500u32);

    (env, contract_id, admin, usdc, hive)
}

fn client<'a>(env: &'a Env, contract_id: &Address) -> ScoutsHiveContractClient<'a> {
    ScoutsHiveContractClient::new(env, contract_id)
}

fn make_player(env: &Env, c: &ScoutsHiveContractClient<'_>) -> Address {
    let player = Address::generate(env);
    c.register_profile(
        &player,
        &symbol_short!("football"),
        &symbol_short!("striker"),
        &22u32,
        &String::from_str(env, "QmTestHash123"),
    );
    player
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[test]
fn test_initialize() {
    let (env, contract_id, _admin, _usdc, _hive) = setup();
    let c = client(&env, &contract_id);
    assert_eq!(c.get_contact_fee_bps(), 500u32);
    assert_eq!(c.get_accumulated_fees(), 0i128);
}

#[test]
fn test_double_initialize_fails() {
    let (env, contract_id, admin, usdc, hive) = setup();
    let c = client(&env, &contract_id);
    let result = c.try_initialize(&admin, &usdc, &hive, &500u32);
    assert_eq!(result, Err(Ok(Error::AlreadyInitialized)));
}

#[test]
fn test_register_and_get_profile() {
    let (env, contract_id, _admin, _usdc, _hive) = setup();
    let c = client(&env, &contract_id);
    let player = make_player(&env, &c);
    let profile = c.get_profile(&player);
    assert_eq!(profile.age, 22u32);
}

#[test]
fn test_duplicate_profile_fails() {
    let (env, contract_id, _admin, _usdc, _hive) = setup();
    let c = client(&env, &contract_id);
    let player = make_player(&env, &c);
    let result = c.try_register_profile(
        &player,
        &symbol_short!("football"),
        &symbol_short!("striker"),
        &22u32,
        &String::from_str(&env, "QmTestHash123"),
    );
    assert_eq!(result, Err(Ok(Error::ProfileAlreadyExists)));
}

#[test]
fn test_update_profile() {
    let (env, contract_id, _admin, _usdc, _hive) = setup();
    let c = client(&env, &contract_id);
    let player = make_player(&env, &c);
    c.update_profile(&player, &String::from_str(&env, "QmNewHash456"));
    let profile = c.get_profile(&player);
    assert_eq!(profile.video_ipfs_hash, String::from_str(&env, "QmNewHash456"));
}

#[test]
fn test_issue_and_verify_scout_pass() {
    let (env, contract_id, admin, _usdc, _hive) = setup();
    let c = client(&env, &contract_id);
    let scout = Address::generate(&env);
    assert!(!c.is_verified_scout(&scout));
    c.issue_scout_pass(&admin, &scout);
    assert!(c.is_verified_scout(&scout));
}

#[test]
fn test_revoke_scout_pass() {
    let (env, contract_id, admin, _usdc, _hive) = setup();
    let c = client(&env, &contract_id);
    let scout = Address::generate(&env);
    c.issue_scout_pass(&admin, &scout);
    c.revoke_scout_pass(&admin, &scout);
    assert!(!c.is_verified_scout(&scout));
}

#[test]
fn test_unverified_scout_cannot_initiate_contact() {
    let (env, contract_id, _admin, _usdc, _hive) = setup();
    let c = client(&env, &contract_id);
    let scout = Address::generate(&env);
    let player = make_player(&env, &c);
    let result = c.try_initiate_contact(&scout, &player);
    assert_eq!(result, Err(Ok(Error::ScoutPassNotFound)));
}

#[test]
fn test_invalid_age_rejected() {
    let (env, contract_id, _admin, _usdc, _hive) = setup();
    let c = client(&env, &contract_id);
    let player = Address::generate(&env);
    let result = c.try_register_profile(
        &player,
        &symbol_short!("football"),
        &symbol_short!("striker"),
        &10u32,
        &String::from_str(&env, "QmHash"),
    );
    assert_eq!(result, Err(Ok(Error::InvalidAge)));
}

#[test]
fn test_empty_ipfs_hash_rejected() {
    let (env, contract_id, _admin, _usdc, _hive) = setup();
    let c = client(&env, &contract_id);
    let player = Address::generate(&env);
    let result = c.try_register_profile(
        &player,
        &symbol_short!("football"),
        &symbol_short!("striker"),
        &22u32,
        &String::from_str(&env, ""),
    );
    assert_eq!(result, Err(Ok(Error::InvalidIpfsHash)));
}
