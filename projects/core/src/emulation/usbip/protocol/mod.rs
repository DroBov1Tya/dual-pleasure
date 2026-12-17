//! The USB/IP wire protocol (version 1.1.1): the operations a client uses to list and import
//! a device, then the URB commands that carry its transfers. Everything is big-endian.

mod op;
mod urb;

pub use op::{DeviceInfo, OP_HEADER_LEN, OpRequest, encode_devlist, encode_import_reply, parse_op_request};
pub use urb::{
    Command, Direction, IsoPacket, RetSubmit, Submit, URB_HEADER_LEN, encode_ret_submit, encode_ret_unlink,
    parse_header,
};
