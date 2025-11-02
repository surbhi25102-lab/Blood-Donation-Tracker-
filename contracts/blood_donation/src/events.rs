use soroban_sdk::{Address, BytesN, Env, String, Symbol};

use crate::types::{BloodGroup, DonationStatus, TestStatus};

/// Event: Donation registered
pub fn donation_registered(
    env: &Env,
    donation_id: BytesN<32>,
    donor_id: BytesN<32>,
    blood_group: BloodGroup,
    hospital_id: Address,
    collection_time: u64,
) {
    let topics = (Symbol::new(env, "donation_registered"), donation_id);
    env.events().publish(
        topics,
        (donor_id, blood_group, hospital_id, collection_time),
    );
}

/// Event: Test status updated
pub fn test_updated(
    env: &Env,
    donation_id: BytesN<32>,
    old_status: TestStatus,
    new_status: TestStatus,
) {
    let topics = (Symbol::new(env, "test_updated"), donation_id);
    env.events().publish(topics, (old_status, new_status));
}

/// Event: Storage information updated
pub fn storage_updated(
    env: &Env,
    donation_id: BytesN<32>,
    storage_location: String,
    temperature: i32,
) {
    let topics = (Symbol::new(env, "storage_updated"), donation_id);
    env.events().publish(topics, (storage_location, temperature));
}

/// Event: Donation status changed
pub fn status_changed(
    env: &Env,
    donation_id: BytesN<32>,
    old_status: DonationStatus,
    new_status: DonationStatus,
) {
    let topics = (Symbol::new(env, "status_changed"), donation_id);
    env.events().publish(topics, (old_status, new_status));
}

/// Event: Assigned to recipient
pub fn assigned_to_recipient(
    env: &Env,
    donation_id: BytesN<32>,
    recipient_id: BytesN<32>,
    delivery_time: u64,
) {
    let topics = (Symbol::new(env, "assigned_to_recipient"), donation_id);
    env.events().publish(topics, (recipient_id, delivery_time));
}

/// Event: Blood unit discarded
pub fn discarded(env: &Env, donation_id: BytesN<32>, reason: String) {
    let topics = (Symbol::new(env, "discarded"), donation_id);
    env.events().publish(topics, reason);
}

/// Event: Hospital authorized
pub fn hospital_authorized(env: &Env, hospital_id: Address) {
    let topics = (Symbol::new(env, "hospital_authorized"),);
    env.events().publish(topics, hospital_id);
}

/// Event: Hospital authorization revoked
pub fn hospital_revoked(env: &Env, hospital_id: Address) {
    let topics = (Symbol::new(env, "hospital_revoked"),);
    env.events().publish(topics, hospital_id);
}
