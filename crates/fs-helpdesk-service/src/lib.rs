//! `fs-helpdesk-service`: the natives crate of the helpdesk module. It will serve the two words the sheet declares that no shared word can do,
//! `help-request.open` (the only create of a help request: the asker is the door-stamped initiator, the context is written once) and
//! `help-request.pass-on` (the desk changes only to the settings' `next_desk`, under a revision check), as handlers of the object host
//! (`start_with` + `with_natives`), plus the decision objects they use (the on-duty claim rule). Today it holds only the tests that read
//! the sheet (`sheet/commands.toml`); the handlers arrive before the first tag (TAG GATE T1). Unpublished.
//!
//! Pattern: Command - each native word is one handler object behind the host's `Handler` trait; the rules are objects that answer yes or no.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]
