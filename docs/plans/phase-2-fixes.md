# Phase 2: fixes and decisions that shape what follows

> **Live plan** (2026-12-10). Rules and the step template: [next.md](next.md) §0. Status:
> [TODO.md](../../TODO.md). The notes' detail: [owner-notes.md](owner-notes.md).

## 2.1 Note 22: the owner's check

Nothing to build. **Ask the owner** once, in the reply that starts phase 2: "Note 22 (a new
session asks or switches) was fixed on 2026-12-08 and waits for your check: start `claude` in
another folder while the board shows a session and type a prompt; the strip should ask
'New session in <folder> · Switch · Stay'. Does it?" Tick the line when the owner says yes;
if no, the owner's debug log (`Help → Save debug logs…`) has `board:` lines saying why
(`board: live change`, `board: asked` / `nothing: …`): paste them in your reply and **ask the
advisor** what they mean before touching code.
