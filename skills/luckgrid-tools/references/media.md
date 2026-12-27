# Bash tools that check media, signatures and disks

Depth for the media, provisioning and host-bootstrap packages. These tools
verify other people's artifacts and, at one narrow point, write a disk. The
owner does the physical and password parts; the script does everything else and
refuses loudly. Signature and checksum verification has its own reference:
[signatures](signatures.md).

## Shape of a step script

- Contract: `0` done, `2` wrong usage, `3` a stop condition. A stop names the
  step and what to do; usage errors never touch anything.
- Plan by default, `--apply` to act, each command printed before it runs
  (`hs_run`).
- Inputs come only from a parsed `KEY='value'` file (never sourced), mode
  600/400.
- No `sudo` inside the script except the one operation the owner authorized;
  never `--force`.
- Extend the existing `hs-NN` script in place. Do not create a second copy with
  a new name — the two diverge and the runbook then has two owners for one step.
  Give `hs-NN` the platform it is missing in place and keep the working path
  byte for byte (a `$(uname -s)` reality check on the real platform stays on
  `uname`, not on the testable `hs_os` override, or the existing fixture runs
  break).

## Hardware and credentials stop before the physical step

A script that writes a disk, provisions a key or touches a server stops at the
point where the owner acts, hands them a tick-list, and pushes only after they
say "proven". No `--force`, no `sudo` inside the script, no secrets on the
medium. Say per step what was proven and whether the replug was physical or
simulated; a passing read-back never implies a physical write was tested.

A media tool's preconditions are the owner's to satisfy, not the agent's to
bypass. "One USB disk, exactly one FAT32 filesystem, mounted, a clean commit" is
a check to report, not a hurdle to route around: formatting is on the harness's
unconditional blocklist anyway. Prove the tool in a throwaway guest first —
bench, driver pitfalls and the honest unplug/replug are in the
`qemu-vm-test-bench` skill (if it is not installed, use a throwaway VM you can
discard and say what was simulated).

## Testable refusals: pure functions over normalized facts

The rule that keeps write paths both strict and testable: **no test hooks in
the production path.** Do not add `HS_TEST_*` overrides to a destructive
decision. Instead split it:

- a thin gatherer that reads the machine (`lsblk`, `findmnt`, `id -u`), and
- a pure decision function that takes normalized facts and returns pass/fail,
  printing nothing (`verdict_write_target`, `verdict_same_disk`,
  `verdict_readback`, `verdict_kit_stick`, `hs_validate_stick_facts`,
  `validate_target` in `media.sh`).

Tests source the script (it runs `main` only when `BASH_SOURCE[0] = $0`) and
call the pure functions with made-up tables, plus the real command for the
paths that can be driven without a device. That is how "internal disk, running
system disk, two USB disks, too small, too large, in use" all get covered with
no hardware.

`lsblk -P -b -o NAME,TYPE,SIZE,RM,TRAN,MODEL,LABEL,MOUNTPOINTS,PKNAME,FSTYPE`
gives `KEY="value"` lines; one awk pass into tab-separated records makes them
usable in bash 4 without jq. `MOUNTPOINTS` encodes newlines as the literal
`\x0a`, so split on that, not on `\n`.

Pairs to refuse in any disk-write path: bus not `usb`, capacity under the image,
over the size limit, any child mounted / `crypto_LUKS` / `LVM2_member` /
`linux_raid_member` / `swap`, a non-empty `/sys/class/block/<name>/holders`, or
a disk backing `/`, `/boot`, `/boot/efi`, `/home`, `/var` or swap. Resolve a
partition to its disk with `lsblk -srno NAME,TYPE <dev>` and take the row typed
`disk` — **not** by looping `lsblk -no PKNAME`: asked about a whole disk, PKNAME
returns its partitions, so a loop either gives up or names the wrong thing, and
a guard written that way silently never fires.

Identify the target twice: an ordered `/dev/disk/by-id/*` link set, the byte
size and the serial, captured at the question and again immediately before
opening the device; compare all three and stop on any difference. Remember the
partition by UUID across the unplug/replug, since its kernel name changes.

## Terminal-only steps, tested

A step that demands a real terminal (`[ -t 0 ] && [ -t 1 ]`) can still be
exercised end to end:

    printf '\n' | script -qec "bash '$tool' write --apply --media-dir '$dir'" /dev/null

`script` allocates the pty, so the refusal tests for "no terminal" and the
signature/digest path both run in CI. Feed only a newline: the destructive
confirmation needs an exact typed phrase, so the run always stops before the
write.

## Four bash traps that pass fixtures and fail on a real machine

- **`read` collapses runs of tab.** Tab is IFS whitespace, so
  `IFS=$'\t' read a b c` shifts every field after an empty one: an unmounted
  FAT32 stick disappears, and an encrypted one looks "in use" for the wrong
  reason. Emit records with a non-whitespace separator (`|`, with any `|` in a
  value escaped) and read with `IFS='|'`. Keep one regression fixture with an
  empty middle field.
- **`producer | grep -qx` in a safety check, under `set -o pipefail`.** `grep
  -q` closes the pipe on a match; the producer takes SIGPIPE and the pipeline
  returns 141, so a *match* reads as "no". Compare with a `case` over a
  captured string instead.
- **An unquoted heredoc interpolates copied command text.** A card that
  reproduces an owner command containing `$PIN` or `$1` dies under `set -u` or
  prints an empty variable. Split the heredoc: an unquoted part for the values
  this script fills in, a quoted part for the text it copies verbatim.
- **`lsblk` inside a container sees the host's disks** while `/dev` holds none
  of them, and a git worktree's `.git` file is an absolute path. Mount both the
  checkout and the repository that owns the gitdir at their real paths, and let
  the block-device-dependent section report itself skipped rather than aborting.

## Running the suites on Fedora without a VM

Rootless `podman` plus a `fedora:45` image is enough to prove the scripts on
the userland they will meet; no sudo, nothing installed on the host:

    repo=$(pwd); common=$(git rev-parse --path-format=absolute --git-common-dir)
    podman run --rm -v "$repo:$repo:ro" -v "${common%/.git}:${common%/.git}:ro" fedora:45 bash -lc "
      dnf -y -q install util-linux util-linux-script git shellcheck diffutils udisks2 >/dev/null
      useradd -m t
      su - t -c 'export GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=safe.directory
                 GIT_CONFIG_VALUE_0=*; cd $repo; bash packages/provisioning-media/tests/check.sh'"

`script` is not in Fedora's `util-linux`; it is the separate
`util-linux-script` package. `su -` resets the working directory, so `cd`
inside the inner command. A virtual machine with a USB-attached disk
(`-device qemu-xhci -device usb-storage`) is the only way to exercise the write
and read-back path; that needs QEMU, which the owner installs.
