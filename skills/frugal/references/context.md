# context

Read what the task needs, in the order that finds it cheapest.

## Order

1. **What is already loaded.** Don't reread a file or page that is in context
   and unchanged.
2. **The entry page.** The repository's README, then its STATE or equivalent:
   the current position and links out. Follow a link only when the task needs
   what it points to.
3. **An index.** A generated index (ID, path, summary), a front-matter listing
   or a table of contents before opening files.
4. **Search.** `rg -n <term>` or `rg -l <term>` over the likely folder. Search
   by the most specific term first (an ID, an error string, a function name).
5. **A range.** Open the matched file at the matched lines, with enough
   surrounding lines to understand them; widen only if needed.
6. **The whole file.** Only when the task is about the whole file (editing it
   end to end, reviewing it) or it is small.

## Habits

- Note what you've ruled out so you don't search for it twice.
- Prefer one specific search to several broad ones.
- Large generated files (lock files, build output, logs, data) are searched,
  never read whole.
- Dated records are history. Read them when the task is about that history, not
  to orient. For architecture migration, follow stable IDs, source locators and
  supersession links; retain unresolved decisions and provenance.
- An index is a derived view, not the owner of the facts. Verify relevant hits
  against the owning source and revision before a decision or write. Check
  scope and freshness; fall back to the source if the index is stale, partial
  or unavailable. Never expand access or sync private context just to save tokens.

## qmd, when installed

qmd indexes Markdown for keyword, vector and hybrid search. Use it only when it
is already installed and admitted by the environment:

- Start with keyword search (`qmd search`); it needs no models and is closest to
  `rg`.
- Use vector or hybrid search when the right word isn't known.
- Fetch the matched document or section, not the whole collection.
- A stale index misses recent edits; fall back to `rg` for anything changed in
  the current session.

Without qmd, `rg` and the order above are the method.
