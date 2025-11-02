#![no_std]

mod events;
mod storage;
mod types;

#[cfg(test)]
mod test;

use soroban_sdk::{contract, contractimpl, contracterror, Address, BytesN, Env, String, Vec};

use storage::Storage;
use types::{BloodGroup, DonationRecord, DonationStatus, TestStatus};

/// Error codes for the contract
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    Unauthorized = 3,
    DonationNotFound = 4,
    DonationAlreadyExists = 5,
    InvalidTemperature = 6,
    InvalidStatus = 7,
    TestNotPassed = 8,
    AlreadyAssigned = 9,
    CannotDiscard = 10,
}

#[contract]
pub struct BloodDonationContract;

#[contractimpl]
impl BloodDonationContract {
    /// Initialize the contract with admin address
    pub fn initialize(env: Env, admin: Address) -> Result<(), Error> {
        if Storage::get_admin(&env).is_some() {
            return Err(Error::AlreadyInitialized);
        }

        admin.require_auth();
        Storage::set_admin(&env, &admin);
        Ok(())
    }

    /// Authorize a hospital (admin only)
    pub fn authorize_hospital(env: Env, admin: Address, hospital: Address) -> Result<(), Error> {
        admin.require_auth();
        
        if !Storage::is_admin(&env, &admin) {
            return Err(Error::Unauthorized);
        }

        Storage::authorize_hospital(&env, &hospital);
        events::hospital_authorized(&env, hospital);
        Ok(())
    }

    /// Revoke hospital authorization (admin only)
    pub fn revoke_hospital(env: Env, admin: Address, hospital: Address) -> Result<(), Error> {
        admin.require_auth();
        
        if !Storage::is_admin(&env, &admin) {
            return Err(Error::Unauthorized);
        }

        Storage::revoke_hospital(&env, &hospital);
        events::hospital_revoked(&env, hospital);
        Ok(())
    }

    /// Register a new blood donation
    pub fn register_donation(
        env: Env,
        hospital: Address,
        donation_id: BytesN<32>,
        donor_id: BytesN<32>,
        blood_group: BloodGroup,
        collection_time: u64,
    ) -> Result<(), Error> {
        hospital.require_auth();

        // Check if hospital is authorized
        if !Storage::is_authorized_hospital(&env, &hospital) {
            return Err(Error::Unauthorized);
        }

        // Check if donation already exists
        if Storage::donation_exists(&env, &donation_id) {
            return Err(Error::DonationAlreadyExists);
        }

        // Create new donation record
        let record = DonationRecord::new(
            &env,
            donation_id.clone(),
            donor_id.clone(),
            blood_group.clone(),
            hospital.clone(),
            collection_time,
        );

        // Save to storage
        Storage::save_donation(&env, &record);

        // Add to index
        let index = Storage::increment_donation_counter(&env);
        Storage::add_to_index(&env, index - 1, &donation_id);

        // Emit event
        events::donation_registered(
            &env,
            donation_id,
            donor_id,
            blood_group,
            hospital,
            collection_time,
        );

        Ok(())
    }

    /// Update test status of a blood donation
    pub fn update_test_status(
        env: Env,
        hospital: Address,
        donation_id: BytesN<32>,
        test_status: TestStatus,
    ) -> Result<(), Error> {
        hospital.require_auth();

        if !Storage::is_authorized_hospital(&env, &hospital) {
            return Err(Error::Unauthorized);
        }

        let mut record = Storage::get_donation(&env, &donation_id)
            .ok_or(Error::DonationNotFound)?;

        let old_status = record.test_status.clone();
        record.test_status = test_status.clone();

        // If test passed, move to Tested status
        if test_status == TestStatus::Passed && record.status == DonationStatus::Collected {
            record.status = DonationStatus::Tested;
        }

        Storage::save_donation(&env, &record);
        Storage::extend_donation_ttl(&env, &donation_id);

        events::test_updated(&env, donation_id, old_status, test_status);

        Ok(())
    }

    /// Update storage location and temperature
    pub fn update_storage(
        env: Env,
        hospital: Address,
        donation_id: BytesN<32>,
        storage_location: String,
        temperature: i32,
    ) -> Result<(), Error> {
        hospital.require_auth();

        if !Storage::is_authorized_hospital(&env, &hospital) {
            return Err(Error::Unauthorized);
        }

        // Validate temperature range (2°C to 8°C)
        if !DonationRecord::validate_temperature(temperature) {
            return Err(Error::InvalidTemperature);
        }

        let mut record = Storage::get_donation(&env, &donation_id)
            .ok_or(Error::DonationNotFound)?;

        record.storage_location = storage_location.clone();
        record.storage_temp_celsius = temperature;

        // If tested and not yet stored, move to Stored status
        if record.test_status == TestStatus::Passed && record.status == DonationStatus::Tested {
            record.status = DonationStatus::Stored;
        }

        Storage::save_donation(&env, &record);
        Storage::extend_donation_ttl(&env, &donation_id);

        events::storage_updated(&env, donation_id, storage_location, temperature);

        Ok(())
    }

    /// Mark blood unit as ready for use (moves to Stored if all checks pass)
    pub fn mark_ready_for_use(
        env: Env,
        hospital: Address,
        donation_id: BytesN<32>,
    ) -> Result<(), Error> {
        hospital.require_auth();

        if !Storage::is_authorized_hospital(&env, &hospital) {
            return Err(Error::Unauthorized);
        }

        let mut record = Storage::get_donation(&env, &donation_id)
            .ok_or(Error::DonationNotFound)?;

        // Can only mark as ready if test passed
        if record.test_status != TestStatus::Passed {
            return Err(Error::TestNotPassed);
        }

        let old_status = record.status.clone();
        record.status = DonationStatus::Stored;

        Storage::save_donation(&env, &record);
        Storage::extend_donation_ttl(&env, &donation_id);

        events::status_changed(&env, donation_id, old_status, DonationStatus::Stored);

        Ok(())
    }

    /// Assign blood unit to a recipient
    pub fn assign_to_recipient(
        env: Env,
        hospital: Address,
        donation_id: BytesN<32>,
        recipient_id: BytesN<32>,
        delivery_time: u64,
    ) -> Result<(), Error> {
        hospital.require_auth();

        if !Storage::is_authorized_hospital(&env, &hospital) {
            return Err(Error::Unauthorized);
        }

        let mut record = Storage::get_donation(&env, &donation_id)
            .ok_or(Error::DonationNotFound)?;

        // Validate can assign
        if !record.can_assign_to_recipient() {
            return Err(Error::InvalidStatus);
        }

        record.has_recipient = true;
        record.recipient_id = recipient_id.clone();
        record.delivery_time = delivery_time;
        
        let old_status = record.status.clone();
        record.status = DonationStatus::Dispatched;

        Storage::save_donation(&env, &record);
        Storage::extend_donation_ttl(&env, &donation_id);

        events::assigned_to_recipient(&env, donation_id.clone(), recipient_id, delivery_time);
        events::status_changed(&env, donation_id, old_status, DonationStatus::Dispatched);

        Ok(())
    }

    /// Mark donation as delivered
    pub fn mark_delivered(
        env: Env,
        hospital: Address,
        donation_id: BytesN<32>,
    ) -> Result<(), Error> {
        hospital.require_auth();

        if !Storage::is_authorized_hospital(&env, &hospital) {
            return Err(Error::Unauthorized);
        }

        let mut record = Storage::get_donation(&env, &donation_id)
            .ok_or(Error::DonationNotFound)?;

        if record.status != DonationStatus::Dispatched {
            return Err(Error::InvalidStatus);
        }

        let old_status = record.status.clone();
        record.status = DonationStatus::Delivered;

        Storage::save_donation(&env, &record);
        Storage::extend_donation_ttl(&env, &donation_id);

        events::status_changed(&env, donation_id, old_status, DonationStatus::Delivered);

        Ok(())
    }

    /// Discard a blood unit with reason
    pub fn discard_blood_unit(
        env: Env,
        hospital: Address,
        donation_id: BytesN<32>,
        reason: String,
    ) -> Result<(), Error> {
        hospital.require_auth();

        if !Storage::is_authorized_hospital(&env, &hospital) {
            return Err(Error::Unauthorized);
        }

        let mut record = Storage::get_donation(&env, &donation_id)
            .ok_or(Error::DonationNotFound)?;

        if !record.can_discard() {
            return Err(Error::CannotDiscard);
        }

        let old_status = record.status.clone();
        record.status = DonationStatus::Discarded;
        record.discard_reason = Some(reason.clone());

        Storage::save_donation(&env, &record);
        Storage::extend_donation_ttl(&env, &donation_id);

        events::discarded(&env, donation_id.clone(), reason);
        events::status_changed(&env, donation_id, old_status, DonationStatus::Discarded);

        Ok(())
    }

    /// Get donation record by ID (read-only)
    pub fn get_donation(env: Env, donation_id: BytesN<32>) -> Option<DonationRecord> {
        Storage::get_donation(&env, &donation_id)
    }

    /// Get only the status of a donation (read-only)
    pub fn get_status(env: Env, donation_id: BytesN<32>) -> Option<DonationStatus> {
        Storage::get_donation(&env, &donation_id).map(|r| r.status)
    }

    /// Check if hospital is authorized (read-only)
    pub fn is_authorized(env: Env, hospital: Address) -> bool {
        Storage::is_authorized_hospital(&env, &hospital)
    }

    /// Get total number of donations (read-only)
    pub fn get_donation_count(env: Env) -> u32 {
        Storage::get_donation_counter(&env)
    }

    /// List donations with pagination (read-only)
    /// Returns vector of donation IDs from start_index to end_index (exclusive)
    pub fn list_donations(env: Env, start_index: u32, limit: u32) -> Vec<BytesN<32>> {
        let mut result = Vec::new(&env);
        let total = Storage::get_donation_counter(&env);
        let end_index = (start_index + limit).min(total);

        for i in start_index..end_index {
            if let Some(donation_id) = Storage::get_from_index(&env, i) {
                result.push_back(donation_id);
            }
        }

        result
    }

    /// Get donation records in batch (read-only)
    pub fn get_donations_batch(env: Env, donation_ids: Vec<BytesN<32>>) -> Vec<DonationRecord> {
        let mut result = Vec::new(&env);

        for donation_id in donation_ids.iter() {
            if let Some(record) = Storage::get_donation(&env, &donation_id) {
                result.push_back(record);
            }
        }

        result
    }
}
