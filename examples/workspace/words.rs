//! Keep every interface label in one place, including empty and error states.
//! Replacing the data module must not overwrite the application's language.
pub const CHINESE: bool = false;

pub const fn label(en: &'static str, zh: &'static str) -> &'static str {
    if CHINESE { zh } else { en }
}

pub const SEARCH: &str = label("Search notes", "输入关键词搜索");
pub const SAVED_NOTE: &str = label("Saved for this session", "已收藏，本次会话有效");
pub const REMOVED: &str = label("Removed from saved notes", "已取消收藏");
pub const ALL: &str = label("All notes", "全部");
pub const SAVED: &str = label("Saved", "已收藏");
pub const SAVE: &str = label("Save", "收藏");
pub const APPEARANCE: &str = label("Switch light and dark", "切换明暗主题");
pub const LIST: &str = label("Notes", "内容列表");
pub const EMPTY: &str = label("No saved notes", "还没有收藏");
pub const NO_MATCH: &str = label("No matches", "没有匹配的结果");
pub const HINT_ALL: &str = label("Try all notes.", "可以返回全部内容继续浏览。");
pub const HINT_QUERY: &str = label("Try a shorter search.", "试试更短的关键词。");
pub const RESET: &str = label("Show all notes", "显示全部");
pub const BACK: &str = label("Back to list", "返回列表");
pub const SMALLER: &str = label("Smaller text", "缩小文字");
pub const LARGER: &str = label("Larger text", "放大文字");
pub const LOADING: &str = label("Loading notes…", "正在读取…");
pub const NO_DATA: &str = label("No notes are available yet.", "这里还没有可阅读的内容。");
pub const UNAVAILABLE: &str = label("Notes unavailable", "暂时无法读取内容");
pub const RETRY: &str = label("Try again", "重试");
pub const PROMPT: &str = label("Choose a note from the list", "从列表选择一项查看详情");
pub const INVALID: &str = label(
    "Each note needs a title and a unique key.",
    "每项都要有标题和唯一的标识。",
);
#[cfg(feature = "capture")]
pub const UNREADABLE: &str = label(
    "The local collection could not be read.",
    "无法读取本地内容。",
);

pub fn count(n: usize, saved: usize) -> String {
    let visible = if CHINESE {
        format!("{n} 项")
    } else {
        format!("{n} {}", if n == 1 { "note" } else { "notes" })
    };
    if saved == 0 {
        visible
    } else if CHINESE {
        format!("{visible}  ·  已收藏 {saved} 项")
    } else {
        format!("{visible}  ·  {saved} saved")
    }
}
