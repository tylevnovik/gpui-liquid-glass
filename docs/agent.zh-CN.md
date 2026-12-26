# 从一条需求做出可验收的原生界面

[English](agent.md) · [组件索引](uikit.md) · [布局尺寸](design.md) · [性能验证](performance.md)

在 Windows x64 上从本仓库运行。构建需要稳定版 Rust MSVC、Visual Studio C++ 生成工具和带 `fxc.exe` 的 Windows SDK。查找脚本只用 Python 3 标准库，可以离线使用。模板和脚本随源码提供。

## 按最难的交互选模板

先写三行。用户做什么，哪些数据应该变化，取消或失败时哪些数据必须保留。按这条规则选模板。对照原始需求，给模板尚未覆盖的行为补测试。只换内容能继承外观，也会把旧的交互限制带过来。

| 要做什么 | 起点 | 先改哪里 | 必须保留的行为 |
| --- | --- | --- | --- |
| 场次、日期、合计、冲突替换 | [planner](../examples/planner/main.rs) | [带起止时间的记录](../examples/planner/content.rs) | 筛选不改总量，确认前列出全部冲突，取消保留选择。 |
| 搜索、列表、详情、收藏 | [workspace](../examples/workspace/main.rs) | [content.rs](../examples/workspace/content.rs) | 同名记录用不同 ID。筛选后尽量保留选中项。窄窗口能返回列表。 |
| 设置、实时预览、确认放弃 | [settings](../examples/settings/main.rs) | [model.rs](../examples/settings/model.rs) | 预览只改草稿。应用一次。取消放弃后保留草稿。 |
| 单窗口试验 | [quick](../examples/quick_start.rs) | 生成项目的 `src/main.rs` | 预览和已应用的值分开，自己补交互测试。 |
| 已有应用里加一个控件 | [组件查找](../scripts/find-ui.py) | 现有视图中的事件和数据 | 复用当前窗口、输入框、主题与导航，直接打开查找结果里的函数。 |

```powershell
# 在库根目录选择一个新目录。重复执行不会覆盖原项目。
./scripts/new-app.ps1 ../agenda -Template planner -Name agenda -Chinese
Set-Location ../agenda
cargo run
# 先确认示例能运行
./check.ps1 -Native
# 实现需求、补上应用测试和 acceptance.json 后
cargo fmt
./check.ps1 -Delivery
```

把 `planner` 换成上表中的模板名，省略参数会生成最小的 `quick`。保留首次检查生成的 Cargo.lock。依赖指向同一份库和渲染器，已有工作区参见[接入说明](integration.md)。从[能编译的验收示例](acceptance.md)复制测试与清单的写法。

`-Chinese` 让阅读器、设置页和最小示例使用中文控件。排程示例默认中文。应用自己提供的数据和正文需自行本地化。阅读器和设置页在 `src/words.rs` 集中管理文案，最小示例在 `src/main.rs`。检查空态、弹窗和图标按钮的辅助名称。

排程、阅读器和设置页默认跟随 Windows 动画偏好。在生成的项目中运行 `cargo run --release -- --full-motion`，可以只为本次预览打开完整弹动。系统设置保持不变。

### 日期、合计与冲突确认

![叠印设计周，左侧按日期选场，右侧显示时段、场地和加入日程按钮](media/planner.png)

1. 在 [content.rs](../examples/planner/content.rs) 修改名称、操作文案、两个日期和场次。用 `at(9, 30)` 填时间。每场有独立 ID，同名加场可单独选择。示例只在本次运行保留选择，每天至少留一条数据给回放。
2. [model.rs](../examples/planner/model.rs) 把全部场次、已选 ID 和当前可见行分开。合计和冲突都从全日程计算。时间段首尾相接可共存。点有冲突的场次时，`toggle` 返回提议。[窗口](../examples/planner/main.rs)先列全影响范围，只有确认才调用 `accept`，提交前再次核对冲突。筛选时隐藏的选择仍然有效。
3. 打开[页面](../examples/planner/view.rs)，用 Ctrl+1、2、3 切换日期和已选项，Ctrl+F 搜索，方向键选场，Enter 看详情，Page Up 和 Page Down 读长文，Ctrl+Enter 增删。确认框用左右键选按钮再按 Enter，Esc 保留原值。窄窗口可直接返回列表。
4. [回放](../examples/planner/replay.rs)用第一天连续三场，其中中间一场与前后两场都重叠，前后两场互不重叠。先选前后两场和第二天的一场。筛选到中间场，分别试 Esc、点击取消、确认替换。若数据缺少该组合，会明确打印跳过。此时要换测试数据或改回放，再验冲突。

### 列表与详情

![阅读界面，左侧为搜索与收藏列表，右侧为正文和工具栏](media/workspace.png)

1. 用合成数据改 [content.rs](../examples/workspace/content.rs)。保留 `TITLE` 和 `load()`，每行使用唯一 ID。按产品修改 [words.rs](../examples/workspace/words.rs) 的 `CHINESE`、搜索提示和动作名称。回放至少要两条记录，另测空列表与单条记录。收藏仅在本次会话保留。
2. 修改[数据规则](../examples/workspace/model.rs)再改[页面](../examples/workspace/view.rs)。输入框、滚动位置、选中项和后台任务由[视图](../examples/workspace/main.rs)长期持有。加载失败要能重试。搜索无匹配时允许清空条件。数据量大时用后台查询或分页，虚拟列表只解决可见行绘制。
3. 延伸[回放](../examples/workspace/replay.rs)。试 Ctrl+F、方向键、Home、End、Enter 和 Esc。拖窄窗口，进入最后一行，再返回。确认选中行完整可见。加入超长标题、中文、同名不同 ID 和加载失败的样例。

### 设置与草稿

![设置页在应用之前实时预览封面、字号和位置显示](media/settings.png)

1. 在[模型](../examples/settings/model.rs)分别保存草稿和已应用的值。控件只改草稿。示例只应用到本次会话。如需落盘，先保留提交快照，等待写入成功再标记已应用。失败保留草稿，允许重试。
2. [页面](../examples/settings/view.rs)按修改状态启用操作。[命令](../examples/settings/main.rs)共用一条提交流程。弹窗先处理键盘事件，关掉后恢复焦点。确认放弃要回到上次应用的值。
3. 在[回放](../examples/settings/replay.rs)检查禁用按钮、调节字号、Ctrl+S、Esc、确认和取消。每次断言业务状态，尤其要测弹窗期间按 Ctrl+S 不会提交。

## 查控件不用通读全库

在库根目录运行。生成项目的 AGENTS.md 也写好了相对路径。

```powershell
python -B scripts/find-ui.py 能排序的表格
python -B scripts/find-ui.py DataTable --code
python -B scripts/find-ui.py 确认框 --limit 1 --json
python -B scripts/find-ui.py Tabs::icon_labels
```

默认返回前三项。按 `source` 和 `line` 打开真实 Rust 函数，也可以用 `--code` 只取首项的函数体。`api` 给出类型，`rule` 和 `try` 给出行为和试法。需要完整流程时打开 `example`。带 `flow` 的条目会给出模板名、处理函数和对应回放行号。例如查 `确认替换` 会指向 `planner` 中的 `toggle` 和确认前的状态断言。从源码运行 Playground，在 Components 中按 Ctrl+F 可以查中文关键词。示例函数和界面里的 Copy Rust 都需要宿主提供状态和回调。

## 修改时守住这些约束

- 从 `Palette::get(cx)` 取色。正文用安静的实色面，导航、选中层、临时面板用玻璃。外边距 20，组间距 12，常规控件高 32，工具栏高 42，单位为逻辑像素。优先引用 `surfaces::metrics`。
- 一个区域保留一个明确的主操作。图标按钮也要有可访问名称。位置固定，动的是选中层。点击、拖出取消、快捷键与键盘焦点都要走通。避免用颜色单独表示状态。
- 在事件中更新业务状态，在 render 中组装可见内容。保留输入实体与滚动句柄。按 ID 选择，异步结果过期就丢弃。避免在渲染时做 IO、重建索引、遍历整张长表或持续请求空闲帧。
- 优先复用控件自带的弹簧、反馈和系统偏好。保留完整动效、减少动态效果与实色回退。每个变更都要能说明，动作发生一次后，是什么状态证明成功。

### 复用或引入控件时先定边界

- 同一组导航只用一层玻璃和一个移动选中块。正文、表格和指标共用安静的底面。用 `MetricCard::choice` 处理首尾项，用 `DataTable::append` 和 `detail` 把说明放在主行下面。分隔线只放在两条记录之间。
- GPUI 的 `overflow_hidden()` 按矩形裁剪。先给宿主设圆角，再用 `ControlStyle::with_feedback`，最后加文字。拼接边取直角。已有底色的键帽和步进器用 `.confined()`，需要给分隔线让位的行用 `.inset(px(4.))`。外圆角 19、内缩 4 时内圆角取 15。
- 选中块以实际排版后的格子为准。分段四周各留 4，常规标签栏各留 5，工具栏里用 `Tabs::segments(...).in_toolbar()`。拖动时允许镜片抬起，停稳后要回到格子边界。
- 悬停、选中和焦点只改变绘制。给会变化的数值预留宽度。切换 0% 和 100%、首尾项、浅深色、实色和减少动效，再看[原生回放](verification.md#control-geometry)。[设计规则](design.md#one-set-of-rules-for-every-control)同样适用于外部贡献。

## 检查失败时先查哪里

| 症状 | 先查哪里 | 怎样验证修复 |
| --- | --- | --- |
| 渲染器补丁丢失或默认开启了截图 | 在工作区根目录运行 `cargo tree -e features -i gpui_renderer_d3d11`，按[接入说明](integration.md)核对两个路径是否来自同一份源码。 | `./check.ps1` 能找到唯一的本地渲染器和 `liquid-glass` 特性。只在回放时开启截图。 |
| 提示 `Missing control` 或点击无效 | 核对页面和回放里的 ID、序号。等加载结束，把虚拟行滚进视口，检查遮挡，再绘制。 | 调用 [checked_click](../src/capture.rs) 后断言具体哪条记录或哪个草稿值变了。快进动画时钟无法替代等待数据。 |
| 点击区域太小或超出窗口 | 打开窄窗口截图。让文字可收缩或换行，必要时把次要操作收进菜单。 | 保留命中区域的尺寸断言。换成长标题，验证 Tab 能到达、Enter 能执行。 |
| 弹窗打开时误触了页面快捷键 | 让弹窗先处理按键，关闭后恢复焦点。 | 在[设置页回放](../examples/settings/replay.rs)中断言 Ctrl+S 没有改动草稿和已应用的值，按 Esc 后草稿仍在。 |

## 一段可直接交给 Agent 的任务

> 做一个中文报告阅读器。两份报告同名，只有一份被收藏。修改搜索条件后再清空，原来收藏的 ID 必须不变。取消最后一个收藏后能恢复全部报告。用键盘走到最后一条，在 420 像素宽的窗口进入长标题详情再返回。先补状态测试，再改数据、中文文案和界面。给每项预期写对应的测试名和截图名，运行 cargo fmt 和 ./check.ps1 -Delivery。逐张检查文字、焦点和遮挡。交代改动、实测路径、未验证项和截图目录。

`./check.ps1` 做源码检查。`-Native` 验证模板，quick 只截两种尺寸。`-Delivery` 核对 `acceptance.json` 中声明的测试与本次生成的图片，把 `evidence.json` 写入新的 `captures` 子目录。按[验收示例](acceptance.md)补充自己的断言，核对未声明的需求，再用前台窗口检查手感。
