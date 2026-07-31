use crate::frame_info::PlayerInput;
use crate::{Config, Frame, InputPredictor, InputStatus, NULL_FRAME};
use std::cmp;

const INPUT_QUEUE_LENGTH: usize = 128;

#[derive(Debug, Clone)]
pub(crate) struct InputQueue<T>
where
    T: Config,
{
    
    head: usize,
    
    tail: usize,
    
    length: usize,
    
    first_frame: bool,

    last_added_frame: Frame,
    
    last_user_frame: Frame,
    
    first_incorrect_frame: Frame,
    
    last_requested_frame: Frame,

    frame_delay: usize,

    inputs: Vec<PlayerInput<T::Input>>,
    
    prediction: PlayerInput<T::Input>,
}

impl<T: Config> InputQueue<T> {
    fn prev_pos(head: usize) -> usize { panic!("STUB: not implemented") }

    pub(crate) fn new() -> Self { panic!("STUB: not implemented") }

    pub(crate) fn first_incorrect_frame(&self) -> Frame { panic!("STUB: not implemented") }

    pub(crate) fn set_frame_delay(&mut self, delay: usize) -> Vec<PlayerInput<T::Input>> { panic!("STUB: not implemented") }

    pub(crate) fn reset_prediction(&mut self) { panic!("STUB: not implemented") }

    pub(crate) fn confirmed_input(&self, requested_frame: Frame) -> PlayerInput<T::Input> { panic!("STUB: not implemented") }

    pub(crate) fn discard_confirmed_frames(&mut self, mut frame: Frame) { panic!("STUB: not implemented") }

    pub(crate) fn input(&mut self, requested_frame: Frame) -> (T::Input, InputStatus) { panic!("STUB: not implemented") }

    pub(crate) fn add_input(&mut self, input: PlayerInput<T::Input>) -> Frame { panic!("STUB: not implemented") }

    fn add_input_by_frame(&mut self, input: PlayerInput<T::Input>, frame_number: Frame) { panic!("STUB: not implemented") }

    fn advance_queue_head(&mut self, mut input_frame: Frame) -> Frame { panic!("STUB: not implemented") }
}

#[cfg(test)]
mod input_queue_tests {

    use std::net::SocketAddr;

    use serde::{Deserialize, Serialize};

    use crate::PredictRepeatLast;

    use super::*;

    #[repr(C)]
    #[derive(Copy, Clone, PartialEq, Default, Serialize, Deserialize)]
    struct TestInput {
        inp: u8,
    }

    struct TestConfig;

    impl Config for TestConfig {
        type Input = TestInput;
        type InputPredictor = PredictRepeatLast;
        type State = Vec<u8>;
        type Address = SocketAddr;
    }

    #[test]
    fn test_add_input_wrong_frame() {
        let mut queue = InputQueue::<TestConfig>::new();
        let input = PlayerInput::new(0, TestInput { inp: 0 });
        assert_eq!(queue.add_input(input), 0); 
        let input_wrong_frame = PlayerInput::new(3, TestInput { inp: 0 });
        assert_eq!(queue.add_input(input_wrong_frame), NULL_FRAME); 
    }

    #[test]
    fn test_add_input_twice() {
        let mut queue = InputQueue::<TestConfig>::new();
        let input = PlayerInput::new(0, TestInput { inp: 0 });
        assert_eq!(queue.add_input(input), 0); 
        assert_eq!(queue.add_input(input), NULL_FRAME); 
    }

    #[test]
    fn test_add_input_sequentially() {
        let mut queue = InputQueue::<TestConfig>::new();
        for i in 0..10 {
            let input = PlayerInput::new(i, TestInput { inp: 0 });
            queue.add_input(input);
            assert_eq!(queue.last_added_frame, i);
            assert_eq!(queue.length, (i + 1) as usize);
        }
    }

    #[test]
    fn test_input_sequentially() {
        let mut queue = InputQueue::<TestConfig>::new();
        for i in 0..10 {
            let input = PlayerInput::new(i, TestInput { inp: i as u8 });
            queue.add_input(input);
            assert_eq!(queue.last_added_frame, i);
            assert_eq!(queue.length, (i + 1) as usize);
            let (input_in_queue, _status) = queue.input(i);
            assert_eq!(input_in_queue.inp, i as u8);
        }
    }

    #[test]
    fn test_delayed_inputs() {
        let mut queue = InputQueue::<TestConfig>::new();
        let delay: i32 = 2;
        queue.set_frame_delay(delay as usize);
        for i in 0..10 {
            let input = PlayerInput::new(i, TestInput { inp: i as u8 });
            queue.add_input(input);
            assert_eq!(queue.last_added_frame, i + delay);
            assert_eq!(queue.length, (i + delay + 1) as usize);
            let (input_in_queue, _status) = queue.input(i);
            let correct_input = std::cmp::max(0, i - delay) as u8;
            assert_eq!(input_in_queue.inp, correct_input);
        }
    }

    #[test]
    fn test_prediction_returned_for_missing_frame() {
        let mut queue = InputQueue::<TestConfig>::new();
        let input = PlayerInput::new(0, TestInput { inp: 42 });
        queue.add_input(input);
        
        let (_inp, status) = queue.input(1);
        assert_eq!(status, InputStatus::Predicted);
    }

    #[test]
    fn test_prediction_repeats_last_input() {
        let mut queue = InputQueue::<TestConfig>::new();
        let input = PlayerInput::new(0, TestInput { inp: 77 });
        queue.add_input(input);
        
        let (predicted, _status) = queue.input(1);
        assert_eq!(predicted.inp, 77);
    }

    #[test]
    fn test_confirmed_input_after_prediction_no_mismatch() {
        let mut queue = InputQueue::<TestConfig>::new();
        queue.add_input(PlayerInput::new(0, TestInput { inp: 5 }));
        
        queue.input(1);
        
        queue.add_input(PlayerInput::new(1, TestInput { inp: 5 }));
        assert_eq!(queue.first_incorrect_frame(), NULL_FRAME);
    }

    #[test]
    fn test_first_incorrect_frame_tracked_on_mismatch() {
        let mut queue = InputQueue::<TestConfig>::new();
        queue.add_input(PlayerInput::new(0, TestInput { inp: 5 }));
        
        queue.input(1);
        
        queue.add_input(PlayerInput::new(1, TestInput { inp: 99 }));
        assert_eq!(queue.first_incorrect_frame(), 1);
    }

    #[test]
    fn test_reset_prediction_clears_state() {
        let mut queue = InputQueue::<TestConfig>::new();
        queue.add_input(PlayerInput::new(0, TestInput { inp: 5 }));
        queue.input(1);
        queue.add_input(PlayerInput::new(1, TestInput { inp: 99 }));
        assert_eq!(queue.first_incorrect_frame(), 1);

        queue.reset_prediction();

        assert_eq!(queue.first_incorrect_frame(), NULL_FRAME);
        assert_eq!(queue.last_requested_frame, NULL_FRAME);
    }

    #[test]
    fn test_confirmed_input_returns_correct_value() {
        let mut queue = InputQueue::<TestConfig>::new();
        for i in 0..6 {
            queue.add_input(PlayerInput::new(i, TestInput { inp: i as u8 * 10 }));
        }
        let confirmed = queue.confirmed_input(3);
        assert_eq!(confirmed.frame, 3);
        assert_eq!(confirmed.input.inp, 30);
    }

    #[test]
    fn test_discard_confirmed_frames_reduces_length() {
        let mut queue = InputQueue::<TestConfig>::new();
        for i in 0..10 {
            queue.add_input(PlayerInput::new(i, TestInput { inp: i as u8 }));
        }
        let len_before = queue.length;
        queue.discard_confirmed_frames(5);
        assert!(queue.length < len_before);
    }

    #[test]
    fn test_increase_delay_mid_session_does_not_drop_next_input() {
        let mut queue = InputQueue::<TestConfig>::new();
        
        for i in 0..5_i32 {
            let result = queue.add_input(PlayerInput::new(i, TestInput { inp: i as u8 }));
            assert_ne!(result, NULL_FRAME, "frame {i} should be accepted");
        }

        queue.set_frame_delay(2);

        let result = queue.add_input(PlayerInput::new(5, TestInput { inp: 5 }));
        assert_ne!(
            result, NULL_FRAME,
            "first input after delay increase should not be dropped"
        );
    }

    #[test]
    fn test_increase_delay_fills_with_last_input() {
        let mut queue = InputQueue::<TestConfig>::new();
        
        for i in 0..5_i32 {
            queue.add_input(PlayerInput::new(i, TestInput { inp: i as u8 }));
        }

        let fills = queue.set_frame_delay(2);

        assert_eq!(fills.len(), 2);
        
        assert!(fills.iter().all(|f| f.input.inp == 4));
        
        assert_eq!(fills[0].frame, 5);
        assert_eq!(fills[1].frame, 6);
    }

    #[test]
    fn test_decrease_delay_mid_session_continues_sequentially() {
        let mut queue = InputQueue::<TestConfig>::new();
        queue.set_frame_delay(3);
        for i in 0..5_i32 {
            let result = queue.add_input(PlayerInput::new(i, TestInput { inp: i as u8 }));
            assert_ne!(result, NULL_FRAME, "frame {i} should be accepted");
        }

        queue.set_frame_delay(1);

        let mut accepted = 0;
        for i in 5..10_i32 {
            let result = queue.add_input(PlayerInput::new(i, TestInput { inp: i as u8 }));
            if result != NULL_FRAME {
                accepted += 1;
            }
        }
        assert!(
            accepted > 0,
            "at least some inputs after delay decrease should be accepted"
        );
    }

    #[test]
    fn test_queue_wraps_around_without_panic() {
        let mut queue = InputQueue::<TestConfig>::new();
        
        for i in 0..200_i32 {
            let result = queue.add_input(PlayerInput::new(i, TestInput { inp: i as u8 }));
            assert_ne!(result, NULL_FRAME, "frame {i} should have been accepted");
            
            if i > 0 && i % 64 == 0 {
                queue.discard_confirmed_frames(i - 1);
            }
        }
    }
}
