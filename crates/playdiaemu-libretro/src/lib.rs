//! Playdia libretro core 鈥?thin C ABI shell over the HLE DiscPlayer.

#![allow(dead_code)]
#![allow(static_mut_refs)]
#![allow(clippy::not_unsafe_ptr_arg_deref)]

mod api;
mod callbacks;
mod constants;
#[cfg(feature = "libnx")]
mod newlib;
mod switch_dirent;
#[cfg(all(
    feature = "libnx",
    not(all(target_arch = "aarch64", target_os = "linux"))
))]
compile_error!("the libnx feature is only for the Switch build (aarch64-unknown-linux-gnu, see .gitlab-ci.yml)");
mod logger;
mod types;
mod vfs;

use playdiaemu_core::player::DiscPlayer;
use std::sync::Mutex;

pub(crate) static CORE: Mutex<Option<DiscPlayer>> = Mutex::new(None);
