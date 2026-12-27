# Operating `packages/relay`

Using the relay package, not changing it. Relay records intents, briefs and
context; it holds no leases and no authorization.

## Invoking it

- When no `relay` binary is installed, invoke the package file:
  `RELAY_HOME=<store> python3 <tools>/packages/relay/relay.py …`.
- Set `RELAY_HOME` explicitly in every command and print it first. The tool's
  default is an owner's live store; never let a test or trial inherit it.
- `--json` is a **global** flag, before the subcommand (`relay --json list`).
  After the subcommand it is a usage error, exit 2.
- `capture - --by <name>` reads the words from stdin:
  `printf '%s' "$words" | …` keeps them byte-exact where a heredoc or shell
  quoting would change them.
- `show <id>` prints the intent and its history but **not** the answers; read
  answers and remarks with `context <id>`.
- To pin what you actually ran, record `git -C <tools> rev-parse HEAD` (full
  commit); `--version` prints the same number for every tree.
- Before storing, look in the list for identical words — the tool accepts a
  duplicate as a new intent.

## Rules that are easy to get wrong

- **`relay` closes only by a status change, and an answer is an ordinary
  event.** `update --status done|dropped` is the only close;
  `log note|answer|progress|handoff|blocker|evidence` carries text with a `by`
  but no reply link and no addressee, so "answered" and "settled" have to be
  derived in the reader. The current tree does enforce ownership — a close from
  anyone but the original asker is refused (`only the asker (owner) may close
  or drop …; log an answer instead`) — so check the tree before repeating the
  older claim that this needs a schema change. Never encode a reply or an
  ownership rule in an event's free text and call it done.
- **A delivery tool that reports `delivered` is reporting admission, not an
  answer.** When a person reads the list it must say so in words ("sent, no
  answer yet", with the time sent); a session cancelled seconds later leaves
  the same row, so nothing about it may read as finished.
