//! A bounded node-link view with a separate hover readout and keyboard focus.
//! Layout is only for display. Feed it a small subset of a larger dataset.
use crate::components::*;
use gpui_kit::{component::tooltip::Tooltip, prelude::*, *};
use std::{
    cell::{Cell, RefCell},
    f32::consts::TAU,
    rc::Rc,
};

/// Upper bound for the interactive, quadratic layout.
pub const MAX_NODES: usize = 80;

/// Optional programmatic focus for the page that contains a graph. Normal
/// controls have index zero. With focus on this anchor, Tab enters the first
/// node directly, even if the page has a long toolbar. The anchor itself is
/// skipped in regular Tab traversal. Track it on the containing element and
/// pass the same handle to [`GraphView::key`] as the Escape destination.
pub fn page_focus(cx: &App) -> FocusHandle {
    cx.focus_handle().tab_index(1).tab_stop(false)
}

pub enum GraphEvent<A> {
    Focus,
    Activate(A),
}

pub struct GraphScene {
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
    pub width: f32,
    pub directed: bool,
}

fn normalize(edges: &mut Vec<Edge>, n: usize) {
    edges.retain_mut(|e| {
        if e.0 >= n || e.1 >= n || e.0 == e.1 || !e.2.is_finite() {
            return false;
        }
        e.2 = e.2.clamp(0., 1.);
        true
    });
}

#[derive(Clone, Debug)]
pub struct Node {
    pub id: String,
    pub caption: String,
    pub tip: String,
    pub color: u32,
    pub active: bool,
    pub seed: bool,
}
/// Source and target indices, relative strength (0 to 1) and hover text.
#[derive(Clone, Debug)]
pub struct Edge(pub usize, pub usize, pub f32, pub String);
pub fn color(p: Palette, i: usize) -> u32 {
    [
        p.blue,
        p.plus,
        p.card[1],
        p.amber,
        p.card[0],
        p.minus,
        if p.dark { 0xc2aeff } else { 0x7054ba },
        if p.dark { 0xffb78f } else { 0x97572f },
    ][i % 8]
}
fn arrange(n: usize, edges: &[Edge], w: f32, h: f32) -> Vec<(f32, f32)> {
    if n < 2 {
        return vec![(w / 2., h / 2.); n];
    }
    let mut points = (0..n)
        .map(|i| {
            let ang = i as f32 * TAU * 0.381_966;
            let radial = 0.42 * ((i + 1) as f32 / n as f32).sqrt();
            (
                w * (0.5 + radial * ang.cos()),
                h * (0.5 + radial * ang.sin()),
            )
        })
        .collect::<Vec<_>>();
    let k = ((w * h / n as f32).sqrt() * 0.83).clamp(46., 150.);
    let mut forces = vec![(0f32, 0f32); n];
    for tick in 0..48 {
        for (step, (x, y)) in forces.iter_mut().zip(&points) {
            *step = ((w * 0.5 - x) * 0.27, (h * 0.5 - y) * 0.3);
        }
        for (i, (x, y)) in points.iter().enumerate() {
            for (j, (a, b)) in points.iter().enumerate().take(i) {
                let (dx, dy) = (x - a, y - b);
                let strength = k * k / (dx * dx + dy * dy).max(1.);
                forces[i].0 += dx * strength;
                forces[i].1 += dy * strength;
                forces[j].0 -= dx * strength;
                forces[j].1 -= dy * strength;
            }
        }
        for &Edge(i, j, weight, _) in edges {
            let (dx, dy) = (points[i].0 - points[j].0, points[i].1 - points[j].1);
            let f = dx.hypot(dy) * (0.3 + 0.5 * weight) / k;
            forces[i].0 -= dx * f;
            forces[i].1 -= dy * f;
            forces[j].0 += dx * f;
            forces[j].1 += dy * f;
        }
        let max = 11. * (1. - tick as f32 / 48.);
        for ((x, y), &(dx, dy)) in points.iter_mut().zip(&forces) {
            let step = (max / dx.hypot(dy).max(0.01)).min(0.23);
            *x = (*x + dx * step).clamp(52., w - 52.);
            *y = (*y + dy * step).clamp(21., h - 33.);
        }
    }
    // Resolve boundary collisions separately so disconnected nodes remain selectable.
    let space = if n > 45 { 25. } else { 38. };
    for _ in 0..20 {
        let mut collided = false;
        for i in 0..n {
            for j in 0..i {
                let (dx, dy) = (points[i].0 - points[j].0, points[i].1 - points[j].1);
                if dx.abs() >= space || dy.abs() >= space {
                    continue;
                }
                let dist = dx.hypot(dy);
                if dist >= space {
                    continue;
                }
                collided = true;
                let scale = (space - dist) * 0.51 / dist.max(0.05);
                let offset = if dist < 0.05 {
                    (9., 7.)
                } else {
                    (dx * scale, dy * scale)
                };
                for (k, sgn) in [(i, 1.), (j, -1.)] {
                    points[k].0 = (points[k].0 + sgn * offset.0).clamp(48., w - 48.);
                    points[k].1 = (points[k].1 + sgn * offset.1).clamp(20., h - 30.);
                }
            }
        }
        if !collided {
            break;
        }
    }
    points
}

/// One layout per view. These are exactly the inputs used by arrange, including
/// edge order (floating-point sums). Labels, actions and hit tests stay live.
#[derive(Default)]
struct Layout {
    size: XY,
    links: Vec<(usize, usize, f32)>,
    points: Rc<[XY]>,
}
impl Layout {
    fn get(&mut self, n: usize, edges: &[Edge], size: XY) -> Rc<[XY]> {
        let links = edges.iter().map(|e| (e.0, e.1, e.2));
        if self.size == size
            && self.points.len() == n
            && self.links.len() == edges.len()
            && self.links.iter().copied().eq(links.clone())
        {
            return self.points.clone();
        }
        let points: Rc<[XY]> = arrange(n, edges, size.0, size.1).into();
        // A caller can supply arbitrarily many parallel edges. Draw them all
        // but never retain an unbounded second copy of the topology.
        if edges.len() <= MAX_NODES * MAX_NODES {
            self.size = size;
            self.links.clear();
            self.links.extend(links);
            self.points = points.clone();
        }
        points
    }
}
struct Readout {
    help: String,
    value: String,
}
impl Render for Readout {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::get(cx);
        let s = if self.value.is_empty() {
            self.help.clone()
        } else {
            self.value.clone()
        };
        text(s.clone(), 12.5, p.ink)
            .w_full()
            .h(px(28.))
            .flex_shrink_0()
            .px(px(9.))
            .line_height(px(28.))
            .bg(rgb(p.selected))
            .rounded(p.radius(5., 12.))
            .truncate()
            .id("relation-readout")
            .tooltip(move |w, cx| Tooltip::new(s.clone()).build(w, cx))
    }
}
type XY = (f32, f32);
struct Segment {
    a: XY,
    b: XY,
    tip: String,
}
impl Segment {
    fn distance(&self, x: f32, y: f32) -> f32 {
        let (ax, ay) = self.a;
        let (dx, dy) = (self.b.0 - ax, self.b.1 - ay);
        let t = ((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy).max(0.01);
        if !(0.0..=1.0).contains(&t) {
            return f32::INFINITY;
        }
        (ax + t * dx - x).hypot(ay + t * dy - y)
    }
}
struct Map<A> {
    points: Vec<(XY, String, A)>,
    edges: Vec<Segment>,
}
impl<A> Map<A> {
    fn at(&self, x: f32, y: f32) -> &str {
        for &((a, b), ref line, _) in &self.points {
            if (x - a).hypot(y - b) < 12. {
                return line;
            }
        }
        let mut nearest = 5.;
        let mut message = "";
        for segment in &self.edges {
            let d = segment.distance(x, y);
            if d < nearest {
                nearest = d;
                message = &segment.tip;
            }
        }
        message
    }
}

/// Focus order follows input order even when painting the active node last.
/// Store one view per interactive graph. A is the action delivered on selection.
pub struct GraphView<A = String> {
    handles: Vec<FocusHandle>,
    layout: RefCell<Layout>,
    map: Rc<RefCell<Map<A>>>,
    bounds: Rc<Cell<Bounds<Pixels>>>,
    readout: Entity<Readout>,
    visible: Cell<bool>,
}

fn show(readout: &Entity<Readout>, s: &str, cx: &mut App) {
    if readout.read(cx).value != s {
        readout.update(cx, |v, cx| {
            v.value = s.to_owned();
            cx.notify()
        });
    }
}

impl<A: Clone + 'static> GraphView<A> {
    pub fn new(cx: &mut App) -> Self {
        Self::with_help(
            cx,
            "Hover for details. Tab to enter, arrows to move, Enter to select, Esc to leave.",
        )
    }
    pub fn with_help(cx: &mut App, help: impl Into<String>) -> Self {
        Self {
            layout: Default::default(),
            handles: (0..MAX_NODES as isize)
                // A graph is one stop. Arrow navigation can focus every node.
                .map(|i| cx.focus_handle().tab_index(i + 2).tab_stop(i == 0))
                .collect(),
            map: Rc::new(RefCell::new(Map {
                points: Vec::new(),
                edges: Vec::new(),
            })),
            bounds: Default::default(),
            visible: Cell::new(false),
            readout: cx.new(|_| Readout {
                help: help.into(),
                value: String::new(),
            }),
        }
    }
    /// Index of the node holding keyboard focus, regardless of paint order.
    pub fn focused(&self, w: &Window) -> Option<usize> {
        self.handles.iter().position(|h| h.is_focused(w))
    }
    pub fn hide(&self) {
        self.visible.set(false);
    }
    fn handle(&self, i: usize) -> &FocusHandle {
        &self.handles[i]
    }
    fn bind(&self, nodes: &[Node], edges: &mut [Edge], coords: &[XY], select: fn(String) -> A) {
        let mut map = self.map.borrow_mut();
        map.points = nodes
            .iter()
            .zip(coords)
            .map(|(n, &xy)| (xy, n.tip.replace('\n', " · "), select(n.id.clone())))
            .collect();
        map.edges = edges
            .iter_mut()
            .map(|e| Segment {
                a: coords[e.0],
                b: coords[e.1],
                tip: std::mem::take(&mut e.3),
            })
            .collect();
        self.visible.set(true);
    }
    fn decorate(&self, body: Div) -> Div {
        let info = self.readout.clone();
        let hover = info.clone();
        let b = self.bounds.clone();
        let map = self.map.clone();
        let canvas = body
            .id(("network-diagram", self.readout.entity_id()))
            .on_mouse_move(move |e, _, cx| {
                let point = e.position - b.get().origin;
                show(&info, map.borrow().at(point.x.into(), point.y.into()), cx);
            })
            .on_hover(move |over, _, cx| {
                if !*over {
                    show(&hover, "", cx);
                }
            });
        col()
            .w_full()
            .flex_shrink_0()
            .gap(px(5.))
            .child(self.readout.clone())
            .child(canvas)
    }
    #[cfg(feature = "capture")]
    pub fn sample(&self, cx: &App) -> (Vec<Point<Pixels>>, Vec<Point<Pixels>>, String) {
        let origin = self.bounds.get().origin;
        let map = self.map.borrow();
        (
            map.points
                .iter()
                .map(|&((x, y), _, _)| origin + point(px(x), px(y)))
                .collect(),
            map.edges
                .iter()
                .map(|s| origin + point(px((s.a.0 + s.b.0) / 2.), px((s.a.1 + s.b.1) / 2.)))
                .collect(),
            self.readout.read(cx).value.clone(),
        )
    }
}

impl<A: Clone + 'static> GraphView<A> {
    /// Forward keys from the parent after giving modal and text controls priority.
    pub fn key(
        &self,
        k: &Keystroke,
        w: &mut Window,
        cx: &mut App,
        return_focus: &FocusHandle,
        scroll: Option<&ScrollHandle>,
    ) -> Option<GraphEvent<A>> {
        let pic = self;
        if !pic.visible.get() || k.modifiers.control || k.modifiers.alt || k.modifiers.platform {
            return None;
        }
        let mut event = GraphEvent::Focus;
        let n = pic.map.borrow().points.len();
        if n == 0 {
            return None;
        }
        let current = pic.handles[..n].iter().position(|h| h.is_focused(w));
        let next = match (k.key.as_str(), current) {
            ("tab", None) if return_focus.is_focused(w) && !k.modifiers.shift => Some(0),
            ("escape", Some(_)) => None,
            ("left" | "up", Some(i)) => Some((i + n - 1) % n),
            ("right" | "down", Some(i)) => Some((i + 1) % n),
            ("home", Some(_)) => Some(0),
            ("end", Some(_)) => Some(n - 1),
            ("enter" | "space", Some(i)) => {
                let command = pic.map.borrow().points[i].2.clone();
                event = GraphEvent::Activate(command);
                Some(i)
            }
            _ => return None,
        };
        if let Some(i) = next {
            w.focus(&pic.handles[i], cx);
            let map = pic.map.borrow();
            let ((_, y), tip, _) = &map.points[i];
            show(&pic.readout, tip, cx);
            let y = f32::from(pic.bounds.get().origin.y) + *y;
            let max = f32::from(w.viewport_size().height) - 25.;
            let delta = if y < 120. {
                120. - y
            } else if y > max {
                max - y
            } else {
                0.
            };
            if let Some(scroll) = scroll.filter(|_| delta != 0.) {
                scroll.set_offset(scroll.offset() + point(px(0.), px(delta)));
            }
        } else {
            w.focus(return_focus, cx);
            show(&pic.readout, "", cx);
        }
        Some(event)
    }
}

impl<A: Clone + 'static> GraphView<A> {
    /// The caller owns selection. Edges outside this visible subset are skipped.
    /// Pass the available inner width of the diagram in logical pixels.
    pub fn build(
        &self,
        p: Palette,
        scene: GraphScene,
        select: fn(String) -> A,
        change: impl Fn(&A, &mut Window, &mut App) + 'static,
    ) -> Div {
        let control = self;
        let GraphScene {
            nodes,
            mut edges,
            width,
            directed,
        } = scene;
        if nodes.len() > MAX_NODES {
            self.hide();
            return text(
                format!("{} / {MAX_NODES} nodes · narrow the selection", nodes.len()),
                13.,
                p.muted,
            );
        }
        normalize(&mut edges, nodes.len());
        let change = Rc::new(change);
        let w = if width.is_finite() {
            width.max(120.)
        } else {
            300.
        };
        let h = if nodes.len() > 30 {
            440.
        } else if nodes.len() > 10 {
            348.
        } else {
            266.
        };
        let coords = self.layout.borrow_mut().get(nodes.len(), &edges, (w, h));
        let mut near = vec![false; nodes.len()];
        for &Edge(a, b, _, _) in &edges {
            if nodes[a].active {
                near[b] = true
            }
            if nodes[b].active {
                near[a] = true
            }
        }
        let radius: Vec<f32> = nodes
            .iter()
            .map(|r| {
                if r.active {
                    13.
                } else if r.seed {
                    10.
                } else {
                    8.
                }
            })
            .collect();
        control.bind(&nodes, &mut edges, &coords, select);
        let region = control.bounds.clone();
        let pixels = coords.clone();
        let sizes = radius.clone();
        let focus = nodes.iter().position(|v| v.active);
        let layer = canvas(
            move |_, _, _| {},
            move |bounds, _, window, _| {
                region.set(bounds);
                let origin = bounds.origin;
                for highlight in [false, true] {
                    for &Edge(a, b, weight, _) in &edges {
                        if (focus == Some(a) || focus == Some(b)) != highlight {
                            continue;
                        }
                        let (x, y) = pixels[a];
                        let (tx, ty) = pixels[b];
                        let (dx, dy) = (tx - x, ty - y);
                        let dist = dx.hypot(dy);
                        if dist < sizes[a] + sizes[b] + 1. {
                            continue;
                        }
                        let (dx, dy) = (dx / dist, dy / dist);
                        let end = (tx - dx * (sizes[b] + 1.), ty - dy * (sizes[b] + 1.));
                        let pt = |x, y| point(origin.x + px(x), origin.y + px(y));
                        let c = if highlight {
                            tint(p.blue, 200)
                        } else {
                            tint(p.muted, if edges.len() > 180 { 29 } else { 68 })
                        };
                        let width = if highlight { 1.5 } else { 0.7 }
                            + if directed { 0. } else { weight.sqrt() * 2.3 };
                        let mut path = PathBuilder::stroke(px(width));
                        path.move_to(pt(x + dx * sizes[a], y + dy * sizes[a]));
                        path.line_to(pt(end.0, end.1));
                        if directed {
                            path.move_to(pt(end.0 - 6. * dx - 3. * dy, end.1 - 6. * dy + 3. * dx));
                            path.line_to(pt(end.0, end.1));
                            path.line_to(pt(end.0 - 6. * dx + 3. * dy, end.1 - 6. * dy - 3. * dx));
                        }
                        if let Ok(shape) = path.build() {
                            window.paint_path(shape, c);
                        }
                    }
                }
            },
        )
        .absolute()
        .size_full();
        let mut body = div()
            .relative()
            .w_full()
            .h(px(h))
            .flex_shrink_0()
            .bg(rgb(p.soft))
            .rounded(p.radius(8., 14.))
            .overflow_hidden()
            .child(layer);
        let mut shown: Vec<(f32, f32)> = vec![];
        let mut order: Vec<_> = (0..nodes.len()).collect();
        order.sort_by_key(|&i| (!nodes[i].active, !nodes[i].seed, !near[i]));
        for &i in &order {
            let n = &nodes[i];
            if n.caption.is_empty() {
                continue;
            }
            let (x, y) = coords[i];
            let label_y = y + radius[i] + 1.;
            let width = if n.caption.len() < 4 { 24. } else { 88. };
            if shown
                .iter()
                .any(|(a, b)| (x - *a).abs() < width && (label_y - *b).abs() < 17.)
                || (!n.active
                    && coords.iter().enumerate().any(|(j, (a, b))| {
                        j != i
                            && (x - *a).abs() < width * 0.5 + 7.
                            && (label_y + 7. - *b).abs() < 17.
                    }))
            {
                continue;
            }
            shown.push((x, label_y));
            body = body.child(
                text(
                    n.caption.clone(),
                    11.5,
                    if n.active { p.blue } else { p.ink },
                )
                .absolute()
                .left(px(x - width / 2.))
                .top(px(label_y))
                .w(px(width))
                .bg(tint(p.soft, 210))
                .line_height(px(15.))
                .rounded(px(4.))
                .text_center()
                .truncate(),
            );
        }
        for i in order.into_iter().rev() {
            let n = &nodes[i];
            let tip = n.tip.clone();
            let (x, y) = coords[i];
            let r = radius[i];
            let color = if n.active || near[i] || focus.is_none() {
                rgb(n.color)
            } else {
                tint(n.color, 153)
            };
            body = body.child(
                div()
                    .id((
                        ElementId::from(("graph-node", self.readout.entity_id())),
                        i.to_string(),
                    ))
                    .track_focus(control.handle(i))
                    .role(Role::Button)
                    .aria_label(tip.clone())
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .on_click({
                        let change = change.clone();
                        let value = select(n.id.clone());
                        let handle = control.handle(i).clone();
                        move |_, w, cx| {
                            cx.stop_propagation();
                            w.focus(&handle, cx);
                            change(&value, w, cx);
                        }
                    })
                    .absolute()
                    .left(px(x - r))
                    .top(px(y - r))
                    .size(px(2. * r))
                    .rounded_full()
                    .border_2()
                    .border_color(rgb(if n.active { p.ink } else { p.sheet }))
                    .bg(color)
                    .justify_center()
                    .child(crate::components::Feedback::outline(px(r), p.ink))
                    .focus(move |d| d.border_color(rgb(p.amber)).border_3().bg(rgb(p.blue)))
                    .when(n.active, |d| d.child(dot(p.sheet)))
                    .tooltip(move |w, cx| Tooltip::new(tip.clone()).build(w, cx)),
            );
        }
        control.decorate(body)
    }
}
#[cfg(test)]
mod hover_tests {
    use super::*;
    #[::core::prelude::v1::test]
    fn hover_uses_segment_not_bounding_box() {
        let e = Segment {
            a: (0., 0.),
            b: (60., 80.),
            tip: "a".into(),
        };
        assert!(e.distance(30., 40.) < 0.001);
        assert!(e.distance(60., 0.) > 5.);
        assert!(e.distance(61., 81.).is_infinite());
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[::core::prelude::v1::test]
    fn layout_reuses_only_identical_geometry_and_never_rounds_a_width() {
        let mut layout = Layout::default();
        let mut edges = vec![Edge(0, 1, 0.6, "a".into()), Edge(1, 2, 0.3, "b".into())];
        let size = (560., 266.);
        let original = layout.get(3, &edges, size);
        edges[0].3 = "relabelled".into();
        assert!(Rc::ptr_eq(&original, &layout.get(3, &edges, size)));
        let mut previous = original;
        let mut changed = |n, edges: &[Edge], wh: XY| {
            let points = layout.get(n, edges, wh);
            assert!(!Rc::ptr_eq(&previous, &points));
            assert_eq!(&*points, arrange(n, edges, wh.0, wh.1));
            previous = points;
        };
        edges[0].2 = 0.65;
        changed(3, &edges, size);
        edges[0].1 = 2;
        changed(3, &edges, size);
        edges.reverse();
        changed(3, &edges, size);
        changed(3, &edges, (560.25, 266.));
        changed(3, &edges, (560.25, 267.));
        changed(4, &edges, (560.25, 267.));
        changed(0, &[], size);
    }
    #[::core::prelude::v1::test]
    fn parallel_edges_are_rendered_without_retaining_an_unbounded_cache() {
        let mut layout = Layout::default();
        let edges = vec![Edge(0, 1, 0.6, String::new()); MAX_NODES * MAX_NODES + 1];
        let points = layout.get(2, &edges, (600., 266.));
        assert_eq!(points.len(), 2);
        assert!(layout.links.is_empty());
    }
    #[::core::prelude::v1::test]
    fn bad_edges_cannot_index_missing_nodes_or_poison_the_layout() {
        let mut edges = vec![
            Edge(0, 0, 0., "".into()),
            Edge(0, 1, -1., "".into()),
            Edge(0, 2, f32::NAN, "".into()),
            Edge(1, 3, 1., "".into()),
        ];
        normalize(&mut edges, 3);
        assert_eq!(edges.len(), 1);
        assert_eq!(edges[0].2, 0.);
        assert!(
            arrange(3, &edges, 120., 266.)
                .iter()
                .all(|(x, y)| x.is_finite() && y.is_finite())
        );
    }
    #[::core::prelude::v1::test]
    fn layout_is_stable_and_bounded() {
        let links = (1..80)
            .map(|i| Edge(0, i, 1., String::new()))
            .collect::<Vec<_>>();
        let points = arrange(80, &links, 690., 440.);
        assert_eq!(points, arrange(80, &links, 690., 440.));
        assert!(
            points
                .iter()
                .all(|(x, y)| (48.0..=642.).contains(x) && (20.0..=410.).contains(y))
        );
    }
}
