# records

Record-keeping should cost less than the work it records. Git, Conventional
Commits and PR descriptions are the default carrier for a change's narrative:
what changed and why. They don't replace evidence an environment requires,
such as immutable receipts, run history or private evidence; keep that where
the environment's rules say. Write anything more only when it holds what
neither can.

## Environment rules come first

This page is the portable default. An environment's or owner's own rules
override it wherever they are stricter or more specific: a dated amendment
convention for decisions, a receipt or run-history retention rule, a private
evidence store, a publication path for handoffs. Follow those, and use this
page for what they leave open.

## Where each kind of information lives

| Information | Default home | Not here |
| --- | --- | --- |
| A change and its reason | Commit message and PR description | A session record |
| A handoff | The packet in the commit body or PR description, unless the environment publishes handoffs elsewhere (see `handoff`) | A second copy in a new file |
| Work, status, blockers, threads | The tracker or threads register the environment uses | The entry page's history |
| A decision | The environment's decision convention (for example dated amendments to an ADR); where none is set, a short record superseded by a new one | Undated edits to an old decision |
| How the system works | Architecture or guide pages, edited in place | Dated research cited as authority |
| Where things stand | The entry page: current position only | History |
| Evidence (check output, receipts, run history) | Where the environment keeps it, linked by locator | Only in a link that can expire |

**Evidence that must survive.** CI artifacts and other hosted links expire,
and private evidence can't go in a public repository. When the environment
requires the evidence to be kept, store the required copy in its durable,
access-appropriate place before the link lapses, and link that copy.

## Entry pages

An entry page (README, STATE, a roadmap) is read at the start of most
sessions, so every byte on it is paid for again and again.

- Hold the **current position**: what exists, what is open, what is decided and
  still binding, and where to look next.
- Keep each item to one row or line, with a link for detail.
- **Keep every open gate and hold** (an unmet check, an unadmitted use, a
  blocked step) as a one-line pointer until it closes. Shortening a page never
  removes an open item.
- Say which state each claim describes: merged on the default branch, a
  candidate in an open PR, pinned, installed, admitted.
- **History goes to an archive.** By default the archive is git: link the last
  full version of the page at its commit (a permalink to the blob at that SHA).
  Copy it into an archive file only if the environment asks for one.
- When an item closes, remove it, or fold it into the line that describes
  what now exists. Don't keep a done list.
- Stay under the budget (`agents-check --budget`, or `wc -c`). Over the budget
  means something on the page is history.

## When a record is worth writing

Write a separate record only for:

- a decision that binds later work, in the environment's decision convention;
- durable research that later work will cite (sources, measurements, findings);
- an incident, with its evidence kept word for word;
- evidence or run history the environment requires as a record.

Not for: a session's steps, a recap of a PR, a status that the tracker or git
already shows, or a review round whose findings live in the PR.

## Writing one

- Put the conclusion first.
- Capture the owner's intent in your words; quote only when asked.
- Link evidence by locator (commit, PR, file at a SHA). Copy it only when the
  environment requires a retained copy or the link can expire.
- Keep it under the reference budget. A record that keeps growing is a page
  that should be split or a status that belongs in the tracker.
