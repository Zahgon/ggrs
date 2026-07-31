use crate::error::GgrsError;
use crate::frame_info::PlayerInput;
use crate::network::messages::ConnectionStatus;
use crate::network::network_stats::NetworkStats;
use crate::network::protocol::{UdpProtocol, MAX_CHECKSUM_HISTORY_SIZE};
use crate::sessions::builder::MAX_EVENT_QUEUE_SIZE;
use crate::sync_layer::SyncLayer;
use crate::DesyncDetection;
use crate::{
    network::protocol::Event, Config, Frame, GgrsEvent, GgrsRequest, InputStatus,
    NonBlockingSocket, PlayerHandle, PlayerType, SessionState, NULL_FRAME,
};
use tracing::{debug, trace, warn};

use instant::{Duration, Instant};
use std::collections::vec_deque::Drain;
use std::collections::VecDeque;
use std::collections::{BTreeMap, HashMap};
use std::convert::TryInto;

const RECOMMENDATION_INTERVAL: Frame = 60;
const MIN_RECOMMENDATION: u32 = 3;

pub(crate) struct PlayerRegistry<T>
where
    T: Config,
{
    pub(crate) handles: HashMap<PlayerHandle, PlayerType<T::Address>>,
    pub(crate) remotes: HashMap<T::Address, UdpProtocol<T>>,
    pub(crate) spectators: HashMap<T::Address, UdpProtocol<T>>,
}

impl<T> std::fmt::Debug for PlayerRegistry<T>
where
    T: Config,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { panic!("STUB: not implemented") }
}

impl<T: Config> PlayerRegistry<T> {
    pub(crate) fn new() -> Self { panic!("STUB: not implemented") }

    pub(crate) fn local_player_handles(&self) -> Vec<PlayerHandle> { panic!("STUB: not implemented") }

    pub(crate) fn remote_player_handles(&self) -> Vec<PlayerHandle> { panic!("STUB: not implemented") }

    pub(crate) fn spectator_handles(&self) -> Vec<PlayerHandle> { panic!("STUB: not implemented") }

    pub(crate) fn num_players(&self) -> usize { panic!("STUB: not implemented") }

    pub(crate) fn num_spectators(&self) -> usize { panic!("STUB: not implemented") }

    pub fn handles_by_address(&self, addr: T::Address) -> Vec<PlayerHandle> { panic!("STUB: not implemented") }
}

pub struct P2PSession<T>
where
    T: Config,
{
    
    num_players: usize,
    
    max_prediction: usize,
    
    sync_layer: SyncLayer<T>,
    
    sparse_saving: bool,

    disconnect_frame: Frame,

    state: SessionState,
    
    fps: usize,

    socket: Box<dyn NonBlockingSocket<T::Address>>,
    
    player_reg: PlayerRegistry<T>,
    
    local_connect_status: Vec<ConnectionStatus>,

    next_spectator_frame: Frame,
    
    next_recommended_sleep: Frame,
    
    frames_ahead: i32,

    event_queue: VecDeque<GgrsEvent<T>>,
    
    pending_local_inputs: HashMap<PlayerHandle, PlayerInput<T::Input>>,
    
    outgoing_local_inputs: BTreeMap<Frame, HashMap<PlayerHandle, PlayerInput<T::Input>>>,
    
    last_sent_outgoing_input_frame: Frame,

    desync_detection: DesyncDetection,
    
    local_checksum_history: HashMap<Frame, u128>,
    
    last_sent_checksum_frame: Frame,
}

impl<T: Config> P2PSession<T> {
    
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        num_players: usize,
        max_prediction: usize,
        socket: Box<dyn NonBlockingSocket<T::Address>>,
        players: PlayerRegistry<T>,
        sparse_saving: bool,
        desync_detection: DesyncDetection,
        input_delay: usize,
        fps: usize,
    ) -> Self { panic!("STUB: not implemented") }

    pub fn add_local_input(
        &mut self,
        player_handle: PlayerHandle,
        input: T::Input,
    ) -> Result<(), GgrsError> { panic!("STUB: not implemented") }

    pub fn advance_frame(&mut self) -> Result<Vec<GgrsRequest<T>>, GgrsError> { panic!("STUB: not implemented") }

    pub fn advance_frame_with_wait(&mut self) -> Result<Vec<GgrsRequest<T>>, GgrsError> { panic!("STUB: not implemented") }

    pub fn advance_frame_with_wait_timeout(
        &mut self,
        timeout: Duration,
    ) -> Result<Vec<GgrsRequest<T>>, GgrsError> { panic!("STUB: not implemented") }

    fn advance_frame_after_poll(&mut self) -> Result<Vec<GgrsRequest<T>>, GgrsError> { panic!("STUB: not implemented") }

    pub fn poll_remote_clients(&mut self) { panic!("STUB: not implemented") }

    pub fn disconnect_player(&mut self, player_handle: PlayerHandle) -> Result<(), GgrsError> { panic!("STUB: not implemented") }

    pub fn set_input_delay(
        &mut self,
        player_handle: PlayerHandle,
        delay: usize,
    ) -> Result<(), GgrsError> { panic!("STUB: not implemented") }

    pub fn network_stats(&self, player_handle: PlayerHandle) -> Result<NetworkStats, GgrsError> { panic!("STUB: not implemented") }

    pub fn confirmed_frame(&self) -> Frame { panic!("STUB: not implemented") }

    fn lockstep_current_frame_confirmed(&self) -> bool { panic!("STUB: not implemented") }

    fn yield_lockstep_wait() { panic!("STUB: not implemented") }

    pub fn current_frame(&self) -> Frame { panic!("STUB: not implemented") }

    pub fn max_prediction(&self) -> usize { panic!("STUB: not implemented") }

    pub fn in_lockstep_mode(&self) -> bool { panic!("STUB: not implemented") }

    pub fn current_state(&self) -> SessionState { panic!("STUB: not implemented") }

    pub fn events(&mut self) -> Drain<'_, GgrsEvent<T>> { panic!("STUB: not implemented") }

    pub fn num_players(&self) -> usize { panic!("STUB: not implemented") }

    pub fn num_spectators(&self) -> usize { panic!("STUB: not implemented") }

    fn register_local_inputs(&mut self) { panic!("STUB: not implemented") }

    fn queue_outgoing_local_input(
        &mut self,
        player_handle: PlayerHandle,
        input: PlayerInput<T::Input>,
    ) { panic!("STUB: not implemented") }

    fn send_ready_outgoing_inputs_to_remotes(&mut self) { panic!("STUB: not implemented") }

    fn next_complete_outgoing_input_frame(&self, local_handles: &[PlayerHandle]) -> Option<Frame> { panic!("STUB: not implemented") }

    pub fn local_player_handles(&self) -> Vec<PlayerHandle> { panic!("STUB: not implemented") }

    pub fn remote_player_handles(&self) -> Vec<PlayerHandle> { panic!("STUB: not implemented") }

    pub fn spectator_handles(&self) -> Vec<PlayerHandle> { panic!("STUB: not implemented") }

    pub fn handles_by_address(&self, addr: T::Address) -> Vec<PlayerHandle> { panic!("STUB: not implemented") }

    pub fn frames_ahead(&self) -> i32 { panic!("STUB: not implemented") }

    pub fn desync_detection(&self) -> DesyncDetection { panic!("STUB: not implemented") }

    fn disconnect_player_at_frame(&mut self, player_handle: PlayerHandle, last_frame: Frame) { panic!("STUB: not implemented") }

    fn check_initial_sync(&mut self) { panic!("STUB: not implemented") }

    fn advance_lockstep_frame(&mut self, requests: &mut Vec<GgrsRequest<T>>) { panic!("STUB: not implemented") }

    fn advance_rollback_frame(&mut self, requests: &mut Vec<GgrsRequest<T>>) { panic!("STUB: not implemented") }

    fn handle_rollback_and_save(
        &mut self,
        confirmed_frame: Frame,
        requests: &mut Vec<GgrsRequest<T>>,
    ) { panic!("STUB: not implemented") }

    fn adjust_gamestate(
        &mut self,
        first_incorrect: Frame,
        min_confirmed: Frame,
        requests: &mut Vec<GgrsRequest<T>>,
    ) { panic!("STUB: not implemented") }

    fn send_confirmed_inputs_to_spectators(&mut self, confirmed_frame: Frame) { panic!("STUB: not implemented") }

    fn update_player_disconnects(&mut self) { panic!("STUB: not implemented") }

    fn max_frame_advantage(&self) -> i32 { panic!("STUB: not implemented") }

    fn check_wait_recommendation(&mut self) { panic!("STUB: not implemented") }

    fn check_last_saved_state(
        &mut self,
        last_saved: Frame,
        confirmed_frame: Frame,
        requests: &mut Vec<GgrsRequest<T>>,
    ) { panic!("STUB: not implemented") }

    fn handle_event(
        &mut self,
        event: Event<T>,
        player_handles: Vec<PlayerHandle>,
        addr: T::Address,
    ) { panic!("STUB: not implemented") }

    fn compare_local_checksums_against_peers(&mut self) { panic!("STUB: not implemented") }

    fn check_checksum_send_interval(&mut self) { panic!("STUB: not implemented") }
}
