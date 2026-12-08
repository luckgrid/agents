# records

Record-keeping should cost less than the work it records. Git, Conventional
Commits and PR descriptions already record what changed and why; write
anything more only when it holds what they can't.

## Where each kind of information lives

| Information | Home | Not here |
| --- | --- | --- |
| A change and its reason | Commit message and PR description | A session record |
| A handoff | The packet in the commit body or PR description (see `handoff`) | A separate handoff file |
| Work, status, blockers, threads | The tracker or threads register the environment uses | The entry page's history |
| A decision | A short decision record, superseded by a new one rather than amended | Paragraphs added to an old decision |
| How the system works | Architecture or guide pages, edited in place | Dated research cited as authority |
| Where things stand | The entry page: current position only | History |
| Evidence (check output, receipts) | CI or run artifacts, or a file at a SHA, linked | Pasted into a record |

## Entry pages

An entry page (README, STATE, a roadmap) is read at the start of most
sessions, so every byte on it is paid for again and again.

- Hold the **current position**: what exists, what is open, what is decided and
  still binding, and where to look next.
- Keep each item to one row or line, with a link for detail.
- **History goes to an archive.** By default the archive is git: link the last
  full version of the page at its commit (a permalink to the blob at that SHA).
  Copy it into an archive file only if the environment asks for one.
- When an item closes, remove it, or fold it into the line that describes
  what now exists. Don't keep a done list.
- Stay under the budget (`agents-check --budget`, or `wc -c`). Over the budget
  means something on the page is history.

## When a record is worth writing

Write a separate record only for:

- a decision that binds later work, as a short decision record;
- durable research that later work will cite (sources, measurements, findings);
- an incident, with its evidence kept word for word.

Not for: a session's steps, a recap of a PR, a status that the tracker or git
already shows, or a review round whose findings live in the PR.

## Writing one

- Put the conclusion first.
- Capture the owner's intent in your words; quote only when asked.
- Link evidence by locator (commit, PR, file at a SHA); don't paste it.
- Keep it under the reference budget. A record that keeps growing is a page
  that should be split or a status that belongs in the tracker.
