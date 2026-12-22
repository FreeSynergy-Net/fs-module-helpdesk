//! `fs-helpdesk-rules`: the rules of the helpdesk module that need code (the on-duty claim rule, the pass-on step) will live here as
//! decision objects; today the module is only its sheet (`sheet/commands.toml`: the kind `HelpRequest`, a kind of `Task`, a request for
//! help that is taken, never handed out, with its owned part `context`). The object host reads the sheet at start; nothing generated is
//! committed. The crate is unpublished and its tests read the sheet.
//!
//! Pattern: Specification - the rules are objects that answer yes or no; the sheet is the data they read.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]
