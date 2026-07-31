use std::collections::{vec_deque::Drain, VecDeque};

use crate::{
    frame_info::PlayerInput,
    network::{
        messages::ConnectionStatus,
        protocol::{Event, UdpProtocol},
    },
    sessions::builder::{MAX_EVENT_QUEUE_SIZE, SPECTATOR_BUFFER_SIZE},
    Config, Frame, GgrsError, GgrsEvent, GgrsRequest, InputStatus, NetworkStats, NonBlockingSocket,
    SessionState, NULL_FRAME,
};

const NORMAL_SPEED: usize = 1;

pub struct SpectatorSession<T>
where
    T: Config,
{
    state: SessionState,
    num_players: usize,
    inputs: Vec<Vec<PlayerInput<T::Input>>>,
    host_connect_status: Vec<ConnectionStatus>,
    socket: Box<dyn NonBlockingSocket<T::Address>>,
    host: UdpProtocol<T>,
    event_queue: VecDeque<GgrsEvent<T>>,
    current_frame: Frame,
    last_recv_frame: Frame,
    max_frames_behind: usize,
    catchup_speed: usize,
}

impl<T: Config> SpectatorSession<T> {
    
    pub(crate) fn new(
        num_players: usize,
        socket: Box<dyn NonBlockingSocket<T::Address>>,
        host: UdpProtocol<T>,
        max_frames_behind: usize,
        catchup_speed: usize,
    ) -> Self { panic!("STUB: not implemented") }

    pub fn current_state(&self) -> SessionState { panic!("STUB: not implemented") }

    pub fn frames_behind_host(&self) -> usize { panic!("STUB: not implemented") }

    pub fn network_stats(&self) -> Result<NetworkStats, GgrsError> { panic!("STUB: not implemented") }

    pub fn events(&mut self) -> Drain<'_, GgrsEvent<T>> { panic!("STUB: not implemented") }

    pub fn advance_frame(&mut self) -> Result<Vec<GgrsRequest<T>>, GgrsError> { panic!("STUB: not implemented") }

    pub fn poll_remote_clients(&mut self) { panic!("STUB: not implemented") }

    pub fn current_frame(&self) -> Frame { panic!("STUB: not implemented") }

    pub fn num_players(&self) -> usize { panic!("STUB: not implemented") }

    fn inputs_at_frame(
        &self,
        frame_to_grab: Frame,
    ) -> Result<Vec<(T::Input, InputStatus)>, GgrsError> { panic!("STUB: not implemented") }

    fn handle_event(&mut self, event: Event<T>, addr: T::Address) { panic!("STUB: not implemented") }
}
