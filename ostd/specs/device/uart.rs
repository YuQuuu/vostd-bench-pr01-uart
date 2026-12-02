//! UART register model specifications.

use vstd::prelude::*;

use vstd_extra::prelude::*;

use core::fmt::Debug;
use core::mem::size_of;

verus! {
pub open spec fn valid_com_port(base: u16) -> bool {
    base == 0x3F8 || base == 0x2F8
}
} // verus!
