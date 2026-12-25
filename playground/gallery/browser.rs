use super::*;
use glass::{
    ActionButton, ButtonStyle, CollectionItem, CollectionView, OutlineEvent, OutlineItem,
    OutlineView, Selection,
};
use std::collections::BTreeSet;

pub(super) struct Browser {
    pub selection: Selection,
    pub reverse: bool,
    pub large: bool,
    pub as_outline: bool,
    pub expanded: BTreeSet<SharedString>,
    pub folder: SharedString,
}
impl Default for Browser {
    fn default() -> Self {
        Self {
            selection: Selection::default(),
            reverse: false,
            large: false,
            as_outline: false,
            expanded: ["Journal".into()].into(),
            folder: "Journal".into(),
        }
    }
}
pub(super) const ART: [(&str, [u32; 4]); 8] = [
    ("Lagoon", [0x42bbdf, 0xc9fff3, 0x237d98, 0x0d3c62]),
    ("Alpine", [0x8e9ef1, 0xffd4e3, 0x7369ad, 0x243366]),
    ("Solstice", [0xff8654, 0xffda85, 0xca5744, 0x68283d]),
    ("Glacier", [0x568ddb, 0xdbeaff, 0x5488b9, 0x153d6d]),
    ("Dusk", [0x342d62, 0xd386c3, 0x674178, 0x211e43]),
    ("Meadow", [0x7bc9b5, 0xf7f3b2, 0x499779, 0x214e56]),
    ("Canyon", [0xdc6999, 0xffd0b1, 0xbc5771, 0x6f2c60]),
    ("Moonrise", [0x191d52, 0x4c78c5, 0x2b467f, 0x101e4e]),
];

pub(super) fn landscape(index: usize) -> Div {
    let (_, [a, b, c, d]) = ART[index];
    let paint = canvas(
        |_, _, _| (),
        move |area, _, w, _| {
            let point_at =
                |x: f32, y: f32| area.origin + point(area.size.width * x, area.size.height * y);
            let r = area.size.height * (0.114 + 0.025 * (index % 3) as f32);
            let x = 0.22 + 0.52 * ((7 * index) % 5) as f32 / 4.;
            let center = point_at(x, 0.32);
            for (scale, alpha) in [(1.34, 33u8), (1.12, 45), (1., 244)] {
                let r = r * scale;
                w.paint_quad(
                    fill(
                        Bounds::new(center - point(r, r), size(r * 2., r * 2.)),
                        tint(0xfff6de, alpha),
                    )
                    .corner_radii(r),
                );
            }
            for (j, tone) in [c, d].into_iter().enumerate() {
                let mut path = PathBuilder::fill();
                let rad = px(14.).min(area.size.width * 0.45);
                path.move_to(point_at(0., 1.) - point(px(0.), rad));
                for step in 0..=48 {
                    let x = step as f32 / 48.;
                    let t = 1.6 * index as f32 + 2.4 * j as f32;
                    let y = 0.55
                        + 0.22 * (j as f32)
                        + 0.12 * (5.8 * x + t).sin()
                        + 0.047 * (11. * x + t * 0.74).cos()
                        + 0.008 * (53. * x + t).sin();
                    path.line_to(point_at(x, y.min(0.85)));
                }
                let br = point_at(1., 1.);
                let bl = point_at(0., 1.);
                path.line_to(br - point(px(0.), rad));
                path.curve_to(br - point(rad, px(0.)), br);
                path.line_to(bl + point(rad, px(0.)));
                path.curve_to(bl - point(px(0.), rad), bl);
                path.close();
                if let Ok(shape) = path.build() {
                    w.paint_path(shape, rgb(tone));
                }
            }
        },
    )
    .absolute()
    .inset_0();
    div()
        .relative()
        .h(px(100.))
        .w_full()
        .overflow_hidden()
        .rounded(px(14.))
        .bg(linear_gradient(
            180.,
            linear_color_stop(rgb(a), 0.),
            linear_color_stop(rgb(b), 1.),
        ))
        .child(paint)
}

impl Browser {
    fn entries(&self) -> [OutlineItem; 3] {
        let b = self;
        let leaf = |label| b.tree(label, vec![]);
        [
            b.tree(
                "Journal",
                vec![
                    b.tree("Coast", vec![leaf("Dune trail"), leaf("North beach")]),
                    leaf("Packing list"),
                    leaf("Reading list"),
                ],
            ),
            b.tree(
                "Field notes",
                vec![leaf("Spring observations"), leaf("Summer observations")],
            ),
            b.tree("Archive", vec![leaf("Last year")]),
        ]
    }
    fn order(&self) -> [&'static str; 8] {
        let mut order = ART.map(|(name, _)| name);
        if self.reverse {
            order.reverse();
        }
        order
    }
    fn tree(&self, label: &'static str, items: Vec<OutlineItem>) -> OutlineItem {
        let open = self.expanded.contains(label);
        let leaf = items.is_empty();
        let glyph = if leaf {
            Icon::FileText
        } else if open {
            Icon::FolderOpen
        } else {
            Icon::Folder
        };
        let mut row = OutlineItem::new(label, label, glyph).selected(self.folder.as_str() == label);
        if !leaf {
            row = row.detail(items.len().to_string()).children(open, items);
        }
        row
    }
}
impl Gallery {
    pub(super) fn collection_demo(&self, width: f32, p: Palette, cx: &Context<Self>) -> Div {
        let f = Form::new(p);
        let s = &self.browser;
        let count = s.selection.keys().count();
        let large = Switch::new(
            "roomy",
            "Large tiles",
            s.large,
            cx.listener(|g, _, _, cx| {
                g.browser.large = !g.browser.large;
                cx.notify()
            }),
        );
        let reverse = ActionButton::new(
            "album-reverse",
            "Reverse",
            cx.listener(|g, _, _, cx| {
                g.browser.reverse = !g.browser.reverse;
                cx.notify()
            }),
        )
        .style(ButtonStyle::Tinted)
        .icon(Icon::ArrowUpDown);
        let cells = (0..ART.len()).map(|pos| {
            let i = if s.reverse { ART.len() - pos - 1 } else { pos };
            let name = ART[i].0;
            CollectionItem::new(name, name, landscape(i)).selected(s.selection.contains(name))
        });
        let grid = CollectionView::new(
            "artworks",
            "Landscapes",
            cells,
            cx.listener(move |g, e, _, cx| {
                let order = g.browser.order();
                g.browser.selection.apply(e, &order);
                cx.notify();
            }),
        )
        .adaptive(width, if s.large { 244. } else { 172. });
        f.stack()
            .child(
                row()
                    .gap(px(16.))
                    .child(bold(format!("{count} selected"), 15., p.ink))
                    .child(gap())
                    .child(large)
                    .child(probe("art-reverse", reverse)),
            )
            .child(grid)
    }
    pub(super) fn columns_demo(&self, p: Palette, cx: &Context<Self>) -> Div {
        let b = &self.browser;
        let f = Form::new(p);
        let switch = Tabs::labels(
            "folder-style",
            p,
            [
                ("Columns", !b.as_outline, false),
                ("Outline", b.as_outline, true),
            ],
            false,
            cx.listener(|g, &on, _, cx| {
                g.browser.as_outline = on;
                if on {
                    let keys = OutlineItem::selected_ancestors(&g.browser.entries());
                    g.browser.expanded.extend(keys);
                }
                cx.notify()
            }),
        );
        let title = row()
            .child(bold("Notebooks", 16., p.ink))
            .child(gap())
            .child(switch);
        if b.as_outline {
            return f.stack().child(title).child(self.outline_demo(p, cx));
        }
        let detail = col()
            .size_full()
            .gap(px(12.))
            .items_center()
            .justify_center()
            .child(
                div()
                    .w_full()
                    .max_w(px(230.))
                    .child(landscape(b.folder.len() % ART.len())),
            )
            .child(bold(b.folder.clone(), 15., p.ink).truncate())
            .child(f.hint("Illustrated note"));
        let browser = glass::ColumnView::new(
            "columns",
            "Notebooks",
            b.entries(),
            cx.listener(|g, key: &SharedString, _, cx| {
                g.browser.folder = key.clone();
                cx.notify()
            }),
        )
        .column_width(182.)
        .preview(detail);
        f.stack()
            .child(title)
            .child(div().w_full().h(px(308.)).child(browser))
            .child(f.hint(format!("Selected  ·  {}", b.folder)))
    }
    pub(super) fn outline_demo(&self, p: Palette, cx: &Context<Self>) -> Div {
        let f = Form::new(p);
        let b = &self.browser;
        let entries = b.entries();
        let tree = OutlineView::new(
            "directory",
            "Notebook folders",
            entries,
            cx.listener(|g, e, _, cx| {
                match e {
                    OutlineEvent::Expand(key, true) => {
                        g.browser.expanded.insert(key.clone());
                    }
                    OutlineEvent::Expand(key, false) => {
                        g.browser.expanded.remove(key);
                    }
                    OutlineEvent::Select(key) => g.browser.folder = key.clone(),
                }
                cx.notify();
            }),
        );
        f.card()
            .child(tree)
            .child(glass::components::hairline(p))
            .child(
                row()
                    .gap(px(9.))
                    .child(icon(Icon::Check, 15., p.blue))
                    .child(f.hint(format!("Selected  ·  {}", b.folder))),
            )
    }
}
