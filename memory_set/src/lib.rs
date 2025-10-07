#![cfg_attr(not(test), no_std)]
#![doc = include_str!("../README.md")]

extern crate alloc;

mod area;
mod backend;
mod set;

#[cfg(test)]
mod tests;

use axerrno::AxError;

pub use self::area::MemoryArea;
pub use self::backend::MappingBackend;
pub use self::set::MemorySet;

/// Error type for memory mapping operations.
#[derive(Debug, Eq, PartialEq)]
pub enum MappingError {
    /// Invalid parameter (e.g., `addr`, `size`, `flags`, etc.)
    InvalidParam,
    /// The given range overlaps with an existing mapping.
    AlreadyExists,
    /// The backend page table is in a bad state.
    BadState,
}

impl From<MappingError> for AxError {
    fn from(value: MappingError) -> Self {
        match value {
            MappingError::InvalidParam => AxError::InvalidInput,
            MappingError::AlreadyExists => AxError::AlreadyExists,
            MappingError::BadState => AxError::BadState,
        }
    }
}

/// A [`Result`] type with [`MappingError`] as the error type.
pub type MappingResult<T = ()> = Result<T, MappingError>;
