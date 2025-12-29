use crate::support::Float;

/// Absolute value.
#[inline]
pub const fn fabs<F: const Float>(x: F) -> F {
    let abs_mask = !F::SIGN_MASK;
    F::from_bits(x.to_bits() & abs_mask)
}
