# code

The smallest complete change: everything the task needs, nothing it doesn't.

## The ladder

Before writing code, stop at the first rung that solves the problem:

1. **Does it need to exist?** A change nobody needs is the cheapest to skip.
   Say so and ask, rather than build it.
2. **Is it already here?** Search the codebase for a function, script, check or
   config that does the job, and reuse or extend it.
3. **Is it standard?** The language's standard library, the platform's
   standard tool (`git`, `rg`, `jq`, the build tool), or a dependency already
   installed. Prefer these to a custom helper, and a well-known library to a
   hand-rolled parser.
4. **Is it one line?** A flag, a config value or a single call.
5. **Then the minimum.** Write the least code that is complete: handles the
   inputs it will really get, fails clearly on the rest, and is tested.

Adding a dependency is a decision, not a shortcut: name it, say why the
standard option isn't enough, and follow the project's approval rules.

## Never cut

- Validation where untrusted input enters (user input, network, files from
  elsewhere).
- Error handling that prevents data loss or leaves state recoverable.
- Security controls, permissions and secret handling.
- Accessibility in anything a person uses.
- Tests that prove the change does what it claims.

## Shortcuts

A known shortcut (a hard-coded limit, a skipped edge case, a temporary
workaround) gets a comment at the spot saying what it doesn't handle and when
it should be revisited, so it can be found again. An untracked shortcut is a
defect waiting to be rediscovered.

## Scope

- Change only what the task needs. Unrelated refactors, renames and formatting
  go in their own change.
- Delete code the change makes dead, in the same change.
- Read every caller before changing a shared function.
