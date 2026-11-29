---
id: AS-REC-2026-11-28-U16-CELL-S1
kind: session
title: U16 install and Cell S1 source-record reconciliation
summary: "Owner installed the first Agents pin 44f44ca… via U16 (20 skills). Claude and Cursor Cell S1 harness checks were accepted. This record closes the STATE pin≠install gap: tip 7c8b698… (#33), pin 44f44ca…, installation, and remaining owner-window / admission gaps stay distinct. Check 6 is the Workstation #124 Explicit-only convention. Stripe skill-name duplicate noted; no plugin change. P11 acceptance, checker cutover, Moon and new pin out of scope."
status: active
created: 2026-11-28
updated: 2026-11-28
related: [AS-STATE, AS-ARCH-GUEST-INSTALL, AS-ARCH-AG12-CHECK-CONTRACT, AS-ARCH-P11-PACKAGING-CONTRACT, AS-PROGRAM]
---

# U16 install and Cell S1 source-record reconciliation (2026-11-28)

## Intent

Close the Agents STATE claim that U16 and Cell S1 were still pending after the first pin was set. Keep **source tip**, **pin**, **installation** and **admitted** proof separate. Do not accept P11, cut over the checker, admit Moon or set a new pin.

## What was checked

This record preserves the evidence cutoff of the original reconciliation commit. The runtime observations below come from the guest and owner records; they are not a new cloud-side runtime test.

| Item | Result |
| --- | --- |
| Agents tip | `7c8b698aa95b53bd106c64cd61ccacee8cf80cc4` (#33) on `main` / `develop` / `origin/main` as last fetched |
| Installed pin | `44f44ca2da5e44582689e54c906c43cc9e635e94` (#32); `skills.state.agents` equals that SHA |
| U16 inventory | 20 folders under `~/.agents/skills`; 20 Claude links under `~/.claude/skills`; `~/.cursor/skills` absent |
| Cell S1 Claude | Checks 2 (owner digests), 3, 4, 7, 11 pass; 9 doc drift noted; 10 operator half pass; worker half unrun |
| Cell S1 Cursor | Checks 3 and 4 pass |
| Check 6 | Amended convention (Workstation #124): Explicit-only is description-only; no `disable-model-invocation` |
| Owner window | Checks **5**, **8** and **Codex 3 and 6** still require the owner's evidence-window session |
| Stripe name duplicate | Two plugin families (`cursor-public/stripe` and `claude-plugins-official/stripe`) each expose `stripe-best-practices`; Cursor listed both; no plugin configuration change |

## Decisions (owner, already taken elsewhere)

No new Agents ADR. Owner decisions recorded on Workstation and the controller board: U16 ran; Cell S1 Claude and Cursor reports accepted; check 6 convention amended; P11 pair B already chosen and the P11 contract stays proposed.

## Evidence (locators)

Guest run notes and sealed reports (home-normalized):

- `~/.workers/state/runs/20261128-223237-agents/notes/REPORT.md`
- `~/.workers/state/runs/20261128-223237-agents/notes/01-skills-state.json`
- `~/.workers/state/runs/20261128-223237-agents/notes/03-cell-s1-checks.md`
- `~/.workers/state/runs/20261128-223237-agents/notes/06-stripe-best-practices-duplicate.md`
- `~/.workers/state/runs/20261128-164406-workstation/notes/REPORT.md`
- `~/.workers/state/runs/20261128-164412-site-system/notes/REPORT.md`
- `~/.workers/state/runs/20261128-164412-site-system/notes/03-native-cursor-skill-list.md`

Workstation's owner session record (private) and the controller board carry the acceptance lines and the owner-supplied U16 digests.

## Proposals

None beyond aligning this repository's STATE, guest-install architecture page and records index with the facts above.

## What's next

- Owner evidence-window for Cell S1 checks 5, 8 and Codex 3/6.
- Check 10 worker-half in a non-operator session remained outstanding at this record's cutoff.
- P11 contract acceptance or amendment, AG1.2 digest-parity adoption, checker cutover and Moon admission remain separate owner gates.
- Any new Agents pin is a separate owner action.
