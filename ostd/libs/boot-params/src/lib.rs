//! Boot parameter structures.

use vstd::prelude::*;

verus! {
pub open spec fn valid_magic(v: u32) -> bool {
    v == 0x5372_6448
}
} // verus!

#[verus_verify]
#[verus_spec(returns valid_magic(v))]
pub fn is_valid_magic(v: u32) -> bool {
    v == 0x5372_6448
}
