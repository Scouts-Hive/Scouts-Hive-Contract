use soroban_sdk::{Address, Env};

use crate::{errors::Error, events, payments, storage, types::Handshake};

pub fn initiate_contact(env: &Env, scout: Address, player: Address) -> Result<(), Error> {
    scout.require_auth();

    // Scout Pass gate
    let pass = storage::get_scout_pass(env, &scout)?;
    if !pass.is_active {
        return Err(Error::NotVerifiedScout);
    }

    // Player must exist
    if !storage::has_profile(env, &player) {
        return Err(Error::ProfileNotFound);
    }

    // No duplicate handshakes
    if storage::has_handshake(env, &scout, &player) {
        return Err(Error::HandshakeAlreadyExists);
    }

    // Collect contact fee
    payments::collect_contact_fee(env, &scout)?;

    let handshake = Handshake {
        scout: scout.clone(),
        player: player.clone(),
        initiated_at: env.ledger().timestamp(),
    };
    storage::save_handshake(env, &handshake);
    events::contact_initiated(env, &scout, &player);
    Ok(())
}

pub fn get_handshake(env: &Env, scout: Address, player: Address) -> Result<Handshake, Error> {
    storage::get_handshake(env, &scout, &player)
}
