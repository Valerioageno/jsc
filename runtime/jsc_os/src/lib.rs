#![no_std]

#[cfg(unix)]
pub mod memory;

#[cfg(unix)]
pub mod io;
