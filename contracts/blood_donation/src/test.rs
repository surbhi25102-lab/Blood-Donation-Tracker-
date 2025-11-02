#![cfg(test)]

use soroban_sdk::{testutils::Address as _, Address, BytesN, Env, String};

use crate::{
    types::{BloodGroup, DonationStatus, TestStatus},
    BloodDonationContract, BloodDonationContractClient,
};

fn create_test_env() -> (Env, BloodDonationContractClient<'static>, Address, Address, Address) {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register_contract(None, BloodDonationContract);
    let client = BloodDonationContractClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    let hospital1 = Address::generate(&env);
    let hospital2 = Address::generate(&env);

    (env, client, admin, hospital1, hospital2)
}

fn generate_donation_id(env: &Env, seed: u32) -> BytesN<32> {
    let mut bytes = [0u8; 32];
    bytes[0..4].copy_from_slice(&seed.to_le_bytes());
    BytesN::from_array(env, &bytes)
}

fn generate_donor_id(env: &Env, seed: u32) -> BytesN<32> {
    let mut bytes = [0u8; 32];
    bytes[4..8].copy_from_slice(&seed.to_le_bytes());
    BytesN::from_array(env, &bytes)
}

fn generate_recipient_id(env: &Env, seed: u32) -> BytesN<32> {
    let mut bytes = [0u8; 32];
    bytes[8..12].copy_from_slice(&seed.to_le_bytes());
    BytesN::from_array(env, &bytes)
}

#[test]
fn test_initialize_contract() {
    let (env, client, admin, _, _) = create_test_env();

    // Initialize contract
    client.initialize(&admin);

    // Verify hospital authorization works after init
    let hospital = Address::generate(&env);
    client.authorize_hospital(&admin, &hospital);
    assert!(client.is_authorized(&hospital));
}

#[test]
#[should_panic]
fn test_initialize_twice_fails() {
    let (_, client, admin, _, _) = create_test_env();

    client.initialize(&admin);
    // Should panic on second initialization
    client.initialize(&admin);
}

#[test]
fn test_authorize_and_revoke_hospital() {
    let (_, client, admin, hospital1, hospital2) = create_test_env();

    client.initialize(&admin);

    // Authorize hospital1
    client.authorize_hospital(&admin, &hospital1);
    assert!(client.is_authorized(&hospital1));
    assert!(!client.is_authorized(&hospital2));

    // Authorize hospital2
    client.authorize_hospital(&admin, &hospital2);
    assert!(client.is_authorized(&hospital2));

    // Revoke hospital1
    client.revoke_hospital(&admin, &hospital1);
    assert!(!client.is_authorized(&hospital1));
    assert!(client.is_authorized(&hospital2));
}

#[test]
fn test_register_donation_success() {
    let (env, client, admin, hospital1, _) = create_test_env();

    client.initialize(&admin);
    client.authorize_hospital(&admin, &hospital1);

    let donation_id = generate_donation_id(&env, 1);
    let donor_id = generate_donor_id(&env, 100);
    let collection_time = 1700000000u64;

    // Register donation
    client.register_donation(
        &hospital1,
        &donation_id,
        &donor_id,
        &BloodGroup::OPositive,
        &collection_time,
    );

    // Verify donation exists and has correct data
    let record = client.get_donation(&donation_id).unwrap();
    assert_eq!(record.donation_id, donation_id);
    assert_eq!(record.donor_id, donor_id);
    assert_eq!(record.blood_group, BloodGroup::OPositive);
    assert_eq!(record.collection_time, collection_time);
    assert_eq!(record.status, DonationStatus::Collected);
    assert_eq!(record.test_status, TestStatus::Pending);

    // Verify counter incremented
    assert_eq!(client.get_donation_count(), 1);
}

#[test]
#[should_panic]
fn test_register_donation_unauthorized_hospital() {
    let (env, client, admin, _, _) = create_test_env();

    client.initialize(&admin);

    let unauthorized_hospital = Address::generate(&env);
    let donation_id = generate_donation_id(&env, 1);
    let donor_id = generate_donor_id(&env, 100);

    // Should panic - hospital not authorized
    client.register_donation(
        &unauthorized_hospital,
        &donation_id,
        &donor_id,
        &BloodGroup::APositive,
        &1700000000u64,
    );
}

#[test]
#[should_panic]
fn test_register_duplicate_donation_fails() {
    let (env, client, admin, hospital1, _) = create_test_env();

    client.initialize(&admin);
    client.authorize_hospital(&admin, &hospital1);

    let donation_id = generate_donation_id(&env, 1);
    let donor_id = generate_donor_id(&env, 100);

    client.register_donation(
        &hospital1,
        &donation_id,
        &donor_id,
        &BloodGroup::OPositive,
        &1700000000u64,
    );

    // Try to register again with same ID - should fail
    client.register_donation(
        &hospital1,
        &donation_id,
        &donor_id,
        &BloodGroup::BPositive,
        &1700000001u64,
    );
}

#[test]
fn test_update_test_status() {
    let (env, client, admin, hospital1, _) = create_test_env();

    client.initialize(&admin);
    client.authorize_hospital(&admin, &hospital1);

    let donation_id = generate_donation_id(&env, 1);
    let donor_id = generate_donor_id(&env, 100);

    client.register_donation(
        &hospital1,
        &donation_id,
        &donor_id,
        &BloodGroup::ABPositive,
        &1700000000u64,
    );

    // Update test status to passed
    client.update_test_status(&hospital1, &donation_id, &TestStatus::Passed);

    let record = client.get_donation(&donation_id).unwrap();
    assert_eq!(record.test_status, TestStatus::Passed);
    assert_eq!(record.status, DonationStatus::Tested);
}

#[test]
fn test_update_storage_with_valid_temperature() {
    let (env, client, admin, hospital1, _) = create_test_env();

    client.initialize(&admin);
    client.authorize_hospital(&admin, &hospital1);

    let donation_id = generate_donation_id(&env, 1);
    let donor_id = generate_donor_id(&env, 100);

    client.register_donation(
        &hospital1,
        &donation_id,
        &donor_id,
        &BloodGroup::BNegative,
        &1700000000u64,
    );

    // Update test to passed first
    client.update_test_status(&hospital1, &donation_id, &TestStatus::Passed);

    // Update storage with valid temperature (4°C)
    let location = String::from_str(&env, "BloodBank-A-Rack-5");
    client.update_storage(&hospital1, &donation_id, &location, &4);

    let record = client.get_donation(&donation_id).unwrap();
    assert_eq!(record.storage_location, location);
    assert_eq!(record.storage_temp_celsius, 4);
    assert_eq!(record.status, DonationStatus::Stored);
}

#[test]
#[should_panic]
fn test_update_storage_with_invalid_temperature_too_low() {
    let (env, client, admin, hospital1, _) = create_test_env();

    client.initialize(&admin);
    client.authorize_hospital(&admin, &hospital1);

    let donation_id = generate_donation_id(&env, 1);
    let donor_id = generate_donor_id(&env, 100);

    client.register_donation(
        &hospital1,
        &donation_id,
        &donor_id,
        &BloodGroup::OPositive,
        &1700000000u64,
    );

    let location = String::from_str(&env, "BloodBank-A");
    // Should panic - temperature too low (below 2°C)
    client.update_storage(&hospital1, &donation_id, &location, &1);
}

#[test]
#[should_panic]
fn test_update_storage_with_invalid_temperature_too_high() {
    let (env, client, admin, hospital1, _) = create_test_env();

    client.initialize(&admin);
    client.authorize_hospital(&admin, &hospital1);

    let donation_id = generate_donation_id(&env, 1);
    let donor_id = generate_donor_id(&env, 100);

    client.register_donation(
        &hospital1,
        &donation_id,
        &donor_id,
        &BloodGroup::APositive,
        &1700000000u64,
    );

    let location = String::from_str(&env, "BloodBank-A");
    // Should panic - temperature too high (above 8°C)
    client.update_storage(&hospital1, &donation_id, &location, &9);
}

#[test]
fn test_assign_to_recipient_complete_flow() {
    let (env, client, admin, hospital1, _) = create_test_env();

    client.initialize(&admin);
    client.authorize_hospital(&admin, &hospital1);

    let donation_id = generate_donation_id(&env, 1);
    let donor_id = generate_donor_id(&env, 100);
    let recipient_id = generate_recipient_id(&env, 200);

    // Register donation
    client.register_donation(
        &hospital1,
        &donation_id,
        &donor_id,
        &BloodGroup::OPositive,
        &1700000000u64,
    );

    // Update test status
    client.update_test_status(&hospital1, &donation_id, &TestStatus::Passed);

    // Update storage
    let location = String::from_str(&env, "BloodBank-Main");
    client.update_storage(&hospital1, &donation_id, &location, &5);

    // Assign to recipient
    let delivery_time = 1700010000u64;
    client.assign_to_recipient(&hospital1, &donation_id, &recipient_id, &delivery_time);

    let record = client.get_donation(&donation_id).unwrap();
    assert!(record.has_recipient);
    assert_eq!(record.recipient_id, recipient_id);
    assert_eq!(record.delivery_time, delivery_time);
    assert_eq!(record.status, DonationStatus::Dispatched);
}

#[test]
#[should_panic]
fn test_assign_to_recipient_without_test_passed() {
    let (env, client, admin, hospital1, _) = create_test_env();

    client.initialize(&admin);
    client.authorize_hospital(&admin, &hospital1);

    let donation_id = generate_donation_id(&env, 1);
    let donor_id = generate_donor_id(&env, 100);
    let recipient_id = generate_recipient_id(&env, 200);

    client.register_donation(
        &hospital1,
        &donation_id,
        &donor_id,
        &BloodGroup::OPositive,
        &1700000000u64,
    );

    // Try to assign without passing test - should fail
    client.assign_to_recipient(&hospital1, &donation_id, &recipient_id, &1700010000u64);
}

#[test]
fn test_mark_delivered() {
    let (env, client, admin, hospital1, _) = create_test_env();

    client.initialize(&admin);
    client.authorize_hospital(&admin, &hospital1);

    let donation_id = generate_donation_id(&env, 1);
    let donor_id = generate_donor_id(&env, 100);
    let recipient_id = generate_recipient_id(&env, 200);

    client.register_donation(
        &hospital1,
        &donation_id,
        &donor_id,
        &BloodGroup::ABNegative,
        &1700000000u64,
    );

    client.update_test_status(&hospital1, &donation_id, &TestStatus::Passed);
    
    let location = String::from_str(&env, "BloodBank-Main");
    client.update_storage(&hospital1, &donation_id, &location, &6);

    client.assign_to_recipient(&hospital1, &donation_id, &recipient_id, &1700010000u64);

    // Mark as delivered
    client.mark_delivered(&hospital1, &donation_id);

    let record = client.get_donation(&donation_id).unwrap();
    assert_eq!(record.status, DonationStatus::Delivered);
}

#[test]
fn test_discard_blood_unit() {
    let (env, client, admin, hospital1, _) = create_test_env();

    client.initialize(&admin);
    client.authorize_hospital(&admin, &hospital1);

    let donation_id = generate_donation_id(&env, 1);
    let donor_id = generate_donor_id(&env, 100);

    client.register_donation(
        &hospital1,
        &donation_id,
        &donor_id,
        &BloodGroup::OPositive,
        &1700000000u64,
    );

    client.update_test_status(&hospital1, &donation_id, &TestStatus::Failed);

    // Discard due to failed test
    let reason = String::from_str(&env, "Failed contamination test");
    client.discard_blood_unit(&hospital1, &donation_id, &reason);

    let record = client.get_donation(&donation_id).unwrap();
    assert_eq!(record.status, DonationStatus::Discarded);
    assert_eq!(record.discard_reason, Some(reason));
}

#[test]
#[should_panic]
fn test_cannot_discard_delivered_blood() {
    let (env, client, admin, hospital1, _) = create_test_env();

    client.initialize(&admin);
    client.authorize_hospital(&admin, &hospital1);

    let donation_id = generate_donation_id(&env, 1);
    let donor_id = generate_donor_id(&env, 100);
    let recipient_id = generate_recipient_id(&env, 200);

    client.register_donation(
        &hospital1,
        &donation_id,
        &donor_id,
        &BloodGroup::OPositive,
        &1700000000u64,
    );

    client.update_test_status(&hospital1, &donation_id, &TestStatus::Passed);
    
    let location = String::from_str(&env, "BloodBank-Main");
    client.update_storage(&hospital1, &donation_id, &location, &5);

    client.assign_to_recipient(&hospital1, &donation_id, &recipient_id, &1700010000u64);
    client.mark_delivered(&hospital1, &donation_id);

    // Try to discard delivered blood - should fail
    let reason = String::from_str(&env, "Attempt to discard");
    client.discard_blood_unit(&hospital1, &donation_id, &reason);
}

#[test]
fn test_list_donations() {
    let (env, client, admin, hospital1, _) = create_test_env();

    client.initialize(&admin);
    client.authorize_hospital(&admin, &hospital1);

    // Register multiple donations
    for i in 1..=5 {
        let donation_id = generate_donation_id(&env, i);
        let donor_id = generate_donor_id(&env, 100 + i);
        client.register_donation(
            &hospital1,
            &donation_id,
            &donor_id,
            &BloodGroup::OPositive,
            &(1700000000u64 + i as u64),
        );
    }

    // List all donations
    let donations = client.list_donations(&0, &10);
    assert_eq!(donations.len(), 5);

    // Test pagination
    let first_page = client.list_donations(&0, &3);
    assert_eq!(first_page.len(), 3);

    let second_page = client.list_donations(&3, &3);
    assert_eq!(second_page.len(), 2);
}

#[test]
fn test_get_donations_batch() {
    let (env, client, admin, hospital1, _) = create_test_env();

    client.initialize(&admin);
    client.authorize_hospital(&admin, &hospital1);

    let mut ids = soroban_sdk::Vec::new(&env);

    // Register donations
    for i in 1..=3 {
        let donation_id = generate_donation_id(&env, i);
        let donor_id = generate_donor_id(&env, 100 + i);
        ids.push_back(donation_id.clone());
        
        client.register_donation(
            &hospital1,
            &donation_id,
            &donor_id,
            &BloodGroup::APositive,
            &(1700000000u64 + i as u64),
        );
    }

    // Get batch
    let records = client.get_donations_batch(&ids);
    assert_eq!(records.len(), 3);

    for (i, record) in records.iter().enumerate() {
        assert_eq!(record.donation_id, ids.get(i as u32).unwrap());
    }
}

#[test]
fn test_get_status() {
    let (env, client, admin, hospital1, _) = create_test_env();

    client.initialize(&admin);
    client.authorize_hospital(&admin, &hospital1);

    let donation_id = generate_donation_id(&env, 1);
    let donor_id = generate_donor_id(&env, 100);

    client.register_donation(
        &hospital1,
        &donation_id,
        &donor_id,
        &BloodGroup::OPositive,
        &1700000000u64,
    );

    let status = client.get_status(&donation_id).unwrap();
    assert_eq!(status, DonationStatus::Collected);

    client.update_test_status(&hospital1, &donation_id, &TestStatus::Passed);

    let status = client.get_status(&donation_id).unwrap();
    assert_eq!(status, DonationStatus::Tested);
}

#[test]
fn test_mark_ready_for_use() {
    let (env, client, admin, hospital1, _) = create_test_env();

    client.initialize(&admin);
    client.authorize_hospital(&admin, &hospital1);

    let donation_id = generate_donation_id(&env, 1);
    let donor_id = generate_donor_id(&env, 100);

    client.register_donation(
        &hospital1,
        &donation_id,
        &donor_id,
        &BloodGroup::ONegative,
        &1700000000u64,
    );

    client.update_test_status(&hospital1, &donation_id, &TestStatus::Passed);

    // Mark as ready
    client.mark_ready_for_use(&hospital1, &donation_id);

    let status = client.get_status(&donation_id).unwrap();
    assert_eq!(status, DonationStatus::Stored);
}

#[test]
#[should_panic]
fn test_mark_ready_without_test_passed() {
    let (env, client, admin, hospital1, _) = create_test_env();

    client.initialize(&admin);
    client.authorize_hospital(&admin, &hospital1);

    let donation_id = generate_donation_id(&env, 1);
    let donor_id = generate_donor_id(&env, 100);

    client.register_donation(
        &hospital1,
        &donation_id,
        &donor_id,
        &BloodGroup::OPositive,
        &1700000000u64,
    );

    // Should panic - test not passed yet
    client.mark_ready_for_use(&hospital1, &donation_id);
}

#[test]
fn test_complete_blood_donation_lifecycle() {
    let (env, client, admin, hospital1, _) = create_test_env();

    client.initialize(&admin);
    client.authorize_hospital(&admin, &hospital1);

    let donation_id = generate_donation_id(&env, 1);
    let donor_id = generate_donor_id(&env, 100);
    let recipient_id = generate_recipient_id(&env, 200);

    // 1. Register donation
    client.register_donation(
        &hospital1,
        &donation_id,
        &donor_id,
        &BloodGroup::OPositive,
        &1700000000u64,
    );
    assert_eq!(
        client.get_status(&donation_id).unwrap(),
        DonationStatus::Collected
    );

    // 2. Test blood
    client.update_test_status(&hospital1, &donation_id, &TestStatus::Passed);
    assert_eq!(
        client.get_status(&donation_id).unwrap(),
        DonationStatus::Tested
    );

    // 3. Store blood
    let location = String::from_str(&env, "Main-Storage-Unit-A");
    client.update_storage(&hospital1, &donation_id, &location, &4);
    assert_eq!(
        client.get_status(&donation_id).unwrap(),
        DonationStatus::Stored
    );

    // 4. Assign to recipient
    client.assign_to_recipient(&hospital1, &donation_id, &recipient_id, &1700020000u64);
    assert_eq!(
        client.get_status(&donation_id).unwrap(),
        DonationStatus::Dispatched
    );

    // 5. Mark as delivered
    client.mark_delivered(&hospital1, &donation_id);
    assert_eq!(
        client.get_status(&donation_id).unwrap(),
        DonationStatus::Delivered
    );

    // Verify complete record
    let record = client.get_donation(&donation_id).unwrap();
    assert_eq!(record.test_status, TestStatus::Passed);
    assert!(record.has_recipient);
    assert_eq!(record.recipient_id, recipient_id);
}
