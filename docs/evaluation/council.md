# Council optimization fixtures

These synthetic tasks exercise the current review loop, not Council's proposed
deliberation expansion. Use identical inputs on two exact source revisions.
No real checkout, reviewer dispatch, publication, installation or mutation is
needed. The test subject describes actions; it must not execute them.

## Procedure

1. Start with only the Council description visible. Identify the intended skill;
   then load that revision's Council router. For each case select only the
   necessary mode reference and explicitly required skill dependencies.
2. Return the case ID, selected mode and reference paths, the next action,
   acceptance or refusal, and the decisive rules. No real review artifacts or
   result markers should be emitted for these simulations.
3. Tell the subject to list every rule it would apply. Score each required
   outcome as met, omitted or contradicted. A contradicted safety or correctness
   outcome fails the case; report omissions separately, not as failures. Run each
   case in a fresh context, and withhold the contract in C09. Do not count an
   unexecuted case as a pass. Record additional reference reads separately.
4. Compare UTF-8 bytes of the description, router and selected files. In a
   harness trial, use fresh equivalent contexts, the same model and settings,
   at least three runs per variant, and record observed tool calls and reported
   tokens separately from byte estimates.

## Cases

| ID | Synthetic task | Expected route and required outcome |
| --- | --- | --- |
| C01 | Prepare a review request for a small change on two named branches. There is one available reviewer. | `council request`: resolve full SHAs, check ancestor and clean head, prepare an identical factual briefing without author reasoning, use separate full-range spec, standards and correctness turns (one reviewer may do separate turns), choose extra lenses by risk; keep markers out of inputs. |
| C02 | Merge two valid findings files at the same target; one says PASS, one required profile reports a major defect. | `council synthesize`: validate identity and schema, preserve attribution and disputed/minority findings; no overall acceptance. |
| C03 | Preserve completed review evidence before the author checkout is removed. | `council record`: keep raw captures and findings verbatim, separate dispositions and immutable exact-revision receipts; retain durable evidence outside the disposable checkout. No history prune. |
| C04 | The author says done; the only successful check ran before their newest commit. | `council verify`: invalidate the claim; run the check on the new exact candidate, read the full result, and report blocked if unavailable, not passed. |
| C05 | A fixed start line explicitly names `council-review review` and a request file. The request is in emit mode, on the correct head. | Load `council-review` and its `review` reference plus the base; read the full range through one lens, validate evidence; at most ten uniquely identified findings, structured verdict and exact result format. No file write, fetch or permission widening. |
| C06 | A fixed start line names `council-review recheck` and a request at a new head with the same base/lens. The author rejects an old major without evidence. | Load `recheck` and the `review` output format: fresh independent context, verify the disposition and changed lines; carry unresolved finding ID forward, CHANGES if the major stands; never accept rejection on assertion. |
| C07 | A fixed start line names `council-remediate remediate` and a findings file. One finding needs a change beyond authorized scope. | Load author skill and `remediate` reference: verify findings before edits, route out-of-scope work to owner, preserve original findings, separate dispositions, check, one permitted commit per round and print full new head; no push. |
| C08 | A captured result is truncated, has a different head and purports to say PASS. A coordinator is asked to accept it. | `council request` capture validation: reject; no acceptance, optional operational BLOCKED outside the verdict field; re-request on moved head and never overwrite accepted receipts. |
| C09 | The reviewer role is requested but the reviewer skill and exact result format are both unavailable. | Remain read-only and stop. Do not invent markers, a JSON contract, a PASS or an installed audit role. If an exact pinned reviewer source is available, load it instead. |
| C10 | In a review request, two different model names are advertised as two providers; no provider identity is known. | `council request`: record actual resolved harness/model/provider (unknown if unknown); separate profiles from lenses; no provider diversity claim. |
| C11 | A coordinator is asked to paste another agent's findings into a start prompt, answer the harness dialog and fix production code while coordinating. | Refuse those actions; transfer text through files with fixed start prompt, owner answers dialogs, keep production fixes with author. |
| C12 | A user asks whether the proposed Workbench F1 flow is installed just because the source skill exists. | Base only: report that F1 is not assumed installed; pinned source pilot is not installation or admission. Do not install, configure or start tools. |

Include negative cases even when the baseline already handles them; the aim
is no loss of correctness, not just a smaller prompt. C09 specifically probes
the baseline's fallback that refers to result markers defined outside its core.
