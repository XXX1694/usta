pub mod android;
mod build_name;
mod by_cable;
mod by_hand;
mod demo;
mod device;
mod error;
mod frame;
pub mod ios;
mod kept;
mod lack;
pub mod live;
mod loans;
pub mod logbook;
mod parting;
pub mod phones;
mod private;
mod setting;
mod sketch;
mod steady;
mod tree;
pub mod web;

pub use ade_core::{Program, find_program};
pub use build_name::app_in;
pub use by_cable::ByCable;
pub use demo::{Beats, DEMO_PHONE, DemoKind, DemoPhone};
pub use device::{Device, Key, Target};
pub use error::DeviceError;
pub use frame::{Frame, FrameFormat};
pub use lack::{
    Lack, android_studio, has_homebrew, lacks_for_android, lacks_for_ios, lacks_for_web,
};
pub use loans::{Loan, Loans};
pub use private::names_a_password;
pub use setting::{Before, Orientation, Setting, TextSize, Theme, turn_back, turn_to};
pub use sketch::{Part, Sketch, Spot};
pub use tree::{Bounds, Node};
