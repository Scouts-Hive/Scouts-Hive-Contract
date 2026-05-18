use soroban_sdk::{Address, Env, token};

use crate::{errors::Error, events, storage};

/// Transfers the contact fee from `scout` into the contract and accumulates it.
/// The scout must have pre-approved the contract to spend at least `fee_amount`
/// before calling `initiate_contact`.
pub fn collect_contact_fee(env: &Env, scout: &Address) -> Result<(), Error> {
    let fee_bps = storage::get_contact_fee_bps(env);
    if fee_bps == 0 {
        return Ok(()); // free contact
    }

    let fee_amount = fee_bps as i128;
    let usdc = storage::get_usdc_token(env)?;
    let token_client = token::Client::new(env, &usdc);
    // transfer_from requires the scout to have approved the contract as spender
    token_client.transfer_from(
        &env.current_contract_address(),
        scout,
        &env.current_contract_address(),
        &fee_amount,
    );
    storage::add_accumulated_fees(env, fee_amount);
    Ok(())
}

/// Player pays to boost their profile.
pub fn boost_profile(env: &Env, player: Address, duration_days: u32) -> Result<(), Error> {
    player.require_auth();

    if duration_days == 0 {
        return Err(Error::InvalidAmount);
    }

    // Boost fee = duration_days * contact_fee_bps (simple linear pricing)
    let fee_bps = storage::get_contact_fee_bps(env);
    let fee_amount = (fee_bps as i128) * (duration_days as i128);
    if fee_amount == 0 {
        return Err(Error::InvalidAmount);
    }

    let usdc = storage::get_usdc_token(env)?;
    let token_client = token::Client::new(env, &usdc);
    token_client.transfer_from(
        &env.current_contract_address(),
        &player,
        &env.current_contract_address(),
        &fee_amount,
    );
    storage::add_accumulated_fees(env, fee_amount);

    // Update boosted_until on the profile
    let mut profile = storage::get_profile(env, &player)?;
    let seconds = (duration_days as u64) * 86_400;
    let now = env.ledger().timestamp();
    profile.boosted_until = if profile.boosted_until > now {
        profile.boosted_until + seconds
    } else {
        now + seconds
    };
    storage::save_profile(env, &profile);
    events::profile_boosted(env, &player, duration_days);
    Ok(())
}

/// Admin withdraws accumulated platform fees.
pub fn withdraw_fees(env: &Env, caller: Address, to: Address) -> Result<(), Error> {
    caller.require_auth();
    let admin = storage::get_admin(env)?;
    if caller != admin {
        return Err(Error::Unauthorized);
    }

    let amount = storage::get_accumulated_fees(env);
    if amount == 0 {
        return Err(Error::NoFeesToWithdraw);
    }

    let usdc = storage::get_usdc_token(env)?;
    let token_client = token::Client::new(env, &usdc);
    token_client.transfer(&env.current_contract_address(), &to, &amount);
    storage::clear_accumulated_fees(env);
    events::fees_withdrawn(env, &to, amount);
    Ok(())
}
