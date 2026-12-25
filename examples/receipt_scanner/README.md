# Receipt Scanner

A compact Windows example of [custom window sizing](../../docs/integration.md#custom-windows), [equal-width tabs and file input](../../docs/components.md#switch-input-sources-and-accept-files). Run it from the repository root.

```powershell
cargo run --release --locked --example receipt_scanner
```

Choose **Try sample** to simulate a scan with no local data. The result is `DEMO-1042`. Use the moon or sun button to switch between the [day](../../docs/media/receipt-light.png) and [night](../../docs/media/receipt-dark.png) scenes.

| Source | Try it |
| --- | --- |
| Photo | Drop a single JPG, JPEG, PNG or WebP name onto the illustration. Use **Choose file** or Ctrl+O for a picker. Ctrl+V accepts an image or file list from the clipboard. |
| Camera | **Simulate scan** uses the same sample without opening a camera. |
| Manual | Enter four digits, including any leading zeroes, and press Enter. An empty field shows a dismissible error. |

Arrow keys, Home and End move between sources when the tab rail has focus. Escape dismisses an error first. Otherwise it cancels the pending operation and resets the view. The example checks file extensions only. It never decodes a selected file, uploads data or connects to a service.

## Follow the code

- [main.rs](main.rs) retains the input, focus handle, notice and pending task. Only the Photo tab requests clipboard data for import. Cancelling a scan drops its timer task.
- [view.rs](view.rs) draws the title bar, drop target, progress and result with the public API. The scene uses one SVG with a second palette for night.
- [model.rs](model.rs) validates sample inputs without a window.
- [replay.rs](replay.rs) sends synthetic events through a hidden GPUI window. Run it in a Windows desktop session with a fresh output folder.

```powershell
cargo test --locked --example receipt_scanner
cargo run --release --locked --features capture --example receipt_scanner -- --verify captures/receipt
```

The illustrations in [assets](assets/) are provided under the [MIT license](assets/LICENSE).
