pub mod android;
mod by_hand;
mod demo;
mod device;
mod error;
mod frame;
pub mod ios;
mod kept;
mod lack;
mod leash;
pub mod live;
mod loans;
mod parting;
mod program;
mod setting;
mod steady;
mod tree;
pub mod web;

pub use demo::{Beats, DEMO_PHONE, DemoKind, DemoPhone};
pub use device::{Device, Key, Target};
pub use error::DeviceError;
pub use frame::{Frame, FrameFormat};
pub use lack::{
    Lack, android_studio, has_homebrew, lacks_for_android, lacks_for_ios, lacks_for_web,
};
pub use loans::{Loan, Loans};
pub use program::{Program, find_program};
pub use setting::{Before, Orientation, Setting, TextSize, Theme, turn_back, turn_to};
pub use tree::{Bounds, Node};
