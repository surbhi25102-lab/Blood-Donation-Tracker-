use soroban_sdk::{Address, BytesN, Env};

use crate::types::{DataKey, DonationRecord};

/// Storage helper functions for the blood donation contract
pub struct Storage;

impl Storage {
    /// Save a donation record to persistent storage
    pub fn save_donation(env: &Env, record: &DonationRecord) {
        let key = DataKey::Donation(record.donation_id.clone());
        env.storage().persistent().set(&key, record);
    }

    /// Get a donation record by ID
    pub fn get_donation(env: &Env, donation_id: &BytesN<32>) -> Option<DonationRecord> {
        let key = DataKey::Donation(donation_id.clone());
        env.storage().persistent().get(&key)
    }

    /// Check if donation exists
    pub fn donation_exists(env: &Env, donation_id: &BytesN<32>) -> bool {
        let key = DataKey::Donation(donation_id.clone());
        env.storage().persistent().has(&key)
    }

    /// Set the admin address
    pub fn set_admin(env: &Env, admin: &Address) {
        env.storage().instance().set(&DataKey::Admin, admin);
    }

    /// Get the admin address
    pub fn get_admin(env: &Env) -> Option<Address> {
        env.storage().instance().get(&DataKey::Admin)
    }

    /// Check if address is admin
    pub fn is_admin(env: &Env, address: &Address) -> bool {
        if let Some(admin) = Self::get_admin(env) {
            admin == *address
        } else {
            false
        }
    }

    /// Authorize a hospital
    pub fn authorize_hospital(env: &Env, hospital: &Address) {
        let key = DataKey::AuthorizedHospital(hospital.clone());
        env.storage().persistent().set(&key, &true);
    }

    /// Revoke hospital authorization
    pub fn revoke_hospital(env: &Env, hospital: &Address) {
        let key = DataKey::AuthorizedHospital(hospital.clone());
        env.storage().persistent().remove(&key);
    }

    /// Check if hospital is authorized
    pub fn is_authorized_hospital(env: &Env, hospital: &Address) -> bool {
        let key = DataKey::AuthorizedHospital(hospital.clone());
        env.storage()
            .persistent()
            .get(&key)
            .unwrap_or(false)
    }

    /// Increment and get donation counter
    pub fn increment_donation_counter(env: &Env) -> u32 {
        let key = DataKey::DonationCounter;
        let current: u32 = env.storage().persistent().get(&key).unwrap_or(0);
        let next = current + 1;
        env.storage().persistent().set(&key, &next);
        next
    }

    /// Get current donation counter
    pub fn get_donation_counter(env: &Env) -> u32 {
        env.storage()
            .persistent()
            .get(&DataKey::DonationCounter)
            .unwrap_or(0)
    }

    /// Add donation ID to index for listing
    pub fn add_to_index(env: &Env, index: u32, donation_id: &BytesN<32>) {
        let key = DataKey::DonationIndex(index);
        env.storage().persistent().set(&key, donation_id);
    }

    /// Get donation ID from index
    pub fn get_from_index(env: &Env, index: u32) -> Option<BytesN<32>> {
        let key = DataKey::DonationIndex(index);
        env.storage().persistent().get(&key)
    }

    /// Extend TTL for donation record (keep data alive)
    pub fn extend_donation_ttl(env: &Env, donation_id: &BytesN<32>) {
        let key = DataKey::Donation(donation_id.clone());
        env.storage()
            .persistent()
            .extend_ttl(&key, 100, 100);
    }
}
