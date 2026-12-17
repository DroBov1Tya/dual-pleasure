//! The remote API: a local UDP port where game mods send trigger effects, lights and rumble
//! for a controller. It takes our own JSON packets and those of DualSenseX mods; each
//! datagram gets a JSON answer. What mods set lapses a minute after their last packet.

mod dsx;
mod packet;
mod server;

pub use server::serve;
