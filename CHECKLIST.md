# Checklist: fs-module-helpdesk

What is left to complete THIS repo (English; public). Cut: ideas/CUT-helpdesk.md (section 11 binding), plan ideas/NOTE-helpdesk-sheet-plan.md.

- [ ] 23.12. HD-2 (the sheet, local draft DONE 23.12.): left: the `helpdesk` settings sort on a group (inputs, next_desk, topics, outcomes, public, languages, ai_helpers default no, context_wanted, retention default "deleted with the profile"); `topic` as a choice with data per desk; the claim rule "the claimant holds the desk's member role AND the group status `on-duty`" (needs the sheet rule language "role R in the group named by field F", card (a); the status words `member.status.set/clear` are fs-module-group's, C10); `absent` honoured for the inherited natives `assign`, `unassign`, `respond` of Task (host)
- [ ] 23.12. Kit rows (CUT-helpdesk 11): on duty only narrows and is self-only; assign and respond absent; clone absent; `sees` on every read path incl. queue counts; `asker`, `conversation`, `origin`, `desk`, `context` read_only (a helper can never write the context); `desk` changes only by `help-request.pass-on`; export without the conversation and the context; no per-person measure; an unknown target (Task, Conversation, Group) fails the start
- [ ] 23.12. HD-3 workflows (data, local provider only): `help.ask` over the native `help-request.open` (the only create; the asker is the door-stamped initiator, never a param; the conversation is made with asker + desk; the context part is written only here, from the asker's own Send), `help.take`, `help.reply`, `help.invite`, `help.pass-on`, `help.end`; first visible result: ask in a program's help window, a second person on duty takes it, they talk, it ends solved
- [ ] 23.12. Intake gets its own native later (the asker = the profile the connection run resolved); never a generic create
- [ ] 23.12. HD-5 `help.intake` and `help.tell-stored` over ONE input (rate floor per input and per address; never to an address that is not the inbound sender); then a git host issue input
- [ ] 23.12. HD-6 `help.to-text` (the asker's yes, then a text object with `wasDerivedFrom` the request); needs help topics in fs-module-text
- [ ] 23.12. HD-7 security look before the first release (sees, context floor, AI floor: AI seats never claim in V1, an AI may draft, a person sends, labelled); full test before V1
- [ ] 23.12. German texts (Haiku translation); the workflows' texts as text objects
- [ ] 23.12. Platforms (CLAUDE.md section 4): no OS call in the core crate; keep wasm32-unknown-unknown and wasm32-wasip2 in sight
