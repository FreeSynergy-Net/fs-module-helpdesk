# fs-module-helpdesk

The helpdesk module: a help request is a kind of Task (`HelpRequest` extends `Task`), taken from a desk's pool by a helper who is on duty, talked through in ONE conversation, passed on or ended with an outcome. The module is the kind as data (`commands.toml` is the sheet, `catalog/commands.json` is generated from it), one native (`help-request.pass-on`) and the workflows that follow; it holds no ticket store, no chat, no contact list and no transport.

**State: a local draft, not released.** It does not land before the kinds `Task` and `Conversation` are released and resolve as targets.

Written with the help of an AI assistant (Claude).

Dual licensed `MIT OR Apache-2.0`.
