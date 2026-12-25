//! Controlled inputs and navigation. Values belong to the host. Persistent
//! per-element state is limited to gestures, focus, and animation.
use crate::{
    Glass, Palette, Tabs,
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
mod scroll;
pub use scroll::{EdgeStyle, ScrollEdgeEffect, ScrollView};
mod paste;
pub use paste::{PasteControl, PasteStyle};
mod documents;
pub use documents::{DocumentPicker, ImagePicker};
mod formatting;
pub use formatting::{FormattedText, FormattingBar, TextFormat};
mod stack;
pub use stack::{StackAlignment, StackDistribution, StackView};
mod fonts;
pub use fonts::{FontFamilies, FontPicker};
mod viewer;
pub use viewer::LargeContentViewer;
mod effects;
pub use effects::{GlassGroup, VisualEffectView};
mod context;
pub use context::{ContextMenu, EditMenu, MenuCommand};
mod presentation;
pub(crate) use presentation::window_layer;
pub use presentation::{ActionSheet, ActivityView, Detent, Sheet, SheetAction};
mod collection;
pub use collection::{
    CollectionEvent, CollectionItem, CollectionView, ColumnView, OutlineEvent, OutlineItem,
    OutlineView, Selection,
};
mod refresh;
pub use refresh::RefreshControl;
mod editing;
pub use editing::{EditableList, EditableRow, ListEdit, SwipeAction};
mod list;
pub use list::{Disclosure, ListRow, ListSection};
mod choice;
pub use choice::{CheckState, Checkbox, RadioGroup};
mod calendar;
mod color;
pub use calendar::{CalendarEvent, CalendarLabels, CalendarView};
pub use color::{ColorPicker, ColorWell};
mod fields;
mod image;
mod image_well;
pub use fields::{
    DigitEntry, SearchAction, SearchBar, SearchToken, credential_fields, field_message, text_field,
    text_view,
};
pub use image_well::{ImageWell, ImageWellEvent};
mod indicators;
pub use image::ImageView;
mod navigation;
mod page;
mod popover;
pub use popover::Popover;
mod date;
pub use date::DatePicker;
pub use navigation::{
    BarAction, NavigationBar, ScrollingTabBar, TabBar, TabItem, Toolbar, path_control,
};
pub use page::{PageChange, PageControl};
mod stepper;
mod wheel;
pub use buttons::{ActionButton, ButtonStyle};
pub use indicators::{ActivityIndicator, Gauge, ProgressView, Rating};
pub use stepper::Stepper;
pub use time::{Date, Month, Time, Weekday};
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
