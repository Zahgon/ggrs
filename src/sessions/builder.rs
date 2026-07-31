use std::collections::HashMap;

use instant::Duration;

use crate::{
    network::protocol::UdpProtocol, sessions::p2p_session::PlayerRegistry, Config, DesyncDetection,
    GgrsError, NonBlockingSocket, P2PSession, PlayerHandle, PlayerType, SpectatorSession,
    SyncTestSession,
};

pub(crate) const SPECTATOR_BUFFER_SIZE: usize = 60;

const DEFAULT_PLAYERS: usize = 2;
const DEFAULT_SAVE_MODE: bool = false;
const DEFAULT_DETECTION_MODE: DesyncDetection = DesyncDetection::Off;
const DEFAULT_INPUT_DELAY: usize = 0;
const DEFAULT_DISCONNECT_TIMEOUT: Duration = Duration::from_millis(2000);
const DEFAULT_DISCONNECT_NOTIFY_START: Duration = Duration::from_millis(500);
const DEFAULT_FPS: usize = 60;
const DEFAULT_MAX_PREDICTION_FRAMES: usize = 8;
const DEFAULT_CHECK_DISTANCE: usize = 2;

const DEFAULT_MAX_FRAMES_BEHIND: usize = 10;

const DEFAULT_CATCHUP_SPEED: usize = 1;

pub(crate) const MAX_EVENT_QUEUE_SIZE: usize = 100;

#[must_use]
#[derive(Debug)]
pub struct SessionBuilder<T>
where
    T: Config,
{
    num_players: usize,
    local_players: usize,
    max_prediction: usize,
    
    fps: usize,
    sparse_saving: bool,
    desync_detection: DesyncDetection,
    
    disconnect_timeout: Duration,
    
    disconnect_notify_start: Duration,
    player_reg: PlayerRegistry<T>,
    input_delay: usize,
    check_dist: usize,
    max_frames_behind: usize,
    catchup_speed: usize,
}

impl<T: Config> Default for SessionBuilder<T> {
    fn default() -> Self { panic!("STUB: not implemented") }
}

impl<T: Config> SessionBuilder<T> {
    
    pub fn new() -> Self { panic!("STUB: not implemented") }

    pub fn add_player(
        mut self,
        player_type: PlayerType<T::Address>,
        player_handle: PlayerHandle,
    ) -> Result<Self, GgrsError> { panic!("STUB: not implemented") }

    fn validate_player_handle(
        player_type: &PlayerType<T::Address>,
        player_handle: PlayerHandle,
        num_players: usize,
    ) -> Result<(), GgrsError> { panic!("STUB: not implemented") }

    pub fn with_max_prediction_window(mut self, window: usize) -> Self { panic!("STUB: not implemented") }

    pub fn with_input_delay(mut self, delay: usize) -> Self { panic!("STUB: not implemented") }

    pub fn with_num_players(mut self, num_players: usize) -> Result<Self, GgrsError> { panic!("STUB: not implemented") }

    pub fn with_sparse_saving_mode(mut self, sparse_saving: bool) -> Self { panic!("STUB: not implemented") }

    pub fn with_desync_detection_mode(mut self, desync_detection: DesyncDetection) -> Self { panic!("STUB: not implemented") }

    pub fn with_disconnect_timeout(mut self, timeout: Duration) -> Self { panic!("STUB: not implemented") }

    pub fn with_disconnect_notify_delay(mut self, notify_delay: Duration) -> Self { panic!("STUB: not implemented") }

    pub fn with_fps(mut self, fps: usize) -> Result<Self, GgrsError> { panic!("STUB: not implemented") }

    pub fn with_check_distance(mut self, check_distance: usize) -> Self { panic!("STUB: not implemented") }

    pub fn with_max_frames_behind(mut self, max_frames_behind: usize) -> Result<Self, GgrsError> { panic!("STUB: not implemented") }

    pub fn with_catchup_speed(mut self, catchup_speed: usize) -> Result<Self, GgrsError> { panic!("STUB: not implemented") }

    pub fn start_p2p_session(
        mut self,
        socket: impl NonBlockingSocket<T::Address> + 'static,
    ) -> Result<P2PSession<T>, GgrsError> { panic!("STUB: not implemented") }

    pub fn start_spectator_session(
        self,
        host_addr: T::Address,
        socket: impl NonBlockingSocket<T::Address> + 'static,
    ) -> SpectatorSession<T> { panic!("STUB: not implemented") }

    pub fn start_synctest_session(self) -> Result<SyncTestSession<T>, GgrsError> { panic!("STUB: not implemented") }

    fn create_endpoint(
        &self,
        handles: Vec<PlayerHandle>,
        peer_addr: T::Address,
        local_players: usize,
    ) -> UdpProtocol<T> { panic!("STUB: not implemented") }
}
