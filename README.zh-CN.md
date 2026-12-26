# <img src="assets/gpui-liquid-glass.svg" width="34" height="34" alt=""> GPUI Liquid Glass

用 Rust 和 GPUI 为 Windows 原生应用实现的一套液态玻璃设计系统。灵感来自 Apple Liquid Glass，光学模型、控件和弹簧参数由本项目独立实现。

[English](README.md) · [Windows x64 便携包 · v0.3.0](https://github.com/tylevnovik/gpui-liquid-glass/releases/download/v0.3.0/gpui-liquid-glass-v0.3.0-windows-x86_64.zip) · [59 页交互示例](docs/uikit.md) · [Agent 开发指南](docs/agent.zh-CN.md) · [性能实测](docs/performance.md)

<a href="https://github.com/tylevnovik/gpui-liquid-glass/releases/download/v0.3.0/GPUI-Liquid-Glass-ZH-1080p60.mp4">
  <picture>
    <source media="(prefers-reduced-motion: no-preference)" srcset="docs/media/film-zh.webp">
    <img alt="下载《光，也有手感》。玻璃双环之后依次展示镜片折射、按钮融合和悬浮导航条。" src="docs/media/film-zh-still.webp" width="100%">
  </picture>
</a>

**《光，也有手感》** 48 秒有声宣传片 · [1080p](https://github.com/tylevnovik/gpui-liquid-glass/releases/download/v0.3.0/GPUI-Liquid-Glass-ZH-1080p60.mp4) · [4K](https://github.com/tylevnovik/gpui-liquid-glass/releases/download/v0.3.0/GPUI-Liquid-Glass-ZH-4K60.mp4) · [20 秒竖版](https://github.com/tylevnovik/gpui-liquid-glass/releases/download/v0.3.0/GPUI-Liquid-Glass-ZH-9x16.mp4) · [双环标识](https://github.com/tylevnovik/gpui-liquid-glass/releases/download/v0.3.0/GPUI-Liquid-Glass-Brand.zip) · [完整素材包](https://github.com/tylevnovik/gpui-liquid-glass/releases/download/v0.3.0/GPUI-Liquid-Glass-Film.zip)

按住镜片，让它慢慢经过一个字母，再快速反向拖动。切到底部的网格，把折射调到零再调回来。Direct3D 11 渲染器在同一个窗口内采样已经画好的像素。玻璃下面的内容会弯折，最后绘制的按钮文字仍然清晰。

## 直接运行

[下载 v0.3.0 ZIP](https://github.com/tylevnovik/gpui-liquid-glass/releases/download/v0.3.0/gpui-liquid-glass-v0.3.0-windows-x86_64.zip)，用 [SHA-256 文件](https://github.com/tylevnovik/gpui-liquid-glass/releases/download/v0.3.0/gpui-liquid-glass-v0.3.0-windows-x86_64.zip.sha256)核对压缩包，解压后直接运行。程序未做 Windows 代码签名，无需安装 Rust、登录账号或配置后端。

| 程序 | 可以体验什么 |
| --- | --- |
| `glass-playground.exe` | 在四种背景上拖动圆形、圆角方形和胶囊镜片，实时调整折射、模糊、高光、色散、刚度和阻尼。点 **Copy Rust** 复制参数。 |
| `files.exe` | 只读文件管理器。Ctrl+O 选择文件夹，Ctrl+F 实时筛选。支持六种排序、列表与网格、目录历史、隐藏项、文件统计及文本开头 4 KiB 的预览。 |
| `receipt_scanner.exe` | 拖入小票、粘贴图片或用示例数据，体验进度、取消与重试。识别过程在本地模拟。 |
| `ranked_bars.exe` | 用鼠标或 Tab 和回车选中排名行，查看长名称和零计数的排版。 |
| `quick_start.exe` | 一个窗口的最小示例。先预览背景，再点 **Apply** 应用。 |

默认跟随 Windows 动画与透明度设置。若松手时直接归位，在右侧打开 **Animate** 体验回弹。高对比度或系统关闭透明效果时会使用实色控件。进入 **Controls** 可以试用四种预设、切换外观，也可以暂存本次会话的参数。

## 在 Components 里试用 59 页交互示例

[观看 30 秒原生演示](docs/media/playground.mp4) · [镜片动图](docs/media/lens.webp) · [查看静态画面](docs/media/playground.png) · [了解录制方式](docs/verification.md#reproduce-the-readme-film)

打开 `glass-playground.exe`，点 **Components**。按 **Ctrl+F** 搜索控件名、UIKit 类名或用途，回车打开首项。右上角的回转箭头可以重置当前示例，**Copy Rust** 复制用法。[控件对照表](docs/uikit.md)把每一页都链接到 Rust 源码。

![悬浮检查器跟随当前画面更新，拖动面板后仍能切换画面并评分](docs/media/inspector.png)

[观看组件演示](docs/media/components.mp4) · [连续色谱](docs/media/spectrum.png) · [玻璃融合](docs/media/joined.png) · [中文指标解释](docs/media/p99.png) · [分组柱状图](docs/media/components.png)

| 搜索词 | 值得试试的交互 |
| --- | --- |
| `UIGlassContainerEffect` | 拖动 Button gap，让三个按钮分开再融合。点亮爱心，切换场景。 |
| `UIColorWell` | 打开 Spectrum 拖动取色。把一个色井拖到另一个上面，让两端颜色一致。 |
| `P99` | 展开菜单看右侧的中文解释。选 P50，观察新值收回按钮，图表留在原位。 |
| `UISheetPresentationController` | 把面板从半高拖到全高。比较点 Done 和按 Esc 的结果。 |
| `Inspector` | 拖动面板，切换风景和星级。聚焦标题后按 Home 复位。 |

### 从工作台抽出的组件

[工作台组件指南](docs/gallery.md)列出了 12 组示例的数据状态和交互约定。所有示例都用本地样例数据。

- **导航与输入**　在 Pagination 里点 Jump，输入全角 `１２` 再按 ↑ 和回车。试试拖到另一页、按 Esc 取消。Autocomplete 可以输入 Japan，选中 Osaka 后点标签移除。Form 有校验，Action menu 允许连续执行同一条命令。
- **信息组织**　在 Data table 展开一行后切换列组。Split view 的两栏可以独立滚动。Window shell 能收起真实侧栏、搜索收藏并返回上层。Empty state 提供三种可操作的空状态。
- **图形与数据**　在 Charts 切换折线、分组柱和热力图。Graph view 支持悬停查看连线、按方向键移动和回车选点。Metric cards 可以改变统计周期，Timeline 可以展开事件并倒序查看。

**Web view** 可以用本机的 WebView2 Runtime 阅读内置 HTML。没有该运行时也可以使用原生阅读模式。应用不需要 HTML 时可在依赖中设置 `default-features = false`。

## 从源码开发

使用 Windows x64、稳定版 Rust MSVC 工具链、Visual Studio C++ 生成工具，以及带 `fxc.exe` 的 Windows SDK。

```powershell
git clone https://github.com/tylevnovik/gpui-liquid-glass.git
cd gpui-liquid-glass
cargo run --locked --release
cargo run --locked --example quick_start
cargo run --locked --example workspace
cargo run --locked --example settings
cargo run --locked --example planner
cargo run --locked --example files -- .
cargo run --release --locked --example receipt_scanner
cargo run --locked --example ranked_bars
```

### 交给 Agent 做一个页面

按最难的交互选模板。跨筛选合计、按日期排程和冲突替换用 [planner](examples/planner/main.rs)，独立收藏和阅读用 [workspace](examples/workspace/main.rs)，草稿、预览和确认放弃用 [settings](examples/settings/main.rs)。省略模板参数会生成最小的 quick 示例。四种模板和生成器随 v0.3.0 源码提供，便携包里有 Playground 和四个编译好的演示程序。[中文任务指南](docs/agent.zh-CN.md) · [可编译的验收示例](docs/acceptance.md)

![设计周双日排程，已选场次和时长在筛选后仍然可见](docs/media/planner.png)

```powershell
python -B scripts/find-ui.py 确认替换 --limit 1
./scripts/new-app.ps1 ../my-glass-app -Name my-glass-app -Template planner -Chinese
cargo run --manifest-path ../my-glass-app/Cargo.toml
../my-glass-app/check.ps1 -Native
```

排程模板默认中文。其余模板加 `-Chinese` 即可切换控件文案，应用数据需另行替换。已有应用请看[接入说明](docs/integration.md)。需要在使用方的 Cargo 工作区根清单里指定 `gpui_renderer_d3d11` 补丁。当前以源码仓库分发，固定使用 GPUI Kit 1.1.0 和渲染器 0.3.0，光学效果仅验证了 Windows D3D11。

[性能实测](docs/performance.md)区分了界面构建时间、背景复制字节数、矩形绘制次数和截图回读时间。用 `GLASS_CHECK_BACKDROP=1` 能对同一帧执行两次绘制，逐像素复核合并后的画面。使用这项检查时不要采信耗时。

## 不带历史上下文的复用测试

[电影节选片盲测](docs/blind-study.zh-CN.md)中，低推理档 Agent 只改了阅读器的数据。它交出了能搜索和收藏的双栏应用，漏掉了日期、合计和冲突处理。现在 `-Native` 单独检查模板。实现业务后填入 `acceptance.json`，运行 `./check.ps1 -Delivery` 核对应用自己的测试与本次截图。仍需逐项检查原始需求。

另一位编码代理只拿到独立仓库里的库、入门示例和文档，没有继承之前的对话。它用公开接口完成了[文件管理器](examples/files/README.md)，没有改动组件库。测试中发现的输入框清空、虚拟列表和多尺寸截图问题，后来写进了[组件指南](docs/components.md)和[验收记录](docs/agent-review.md)。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/media/files-dark.png">
  <img alt="文件管理器的合成目录，包含左侧分类、文件网格和右侧详情" src="docs/media/files-light.png" width="100%">
</picture>

[浅色网格](docs/media/files-light.png) · [深色列表](docs/media/files-dark.png) · [原生窗口回放](examples/files/replay.rs)

## 小窗口里的文件拖放

[小票扫描示例](examples/receipt_scanner/README.md)把自定义标题栏、等宽图标标签和文件拖放区放进最小为 440 × 488 的窗口。点 **Try sample** 就能体验进度反馈、取消和重试。示例在本地模拟扫描结果，只检查所选文件的扩展名，不读取文件内容，也不会打开摄像头。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/media/receipt-dark.png">
  <img alt="小票扫描示例，海湾插画上方的玻璃面板包含照片、相机和手动输入三个标签" src="docs/media/receipt-light.png" width="100%">
</picture>

[白天](docs/media/receipt-light.png) · [夜晚](docs/media/receipt-dark.png) · [原生窗口回放](examples/receipt_scanner/replay.rs) · [插画许可](examples/receipt_scanner/assets/LICENSE)

## 小卡片里的计数排名

[计数排名示例](examples/ranked_bars.rs)保留了名称过长和计数为零的分组。点行或用 Tab 和回车选中后，卡片下方会显示选中的分组。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/media/ranked-dark.png">
  <img alt="五个分组的计数条与右侧对齐的数字" src="docs/media/ranked.png" width="680">
</picture>

## 阅读源码

- [渲染器](vendor/gpui_renderer_d3d11/README.md)说明了窗口内取样、绘制顺序、遮罩和边缘采样范围。
- [形变与弹簧](src/motion/liquid.rs)和[菜单动效](src/motion/menu.rs)分别管理跟手、回弹及菜单宽高和厚度的变化。
- [组件用法](docs/components.md)涵盖按钮、工具栏、侧边栏、选择器、开关、滑块、输入、通知和对话框。
- [设计规范](docs/design.md)和[调参记录](docs/tuning.md)保留尺寸、层级、试错和参数选择的原因。
- [验证说明](docs/verification.md)给出了测试、原生截图和录制命令。常规构建的背景取样在显卡内完成，`capture` 功能只用于测试和录制。

## 许可

采用 [Apache-2.0](LICENSE)。项目包含修改后的 [GPUI 渲染器](vendor/gpui_renderer_d3d11/LICENSE-APACHE)。图标由 GPUI Kit Assets 提供，详见 [NOTICE](NOTICE) 和 [Lucide、Feather 许可](docs/LICENSE-LUCIDE)。本项目与 Apple 无隶属关系。
