use soroban_sdk::{Address, Env, String, Symbol};

use crate::{errors::Error, events, storage, types::AspirantProfile};

pub fn register_profile(
    env: &Env,
    player: Address,
    sport: Symbol,
    position: Symbol,
    age: u32,
    video_ipfs_hash: String,
) -> Result<(), Error> {
    player.require_auth();

    if age < 14 || age > 45 {
        return Err(Error::InvalidAge);
    }
    if video_ipfs_hash.len() == 0 {
        return Err(Error::InvalidIpfsHash);
    }
    if storage::has_profile(env, &player) {
        return Err(Error::ProfileAlreadyExists);
    }

    let profile = AspirantProfile {
        player_address: player.clone(),
        sport,
        position,
        age,
        video_ipfs_hash,
        boosted_until: 0,
    };
    storage::save_profile(env, &profile);
    events::profile_registered(env, &player);
    Ok(())
}

pub fn update_profile(
    env: &Env,
    player: Address,
    video_ipfs_hash: String,
) -> Result<(), Error> {
    player.require_auth();

    if video_ipfs_hash.len() == 0 {
        return Err(Error::InvalidIpfsHash);
    }

    let mut profile = storage::get_profile(env, &player)?;
    profile.video_ipfs_hash = video_ipfs_hash;
    storage::save_profile(env, &profile);
    events::profile_updated(env, &player);
    Ok(())
}

pub fn get_profile(env: &Env, player: Address) -> Result<AspirantProfile, Error> {
    storage::get_profile(env, &player)
}
