use std::error::Error;
use std::fmt;
use std::fmt::Display;

use crate::Frame;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GgrsError {
    
    PredictionThreshold,
    
    InvalidRequest {
        
        info: String,
    },
    
    MismatchedChecksum {
        
        current_frame: Frame,
        
        mismatched_frames: Vec<Frame>,
    },
    
    NotSynchronized,
    
    SpectatorTooFarBehind,
    
    NotEnoughData,
}

impl Display for GgrsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl Error for GgrsError {}
