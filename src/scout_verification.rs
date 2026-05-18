use soroban_sdk::{Address, Env};

use crate::{errors::Error, events, storage, types::ScoutPass};

pub fn issue_scout_pass(env: &Env, caller: Address, scout: Address) -> Result<(), Error> {
    caller.require_auth();
    let admin = storage::get_admin(env)?;
    if caller != admin {
        return Err(Error::Unauthorized);
    }
    if storage::has_scout_pass(env, &scout) {
        return Err(Error::ScoutPassAlreadyIssued);
    }

    let pass = ScoutPass {
        scout_address: scout.clone(),
        issued_at: env.ledger().timestamp(),
        is_active: true,
    };
    storage::save_scout_pass(env, &pass);
    events::scout_pass_issued(env, &scout);
    Ok(())
}

pub fn revoke_scout_pass(env: &Env, caller: Address, scout: Address) -> Result<(), Error> {
    caller.require_auth();
    let admin = storage::get_admin(env)?;
    if caller != admin {
        return Err(Error::Unauthorized);
    }

    let mut pass = storage::get_scout_pass(env, &scout)?;
    pass.is_active = false;
    storage::save_scout_pass(env, &pass);
    events::scout_pass_revoked(env, &scout);
    Ok(())
}

pub fn is_verified_scout(env: &Env, scout: Address) -> bool {
    storage::get_scout_pass(env, &scout)
        .map(|p| p.is_active)
        .unwrap_or(false)
}
