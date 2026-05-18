use soroban_sdk::contracterror;

#[contracterror]
#[derive(Copy, Clone, PartialEq, Eq)]
pub enum Error {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    ProfileNotFound = 3,
    ProfileAlreadyExists = 4,
    NotVerifiedScout = 5,
    ScoutPassAlreadyIssued = 6,
    ScoutPassNotFound = 7,
    HandshakeAlreadyExists = 8,
    InvalidAmount = 9,
    InvalidFeeBps = 10,
    NoFeesToWithdraw = 11,
    Unauthorized = 12,
    InvalidIpfsHash = 13,
    InvalidAge = 14,
    HandshakeNotFound = 15,
}
