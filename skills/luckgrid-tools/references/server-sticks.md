# Server sticks: what `stick.sh` does, and what the kit is not

Domain note for `packages/provisioning-media` and `packages/host-bootstrap`. Read it before
promising the owner what a stick will accomplish.

## Scope: the kit is an HS-07 controller, not an onboarding runner

- The kit stick carries `fido-v0/`: `provision.sh` plus `SHA256SUMS`. That is all HS-07 needs.
- `provision.sh` exposes exactly `check`, `plan`/`resume`, `target`, `apply`, `status`/`report`.
  It reads Fedora version, Secure Boot, SELinux, lockdown, time and the live root LUKS2 slots,
  guides the recovery-key checkpoint, and records an owner-attested receipt. HS-08 is
  deliberately manual and has no write primitive.
- It does **not** enable SSH, install packages, touch a vault, or set up Tailscale. Its own
  documentation says nothing enables remote access, formats disks, installs packages or runs an
  existing step automatically. When the owner expects "the stick provisions the server", say
  this plainly instead of implying the automation exists.
- The server is already installed and locked down; the workstream is HS-07 onward. Never propose
  a reinstall, and never describe the installer image as part of onboarding.

## The four subcommands, and why the medium is two sticks

| Command | Does | Touches a stick |
| --- | --- | --- |
| `check` | Inventories every USB disk: size, model, label, mount, what it could be used for, no serials | no |
| `kit` | Writes `fido-v0/` (and `hs-kit/` only with hardware-key public files) from a commit, flushes, unmounts, asks for a replug, reads back, prints the server card | adds files |
| `image` | Downloads the Fedora Server image + signed CHECKSUM + key, shows the key fingerprint to compare on another device, verifies signature then image, saves a receipt | no |
| `write` | Re-checks the image, requires exactly one qualifying USB disk and a typed `ERASE <size>`, uses sudo for the write and read-back only, then verifies length and SHA-256 | erases it |

Every command prints its plan and changes nothing without `--apply`; exit 0 done, 2 usage, 3 stop.

One stick cannot serve both roles: the kit stick must stay a plain FAT32 filesystem the server
mounts read-only to copy two files, while `write` produces a raw bootable image and destroys the
filesystem. Kit first; the installer stick is for a repair, a reinstall, or another machine, so
treat `image`/`write` as the lowest priority.

## Proof ladder and the publish gate

1. Fixtures: made-up `lsblk` output, files standing in for disks, every refusal path.
2. VM bench: `qemu-vm-test-bench`, including a simulated unplug/replug.
3. Real host run by the agent, stopping at each physical step, then the owner's console check.

The gate that matters: **do not push or open a pull request until the owner says the tool is
proven**, then one branch, one *draft* PR. The owner's tick-list is check, kit, server accepts the
stick (digest matches and `provision.sh` shows HS-07), image, write on a spare stick. The first
three are enough to go on with the server; image and write need a spare stick because the one in
hand now carries the kit.

## Running `kit` against a real stick

```sh
bash packages/provisioning-media/stick.sh check --apply          # inventory, changes nothing
bash packages/provisioning-media/stick.sh kit --apply --replace  # --replace rewrites a stale kit
```

- Confirm the stick is the only USB disk, FAT32 and mounted. The tool never formats; formatting is
  the owner's step.
- The run stops at a typed gate: the first seven characters of the commit it will copy. Type them
  from the screen, not from memory.
- `--replace` removes the existing `fido-v0/` itself; do not delete files by hand first.
- Kill a stale parked run (`pgrep -af stick.sh`) before starting a new one — it holds the mount and
  the same prompt.
- The run unmounts, asks for a physical unplug/replug, then reads every file back. Drive it from a
  persistent pty and end the turn at that prompt (see `qemu-vm-test-bench`, "The real run on the
  host").

## Verifying a finished kit without trusting the card

```sh
sha256sum /run/media/$USER/<LABEL>/fido-v0/SHA256SUMS     # this digest IS the PIN on the card
sha256sum /run/media/$USER/<LABEL>/fido-v0/provision.sh   # compare with the commit's blob
git -C <repo> show <rev>:packages/host-bootstrap/fedora-server/provision.sh | sha256sum
```

Identical hashes mean the physical stick reproduces the commit. The same PIN as a VM run means the
real and virtual media agree. If the commit is not on the remote, the card's GitHub comparison is
unavailable — give the owner the `git log -1 --format='%H %s'` line to check instead.

## Recording the result

- Results belong in the bench doc (run table: which steps passed, which failed and why), not in the
  repo, and each row states whether the replug was physical or simulated.
- "Proven" is per step, not per tool: say `check`/`kit`/`write`/`image` separately and never let a
  passing read-back imply a physical write was tested.
- The shareable handoff carries state, decisions and open questions only: no serials, hostnames,
  absolute local paths, account names or transcripts.
