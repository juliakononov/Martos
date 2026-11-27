//! Layout of data into stripes.
//!
//! Data of all nodes is split into stripes: a stripe contains one data block
//! from every node. Blocks shorter than the largest block in the stripe are
//! padded with zeros; original sizes are kept in the stripe metadata,
//! which is duplicated on every node.
//!
//! TODO: stripe layout in local storage and metadata format.
