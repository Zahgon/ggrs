
#![forbid(unsafe_code)] 
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
use std::{
    fmt::{self, Debug},
    hash::Hash,
};

pub use error::GgrsError;
pub use network::messages::Message;
pub use network::network_stats::NetworkStats;
pub use network::udp_socket::UdpNonBlockingSocket;
use serde::{de::DeserializeOwned, Serialize};
pub use sessions::builder::SessionBuilder;
pub use sessions::p2p_session::P2PSession;
pub use sessions::p2p_spectator_session::SpectatorSession;
pub use sessions::sync_test_session::SyncTestSession;
pub use sync_layer::{GameStateAccessor, GameStateCell};

pub(crate) mod error;
pub(crate) mod frame_info;
pub(crate) mod input_queue;
pub(crate) mod sync_layer;
pub(crate) mod time_sync;
pub(crate) mod sessions {
    pub(crate) mod builder;
    pub(crate) mod p2p_session;
    pub(crate) mod p2p_spectator_session;
    pub(crate) mod sync_test_session;
}
pub(crate) mod network {
    pub(crate) mod compression;
    pub(crate) mod messages;
    pub(crate) mod network_stats;
    pub(crate) mod protocol;
    pub(crate) mod udp_socket;
}

pub const NULL_FRAME: i32 = -1;

pub type Frame = i32;

pub type PlayerHandle = usize;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum DesyncDetection {
    
    On {
        
        interval: u32,
    },
    
    Off,
}

#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq, Default)]
pub enum PlayerType<A>
where
    A: Clone + PartialEq + Eq + Hash,
{
    
    #[default]
    Local,
    
    Remote(A),
    
    Spectator(A),
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum SessionState {
    
    Synchronizing,
    
    Running,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum InputStatus {
    
    Confirmed,
    
    Predicted,
    
    Disconnected,
}

impl fmt::Display for DesyncDetection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl<A> fmt::Display for PlayerType<A>
where
    A: Clone + PartialEq + Eq + Hash + fmt::Display,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl fmt::Display for SessionState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl fmt::Display for InputStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum GgrsEvent<T>
where
    T: Config,
{
    
    Synchronizing {
        
        addr: T::Address,
        
        total: u32,
        
        count: u32,
    },
    
    Synchronized {
        
        addr: T::Address,
    },
    
    Disconnected {
        
        addr: T::Address,
    },
    
    NetworkInterrupted {
        
        addr: T::Address,
        
        disconnect_timeout: u128,
    },
    
    NetworkResumed {
        
        addr: T::Address,
    },
    
    WaitRecommendation {
        
        skip_frames: u32,
    },
    
    DesyncDetected {
        
        frame: Frame,
        
        local_checksum: u128,
        
        remote_checksum: u128,
        
        addr: T::Address,
    },
}

pub enum GgrsRequest<T>
where
    T: Config,
{
    
    SaveGameState {
        
        cell: GameStateCell<T::State>,
        
        frame: Frame,
    },
    
    LoadGameState {
        
        cell: GameStateCell<T::State>,
        
        frame: Frame,
    },
    
    AdvanceFrame {
        
        inputs: Vec<(T::Input, InputStatus)>,
    },
}

#[cfg(feature = "sync-send")]
pub trait Config: 'static + Send + Sync {
    
    type Input: Copy + Clone + PartialEq + Default + Serialize + DeserializeOwned + Send + Sync;

    type InputPredictor: InputPredictor<Self::Input>;

    type State: Clone + Send + Sync;

    type Address: Clone + PartialEq + Eq + Hash + Send + Sync + Debug;
}

#[cfg(feature = "sync-send")]
pub trait NonBlockingSocket<A>: Send + Sync
where
    A: Clone + PartialEq + Eq + Hash + Send + Sync,
{
    
    fn send_to(&mut self, msg: &Message, addr: &A);

    fn receive_all_messages(&mut self) -> Vec<(A, Message)>;
}

#[cfg(not(feature = "sync-send"))]
pub trait Config: 'static {
    
    type Input: Copy + Clone + PartialEq + Default + Serialize + DeserializeOwned;

    type InputPredictor: InputPredictor<Self::Input>;

    type State;

    type Address: Clone + PartialEq + Eq + Hash + Debug;
}

#[cfg(not(feature = "sync-send"))]
pub trait NonBlockingSocket<A>
where
    A: Clone + PartialEq + Eq + Hash,
{
    
    fn send_to(&mut self, msg: &Message, addr: &A);

    fn receive_all_messages(&mut self) -> Vec<(A, Message)>;
}

pub trait InputPredictor<I> {
    
    fn predict(previous: I) -> I;
}

pub struct PredictRepeatLast;
impl<I> InputPredictor<I> for PredictRepeatLast {
    fn predict(previous: I) -> I { panic!("STUB: not implemented") }
}

pub struct PredictDefault;
impl<I: Default> InputPredictor<I> for PredictDefault {
    fn predict(_previous: I) -> I { panic!("STUB: not implemented") }
}
