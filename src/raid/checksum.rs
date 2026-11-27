//! Decentralized checksum computation.
//!
//! Checksums are weighted sums `S_j = <h_j, x>` of the numbers stored on the
//! nodes. They are computed without a central node using the quantized
//! gossip algorithm (Kashyap et al., 2007): a pair of neighbours exchanges
//! integer values so that their sum is preserved and the difference
//! decreases; values converge to `L` or `L + 1`, which gives the sum.
//!
//! TODO: choice of weights `h_j` that does not overflow on the target
//! platform, gossip step, detection of computation completion.
