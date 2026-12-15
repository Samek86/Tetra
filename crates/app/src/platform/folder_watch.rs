//! Folder and file watches. The operating system's code is behind this; the list itself is
//! [`crate::watch`].

#[cfg(not(windows))]
pub(crate) use super::unported::folder_watch::{
    WatchThread, classify, format_local, notify, pick, start,
};
#[cfg(windows)]
pub(crate) use super::windows::folder_watch::{
    WatchThread, classify, format_local, notify, pick, start,
};
