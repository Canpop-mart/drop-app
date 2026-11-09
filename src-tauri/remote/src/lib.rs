#![feature(sync_nonpoison)]
#![feature(nonpoison_mutex)]

pub mod achievements;
pub mod addons;
pub mod auth;
#[macro_use]
pub mod cache;
pub mod coop;
pub mod error;
pub mod fetch_object;
pub mod goldberg;
pub mod playtime;
pub mod retroarch;
pub mod requests;
pub mod save_sync;
pub mod server_proto;
pub mod streaming_sessions;
pub mod shared_play;
pub mod switchemu;
pub mod utils;
pub mod web_upload;

pub use auth::setup;
