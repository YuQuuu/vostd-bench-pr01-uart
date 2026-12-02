//! Standard COM port base addresses.

use vstd::prelude::*;

pub const COM1_BASE: u16 = 0x3F8;
pub const COM2_BASE: u16 = 0x2F8;

pub fn default_com_base() -> u16 {
    COM1_BASE
}
