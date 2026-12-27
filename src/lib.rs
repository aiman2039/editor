//! Editing core: text buffer, minimal vim-modal engine, indentation, snippet
//! expansion and display-cell math. UI-neutral: hosts map their own keys to
//! [`vim::Key`], paint [`vim::Effect`] and call [`doc::Buffer`].

#![forbid(unsafe_code)]

pub mod cells;
pub mod doc;
pub mod indent;
mod journal;
pub mod snippet;
mod undo;
pub mod vim;
