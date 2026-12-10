# measure

Measure a token-saving change or tool before claiming a saving, and keep the
measurement smaller than the saving.

## What to measure

| Measure | Meaning | How |
| --- | --- | --- |
| Entry cost | Bytes an agent reads to orient before working | `wc -c` of the entry pages and skill cores read at start; `agents-check --budget` reports them |
| Selected context | Bytes delivered to an agent for a task: the prompt or packet plus every file it is told to read | Sum of those files' UTF-8 bytes |
| Discovery | Bytes the agent then read or got back from tools on its own | The harness's tool-result log, summed by tool |
| Quality | Whether the task still met its acceptance | The same checks or review as the baseline, pass or fail |

Bytes are logical file bytes, not tokens. When a token figure is wanted,
divide by four and label it an estimate; use the provider's reported usage
only when it is available and the comparison holds everything else equal.

## Method

1. **Baseline first.** Measure the current way on a fixed task or fixture
   before changing anything.
2. **One change at a time.** Trial one tool or rule per run, so the difference
   is attributable.
3. **Repeat.** At least three runs of each; report the median and the range.
4. **Decide the bar beforehand.** A saving counts only if it is larger than the
   baseline's range and meets the threshold set before the runs, and quality
   passes on every run.
5. **Report plainly.** Baseline, candidate, median, range, quality, and what
   was outside the measurement (ambient harness context, model, version).

## Keep it small

A measurement is a few commands and a table in the PR description. If the
evidence folders, closeouts and registers around a measurement grow larger
than the bytes it saves, stop and simplify. Don't build a harness when `wc -c`
and a log will do.

## Static before and after

For a rewrite of a page or skill, the before-and-after byte count from
`agents-check --budget` (or `wc -c`) on the same paths is the measurement. Put
both numbers and the commit SHAs in the commit message.
