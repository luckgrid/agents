# Signature and checksum verification

Depth for the media and host-bootstrap packages: verifying downloaded release
artifacts before a disk is written. This is the part that costs a day; the
synthetic fixtures pass long before the real files do.

## `gpgv` needs a keybox, not an exported key file

`gpgv --keyring fedora.gpg file` against a file produced by `gpg --export`
fails with `Can't check signature: No public key` even though the key is in it
(it can appear to work for a single-key fixture, so test with a multi-key real
one). Build a keybox instead:

    gpg --batch --quiet --no-default-keyring --keyring "$scratch/keys.kbx" --import "$key"
    gpgv --keyring "$abs/keys.kbx" --output "$verified" "$checksum"

- Build in a scratch dir and `mv` the keybox into place: importing again in
  place leaves a `keys.kbx~` backup beside it, which pollutes a media folder
  the tests compare.
- Set `GNUPGHOME` to a private temp dir for the import so nothing is added to
  the user's keyring.
- **`gpgv` resolves a relative `--keyring` against `GNUPGHOME`, not the cwd.**
  Always absolutize both the key file and the keybox path before calling it.

## Signature order: `gpgv` first, then the digest

Fedora's `*-CHECKSUM` is clearsigned and lists `SHA256 (name) = hex` — neither
`sha256sum -c` nor `shasum -c` can read that form, so extract the digest with a
small awk parser (support `SHA256 (name) = hex`, `hex  name` and `hex *name`)
and compare it against the file's own SHA-256. `gpgv --output` writes the
payload for a clearsigned file and nothing for a detached signature; fall back
to the already-verified file rather than treating an empty output as a failure.

A matching digest is not authenticity: the key and the fingerprint page came
from the same publisher. Have the owner compare the fingerprint with the
project's security page on another device and type back the last 8 characters;
record that limit in the receipt.

## Confirm the key that actually signed

A downloaded keyring holds several release keys, so asking about the first
fingerprint confirms a key that may have signed nothing. Take the signer from
gpgv's own status:

    gpgv --keyring "$box" --status-fd 3 --output "$verified" "$sums" 3>"$status"
    signer=$(awk '$2 == "VALIDSIG" { print $1; exit }' "$status")

and compare the typed characters against that fingerprint's tail.

## Verify against the real artifact before believing the fixtures

Before claiming an external-format parser works, fetch the genuine file
(`curl` the release `CHECKSUM` and the project key, roughly 1 KB) and run the
real functions over it. That is what exposed both `gpgv` traps above; the
synthetic fixtures had passed.
