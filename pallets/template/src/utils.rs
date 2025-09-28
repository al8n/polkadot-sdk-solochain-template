use frame_support::crypto::ecdsa::ECDSAExt;
use sp_core::{ecdsa, Pair, H160};

pub(super) fn generate() -> H160 {
    // 1) ECDSA keypair (secp256k1)
    let pair = ecdsa::Pair::generate().0;
    let pubkey = pair.public();

    H160::from(pubkey.to_eth_address().expect("to_eth_address"))
}
