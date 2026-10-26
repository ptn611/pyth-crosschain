use {
    anchor_lang::solana_program::pubkey::Pubkey,
    anchor_lang::{declare_id, prelude::*},
    pythnet_sdk::wire::v1::MerklePriceUpdate,
};

pub mod config;
// V-IMPL FIX: cpi module tham chiếu các PostUpdate*Params đã bị ẩn dưới idl-build (xem comment trên)
#[cfg(not(feature = "idl-build"))]
pub mod cpi;
pub mod error;
pub mod pda;
pub mod price_update;
pub mod program;

declare_id!("G6EoTTTgpkNBtVXo96EQp2m6uwwVh2Kt6YidjkmQqoha");

pub const PYTH_PUSH_ORACLE_ID: Pubkey = pubkey!("Bt56KjMCV2Ao7DCCffQ7RqGPt6E2zVRoS32hgzkEfEyZ");

// V-IMPL FIX: các struct này là instruction params của PYTH push program (không được drift dùng);
// field MerklePriceUpdate đến từ pythnet_sdk (plain borsh, không có anchor IdlBuild traits) nên
// dưới feature idl-build derive AnchorSerialize sẽ yêu cầu trait không tồn tại -> E0599.
// ẩn chúng khi build idl-build; hành vi build thường giữ nguyên.
#[cfg(not(feature = "idl-build"))]
#[derive(Debug, AnchorSerialize, AnchorDeserialize, Clone)]
pub struct PostMultiUpdatesAtomicParams {
    pub vaa: Vec<u8>,
    pub merkle_price_updates: Vec<MerklePriceUpdate>,
}

#[cfg(not(feature = "idl-build"))]
#[derive(Debug, AnchorSerialize, AnchorDeserialize, Clone)]
pub struct PostUpdateAtomicParams {
    pub vaa: Vec<u8>,
    pub merkle_price_update: MerklePriceUpdate,
}

#[cfg(not(feature = "idl-build"))]
#[derive(Debug, AnchorSerialize, AnchorDeserialize, Clone)]
pub struct PostUpdateParams {
    pub merkle_price_update: MerklePriceUpdate,
}
