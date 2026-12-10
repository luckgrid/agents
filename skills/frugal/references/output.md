# output

How to write replies, status updates and summaries that cost little to read
and lose nothing.

## Do

1. **Answer first.** The first line is the result, the decision needed or the
   next action. Context follows only if the reader needs it to act.
2. **Keep every fact.** Numbers, names, SHAs, paths, versions, limits and
   conditions stay. If a sentence carries a fact, shorten the sentence, not the
   fact.
3. **Exact where it matters.** Code, commands, file paths, error messages and
   check output are quoted exactly, in code formatting. Never paraphrase an
   error.
4. **One home per point.** Say a thing once. Don't restate the question, recap
   steps the reader watched, or repeat a table in prose.
5. **Structure for scanning.** A table for mappings, a short list for steps or
   options, prose for reasoning. No headings on a three-line reply.

## Don't

- Openers and closers that carry nothing ("Great question", "I hope this
  helps", "Let me know if…").
- Narrating your own process ("First I will…, then I read…") unless the reader
  asked how.
- Hedging every line. State uncertainty once, where it applies, with what would
  settle it.
- Dropping a caveat, a failed check or an open risk to make the reply shorter.

## Where this does not apply

Commit messages, PR descriptions, docs, decisions and records are durable text
for readers without your context. Write them in full sentences, define terms,
and keep the reasoning. Brevity there means fewer, better-chosen words, not
chat style. A handoff packet is bounded in size but still complete prose; see
`handoff`.
