use crate::{mock::*, Event, Users};
use frame_support::assert_ok;

use super::utils::generate;

#[test]
fn set_username_and_store_sig() {
    new_test_ext().execute_with(|| {
        System::set_block_number(1);

        let username = b"alice".to_vec();
        let eth = generate();

        // Call extrinsic.
        let who: u64 = 1;
        assert_ok!(Template::set_username(
            RuntimeOrigin::signed(who),
            eth,
            username.clone(),
        ));

        let stored_name = Users::<Test>::get(eth).expect("stored");
        assert_eq!(stored_name.as_slice(), b"alice");

        // Event emitted
        System::assert_last_event(
            Event::Set {
                account_id: eth,
                username: username.try_into().unwrap(),
            }
            .into(),
        );
    });
}
