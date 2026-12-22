# fs-module-helpdesk

The helpdesk module: a help request is a kind of Task (`HelpRequest` extends `Task`), taken from a desk's pool by a helper who is on duty, talked through in ONE conversation, passed on or ended with an outcome. The module is the kind as data (`sheet/commands.toml` is the sheet; nothing generated is committed, the catalog is made at build and release time), two natives (`help-request.open` and `help-request.pass-on`) and the workflows that follow; it holds no ticket store, no chat, no contact list and no transport.

**State: a draft on `main`. It does not start and gets no tag before the kinds `Task` and `Conversation` are released and resolve as targets.** The crate `fs-helpdesk-service` (the natives crate, unpublished) holds only the sheet tests until the handlers arrive.

Written with the help of an AI assistant (Claude).

Dual licensed `MIT OR Apache-2.0`.
