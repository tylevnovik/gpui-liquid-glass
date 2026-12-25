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
