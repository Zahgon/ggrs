use std::collections::HashMap;

use crate::error::GgrsError;
use crate::frame_info::PlayerInput;
use crate::network::messages::ConnectionStatus;
use crate::sync_layer::SyncLayer;
use crate::{Config, Frame, GgrsRequest, PlayerHandle};

pub struct SyncTestSession<T>
where
    T: Config,
{
    num_players: usize,
    max_prediction: usize,
    check_distance: usize,
    sync_layer: SyncLayer<T>,
    dummy_connect_status: Vec<ConnectionStatus>,
    checksum_history: HashMap<Frame, Option<u128>>,
    local_inputs: HashMap<PlayerHandle, PlayerInput<T::Input>>,
}

impl<T: Config> SyncTestSession<T> {
    pub(crate) fn new(
        num_players: usize,
        max_prediction: usize,
        check_distance: usize,
        input_delay: usize,
    ) -> Self { panic!("STUB: not implemented") }

    pub fn add_local_input(
        &mut self,
        player_handle: PlayerHandle,
        input: T::Input,
    ) -> Result<(), GgrsError> { panic!("STUB: not implemented") }

    pub fn advance_frame(&mut self) -> Result<Vec<GgrsRequest<T>>, GgrsError> { panic!("STUB: not implemented") }

    pub fn current_frame(&self) -> Frame { panic!("STUB: not implemented") }

    pub fn num_players(&self) -> usize { panic!("STUB: not implemented") }

    pub fn max_prediction(&self) -> usize { panic!("STUB: not implemented") }

    pub fn check_distance(&self) -> usize { panic!("STUB: not implemented") }

    fn checksums_consistent(&mut self, frame_to_check: Frame) -> bool { panic!("STUB: not implemented") }

    fn adjust_gamestate(&mut self, frame_to: Frame, requests: &mut Vec<GgrsRequest<T>>) { panic!("STUB: not implemented") }
}
