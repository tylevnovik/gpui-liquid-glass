# Building Files without prior conversation history

The reuse test asked a separate coding agent to build a polished read-only file manager. Its project context was a fresh copy of the library, the renderer, the quick example, the two design guides, the dependency lock and `AGENTS.md`. It received no earlier conversation, application sources or Playground implementation. It used the same Windows machine and toolchain, with a separate build directory.

The task allowed edits only under `examples/files`. The agent selected the interactions, layout and implementation. It returned five files covering the app, model, view, tests and directions. The library snapshot was unchanged. This checks whether a new developer can use a documented API. It offers no guarantee about other models or projects.

## What worked

- The app used the library host, palette, sidebar, measured navigation, segmented selection, picker, switch, search, toolbar and notices.
- It included a directory history, six sort orders, type and hidden-file filters, virtual list and grid layout, keyboard navigation, a byte summary and a bounded text preview.
- The independent verification exercised 30 saved interaction states with synthetic files, including fast drag reversal, cancellation, input clearing, the last Unicode entry, missing and empty directories.
- The integration build produced a byte-identical 1060 × 720 dark PNG against the same synthetic directory. This was a same-machine comparison.

## Changes prompted by that test

The original screenshot helper fixed the window size and exited after each capture. The agent wrote its own temporary host to test several sizes and inputs. The library now exposes [a reusable capture host](../src/capture.rs) and the standard examples honor `GLASS_SNAPSHOT_SIZE`. A separate [replay](../examples/files/replay.rs) was added at integration time so anyone can run the checks on a fresh fixture.

The initial guide did not explain programmatic input changes, retaining scroll position as a grid changes width or replacing stale background tasks. Those patterns now have [component recipes](components.md). A new [application generator](../scripts/new-app.ps1) also writes the renderer override in the consuming workspace.

The quick example was simplified after the test. It now previews and commits a real background choice. It demonstrates local versus committed state in a single view. Files remains the larger example for input, data and navigation.

[Run the checks](verification.md) · [Open the Files source](../examples/files/main.rs)

## Repeatable consumer check · 2026-12-26

The [current playbook](agent.md) covers a responsive reader, a preference editor, a two-day planner and a bilingual component lookup. The [consumer test](../scripts/test-starters.ps1) creates all four starters in new workspaces with spaces in their names, enables Chinese controls and exercises duplicate titles, a key shared with a button, long names and Unicode. It also tests an existing destination and accidental capture in a default build. The [finder test](../scripts/test-search.py) follows every page to a Rust method and checks the handler and input replay links.

Use `./scripts/test-starters.ps1 -Native` on a Windows desktop. Quick emits two images. The reader verifies navigation and recovery in nine frames, the editor verifies draft isolation and decisions in five, and the default planner covers a full replacement across eleven. The script compiles the [documented acceptance test](acceptance.md) and exercises rejected and accepted submissions. The independent Files experiment above predates these starters.

## Festival guide · 2026-12-26

A single fresh agent (`gpt-5.6-luna`, low reasoning effort) received an isolated copy of the source tree, a weekend festival brief and environment directions. It had no earlier conversation, solution advice or rubric. It changed only the reader's records. Although three tests and an eight-frame replay of that version passed, a separate native probe demonstrated that a conflicting screening was added to two existing bookings immediately, with no decision point.

The [predefined rubric and observed results](blind-study.zh-CN.md) gave the submission **61/100**. It preserved search, independent repeats, compact navigation and system appearance. Date controls, global totals and conflict resolution were missing. This prompted the decision-first guide, a planner using workshop data, optional Chinese controls and a distinction between starter checks and declared application evidence. First matches in the [targeted lookup checks](measurements/2026-12-26-finder.csv) rose from 11 to 30 out of 30.

The evaluator then built a separate festival implementation from the planner. Its seven tests include an independent enumeration of 1,080 valid plans and 12,960 edits. A 16-frame replay verifies cancellation, replacement, repeat screenings and narrow layouts. These checks establish behavior for the example. Another fresh task would be needed to measure agent performance after the changes.
