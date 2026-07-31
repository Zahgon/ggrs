use crate::Frame;

const FRAME_WINDOW_SIZE: usize = 30;

#[derive(Debug)]
pub(crate) struct TimeSync {
    local: [i32; FRAME_WINDOW_SIZE],
    remote: [i32; FRAME_WINDOW_SIZE],
}

impl Default for TimeSync {
    fn default() -> Self { panic!("STUB: not implemented") }
}

impl TimeSync {
    pub(crate) fn new() -> Self { panic!("STUB: not implemented") }

    pub(crate) fn advance_frame(&mut self, frame: Frame, local_adv: i32, remote_adv: i32) { panic!("STUB: not implemented") }

    pub(crate) fn average_frame_advantage(&self) -> i32 { panic!("STUB: not implemented") }
}

#[cfg(test)]
mod sync_layer_tests {

    use super::*;

    #[test]
    fn test_advance_frame_no_advantage() {
        let mut time_sync = TimeSync::default();

        for i in 0..60 {
            let local_adv = 0;
            let remote_adv = 0;
            time_sync.advance_frame(i, local_adv, remote_adv)
        }

        assert_eq!(time_sync.average_frame_advantage(), 0);
    }

    #[test]
    fn test_advance_frame_local_advantage() {
        let mut time_sync = TimeSync::default();

        for i in 0..60 {
            let local_adv = 5;
            let remote_adv = -5;
            time_sync.advance_frame(i, local_adv, remote_adv)
        }

        assert_eq!(time_sync.average_frame_advantage(), -5);
    }

    #[test]
    fn test_advance_frame_small_remote_advantage() {
        let mut time_sync = TimeSync::default();

        for i in 0..60 {
            let local_adv = -1;
            let remote_adv = 1;
            time_sync.advance_frame(i, local_adv, remote_adv)
        }

        assert_eq!(time_sync.average_frame_advantage(), 1);
    }

    #[test]
    fn test_advance_frame_remote_advantage() {
        let mut time_sync = TimeSync::default();

        for i in 0..60 {
            let local_adv = -4;
            let remote_adv = 4;
            time_sync.advance_frame(i, local_adv, remote_adv)
        }

        assert_eq!(time_sync.average_frame_advantage(), 4);
    }

    #[test]
    fn test_advance_frame_big_remote_advantage() {
        let mut time_sync = TimeSync::default();

        for i in 0..60 {
            let local_adv = -40;
            let remote_adv = 40;
            time_sync.advance_frame(i, local_adv, remote_adv)
        }

        assert_eq!(time_sync.average_frame_advantage(), 40);
    }

    #[test]
    fn test_window_wraparound_uses_only_recent_frames() {
        
        let mut time_sync = TimeSync::default();
        for i in 0..30 {
            time_sync.advance_frame(i, -10, 10); 
        }
        for i in 30..60 {
            time_sync.advance_frame(i, 0, 0); 
        }
        assert_eq!(time_sync.average_frame_advantage(), 0);
    }

    #[test]
    fn test_partial_window_includes_zero_initialized_slots() {
        
        let mut time_sync = TimeSync::default();
        for i in 0..10 {
            time_sync.advance_frame(i, -30, 30);
        }
        assert_eq!(time_sync.average_frame_advantage(), 10);
    }

    #[test]
    fn test_asymmetric_advantages() {
        
        let mut time_sync = TimeSync::default();
        for i in 0..30 {
            time_sync.advance_frame(i, 2, 6);
        }
        assert_eq!(time_sync.average_frame_advantage(), 2);
    }
}
