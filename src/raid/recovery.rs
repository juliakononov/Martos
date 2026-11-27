//! Recovery of lost data.
//!
//! Data of up to `m` lost nodes is restored by solving a system of linear
//! equations built from the checksums, where the unknowns are the lost
//! values; then blocks are truncated to their original sizes from metadata.
//!
//! TODO: building and solving the system for a stripe.
