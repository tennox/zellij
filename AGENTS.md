# AGENTS.md

Agent guidance for working in this zellij fork. Read before running anything.

## Running test/fork zellij safely

### The shared-sockdir gotcha

A zellij binary built from this repo (debug, release, e2e) does **not** start in
an isolated world: it discovers the *live* sessions of the machine through the
socket directory derived from `$XDG_RUNTIME_DIR` (see `ZELLIJ_SOCK_DIR` in
`zellij-utils/src/consts.rs`). Inside an agent session `$XDG_RUNTIME_DIR` is the
system runtime dir, so a test build shares the user's production sockdir:
`zellij list-sessions` shows the user's live sessions, and wildcard commands
operate on them.

Before running any zellij binary built from this repo for testing, isolate its
sockets with a private runtime dir:

```bash
export XDG_RUNTIME_DIR=$(mktemp -d)/zd-test
```

(zellij `create_dir_all`s the missing subdirectory itself.) Alternatively set a
private `ZELLIJ_SOCKET_DIR=/tmp/zellij-$USER-test`, which is checked first.

### kill-all is banned

**Never** run `kill-all-sessions` (nor `delete-all-sessions`, nor any
wildcard/multi-session kill) — not for cleanup, not "to reset state", not from
a test harness. Reason in one line: on 2026-11-03 a fork-testing agent ran
`kill-all-sessions` from the shared sockdir and killed every live session of
the user (sincere-cuckoo, marvellous-piano, tremendous-echidna).

Kill only sessions you created yourself, by exact name:
`zellij --session <name>` starts one; `zellij kill-session <name>` closes that
one. Never touch/kill/attach sessions the user started.

### Recommended test-session pattern

```bash
ZD_TEST_RT=$(mktemp -d)/zd-test   # private socket dir (zellij mkdir -p's it)
export XDG_RUNTIME_DIR="$ZD_TEST_RT"

BIN=./target/debug/zellij
SESSION=zj-test-$(date +%s)       # unique, named throwaway

"$BIN" --session "$SESSION"       # your test session
# ... drive / observe it ...
"$BIN" kill-session "$SESSION"    # cleanup 1:1, by name

rm -rf "$ZD_TEST_RT"              # clean the private sockdir
unset XDG_RUNTIME_DIR
```

- One private sockdir per agent/test run; clean it up when the run ends
  (`rm -rf "$ZD_TEST_RT"` also removes socket+log stubs of sessions that died
  uncleanly).
- `cargo xtask integration-test` / `cargo test -p zellij-integration-tests` is
  self-isolating: the harness sets its own `ZELLIJ_SOCKET_DIR`, `XDG_RUNTIME_DIR`,
  `TMPDIR` etc. under a fresh test root (`zellij-integration-tests/src/test_env.rs`),
  so running the suite is safe as-is. The recipe above is for invoking the built
  binary by hand.