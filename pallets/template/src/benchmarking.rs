//! Benchmarking setup for pallet-template

use super::*;
use crate::Pallet as Template;

use frame_benchmarking::v2::*;
use frame_system::RawOrigin;

use sp_core::Get;

use super::utils::*;

#[benchmarks]
mod benches {
    use super::*;

    /// Benchmark setting the username for a range of lengths.
    ///
    /// `l` varies from 1..=MaxUsernameLen so the generated weights reflect input size.
    #[benchmark]
    fn set_username(l: Linear<1, { T::MaxUsernameLen::get() }>) {
        let caller: T::AccountId = whitelisted_caller();

        let username: Vec<u8> = (0..l).map(|i| b'a' + (i % 26) as u8).collect();

        let eth = generate();

        // Produce a valid sig for (eth, username)
        #[extrinsic_call]
        Template::set_username(RawOrigin::Signed(caller), eth, username.clone());

        // Check storage updated
        assert!(crate::Users::<T>::contains_key(eth));
    }

    // Generate the `benchmarks::tests` suite so `cargo test` works with `--features runtime-benchmarks`
    impl_benchmark_test_suite!(Template, crate::mock::new_test_ext(), crate::mock::Test);
}
