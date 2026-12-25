use super::*;
use std::time::Duration;

fn sample(name: &str, group: Category, size: Option<u64>) -> Entry {
    Entry {
        name: name.into(),
        path: Path::new("demo").join(name),
        hidden: name.starts_with('.'),
        folded: name.to_lowercase(),
        group,
        size,
        kind: String::new(),
        modified: Some(UNIX_EPOCH + Duration::from_secs(size.unwrap_or(0))),
        can_preview: group == Category::Documents,
    }
}

fn listing() -> Listing {
    Listing {
        entries: vec![
            sample("Notes.md", Category::Documents, Some(90)),
            sample("Zebra", Category::Folders, None),
            sample("apple.png", Category::Images, Some(120)),
            sample("苹果.md", Category::Documents, Some(12)),
            sample(".hidden", Category::Other, Some(5)),
        ],
        skipped: 0,
        sorted: None,
    }
}

#[test]
fn back_forward_and_branch_stay_inside_the_chosen_root() {
    let root = PathBuf::from("demo");
    let mut h = History::new(root.clone());
    assert_eq!(h.parent(), None);
    assert!(!h.step(false));
    h.visit(root.join("A"));
    h.visit(root.join("A"));
    assert_eq!(h.parent(), Some(root.as_path()));
    assert!(h.step(false));
    assert_eq!(h.current, root);
    assert!(h.step(true));
    assert_eq!(h.current, root.join("A"));
    assert!(h.step(false));
    h.visit(root.join("B"));
    assert!(!h.step(true));
    h.visit(PathBuf::from("outside"));
    assert_eq!(h.current, root.join("B"));
}

#[test]
fn filters_compose_and_recalculate_the_summary() {
    let mut d = Directory::default();
    d.replace(listing());
    assert_eq!(d.visible.len(), 4);
    assert_eq!(d.counts, [1, 2, 1, 0, 0, 0]);
    assert_eq!(d.total_bytes, 222);
    d.show_hidden = true;
    d.rebuild();
    assert_eq!(d.visible.len(), 5);
    d.category = Category::Documents;
    d.query = "  nOtEs  ".into();
    d.rebuild();
    assert_eq!(d.visible.len(), 1);
    assert_eq!(d.item(0).name, "Notes.md");
    assert_eq!(d.total_bytes, 90);
    d.query = "苹果".into();
    d.rebuild();
    assert_eq!(d.item(0).name, "苹果.md");
    d.selected = Some(0);
    d.category = Category::Images;
    d.rebuild();
    assert!(d.selection().is_none());
    assert!(d.visible.is_empty());
    assert_eq!(d.total_bytes, 0);
}

#[test]
fn all_orders_keep_folders_first_and_preserve_selected_path() {
    let mut d = Directory::default();
    d.replace(listing());
    d.selected = Some(2);
    for (order, first_file) in [
        (Order::Name, "apple.png"),
        (Order::Reverse, "苹果.md"),
        (Order::Newest, "apple.png"),
        (Order::Oldest, "苹果.md"),
        (Order::Largest, "apple.png"),
        (Order::Smallest, "苹果.md"),
    ] {
        d.order = order;
        d.rebuild();
        assert_eq!(d.item(0).group, Category::Folders);
        assert_eq!(d.item(1).name, first_file);
        assert_eq!(d.selection().unwrap().name, "Notes.md");
    }
    let mut refreshed = listing();
    refreshed.entries.reverse();
    d.replace(refreshed);
    assert_eq!(d.selection().unwrap().name, "Notes.md");
    d.replace(Listing::default());
    assert!(d.selection().is_none());
}

#[test]
fn text_preview_is_bounded_and_handles_binary_and_empty_data() {
    let input = vec![b'a'; PREVIEW_LIMIT * 3];
    let mut reader = input.as_slice();
    assert_eq!(
        read_text(&mut reader).unwrap().chars().count(),
        PREVIEW_LIMIT + 1
    );
    assert_eq!(reader.len(), input.len() - PREVIEW_LIMIT - 1);
    assert_eq!(
        read_text("First\r\n第二".as_bytes()).unwrap(),
        "First\n第二"
    );
    assert_eq!(
        read_text("x\0y".as_bytes()).unwrap(),
        "No plain text preview."
    );
    assert_eq!(read_text("".as_bytes()).unwrap(), "Empty file");
    assert!(classify("txt").1);
    assert!(!classify("exe").1);
}

#[test]
fn readable_dates_include_leap_days_and_pre_epoch_times() {
    assert_eq!(date(UNIX_EPOCH), "Jan 1, 1970");
    assert_eq!(date(UNIX_EPOCH - Duration::from_nanos(100)), "Dec 31, 1969");
    assert_eq!(
        date(UNIX_EPOCH + Duration::from_secs(951_782_400)),
        "Feb 29, 2000"
    );
    assert_eq!(
        date(UNIX_EPOCH + Duration::from_secs(4_107_542_400)),
        "Mar 1, 2100"
    );
    assert_eq!(bytes(999), "999 B");
    assert_eq!(bytes(1_000), "1.0 KB");
    assert_eq!(bytes(5_120_000), "5.1 MB");
}
