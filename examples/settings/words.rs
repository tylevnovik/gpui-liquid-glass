//! Keep labels for controls, the preview and the consequential action together.
pub const CHINESE: bool = false;

pub const fn label(en: &'static str, zh: &'static str) -> &'static str {
    if CHINESE { zh } else { en }
}

pub const TITLE: &str = label("Reading style", "阅读样式");
pub const APPEARANCE: &str = label("Switch light and dark", "切换明暗主题");
pub const PREVIEW: &str = label("Field Notes", "随手记");
pub const PLACE: &str = label("North inlet", "北湾");
pub const EXCERPT: &str = label(
    "A small wake crossed the water from left to right.",
    "一艘小船驶过，细长的水痕从左向右划开水面。",
);
pub const SIZE: &str = label("Text size", "文字大小");
pub const LOCATION: &str = label("Show location", "显示地点");
pub const DISCARD: &str = label("Discard", "放弃修改");
pub const APPLY: &str = label("Apply", "应用");
pub const UNSAVED: &str = label("Unsaved", "未应用");
pub const APPLIED: &str = label("Applied", "已应用");
pub const LIFETIME: &str = label(
    "Changes apply to this session only.",
    "更改仅在本次使用期间生效。",
);
pub const QUESTION: &str = label("Discard changes?", "放弃这次修改？");
pub const DETAIL: &str = label(
    "The preview will return to your last applied style.",
    "预览会恢复到上次应用的样式。",
);
pub const KEEP: &str = label("Keep editing", "继续编辑");
