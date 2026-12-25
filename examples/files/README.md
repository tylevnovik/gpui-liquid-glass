# Files

Browse a local directory in a native GPUI window. The selected folder is the starting point for navigation. Open another folder to start a new history. Without an argument, Files starts in the working directory.

```powershell
cargo run --locked --example files -- .\examples
cargo test --locked --example files
```

| Action | Input |
| --- | --- |
| Choose a folder | Open folder or Ctrl+O |
| Back, forward, parent folder | Alt+Left, Alt+Right, Alt+Up or Backspace |
| Filter the current folder | Ctrl+F, then type part of a name |
| Select an item | Click, use the arrows or press Home or End |
| Enter a folder or reveal details | Double-click or press Enter |
| Copy the selected path, or the current path without a selection | Copy path or Ctrl+C in the file list |
| Dismiss the menu, clear search or clear selection | Escape |
| Read the directory again | F5 |

The sidebar filters by file type. Show hidden includes dotfiles and files with the Windows hidden attribute. The overview counts only the displayed entries. Its byte total excludes folders and links. File sizes use decimal units and modification dates use UTC. Sorting keeps folders first.

Select a supported text file to preview its first 4 KiB as plain text. Other file types show metadata. The browser does not invoke file associations or follow listed links and junctions. It does not modify files. Native clipboard access occurs when copying a path. The starting folder limits navigation in the UI and is not a security boundary.

The view retains its search field, scroll handles, selection and pending tasks. Directory reads and text previews run on the background executor. A virtual list renders only the visible rows. The same file selection survives changing sort order, changing layout and refreshing the folder.

The palette menu changes theme, material and motion for this session. At compact widths the sidebar uses icons and the list hides the date column. The details pane still shows the date.

For a screenshot, pass a folder containing only synthetic files. The capture feature saves a hidden-window image using the library’s standard dimensions.

```powershell
$env:GLASS_SNAPSHOT = Join-Path $env:TEMP 'files.png'
try {
    cargo run --locked --features capture --example files -- .\sample-files
} finally {
    Remove-Item Env:GLASS_SNAPSHOT
}
```
Set `$env:GLASS_SNAPSHOT_SIZE = '720x500'` before launch to try the compact layout. Remove that variable after the run. To replay the interactions on generated files, give the following command a fresh output directory.

```powershell
cargo run --release --locked --features capture --example files -- --verify captures/files
```

See the [verification guide](../../docs/verification.md) for the other native checks.
