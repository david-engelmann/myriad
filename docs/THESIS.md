# Why Open-World Discovery Refuses a Winner

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="media/spectacle-arc-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="media/spectacle-arc-light.svg">
    <img alt="Spectacle Line ecosystem map" src="media/spectacle-arc-light.svg" width="840">
  </picture>
</p>

## The Category Error of Premature Ranking

Most multi-agent evaluation frameworks treat every problem as if candidate answers already stand on the table waiting to be scored. When an engineering organisation investigates a cross-service incident, maps an unfamiliar protocol surface, or searches for root causes in a flaky distributed system, no finite ballot of answers exists yet. Running a tournament (`deadheat`) or a jury vote (`grandjury`) at the discovery stage destroys the exact signal an operator needs, because early selection pressure collapses the search frontier onto whichever hypothesis sounded plausible first.

Myriad exists to hold the boundary between **mapping an open question** and **judging closed candidates**. A survey is not a duel, and a map is not a vote. Myriad never computes a winner, never averages confidence scores across branches, and never discards ruled-out paths from the record.

| Epistemic question | Wrong collapse | Spectacle instrument | Core invariant |
| --- | --- | --- | --- |
| What does the search space look like before candidate answers exist? | Forcing early majority votes or head-to-head races that prune novel branches | [myriad](https://github.com/david-engelmann/myriad) | `open`, `taken` (`+ finding`), and `abandoned` (`+ reason`) trees with `dibs` worker claims that never declare a winner |
| Does this diff violate unambiguous hygiene or sit on a contextual boundary? | Paying frontier models to catch `except:` or letting rigid regexes reject intentional idioms | [stickler](https://github.com/david-engelmann/stickler) | Six zero-token deterministic smell rules paired with confidence-gated model escalation on three borderline patterns |
| What does a diverse panel conclude on a finite choice without forced guessing? | Simple majority voting over uncalibrated guesses that turns coin-flips into fake certainty | [grandjury](https://github.com/david-engelmann/grandjury) | Sub-`0.5` confidence responses convert to explicit abstentions, spoiled ballots stay isolated, and shares stay exact `Ratio<BigInt>` |
| Which of two concrete implementations actually wins on the task? | Single-sample `pass@1` leaderboards that confound harness jitter with model strength | [deadheat](https://github.com/david-engelmann/deadheat) | Paired workspace duels where `green` beats non-`green`, `<= 5%` gaps require `>= 0.8` adjudication, and loser patches survive via `adopt` |
| Will an active run finish inside its rate-limit or latency window? | IEEE-754 floating-point dashboards that drift across hosts and miss mid-run burn cliffs | [paceghost](https://github.com/david-engelmann/paceghost) | Arbitrary-precision `BigRational` checkpoint projections (`usage * window / elapsed`), standing ghosts, and multi-day meet order statistics |

## Preserving Negative Knowledge Alongside Findings

When human engineers or autonomous workers fan out across an investigation, dead ends cost just as many tokens and wall-clock hours as breakthroughs. Systems that record only winning trajectories condemn the next wave of workers to re-run every failed probe from scratch.

Under `MY-1` through `MY-5`, every branch in a Myriad exploration carries one of three explicit epistemic states, enforced whole by the loader before any reading runs.

- **`open` branches** name unanswered sub-questions on the live frontier and are forbidden to carry premature `finding` or `reason` strings.
- **`taken` branches** record verified discoveries through a mandatory `finding` string while remaining open to further child branches beneath them.
- **`abandoned` branches** preserve falsified hypotheses through a mandatory `reason` string so future workers see why a path was ruled out without re-executing it.

If any branch violates its state contract, references a missing parent, forms a parent cycle, or embeds a raw line break that could forge a report row, Myriad refuses the entire file with structured defect lines rather than printing a half-trusted tree.

## Lock-Free Coordination Through `dibs` Claims

Parallel agent swarms routinely waste half their budget duplicating the exact same obvious first step while leaving harder edge branches untouched. Rather than coupling discovery logs to a networked database or lease server, Myriad embeds optional worker `claim` labels directly on branch records (`MY-5`, carrying forward the `dibs` claim model).

Two complementary readings turn static exploration files into swarm coordination surfaces.

1. **`myriad claims`** summarizes branch state distributions (`branches`, `open`, `taken`, and `abandoned`) per claimant alongside the `unclaimed` frontier so operators can spot stalled workers or inspect the unclaimed frontier before coordinating branch assignments externally.
2. **`myriad census`** groups `taken` findings and `abandoned` reasons under each claim (and `unclaimed`) while listing every remaining `open` branch prompt in one clear inventory.

## Longitudinal Epistemic Dynamics Across Atlases and Lineages

Real engineering domains rarely sit inside a single static tree. Questions appear, split, go dormant for a season, and return when architecture shifts. Myriad composes individual explorations into **atlases** (named multi-question snapshots) and **lineages** (time-ordered chains of atlases).

Across fourteen dedicated lineage readings (`standing`, `returns`, `absence`, `arrivals`, `departures`, `matched`, `runs`, `presence`, `standings`, `company`, `sets`, `rosters`, and `fellows` alongside `lineage`), Myriad measures which questions persist across every logging, which vanish and later return, and which travel together as coupled cohorts. Once an open branch in Myriad crystallizes into concrete discrete choices or competing patches, the workflow hands off cleanly to `grandjury`, `stickler`, `deadheat`, and `paceghost`.
