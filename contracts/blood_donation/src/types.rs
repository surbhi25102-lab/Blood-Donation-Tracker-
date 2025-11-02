use soroban_sdk::{contracttype, Address, BytesN, Env, String};

/// Blood group types
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BloodGroup {
    APositive,
    ANegative,
    BPositive,
    BNegative,
    ABPositive,
    ABNegative,
    OPositive,
    ONegative,
}

/// Test status for blood units
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TestStatus {
    Pending,
    Passed,
    Failed,
}

/// Overall status of blood donation unit
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DonationStatus {
    Collected,
    Tested,
    Stored,
    Dispatched,
    Delivered,
    Discarded,
}

/// Main donation record structure
#[contracttype]
#[derive(Clone, Debug)]
pub struct DonationRecord {
    pub donation_id: BytesN<32>,
    pub donor_id: BytesN<32>,
    pub blood_group: BloodGroup,
    pub hospital_id: Address,
    pub collection_time: u64,
    pub test_status: TestStatus,
    pub storage_location: String,
    pub storage_temp_celsius: i32,
    pub status: DonationStatus,
    pub has_recipient: bool,
    pub recipient_id: BytesN<32>,
    pub delivery_time: u64,
    pub discard_reason: Option<String>,
}

/// Storage key types for the contract
#[contracttype]
#[derive(Clone, Debug)]
pub enum DataKey {
    // Store individual donation records
    Donation(BytesN<32>),
    // Admin address who can authorize hospitals
    Admin,
    // Authorized hospitals (hospital_address)
    AuthorizedHospital(Address),
    // Counter for tracking total donations
    DonationCounter,
    // Index for listing donations (index -> donation_id)
    DonationIndex(u32),
}

impl DonationRecord {
    /// Create a new donation record
    pub fn new(
        env: &Env,
        donation_id: BytesN<32>,
        donor_id: BytesN<32>,
        blood_group: BloodGroup,
        hospital_id: Address,
        collection_time: u64,
    ) -> Self {
        // Create empty BytesN for default recipient_id
        let empty_bytes = BytesN::from_array(env, &[0u8; 32]);
        
        Self {
            donation_id,
            donor_id,
            blood_group,
            hospital_id,
            collection_time,
            test_status: TestStatus::Pending,
            storage_location: String::from_str(env, ""),
            storage_temp_celsius: 0,
            status: DonationStatus::Collected,
            has_recipient: false,
            recipient_id: empty_bytes,
            delivery_time: 0,
            discard_reason: None,
        }
    }

    /// Validate temperature is within safe range (2°C to 8°C)
    pub fn validate_temperature(temp: i32) -> bool {
        temp >= 2 && temp <= 8
    }

    /// Check if donation can be assigned to recipient
    pub fn can_assign_to_recipient(&self) -> bool {
        matches!(
            self.status,
            DonationStatus::Stored | DonationStatus::Dispatched
        ) && self.test_status == TestStatus::Passed
            && !self.has_recipient
    }

    /// Check if donation can be discarded
    pub fn can_discard(&self) -> bool {
        !matches!(self.status, DonationStatus::Delivered | DonationStatus::Discarded)
    }
}
