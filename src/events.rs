use soroban_sdk::{symbol_short, Address, Env};

pub fn profile_registered(env: &Env, player: &Address) {
    env.events().publish((symbol_short!("prof_reg"),), player.clone());
}

pub fn profile_updated(env: &Env, player: &Address) {
    env.events().publish((symbol_short!("prof_upd"),), player.clone());
}

pub fn scout_pass_issued(env: &Env, scout: &Address) {
    env.events().publish((symbol_short!("pass_iss"),), scout.clone());
}

pub fn scout_pass_revoked(env: &Env, scout: &Address) {
    env.events().publish((symbol_short!("pass_rev"),), scout.clone());
}

pub fn contact_initiated(env: &Env, scout: &Address, player: &Address) {
    env.events().publish((symbol_short!("contact"),), (scout.clone(), player.clone()));
}

pub fn profile_boosted(env: &Env, player: &Address, duration_days: u32) {
    env.events().publish((symbol_short!("boosted"),), (player.clone(), duration_days));
}

pub fn fees_withdrawn(env: &Env, to: &Address, amount: i128) {
    env.events().publish((symbol_short!("fees_out"),), (to.clone(), amount));
}
