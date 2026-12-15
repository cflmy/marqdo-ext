# Blocked ADR-0080 reproducers

`proposed-foreign-spawn.mq.md` is not part of the passing acceptance suite. It
uses the proposed `foreign.spawn` builtin from ADR-0080, which no current
installed candidate provides. Static analysis must reject it before execution
and the marker file must remain absent.

Local validation against a temporary Path consumer on candidates
`3.1.1-beta.3` and `3.1.1-beta.4`: `lock` succeeded, `check` and `call` both
failed with `symbol.unknown` for `foreign.spawn`, and the marker file remained
absent after both commands. After ADR-0080 is accepted and implemented, replace
this fixture with the real positive/negative task tests and remove the blocked
entry.
