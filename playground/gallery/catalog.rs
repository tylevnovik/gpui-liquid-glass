use super::*;

// Keep navigation order, search aliases, accessibility names and the tour together.
macro_rules! catalog {
    ($($id:ident, $name:literal, $glyph:ident, $group:literal, $tags:literal, $help:literal;)*) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub(crate) enum Demo { $($id,)* }
        impl Demo {
            pub(crate) const ALL: &'static [Self] = &[$(Self::$id,)*];
            pub(crate) fn name(self) -> &'static str { match self { $(Self::$id => $name,)* } }
            fn glyph(self) -> Icon { match self { $(Self::$id => Icon::$glyph,)* } }
            fn section(self) -> &'static str { match self { $(Self::$id => $group,)* } }
            fn tags(self) -> &'static str { match self { $(Self::$id => $tags,)* } }
            fn help(self) -> &'static str { match self { $(Self::$id => $help,)* } }
        }
    };
}

catalog! {
    Charts, "Charts", ChartNoAxesCombined, "Data & insights", "bars lines heatmap matrix plot series 图表 折线图 柱状图 热力图 矩阵", "Compare weekday traffic. Hover to inspect a value, then click to keep it in view.";
    Graph, "Graph view", Network, "Data & insights", "nodes edges links network canvas graphscene 关系图 网络图 引用图 节点 连线 知识图谱", "Follow a connection with the pointer, or use Tab and the arrow keys to explore.";
    Metrics, "Metric cards", LayoutDashboard, "Data & insights", "totals summary change 指标卡 统计卡 对比 概览 指标卡选中 指标卡圆角 漏色 metriccard::choice", "Choose a reporting period and select a figure to see how it changed.";
    Timeline, "Timeline", Route, "Data & insights", "milestones event history 时间轴 时间线 历史 里程碑", "Open a milestone for its notes. Reverse the order to start at the other end.";
    Table, "Data table", ClipboardList, "Data & insights", "table sort expand columns uitableview uitableviewcell column_groups 数据表 表格 排序 列组 展开行 表头 展开行分隔线 表格详情 datatable::detail datatable::header_row", "Sort by a column, expand a route and switch column groups without losing the route.";
    Pagination, "Pagination", BookOpen, "Data & insights", "page jump scrubber editor seek 分页 翻页 跳页 页码", "Select Jump to type a page or drag the rail. Escape keeps the current page.";
    Split, "Split view", PanelRight, "Workspace", "panes master detail uisplitviewcontroller virtual list uniform_list splitview::navigate 分栏 虚拟列表 窄屏 窄窗口 返回列表 响应式 键盘导航 长标题 滚动到底部 主从 详情 双栏 分栏详情 列表详情 双面板", "Scroll either pane independently. Use ↑ and ↓ to browse, Home and End to skip.";
    Autocomplete, "Autocomplete", TextSearch, "Workspace", "combo suggestions chips 补全 联想 候选 搜索建议", "Type a city, browse with ↑ and ↓, then press Enter. Click a chip to remove it.";
    Form, "Form", ListChecks, "Workspace", "input validation submit grouped boxes 表单 校验 验证 提交", "Create a local task. Try saving an empty name to check the validation state.";
    Menu, "Action menu", Layers, "Workspace", "pull-down commands uimenu uiaction pull down action_menu choice 操作菜单 下拉菜单 命令菜单", "Run a command more than once. The trigger keeps its title after every action.";
    Empty, "Empty state", Archive, "Workspace", "unavailable content placeholder uicontentunavailableview uicontentunavailableconfiguration empty_state empty results no matches 空状态 无匹配 零结果 清空筛选 无数据 无结果 空白页 重试", "Try a different reason for an empty collection, then use the suggested action.";
    Shell, "Window shell", Laptop, "Workspace", "sidebar breadcrumb title bar uiwindow uiscene titlebar 窗口 标题栏 侧栏 侧边栏 外壳", "Collapse the component sidebar, follow the breadcrumb or search the collection.";
    Buttons, "Buttons", MousePointer2, "Controls", "button styles plain tinted glass prominent symbol disabled destructive busy uicontrol uibutton buttonconfiguration uiaction actionbutton buttonstyle actionbutton::new 按钮 主按钮 禁用 忙碌 操作", "Try the same action on a document and over a backdrop. Switch on Busy to block repeated actions.";
    Stepper, "Stepper & rating", Star, "Controls", "increment decrement repeat stars feedback uistepper 步进器 评分 星级 加减 步进器分界线", "Hold either side to repeat. Shift changes ten at a time. Choose a star, or select it again to clear.";
    Progress, "Progress & gauges", Gauge, "Controls", "spinner progress indicator activity rings circular meter uiactivityindicatorview uiprogressview 进度条 加载 活动指示器 仪表盘 等待", "Scrub the progress, run the transfer or pause it. Compare known progress with an operation of unknown length.";
    Segments, "Segmented controls", BetweenHorizontalStart, "Controls", "segments tabs text icons locked disabled uisegmentedcontrol tabs::segments tabs::icon_labels tabs::labels 日期切换 切换日期 分段选择 分段控件 分段按钮 切换选项 分段留白 滑块留白 选中块 tabs::in_toolbar", "Slide between time periods. Press Esc before releasing to keep the current period. Try the icon segments, then lock both groups.";
    Switches, "Sliders & switches", ToggleRight, "Controls", "knob volume mute slider switch toggle uiswitch uislider 开关 滑块 滑杆 拖动 音量", "Drag to change the level. Press Esc during the drag to restore it. Mute keeps the previous level. No audio is played.";
    Tabs, "Tab bar", PanelBottom, "Navigation", "badges destinations tab tabs navigation icon labels uitabbar uitabbaritem uitabbarcontroller tabitem 标签栏 导航标签 页签 选项卡 徽标", "Drag the selected tab to another destination. Try the compact inline layout and clear the badge.";
    Bars, "Navigation & tools", PanelTop, "Navigation", "toolbar item groups path control navigation bar title breadcrumb uibaritem uibarbuttonitem uibarbuttonitemgroup uibarbuttonitemvisibilitypriority uitoolbar uinavigationbar uinavigationitem uinavigationcontroller baraction path_control compactpath collapsed ancestors 紧凑路径 工具栏 导航栏 面包屑 路径 返回", "Open a folder. Use Back or the path to return. Narrow the toolbar. Earlier destinations move under the ellipsis and Share stays visible.";
    Pages, "Page control", GalleryHorizontal, "Navigation", "carousel dots paging pages scrubbing uipagecontrol uipageviewcontroller pagechange 轮播 分页指示器 圆点", "Drag across the dots to preview a collection. Move outside and release to abandon the preview.";
    Image, "Image view", Image, "Navigation", "image zoom fit cover pan preview pinch photo well uiimageview uipinchgesturerecognizer 看图 图片预览 缩放 平移 图像 图片圆角", "Double-click to zoom. Drag the enlarged artwork, use + or − to adjust, and press Esc to fit.";
    Scrolling, "Scrolling tab bar", PanelBottom, "Navigation", "uiscrollview uiscrolledgeeffect hard soft fade blur accessory uitabbarcontroller minimize down compact expand tabs bottom bar uibarminimization uitabaccessory 滚动 边缘渐隐 底栏 收起", "Scroll down to minimize the tab bar. Scroll up or tap the remaining tab to expand it. Advance the itinerary in either layout.";
    Calendar, "Calendar", CalendarDays, "Pickers", "dates calendar month range multi select first weekday uicalendarview uicalendarselectionsingledate uicalendarselectionmultidate calendarevent 日历 日期范围 月历", "Pick a date or mark a range. Select the month name to jump. Use arrows to move and Enter to choose.";
    Wheels, "Date & time", Clock3, "Pickers", "wheels picker date time clock minute interval hours period uidatepicker uipickerview timepicker wheelpicker 日期选择 时间选择 滚轮", "Open the date, then drag a wheel or use the mouse wheel. Choose a minute interval or a 24-hour clock.";
    Colors, "Color wells", Palette, "Pickers", "colors colour picker spectrum grid rgb opacity drag drop uicolorwell uicolorpickerviewcontroller uicolorpicker 颜色 取色器 色板 拾色器 颜色选择器 悬停错位 色块跳动 调色板", "Click either color well to mix a gradient. Drag one color onto the other to match them.";
    Fonts, "Font picker", Type, "Pickers", "type typography search family system text size font picker uifontpickerviewcontroller uifontdescriptor fontfamilies 字体 字体选择", "Open the family menu and type part of a name. Press ↑ or ↓ to preview a match, then Enter. Try local fonts or change the size.";
    Photos, "Image picker", Image, "Pickers", "uiimagepickercontroller photo library thumbnails photos gallery album phpickerviewcontroller 图片选择 相册 选图", "Choose a cover. Change the selection, then press Escape to keep the previous cover or Choose to apply the new one.";
    Documents, "Document picker", FolderOpen, "Pickers", "uidocumentpickerviewcontroller pathfield editable path file open save folder browse select multiple 文件选择 文档选择 打开文件 路径输入 目录选择", "Edit a path or drop one item. The separate system dialog reports a count. Neither example creates a file.";
    Picker, "Pop-up & popover", ChevronDown, "Pickers", "picker pop up button annotated choice hints metric p99 百分位 指标 nspopupbutton uibutton uimenu uiaction uipopoverpresentationcontroller progressview::meter 下拉选择 选择器 弹出框 气泡 浮层", "Choose a metric. Each abbreviation has a Chinese explanation. Open How to read this for details, or hide one reading.";
    Search, "Search & tokens", Search, "Text & input", "uisearchbar field search search_field searchbar ctrl+f clear search chips filters scope cancel uisearchtextfield uisearchcontroller uisearchtoken 搜索 多条件搜索 搜索框 清空搜索 搜索栏 搜索词 筛选 标签筛选", "Filter the collection by name, scope and tags. With an empty query, Backspace removes the last tag.";
    Fields, "Text fields", TextCursorInput, "Text & input", "account password secure sign in username textarea text view validation edit uitextfield uitextview text_field text_view credential_fields 文本框 输入框 密码 凭证 多行文本", "Use sample text only. Try an empty title, edit multiple lines and toggle the sample password. Nothing is sent.";
    Code, "Digit entry", Hash, "Text & input", "otp pin code passcode digits verification uitextcontenttype onetimecode 验证码 数字输入 短码", "Enter six sample digits. Backspace edits, Delete clears, and Ctrl+V accepts one complete code.";
    Formatting, "Text formatting", Highlighter, "Text & input", "text format bold italic underline highlight strike style attributes uitextformattingcoordinator uitextformattingviewcontroller formattedtext formattingbar 文本格式 富文本 排版 加粗", "Select words in the editor or use Select all. Combine styles, edit the text and compare the formatted preview.";
    Paste, "Paste control", Clipboard, "Text & input", "uipastecontrol paste clipboard button files image text pastestyle 粘贴 剪贴板", "Switch the button label or the sample data. Paste counts items without displaying or keeping their contents. The default source is private to the demo.";
    Labels, "Labels & boxes", ALargeSmall, "Text & input", "label title semantic type dynamic scale accessibility group box truncation uilabel uifont nsattributedstring labelstyle groupbox 标签 文本标签 分组框", "Raise the reading size, switch alignment or limit the body to a single line. Use Copy to copy the entire paragraph.";
    Keyboard, "Onscreen keyboard", Keyboard, "Text & input", "virtual keyboards numeric decimal phone qwerty email url uikeyboardtype keyboard input accessory virtualkeyboard keyboardlayout 虚拟键盘 屏幕键盘 数字键盘 键帽 按键反馈", "Select a layout. Type a sample with the on-screen keys or your hardware keyboard. Done records the length only.";
    Prefs, "Grouped list", SlidersHorizontal, "Lists & collections", "settings radio group disclosure checkbox switch section table inset grouped selection uitableview insetgrouped listsection listrow radiogroup 分组列表 设置 偏好 单选 复选 折叠", "Pick a sound with the arrow keys. Expand Alerts to toggle channels individually or together.";
    Edit, "Swipe & reorder", ArrowUpDown, "Lists & collections", "edit drag move actions delete undo swipe list table uicontextualaction uiswipeactionsconfiguration uitableview editablelist editablerow 侧滑 删除 拖拽排序 重排 首尾行圆角 列表漏色", "Drag a row to the left or press ← for actions. Reorder with the handle or Ctrl + ↑ / ↓. Esc cancels a drag.";
    Refresh, "Pull to refresh", RefreshCw, "Lists & collections", "scroll view activity progress uirefreshcontrol pane news 下拉刷新 重新加载", "Scroll the feed. Drag down from the top to refresh, or focus it and press F5. Let go early to cancel.";
    Grid, "Collection view", LayoutGrid, "Lists & collections", "grid collection multiselect pictures gallery thumbnails uicollectionview uicollectionviewcell collectionitem selection 网格 集合 多选 宫格", "Select a landscape. Shift extends the range, Ctrl toggles one item. Reverse the order or change tile size.";
    Tree, "Outline view", ListTree, "Lists & collections", "tree hierarchy folders keyboard expand collapse uicollectionlayoutlistconfiguration nsdiffabledatasourcesnapshot outlineitem 树形 树状目录 大纲 层级", "Use a chevron to expand a folder. With a row focused, press → to open it or enter it, and ← to return.";
    Well, "Image wells", ImagePlus, "Lists & collections", "images drag and drop paste preview imagewell choose uiimageview uidropinteraction 图片框 缩略图 图片槽", "Drag the sample image to the other well. Click either well to load the sample. Delete or Backspace clears a focused well.";
    Alerts, "Alerts & notices", BellRing, "Presentation", "alert controller confirmation notifications error notice dialog uialertcontroller uialertaction question dialog::open dialog::answer 确认 冲突 确认替换 确认弹窗 替换确认 取消确认 二次确认 弹窗 对话框 确认框 弹框 警告 提示 通知 toast", "Open the alert and try Enter before choosing an action. Use Tab or the arrow keys to choose, Esc to cancel. Try each notice.";
    Sheets, "Sheets", PanelBottomOpen, "Presentation", "modal detent medium large resizable drawer sheet fixed header scroll bottom drag presentation uisheetpresentationcontroller uipresentationcontroller 抽屉 编辑面板 固定表头 滚动定位 草稿 底部面板", "Jump between options and the last page with the fixed header. Drag the handle to resize. Only Done commits changes.";
    Actions, "Action sheets", PanelBottom, "Presentation", "actionsheet destructive menu alternate choices cancel uialertcontroller uialertaction sheetaction 操作表 动作面板 操作列表", "Pin, archive or delete a sample draft. Click outside or choose Cancel to keep it unchanged.";
    Activity, "Share & activities", Share, "Presentation", "activityviewcontroller copy favorite share panel uiactivityviewcontroller uiactivity uiactivityitemprovider 分享 共享", "Share a title with a local collection or mark it as a favorite. Only Copy title writes to your clipboard.";
    Context, "Context menus", MousePointer2, "Presentation", "right click secondary commands submenu menu shortcuts shift f10 uicontextmenuinteraction uicontextmenuconfiguration uimenu uiaction uikeycommand menucommand 右键菜单 上下文菜单", "Right-click the entry, press Shift + F10, or use More. Pick a destination with the arrows. Escape returns to the previous menu.";
    EditMenu, "Edit menu", TextCursorInput, "Presentation", "copy cut paste edit menu selection text field uieditmenuinteraction uieditmenuconfiguration 编辑菜单 复制 全选", "Right-click the title or press Shift + F10. Select All, then open the menu again to see the selection commands.";
    BarMenu, "Menu bar", Menu, "Presentation", "command application window bar menu disabled keyboard uimenubuilder uimenusystem uimenu uiaction menucommand 菜单栏 顶栏 菜单项", "Select File to add a page. Move across headings or press ← or →. Try Undo and Redo, then change the cover using the View submenu.";
    Inspector, "Inspector panel", PanelRightOpen, "Presentation", "panel document inspector hud supplementary nonmodal move uipresentationcontroller 检查器 属性面板 浮动面板", "Open the inspector and change the selected scene. Drag its title or focus it and use the arrow keys. Home restores its position. Esc closes it.";
    Stacks, "Stack view", SquareStack, "Layout", "uistackview alignment vertical horizontal spacing automatic equal distribution responsive layout boxes stackdistribution stackalignment 布局 堆栈 横排 竖排 自适应 间距", "Arrange the shortcuts. Change direction, spacing or alignment, then add or remove a shortcut. Select any of them.";
    Columns, "Column view", Columns3, "Layout", "files browser columns resizing hierarchy inspector navigation 多列浏览 文件浏览 分隔条 列视图", "Browse a folder with the arrow keys. Drag a divider or adjust it with ← or →. Double-click to reset. Switch to Outline to keep your selection.";
    Web, "Web view", Globe, "Layout", "wkwebview webkit webview2 local html reading pages help webstatus 网页 浏览器 内嵌页面 离线阅读", "Browse the offline guide. Open in WebView2 to use the embedded HTML reader. Expand a note in the document. Return to Reader at any time.";
    Lockups, "Image lockups", GalleryHorizontalEnd, "Layout", "focus card tvos caption poster icon header lockup 封面 图文卡片 海报", "Choose a landscape with the pointer or with Tab and Enter. Watch how the focused art and caption move together. Toggle the captions.";
    Group, "Glass groups", Blend, "Materials", "container merge spacing liquid glass button group uiglasscontainereffect uiglasseffect 玻璃组 融合 粘连 合并 变形", "Change the gap or merge distance. Switch to Separate, save a scene, then use the arrows to compare backgrounds.";
    Effects, "Visual effects", Layers, "Materials", "uivisualeffectview blur tint vibrancy transparency uivisualeffect uiblureffect uivibrancyeffect uicoloreffect 材质 特效 模糊 折射 毛玻璃 液态玻璃", "Drag the sliders to adjust a live backdrop. Compare the grid with and without blur.";
    Viewer, "Large content", Accessibility, "Accessibility", "large content viewer interaction preview hold icons uilargecontentviewerinteraction uilargecontentvieweritem 大字预览 放大 长按", "Hold a symbol until its name appears, then slide and release. Move off the bar to cancel. Hold F1 to preview the focused item.";
    Ranking, "Ranked bars", ChartBar, "Community", "rank counts drill down comparison ranked_bars rankeditem 排名 排行榜 条形图 排名图", "Change the sort direction. Select a habitat to see its count, including empty groups.";
    Drop, "Drop zone", Import, "Community", "clipboard paste files images icon tabs drag uidropinteraction uidraginteraction uipasteconfiguration drop_zone dropcontent 拖放 拖入 文件拖拽 放置区", "Drop files or paste an image. This demo counts items without opening them or storing names.";
    Histogram, "Histogram", ChartBar, "Community", "histogrambin count bins interval distribution missing values drill down 直方图 频数分布 区间分布 分段统计", "Select a time interval, including the zero count. Switch periods to see how missing observations differ from empty intervals.";
}

impl Demo {
    // The input observer normalizes the query once per change.
    fn matches_query(self, filter: &str) -> bool {
        let name = self.name().to_lowercase();
        self.tags().contains(filter)
            || name.contains(filter)
            || name.replace(' ', "").contains(filter)
            || self.section().to_lowercase().contains(filter)
    }

    // Put the section with an exact term first. Keep the rest searchable
    // and the entries in each section together (e.g. Tab vs Data table).
    fn matching(filter: String) -> impl Iterator<Item = Self> {
        let mut pages = Self::ALL.iter().copied();
        let mut hits = Vec::new();
        if !filter.is_empty() {
            hits.extend(pages.by_ref().filter(|page| page.matches_query(&filter)));
            if let Some(preferred) = hits
                .iter()
                .copied()
                .find(|page| {
                    page.name()
                        .split_ascii_whitespace()
                        .next()
                        .is_some_and(|word| word.eq_ignore_ascii_case(&filter))
                })
                .or_else(|| {
                    hits.iter().copied().find(|page| {
                        page.tags()
                            .split_ascii_whitespace()
                            .any(|tag| tag == filter)
                    })
                })
            {
                hits.sort_by_key(|page| {
                    (page.section() != preferred.section(), *page != preferred)
                });
            }
        }
        pages.chain(hits)
    }

    #[cfg(feature = "capture")]
    pub(crate) fn position(self) -> usize {
        let mut section = "";
        let mut index = 0;
        for &demo in Self::ALL {
            if demo.section() != section {
                section = demo.section();
                index += 1;
            }
            if demo == self {
                return index;
            }
            index += 1;
        }
        unreachable!()
    }

    // Small expressions for a GPUI render method. The host owns p, cx and state.
    fn source(self, view: &Gallery) -> String {
        match self {
            Self::Charts if view.visuals.kind == 2 => r#"HeatMap::new("week", cells)
    .named_columns().row_height(32.).mark(self.point)
    .build(p, cx.listener(Self::select_cell))"#
                .into(),
            Self::Charts => format!(
                r#"Chart::new("week", labels, series)
    .kind(ChartKind::{}).height(162.).mark(self.point)
    .on_pick(cx.listener(Self::select_day))
    .build(p, width)"#,
                if view.visuals.kind == 0 {
                    "Lines"
                } else {
                    "Bars"
                }
            ),
            Self::Graph => format!(
                r#"let scene = GraphScene {{
    nodes, edges, width, directed: {},
}};
self.graph.build(p, scene, std::convert::identity,
    cx.listener(Self::select_node))"#,
                view.visuals.directed
            ),
            Self::Metrics => r#"let cards = MetricCard::new(p, width);
cards.group()
    .child(cards.choice(tap("visits").aria_label("Visits"), 0, 2,
        visits_selected.then_some(p.blue))
        .child(cards.item("Visits", visits, delta, p.blue))
        .on_click(cx.listener(Self::show_visits)))
    .child(cards.choice(tap("orders").aria_label("Orders"), 1, 2,
        (!visits_selected).then_some(p.plus))
        .child(cards.item("Orders", orders, change, p.plus))
        .on_click(cx.listener(Self::show_orders)))"#
                .into(),
            Self::Timeline => r#"let mut log = Timeline::new(p).date_width(74.);
for (date, title) in milestones {
    log.push(date, p.blue, text(title, 14., p.ink));
}
log.build()"#
                .into(),
            Self::Table => r#"let grid = DataTable::new(p);
let header = grid.header_row().child(grid.header(tap("route"), sort_spec));
let line = grid.tr().child(grid.cell(route));
grid.append(grid.table().child(header), line, open, || grid.detail(note, 0.))"#
                .into(),
            Self::Pagination => format!(
                r#"Pagination::new("pages", 997, self.offset, 8)
    .density(Density::{}, width)
    .build(&self.input, self.editor, &self.scroll, cx,
        cx.listener(Self::paginate))"#,
                ["Full", "Compact", "Inline"][view.inputs.density]
            ),
            Self::Split => r#"self.split.tick(w, cx);
let left = self.split.list.body(list);
let right = self.split.detail.body(detail);
SplitView::panes(left, right)"#
                .into(),
            Self::Autocomplete => r#"let field = search_field(p, &self.input);
self.autocomplete.build("cities", field, options, cx,
    cx.listener(Self::suggest),
    cx.listener(Self::scroll_suggestions))"#
                .into(),
            Self::Form => r#"let form = Form::new(p);
form.fields(width, 230., 2)
    .child(form.field("Task", Input::new(&self.task)))
    .child(form.field("Priority", picker))"#
                .into(),
            Self::Menu => r#"action_menu("actions", "Add a stop", vec![
    Choice::heading("Coast"),
    Choice::command("Harbor", "Harbor"),
    Choice::command("Dunes", "Dunes"),
], cx.listener(Self::add_stop))"#
                .into(),
            Self::Empty => r#"empty_state(Icon::Archive, title, explanation, p)
    .child(button("restore", Icon::RefreshCw, action, true, cx)
        .on_click(cx.listener(Self::restore)))"#
                .into(),
            Self::Ranking => r#"let items = data.iter().map(|r|
    RankedItem::new(r.key, r.name, r.count, r.id));
ranked_bars("counts", p, p.card[0], items,
    cx.listener(Self::select_habitat))"#
                .into(),
            Self::Histogram => r#"let bins = ranges.iter().map(|b|
    HistogramBin::new(b.key, b.label, b.count, p.card[0], b.start)
        .selected(self.start == Some(b.start)));
histogram("minutes", p, bins, cx.listener(Self::select_start))"#
                .into(),
            Self::Drop => r#"drop_zone("receive", "Drop files", p,
    cx.listener(Self::receive))
    .child(self.placeholder(cx))
// In your paste handler, use DropContent::from_clipboard(item)."#
                .into(),
            Self::Buttons => r#"ActionButton::new("send", "Share", cx.listener(Self::send))
    .icon(Icon::Share)
    .style(ButtonStyle::Prominent)
    .busy(self.sending)"#
                .into(),
            Self::Stepper => r#"let stepper = Stepper::new("copies", "Copies", self.copies, 1..=20,
    cx.listener(Self::copies)).wraps(self.wrap);
Rating::new("stars", "Rating", self.stars,
    cx.listener(Self::rate))"#
                .into(),
            Self::Progress => {
                r#"let bar = ProgressView::new("sync", "Transfer", Some(self.progress));
let gauge = Gauge::new("gauge", "Storage", self.progress, p.blue)
    .caption(self.percent());
ActivityIndicator::new().size(24.)"#
                    .into()
            }
            Self::Tabs => r#"TabBar::new("sections", [
    TabItem::new(Icon::House, "Home", 0),
    TabItem::new(Icon::Inbox, "Inbox", 1).badge("2"),
], self.active).build(p, cx.listener(Self::open_section))"#
                .into(),
            Self::Bars => r#"let path = CompactPath::new("folders", destinations)
    .track_scroll(&self.scroll).build(p, available, cx.listener(Self::go));
let tools = Toolbar::new("tools", actions)
    .track_scroll(&self.scroll).build(p, available, cx.listener(Self::run));
NavigationBar::new(title).leading(back)
    .trailing(tools).collapse(progress).build(p)"#
                .into(),
            Self::Pages => r#"PageControl::new("scenes", "Scenes", count, self.page,
    cx.listener(Self::page_changed))
// PageChange::Preview, Select or Cancel"#
                .into(),
            Self::Image => r#"ImageView::new("preview", "Sunset over the bay", scene)
    .cover().zoom(self.scale, cx.listener(Self::zoom))"#
                .into(),
            Self::Calendar => r#"CalendarView::new("days", self.month, Some(self.date),
    cx.listener(Self::calendar_event))
    .week_starts(Weekday::Monday)
    .allowed(self.limits.clone()).decorated(events)"#
                .into(),
            Self::Wheels => r#"let date = DatePicker::new("day", self.date,
    cx.listener(Self::set_date)).track_scroll(&self.scroll);
TimePicker::new("at", self.time, cx.listener(Self::set_time))
    .minute_interval(5).periods("AM", "PM")"#
                .into(),
            Self::Colors => r#"ColorWell::new("ink", "Ink", self.ink, cx.listener(Self::ink))
    .track_scroll(&self.document.scroll)
// ColorPicker::new(...) also works inline."#
                .into(),
            Self::Search => r#"SearchBar::new("filter", "Files", &self.query)
    .tokens(tags).cancel("Cancel")
    .build(p, w, cx, cx.listener(Self::search_action))"#
                .into(),
            Self::Fields => r#"let credentials = credential_fields(&self.name, &self.password,
    ["User", "Password"], false, w, cx);
text_view(&self.note).h(px(96.))"#
                .into(),
            Self::Code => r#"// Retain an Entity<OtpState> on your view.
DigitEntry::new("code", "Sample code", &self.digits).group_size(3)"#
                .into(),
            Self::Prefs => r#"ListSection::new("Focus").inset(55.)
    .child(ListRow::new("quiet", "Silent mode")
        .icon(Icon::BellOff, 0xe84a5e)
        .accessory(silent_switch.accessory()))
    .child(Disclosure::new("alerts", "Alerts", expanded, options, toggle))"#
                .into(),
            Self::Edit => r#"let item = EditableRow::new("coast", "Coast")
    .action(SwipeAction::new("Star", Icon::Star, Action::Star));
EditableList::new("albums", "Albums", [item], cx.listener(Self::edit))
    .reorderable(true)"#
                .into(),
            Self::Refresh => r#"RefreshControl::new("feed", self.loading, content,
    cx.listener(Self::refresh))
    .track_scroll(&self.pane.scroll)"#
                .into(),
            Self::Grid => r#"CollectionView::new("gallery", "Landscapes", tiles,
    cx.listener(Self::choose)).adaptive(width, 172.)"#
                .into(),
            Self::Tree => r#"let parent = OutlineItem::new("work", "Work", Icon::Folder)
    .children(open, files);
OutlineView::new("folders", "Folders", [parent], cx.listener(Self::browse))"#
                .into(),
            Self::Well => r#"ImageWell::new("cover", "Choose cover", self.art.clone(),
    cx.listener(Self::set_cover))
    .on_import(cx.listener(Self::import_image))"#
                .into(),
            Self::Alerts => {
                r#"self.alert.open(Question::new("Delete this entry?", detail, "Delete")
    .destructive().cancel_label("Keep entry"), row_id, w, cx);
// Bind the key handler and mount alert.window_layer(...) on the root."#
                    .into()
            }
            Self::Sheets => r#"Sheet::new("print", "Print options", self.detent, content,
    cx.listener(Self::set_detent)).medium_height(398.)
    .fixed_header(shortcuts).track_scroll(&self.scroll)
    .trailing(done_button)"#
                .into(),
            Self::Actions => r#"ActionSheet::new("actions", title, self.open, options,
    cx.listener(Self::decide)).cancel_label("Cancel")"#
                .into(),
            Self::Activity => r#"ActivityView::new("share", "Share entry", self.visible, preview,
    cx.listener(Self::share)).destinations(apps).commands(actions)"#
                .into(),
            Self::Context => r#"ContextMenu::new("actions", "Entry", row, [
    MenuCommand::new("Duplicate", Command::Copy).icon(Icon::Copy),
], cx.listener(Self::perform))"#
                .into(),
            Self::EditMenu => r#"// Create the InputState with .context_menu(false).
EditMenu::new("edit", "Title", &self.field, text_field(&self.field, false))"#
                .into(),
            Self::Group => r#"GlassGroup::new("actions",buttons,cx.listener(Self::choose))
    .diameter(66.).gap(8.).spacing(24.)"#
                .into(),
            Self::Effects => r#"VisualEffectView::new(label).blur(12.).saturation(1.5)
    .tint(tint(p.sheet, 84)).corner_radius(22.)"#
                .into(),
            Self::Viewer => r#"LargeContentViewer::new("library", items, cx.listener(Self::open))
    .delay(Duration::from_millis(420))"#
                .into(),
            Self::Fonts => r#"// Load once off the UI thread with FontFamilies::installed(cx).
FontPicker::new("font", &self.face, &self.fonts, &self.query,
    cx.listener(Self::select_font))"#
                .into(),
            Self::Stacks => r#"StackView::horizontal("shortcuts").spacing(12.)
    .distribution(StackDistribution::Equal)
    .alignment(StackAlignment::Center).children(controls)"#
                .into(),
            Self::Formatting => r#"let range = self.title.read(cx).selected_range();
FormattingBar::new("format", &self.content, range, cx.listener(Self::apply))
// Apply with content.toggle(range, format), render with content.styled()."#
                .into(),
            Self::Photos => r#"ImagePicker::new("photos", "Cover", open, thumbnails,
    cx.listener(Self::commit)).selected(&self.cover)"#
                .into(),
            Self::Documents => r#"PathField::new("path", "Folder", "Browse", &self.input, cx.listener(Self::edit_path))
// On PathFieldEvent::Browse, show recent paths or await a system dialog:
let request = DocumentPicker::folders().open(cx);"#
                .into(),
            Self::Paste => r#"PasteControl::new("paste", "Paste", move |item, w, cx| {
    if let Some(data) = item.and_then(DropContent::from_clipboard) {
        receive(&data, w, cx);
    }
})"#
            .into(),
            Self::Columns => r#"ColumnView::new("files", "Files", rows, cx.listener(Self::select))
    .column_width(182.).preview(details)"#
                .into(),
            Self::Scrolling => {
                r#"let view = ScrollView::new("reading", "Journal", &self.scroll, content);
let tabs = TabBar::new("places", items, self.active)
    .minimize_on_scroll(&self.scroll, width, choose).accessory(now)
    .scroll_edge(EdgeStyle::Soft, 21., 12.);"#
                    .into()
            }
            Self::Picker => r#"Picker::new("latency", "Metric", vec![
    Choice::new("P50", i == 0, 0).hint("中位数"),
    Choice::new("P99", i == 1, 1).hint("第 99 百分位"),
], select).style(PickerStyle::End)"#
                .into(),
            Self::Segments => r#"Tabs::segments("period", p,
    [("Day", day, 0), ("Week", !day, 1)],
    false, select).disabled(locked)"#
                .into(),
            Self::Switches => r#"row().gap(px(12.))
    .child(Slider::new("volume", "Level", level, adjust).step(0.05))
    .child(Switch::new("mute", "Mute", muted, toggle))"#
                .into(),
            Self::BarMenu => r#"MenuBar::new("desk", "Notebook", run)
    .menu("File", [MenuCommand::new("New Page", Cmd::New)])
    .menu("Edit", [MenuCommand::new("Undo", Cmd::Undo)
        .disabled(!can_undo)])"#
                .into(),
            Self::Inspector => r#"Inspector::new("inspector", "Details", open,
    self.details(self.selection), close)
    .size(265., 226.).top_inset(70.)"#
                .into(),
            Self::Web => r#"div().h(px(210.)).child(
    WebView::new("help", "Guide", include_str!("guide.html"))
        .fallback(self.native_guide())
        .on_status(report))"#
                .into(),
            Self::Labels => r#"GroupBox::new("notes", "Trail notes",
    Label::new(description).style(LabelStyle::Body)
        .scale(reading_scale).lines(2))
    .footer("Saved on this device")"#
                .into(),
            Self::Lockups => r#"Lockup::new("coast", "Coast", cover, choose)
    .caption("12 images").selected(selected)"#
                .into(),
            Self::Keyboard => r#"VirtualKeyboard::new("pad", &self.editor, done)
    .layout(KeyboardLayout::Decimal)
    .decimal_separator('.')"#
                .into(),
            Self::Shell => r#"let shell = WindowShell::measure(self.collapsed,
    &mut self.slide, w, cx);
let bar = WindowShell::titlebar(width, w.is_maximized(),
    leading, Some((field, focused)), tools, cx);
shell.overlay(p, &self.scroll, bar)"#
                .into(),
        }
    }
}

impl Gallery {
    pub(super) fn matches(&self) -> impl Iterator<Item = Demo> + use<> {
        Demo::matching(self.filter.clone())
    }

    pub(super) fn rail(
        &self,
        width: f32,
        alpha: f32,
        p: Palette,
        w: &Window,
        cx: &Context<Self>,
    ) -> Div {
        let compact = w.viewport_size().height < px(714.);
        let mut tabs = Tabs::new(
            "component-list",
            col().gap(px(if compact { 2. } else { 4. })).w_full(),
        )
        .vertical()
        .reveal_in(&self.navigation.scroll);
        let mut section = "";
        let mut count = 0;
        for demo in self.matches() {
            if demo.section() != section {
                section = demo.section();
                tabs.heading(
                    col()
                        .w_full()
                        .justify_end()
                        .h(px(if compact { 25. } else { 31. }))
                        .flex_shrink_0()
                        .pb(px(3.))
                        .when(alpha > 0., |v| {
                            v.child(
                                bold(section, 12., p.muted)
                                    .truncate()
                                    .ml(px(11.))
                                    .opacity(alpha),
                            )
                        })
                        .when(alpha == 0., |v| {
                            v.child(glass::components::hairline(p).mb(px(9.)))
                        }),
                );
            }
            count += 1;
            let on = demo == self.current;
            let item = WindowShell::entry(
                ("demo-nav", demo as usize),
                p,
                demo.glyph(),
                demo.name(),
                on,
                alpha,
            )
            .h(px(if compact { 31. } else { 37. }));
            tabs.item(
                on,
                item,
                cx.listener(move |s, _, w, cx| {
                    let previous = w.last_input_was_keyboard().then(|| w.focused(cx)).flatten();
                    s.select(demo, w, cx);
                    if let Some(handle) = previous {
                        w.focus(&handle, cx);
                    }
                }),
            );
        }
        let toggle = tool(
            "sidebar-toggle",
            if self.collapsed {
                Icon::PanelLeftOpen
            } else {
                Icon::PanelLeftClose
            },
            "Toggle sidebar",
            false,
            cx,
        )
        .on_click(cx.listener(|s, _, w, cx| s.collapse(w, cx)));
        let mut heading = row().w_full().flex_shrink_0().h(px(31.)).justify_center();
        if alpha > 0. {
            heading = heading.child(
                bold("Library", 15., p.ink)
                    .ml(px(8.))
                    .flex_1()
                    .truncate()
                    .opacity(alpha),
            );
        }
        let mut rail = sidebar(p)
            .w(px(width))
            .p(px(10.))
            .gap(px(if compact { 7. } else { 12. }))
            .overflow_hidden()
            .child(heading.child(probe("collapse", toggle)));
        if alpha > 0. {
            rail =
                rail.child(probe("component-filter", search_field(p, &self.query)).opacity(alpha));
        } else {
            rail = rail.child(row().justify_center().h(px(34.)).child(
                tool("sidebar-find", Icon::Search, "Find a component", false, cx).on_click(
                    cx.listener(|s, _, w, cx| {
                        s.collapsed = false;
                        s.query.update(cx, |f, cx| f.focus(w, cx));
                        cx.notify();
                    }),
                ),
            ));
        }
        if count == 0 {
            rail.child(text("No matches", 13., p.muted).mx_auto().mt(px(12.)))
        } else {
            rail.child(self.navigation.wrap(
                "catalog-scroll",
                col().pr(px(4.)).pb(px(6.)).child(tabs),
                cx,
                |s| &mut s.navigation,
            ))
        }
    }

    pub(super) fn heading(&self, p: Palette, cx: &Context<Self>) -> Div {
        let demo = self.current;
        let reset = tool("reset-demo", Icon::RotateCcw, "Reset example", false, cx)
            .on_click(cx.listener(|s, _, w, cx| s.reset(w, cx)));
        col()
            .gap(px(5.))
            .flex_shrink_0()
            .child(
                row()
                    .gap(px(10.))
                    .child(bold(demo.name(), 27., p.ink).line_height(px(35.)))
                    .child(gap())
                    .child(probe("reset-example", reset)),
            )
            .child(text(demo.help(), 13.5, p.muted).line_height(px(20.)))
    }
    fn reset(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let clear = |field: &Entity<InputState>, w: &mut Window, cx: &mut App| {
            field.update(cx, |f, cx| f.set_value("", w, cx))
        };
        match self.current {
            Demo::Charts => {
                self.visuals.kind = 0;
                self.visuals.point = None;
                self.visuals.single_series = false;
            }
            Demo::Graph => {
                self.visuals.active = None;
                self.visuals.directed = false;
            }
            Demo::Metrics => {
                self.visuals.metric = 0;
                self.visuals.quarter = false;
            }
            Demo::Timeline => {
                self.visuals.milestone = None;
                self.visuals.reversed = false;
            }
            Demo::Table => {
                self.data.sort = 0;
                self.data.direction = Direction::Unsorted;
                self.data.group = None;
                self.data.expanded = None;
            }
            Demo::Pagination => {
                self.inputs.offset = 0;
                self.inputs.density = 0;
            }
            Demo::Split => {
                self.data.current = 0;
                self.data.compact = false;
                self.split.list.reset();
                self.split.detail.reset();
            }
            Demo::Autocomplete => {
                self.inputs.tags.clear();
                clear(&self.tag_input, w, cx);
            }
            Demo::Form => {
                self.inputs.priority = 0;
                self.inputs.reminder = false;
                self.inputs.submitted = None;
                self.inputs.problem = false;
                clear(&self.task, w, cx);
            }
            Demo::Menu => self.inputs.commands.clear(),
            Demo::Empty => {
                self.data.empty = 0;
                self.data.restored = false;
            }
            Demo::Histogram => {
                self.walk = None;
                self.afternoon = false;
            }
            Demo::Ranking => {
                self.rank = None;
                self.ascending = false;
            }
            Demo::Drop => {
                self.dropped = None;
                self.drop_tab = 0;
            }
            Demo::Buttons => {
                self.basic.last = None;
                self.basic.busy = false;
            }
            Demo::Stepper => {
                self.basic.copies = 2;
                self.basic.stars = 3;
                self.basic.wrap = false;
            }
            Demo::Progress => {
                self.basic.progress = 0.62;
                self.basic.started = None;
                self.basic.unknown = false;
            }
            Demo::Tabs => {
                self.navigation_demo.tab = 0;
                self.navigation_demo.inline = false;
                self.navigation_demo.read = false;
            }
            Demo::Bars => {
                self.navigation_demo.depth = 1;
                self.navigation_demo.narrow = false;
                self.navigation_demo.command = None;
            }
            Demo::Pages => {
                self.navigation_demo.page = 0;
                self.navigation_demo.preview = None;
            }
            Demo::Image => {
                self.navigation_demo.zoom = 1.;
                self.navigation_demo.fill = true;
            }
            Demo::Calendar => {
                self.dates.reset_calendar();
            }
            Demo::Wheels => {
                self.dates.reset_clock();
            }
            Demo::Colors => {
                self.colors = colors::Paint::default();
            }
            Demo::Search => {
                self.editing.reset_search(w, cx);
            }
            Demo::Fields => {
                self.editing.clear_fields(w, cx);
            }
            Demo::Code => {
                self.editing.reset_digits(w, cx);
            }
            Demo::Prefs => {
                self.prefs = Default::default();
            }
            Demo::Edit => {
                self.inbox = Default::default();
            }
            Demo::Refresh => {
                self.feed = Default::default();
            }
            Demo::Grid => {
                self.browser.selection.clear();
                self.browser.large = false;
                self.browser.reverse = false;
            }
            Demo::Tree => {
                self.browser.expanded = ["Journal".into()].into();
                self.browser.folder = "Journal".into();
            }
            Demo::Well => {
                self.wells = Default::default();
            }
            Demo::Alerts => {
                self.panels.deleted = false;
            }
            Demo::Sheets => {
                self.panels = Default::default();
            }
            Demo::Actions => {
                self.shares = Default::default();
            }
            Demo::Activity => {
                self.shares = Default::default();
            }
            Demo::Context => {
                self.commands.pin = false;
                self.commands.copies = 0;
                self.commands.place = 0;
                self.commands.trashed = false;
            }
            Demo::EditMenu => {
                self.commands
                    .description
                    .update(cx, |f, cx| f.set_value("A morning on the coast", w, cx));
            }
            Demo::Group => {
                self.effects = Default::default();
            }
            Demo::Effects => {
                self.effects = Default::default();
            }
            Demo::Viewer => {
                self.viewer = Default::default();
            }
            Demo::Fonts => {
                self.type_demo = typography::Typography::new(w, cx);
            }
            Demo::Stacks => {
                self.layout = Default::default();
            }
            Demo::Formatting => {
                self.format = format::Typeset::new(w, cx);
            }
            Demo::Photos => {
                self.chooser = Default::default();
            }
            Demo::Documents => {
                self.chooser = Default::default();
                self.draft_path.update(cx, |f, cx| f.set_value("", w, cx));
            }
            Demo::Paste => {
                self.paste = Default::default();
            }
            Demo::Columns => {
                self.browser = Default::default();
            }
            Demo::Scrolling => {
                self.reading = Default::default();
            }
            Demo::Picker => {
                self.selection.metric = 4;
                self.selection.notes = false;
                self.selection.missing = false;
            }
            Demo::Segments => {
                self.selection.period = 1;
                self.selection.mode = 0;
                self.selection.lock = false;
            }
            Demo::Switches => {
                self.selection.level = 0.65;
                self.selection.muted = false;
            }
            Demo::BarMenu => {
                self.menu_bar = Default::default();
            }
            Demo::Inspector => {
                self.inspection = Default::default();
            }
            Demo::Web => {
                self.help = Default::default();
            }
            Demo::Labels => {
                self.labels.size = 0;
                self.labels.center = false;
                self.labels.limit = false;
                self.labels.copied = false;
            }
            Demo::Lockups => {
                self.labels.artwork = 0;
                self.labels.short = false;
            }
            Demo::Keyboard => {
                clear(&self.pad.field, w, cx);
                self.pad.layout = 0;
                self.pad.count = None;
            }
            Demo::Shell => {
                self.collapsed = false;
                self.data.folder = 0;
                clear(&self.search, w, cx);
            }
        }
        self.select(self.current, w, cx);
    }
    pub(super) fn snippet(&self, p: Palette, cx: &Context<Self>) -> Div {
        let source = self.current.source(self);
        let copy = source.clone();
        let button = button("demo-copy", Icon::Copy, "Copy Rust", false, cx).on_click(cx.listener(
            move |s, _, _, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(copy.clone()));
                s.notice.done("Rust snippet copied");
                cx.notify();
            },
        ));
        col()
            .w_full()
            .flex_shrink_0()
            .gap(px(8.))
            .child(
                row()
                    .child(bold("Usage", 15., p.ink))
                    .child(gap())
                    .child(button),
            )
            .child(
                text(source, 12.5, p.ink)
                    .font_family("Consolas")
                    .line_height(px(18.))
                    .p(px(15.))
                    .rounded(p.radius(7., 17.))
                    .bg(p.shade(11)),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::Demo;
    use std::collections::HashSet;

    #[test]
    fn index_follows_the_sidebar_without_duplicates_or_orphans() {
        let index = include_str!("../../docs/uikit.md");
        let mut names = HashSet::new();
        let mut groups = HashSet::new();
        let mut previous_group = "";
        let mut entries = index.lines().filter(|line| line.starts_with("| ["));
        for &page in Demo::ALL {
            assert!(names.insert(page.name().to_lowercase()), "{page:?}");
            if page.section() != previous_group {
                previous_group = page.section();
                assert!(
                    groups.insert(previous_group),
                    "split section {previous_group}"
                );
            }
            let line = entries.next().expect("missing page in docs/uikit.md");
            assert!(
                line.starts_with(&format!("| [{}](../playground/gallery/", page.name())),
                "index out of order at {page:?}"
            );
            assert!(page.matches_query(&page.name().to_lowercase()));
            assert!(!page.help().is_empty());
        }
        assert!(entries.next().is_none(), "extra page in docs/uikit.md");
    }

    #[test]
    fn gallery_and_offline_finder_share_the_first_result() {
        let cases = include_str!("../../docs/measurements/2026-12-26-finder.csv");
        for line in cases.lines().skip(1) {
            let mut columns = line.split(',');
            let query = columns.next().unwrap();
            let expected = columns.next().unwrap();
            assert_eq!(
                Demo::matching(query.to_lowercase()).next().map(Demo::name),
                Some(expected),
                "{query}"
            );
        }
    }

    #[test]
    fn find_controls_by_reference_name_or_usage() {
        use Demo::*;
        for (query, page) in [
            ("UIActivityIndicatorView", Progress),
            ("UIAlertController", Alerts),
            ("UIBarButtonItem", Bars),
            ("UIButton", Buttons),
            ("UIDatePicker", Wheels),
            ("UIPickerView", Wheels),
            ("UIColorPickerViewController", Colors),
            ("UIColorWell", Colors),
            ("UIFontPickerViewController", Fonts),
            ("UIImagePickerController", Photos),
            ("UIImageView", Image),
            ("UIPageControl", Pages),
            ("UIProgressView", Progress),
            ("UISearchBar", Search),
            ("UISegmentedControl", Segments),
            ("UISlider", Switches),
            ("UIStackView", Stacks),
            ("UIStepper", Stepper),
            ("UISwitch", Switches),
            ("UITextField", Fields),
            ("UITextFormattingCoordinator", Formatting),
            ("UITextView", Fields),
            ("UIToolbar", Bars),
            ("UIVisualEffectView", Effects),
            ("WKWebView", Web),
            ("UIGlassContainerEffect", Group),
            ("P99", Picker),
            ("百分位", Picker),
            ("RankedBars", Ranking),
            ("直方图", Histogram),
            ("HistogramBin", Histogram),
            ("表格", Table),
            ("关系图", Graph),
            ("分页", Pagination),
            ("表单", Form),
            ("搜索框", Search),
            ("搜索", Search),
            ("Search", Search),
            ("Tab", Tabs),
            ("Ctrl+F", Search),
            ("Tabs::labels", Segments),
            ("virtual list", Split),
            ("窄屏", Split),
            ("返回列表", Split),
            ("无匹配", Empty),
            ("确认替换", Alerts),
            ("确认框", Alerts),
            ("ActionButton", Buttons),
            ("Tabs::icon_labels", Segments),
            ("Tabs::in_toolbar", Segments),
            ("指标卡选中", Metrics),
            ("展开行分隔线", Table),
            ("拾色器", Colors),
            ("首尾行圆角", Edit),
            ("键帽", Keyboard),
            ("滑块留白", Segments),
            ("图片圆角", Image),
            ("ActivityIndicator", Progress),
        ] {
            let filter = query.to_lowercase();
            assert_eq!(Demo::matching(filter).next(), Some(page), "{query}");
        }
    }
}
