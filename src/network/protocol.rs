use crate::frame_info::PlayerInput;
use crate::network::compression::{decode, encode};
use crate::network::messages::{
    ChecksumReport, ConnectionStatus, Input, InputAck, Message, MessageBody, MessageHeader,
    QualityReply, QualityReport, SyncReply, SyncRequest,
};
use crate::time_sync::TimeSync;
use crate::{
    Config, DesyncDetection, Frame, GgrsError, NonBlockingSocket, PlayerHandle, NULL_FRAME,
};
use tracing::{trace, warn};

use instant::{Duration, Instant};
use std::collections::vec_deque::Drain;
use std::collections::{HashMap, HashSet, VecDeque};
use std::convert::TryFrom;
use std::ops::Add;

use super::network_stats::NetworkStats;

const NUM_SYNC_PACKETS: u32 = 5;
const UDP_SHUTDOWN_TIMER: u64 = 5000;
const PENDING_OUTPUT_SIZE: usize = 128;

const SYNC_RETRY_INTERVAL: Duration = Duration::from_millis(200);

const RUNNING_RETRY_INTERVAL: Duration = Duration::from_millis(200);

const KEEP_ALIVE_INTERVAL: Duration = Duration::from_millis(200);

const QUALITY_REPORT_INTERVAL: Duration = Duration::from_millis(200);

pub const MAX_CHECKSUM_HISTORY_SIZE: usize = 32;

fn millis_since_epoch() -> u128 { panic!("STUB: not implemented") }

#[derive(Clone)]
struct InputBytes {
    
    pub frame: Frame,
    
    pub bytes: Vec<u8>,
}

impl InputBytes {
    fn zeroed<T: Config>(num_players: usize) -> Self { panic!("STUB: not implemented") }

    fn from_inputs<T: Config>(
        num_players: usize,
        inputs: &HashMap<PlayerHandle, PlayerInput<T::Input>>,
    ) -> Self { panic!("STUB: not implemented") }

    fn to_player_inputs<T: Config>(
        &self,
        num_players: usize,
    ) -> Result<Vec<PlayerInput<T::Input>>, String> { panic!("STUB: not implemented") }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Event<T>
where
    T: Config,
{
    
    Synchronizing { total: u32, count: u32 },
    
    Synchronized,
    
    Input {
        input: PlayerInput<T::Input>,
        player: PlayerHandle,
    },
    
    Disconnected,
    
    NetworkInterrupted { disconnect_timeout: u128 },
    
    NetworkResumed,
}

#[derive(Debug, PartialEq, Eq)]
enum ProtocolState {
    Initializing,
    Synchronizing,
    Running,
    Disconnected,
    Shutdown,
}

pub(crate) struct UdpProtocol<T>
where
    T: Config,
{
    num_players: usize,
    handles: Vec<PlayerHandle>,
    send_queue: VecDeque<Message>,
    event_queue: VecDeque<Event<T>>,

    state: ProtocolState,
    sync_remaining_roundtrips: u32,
    sync_random_requests: HashSet<u32>,
    running_last_quality_report: Instant,
    running_last_input_recv: Instant,
    disconnect_notify_sent: bool,
    disconnect_event_sent: bool,

    disconnect_timeout: Duration,
    disconnect_notify_start: Duration,
    shutdown_timeout: Instant,
    fps: usize,
    magic: u16,

    peer_addr: T::Address,
    remote_magic: u16,
    peer_connect_status: Vec<ConnectionStatus>,

    pending_output: VecDeque<InputBytes>,
    last_acked_input: InputBytes,
    max_prediction: usize,
    recv_inputs: HashMap<Frame, InputBytes>,

    time_sync_layer: TimeSync,
    local_frame_advantage: i32,
    remote_frame_advantage: i32,

    stats_start_time: u128,
    round_trip_time: u128,
    last_send_time: Instant,
    last_sync_request_time: Instant,
    last_recv_time: Instant,

    pub(crate) pending_checksums: HashMap<Frame, u128>,
    desync_detection: DesyncDetection,
}

impl<T: Config> PartialEq for UdpProtocol<T> {
    fn eq(&self, other: &Self) -> bool { panic!("STUB: not implemented") }
}

impl<T: Config> UdpProtocol<T> {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        mut handles: Vec<PlayerHandle>,
        peer_addr: T::Address,
        num_players: usize,
        local_players: usize,
        max_prediction: usize,
        disconnect_timeout: Duration,
        disconnect_notify_start: Duration,
        fps: usize,
        desync_detection: DesyncDetection,
    ) -> Self { panic!("STUB: not implemented") }

    pub(crate) fn update_local_frame_advantage(&mut self, local_frame: Frame) { panic!("STUB: not implemented") }

    pub(crate) fn network_stats(&self) -> Result<NetworkStats, GgrsError> { panic!("STUB: not implemented") }

    pub(crate) fn handles(&self) -> &Vec<PlayerHandle> { panic!("STUB: not implemented") }

    pub(crate) fn is_synchronized(&self) -> bool { panic!("STUB: not implemented") }

    pub(crate) fn is_running(&self) -> bool { panic!("STUB: not implemented") }

    pub(crate) fn is_handling_message(&self, addr: &T::Address) -> bool { panic!("STUB: not implemented") }

    pub(crate) fn peer_connect_status(&self, handle: PlayerHandle) -> ConnectionStatus { panic!("STUB: not implemented") }

    pub(crate) fn disconnect(&mut self) { panic!("STUB: not implemented") }

    pub(crate) fn synchronize(&mut self) { panic!("STUB: not implemented") }

    pub(crate) fn average_frame_advantage(&self) -> i32 { panic!("STUB: not implemented") }

    pub(crate) fn peer_addr(&self) -> T::Address { panic!("STUB: not implemented") }

    pub(crate) fn poll(&mut self, connect_status: &[ConnectionStatus]) -> Drain<'_, Event<T>> { panic!("STUB: not implemented") }

    fn pop_pending_output(&mut self, ack_frame: Frame) { panic!("STUB: not implemented") }

    pub(crate) fn send_all_messages(
        &mut self,
        socket: &mut Box<dyn NonBlockingSocket<T::Address>>,
    ) { panic!("STUB: not implemented") }

    pub(crate) fn send_input(
        &mut self,
        inputs: &HashMap<PlayerHandle, PlayerInput<T::Input>>,
        connect_status: &[ConnectionStatus],
    ) { panic!("STUB: not implemented") }

    fn send_pending_output(&mut self, connect_status: &[ConnectionStatus]) { panic!("STUB: not implemented") }

    fn send_input_ack(&mut self) { panic!("STUB: not implemented") }

    fn send_keep_alive(&mut self) { panic!("STUB: not implemented") }

    fn send_sync_request(&mut self) { panic!("STUB: not implemented") }

    fn send_quality_report(&mut self) { panic!("STUB: not implemented") }

    fn queue_message(&mut self, body: MessageBody) { panic!("STUB: not implemented") }

    pub(crate) fn handle_message(&mut self, msg: &Message) { panic!("STUB: not implemented") }

    fn on_sync_request(&mut self, body: SyncRequest) { panic!("STUB: not implemented") }

    fn on_sync_reply(&mut self, header: MessageHeader, body: SyncReply) { panic!("STUB: not implemented") }

    fn on_input(&mut self, body: &Input) { panic!("STUB: not implemented") }

    fn on_input_ack(&mut self, body: InputAck) { panic!("STUB: not implemented") }

    fn on_quality_report(&mut self, body: &QualityReport) { panic!("STUB: not implemented") }

    fn on_quality_reply(&mut self, body: &QualityReply) { panic!("STUB: not implemented") }

    fn on_checksum_report(&mut self, body: &ChecksumReport) { panic!("STUB: not implemented") }

    fn last_recv_frame(&self) -> Frame { panic!("STUB: not implemented") }

    pub(crate) fn send_checksum_report(&mut self, frame_to_send: Frame, checksum: u128) { panic!("STUB: not implemented") }
}

#[cfg(test)]
mod protocol_tests {
    use super::*;
    use crate::network::compression::encode;
    use crate::PredictRepeatLast;
    use serde::{Deserialize, Serialize};
    use std::net::{IpAddr, Ipv4Addr, SocketAddr};

    #[derive(Copy, Clone, PartialEq, Default, Serialize, Deserialize)]
    struct TestInput {
        inp: u8,
    }

    struct TestConfig;

    impl Config for TestConfig {
        type Input = TestInput;
        type InputPredictor = PredictRepeatLast;
        type State = ();
        type Address = SocketAddr;
    }

    fn localhost(port: u16) -> SocketAddr {
        SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), port)
    }

    fn running_protocol(handles: Vec<PlayerHandle>, num_players: usize) -> UdpProtocol<TestConfig> {
        let mut protocol = UdpProtocol::new(
            handles,
            localhost(9000),
            num_players,
            1,
            8,
            Duration::from_millis(2000),
            Duration::from_millis(500),
            60,
            DesyncDetection::Off,
        );
        protocol.state = ProtocolState::Running;
        protocol
    }

    fn input_message(body: Input) -> Message {
        Message {
            header: MessageHeader { magic: 0 },
            body: MessageBody::Input(body),
        }
    }

    #[test]
    fn input_packet_with_short_connection_status_is_dropped() {
        let mut protocol = running_protocol(vec![0], 2);
        let msg = input_message(Input {
            peer_connect_status: Vec::new(),
            disconnect_requested: false,
            start_frame: 0,
            ack_frame: NULL_FRAME,
            bytes: Vec::new(),
        });

        protocol.handle_message(&msg);

        assert_eq!(protocol.last_recv_frame(), NULL_FRAME);
        assert!(protocol.event_queue.is_empty());
    }

    #[test]
    fn input_packet_without_reference_frame_is_ignored() {
        let mut protocol = running_protocol(vec![0], 2);
        let frame_zero = bincode::serialize(&TestInput { inp: 7 }).unwrap();
        protocol.recv_inputs.insert(
            0,
            InputBytes {
                frame: 0,
                bytes: frame_zero,
            },
        );
        let msg = input_message(Input {
            peer_connect_status: vec![ConnectionStatus::default(); 2],
            disconnect_requested: false,
            start_frame: 2,
            ack_frame: NULL_FRAME,
            bytes: Vec::new(),
        });

        protocol.handle_message(&msg);

        assert!(!protocol.recv_inputs.contains_key(&2));
        assert!(protocol.event_queue.is_empty());
    }

    #[test]
    fn first_input_packet_with_nonzero_start_frame_is_accepted() {
        
        let mut protocol = running_protocol(vec![0], 1);
        let reference = protocol
            .recv_inputs
            .get(&NULL_FRAME)
            .expect("blank reference input should exist")
            .bytes
            .clone();
        let input_bytes = bincode::serialize(&TestInput { inp: 42 }).unwrap();
        let encoded = encode(&reference, [input_bytes].iter());
        let msg = input_message(Input {
            peer_connect_status: vec![ConnectionStatus::default(); 1],
            disconnect_requested: false,
            start_frame: 2, 
            ack_frame: NULL_FRAME,
            bytes: encoded,
        });

        protocol.handle_message(&msg);

        assert_eq!(protocol.last_recv_frame(), 2);
        assert!(!protocol.event_queue.is_empty());
    }

    #[test]
    fn input_packet_with_wrong_player_byte_shape_is_dropped() {
        let mut protocol = running_protocol(vec![0, 1], 2);
        let reference = protocol
            .recv_inputs
            .get(&NULL_FRAME)
            .expect("blank reference input should exist")
            .bytes
            .clone();
        let decoded_inputs = [vec![1_u8]];
        let encoded = encode(&reference, decoded_inputs.iter());
        let msg = input_message(Input {
            peer_connect_status: vec![ConnectionStatus::default(); 2],
            disconnect_requested: false,
            start_frame: 0,
            ack_frame: NULL_FRAME,
            bytes: encoded,
        });

        protocol.handle_message(&msg);

        assert_eq!(protocol.last_recv_frame(), NULL_FRAME);
        assert!(protocol.event_queue.is_empty());
    }
}
