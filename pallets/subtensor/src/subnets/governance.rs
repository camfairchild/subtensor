use super::*;
use frame_system::ensure_root;
use sp_core::Get;
use substrate_fixed::types::U96F32;
use subtensor_runtime_common::{NetUid, TaoCurrency};
impl<T: Config> Pallet<T> {
    // A `true` vote means to not emit TAO to the subnet.
    pub fn do_set_root_emission_vote(
        origin: T::RuntimeOrigin,
        hotkey: T::AccountId,
        netuid: NetUid,
        vote: bool,
    ) -> DispatchResult {
        let coldkey = ensure_signed(origin)?;
        ensure!(Self::if_subnet_exist(netuid), Error::<T>::SubnetNotExists);
        ensure!(
            Self::coldkey_owns_hotkey(&coldkey, &hotkey),
            Error::<T>::NonAssociatedColdKey
        );

        // Check root stake above threshold
        let root_stake = Self::get_stake_for_hotkey_on_subnet(&hotkey, NetUid::ROOT);
        ensure!(
            root_stake.to_u64() > Self::get_stake_threshold(),
            Error::<T>::NotEnoughStake
        );

        RootEmissionVotes::<T>::insert(netuid, hotkey, vote);
        Self::deposit_event(Event::RootEmissionVoteSet {
            netuid,
            hotkey,
            vote,
        });

        Ok(())
    }

    pub fn get_root_emission_vote(netuid: NetUid) -> bool {
        // total TAO staked to root validators
        let root_tao: U96F32 = SubnetTAO::<T>::get(NetUid::ROOT).saturating_to_fixed();
        // minimum amount of stake to vote
        let voter_stake_threshold: TaoCurrency = Self::get_stake_threshold().into();

        let total_stake_in_favour: U96F32 = U96F32::from_num(
            RootEmissionVotes::<T>::iter_prefix(netuid)
                .filter(|(_, vote)| *vote)
                .map(|(hotkey, _)| {
                    Self::get_stake_for_hotkey_on_subnet(&hotkey, NetUid::ROOT).into()
                })
                .filter(|stake| *stake > voter_stake_threshold.into())
                .sum::<u64>(),
        );

        let vote_threshold: U96F32 = Self::get_root_emission_vote_threshold();
        total_stake_in_favour
            .checked_div(root_tao)
            .and_then(|pc| Some(pc >= vote_threshold))
            .unwrap_or(false)
    }

    pub fn get_root_emission_vote_threshold() -> U96F32 {
        return RootEmissionVoteThreshold::<T>::get();
    }

    pub fn set_root_emission_vote_threshold(
        origin: T::RuntimeOrigin,
        threshold: U96F32,
    ) -> DispatchResult {
        ensure_root(origin)?;
        RootEmissionVoteThreshold::<T>::set(threshold);
        Self::deposit_event(Event::RootEmissionVoteThresholdSet(threshold));
        Ok(())
    }
}
