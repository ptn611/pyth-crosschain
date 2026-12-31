use anchor_lang::{account, prelude::*};

#[account]
#[derive(Default)]
/// This struct records
pub struct ClaimRecord {
    pub sequence: u64,
}
