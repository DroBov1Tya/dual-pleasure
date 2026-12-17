//! What the engine takes from the machine beyond controllers: HidHide, which hides physical
//! pads from games so they see only the virtual mirror.

mod hidhide;

pub use hidhide::HidHide;
