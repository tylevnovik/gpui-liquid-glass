//! Controlled inputs and navigation. Values belong to the host. Persistent
//! per-element state is limited to gestures, focus, and animation.
use crate::{
    ControlStyle, Glass, Palette, Tabs,
    components::{bold, col, focus_ring, icon, row, tap, text, tint},
    motion::{self, Slide},
};
use gpui_kit as gpui;
use gpui_kit::base::A11yDisabledExt;
use gpui_kit::{assets::IconName as Symbol, prelude::*, *};
use std::{
    rc::Rc,
    time::{Duration, Instant},
};

mod buttons;
mod calendar;
mod choice;
mod collection;
mod color;
mod context;
mod date;
mod documents;
mod editing;
mod effects;
mod fields;
mod fonts;
mod formatting;
mod image;
mod image_well;
mod indicators;
mod inspector;
mod keyboard;
mod labels;
mod list;
mod navigation;
mod page;
mod paste;
mod path_field;
mod popover;
mod presentation;
mod refresh;
mod scroll;
mod stack;
mod stepper;
mod viewer;
mod web;
mod wheel;

pub use buttons::{ActionButton, ButtonStyle};
pub use calendar::{CalendarEvent, CalendarLabels, CalendarView};
pub use choice::{CheckState, Checkbox, RadioGroup};
pub use collection::{
    CollectionEvent, CollectionItem, CollectionView, ColumnView, OutlineEvent, OutlineItem,
    OutlineView, Selection,
};
pub use color::{ColorPicker, ColorWell};
pub use context::{ContextMenu, EditMenu, MenuBar, MenuCommand};
pub use date::DatePicker;
pub use documents::{DocumentPicker, ImagePicker};
pub use editing::{EditableList, EditableRow, ListEdit, SwipeAction};
pub use effects::{GlassGroup, VisualEffectView};
pub use fields::{
    DigitEntry, SearchAction, SearchBar, SearchToken, credential_fields, field_message, text_field,
    text_view,
};
pub use fonts::{FontFamilies, FontPicker};
pub use formatting::{FormattedText, FormattingBar, TextFormat};
pub use image::ImageView;
pub use image_well::{ImageWell, ImageWellEvent};
pub use indicators::{ActivityIndicator, Gauge, ProgressView, Rating};
pub use inspector::Inspector;
pub use keyboard::{KeyboardLayout, VirtualKeyboard};
pub use labels::{Emphasis, GroupBox, Label, LabelStyle, Lockup};
pub use list::{Disclosure, ListRow, ListSection};
pub use navigation::{
    BarAction, CompactPath, NavigationBar, ScrollingTabBar, TabBar, TabItem, Toolbar, path_control,
};
pub use page::{PageChange, PageControl};
pub use paste::{PasteControl, PasteStyle};
pub use path_field::{PathField, PathFieldEvent};
pub use popover::Popover;
pub(crate) use presentation::window_layer;
pub use presentation::{ActionSheet, ActivityView, Detent, Sheet, SheetAction};
pub use refresh::RefreshControl;
pub use scroll::{EdgeStyle, ScrollEdgeEffect, ScrollView};
pub use stack::{StackAlignment, StackDistribution, StackView};
pub use stepper::Stepper;
pub use time::{Date, Month, Time, Weekday};
pub use viewer::LargeContentViewer;
pub use web::{WebStatus, WebView};
pub use wheel::{TimePicker, WheelPicker};

type Handler<T> = Rc<dyn Fn(&T, &mut Window, &mut App)>;

fn fraction(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0., 1.)
    } else {
        0.
    }
}

fn targets(_id: &'static str, group: Div) -> Div {
    #[cfg(feature = "capture")]
    let group =
        group.on_children_prepainted(move |bounds, _, cx| crate::capture::record(_id, &bounds, cx));
    group
}
