# 从应用需求到可核对的证据 · Application checks

[中文任务指南](agent.zh-CN.md) · [Agent guide](agent.md) · [Native replay](verification.md)

把任务拆成可观察的结果。先写最容易出错的一项，运行测试，看到预期的失败后补实现。核对所有要求，包括容易被模板掩盖的业务规则和文字。模板自带示例可用于学习，交付时要有针对新应用的断言。

Write one observable outcome per requirement. Start with the rule most likely to fail. Run its test before implementing a missing behavior. Check the result and failure paths in the real UI. Review the original brief again before handoff.

| 场景 / Flow | 动作 / Action | 先检查状态 / Check state | 再看画面 / Inspect |
| --- | --- | --- | --- |
| [安排 / Planner](../examples/planner/model.rs) | 两项首尾相接，选择横跨它们的第三项 | 确认前与取消后都保留两项，确认只替换相交项 | [decision 和 replaced](../examples/planner/replay.rs) 的完整名单和合计 |
| [阅读 / Reader](../examples/workspace/model.rs) | 移除最后一个收藏再清除筛选 | 收藏数为零，全部视图恢复同名条目的不同 ID | [empty 和 recovered](../examples/workspace/replay.rs) 的恢复操作与焦点 |
| [设置 / Settings](../examples/settings/model.rs) | 改草稿，发起放弃并取消 | 已生效值不变，草稿保留，Ctrl+S 只提交一次 | [confirm 和 applied-solid](../examples/settings/replay.rs) 的按钮、预览与实色回退 |

## 可直接运行的例子 · Copyable example

在库目录打开 PowerShell。下例使用原始设计周数据，测试脚本也会编译这段代码。已有项目直接进入工程，保留自己的测试，替换动作、数据和预期值。

Run from the library checkout with a fresh destination. This example assumes the sample program. For an existing app, adapt the actions and expectations to its own data and preserve existing tests.

```powershell
./scripts/new-app.ps1 ../agenda -Template planner -Name agenda
Set-Location ../agenda
./check.ps1 -Native
```

1. 生成器已经接入 `src/acceptance.rs`。将下面的测试放入该文件。只导入需要的类型，`use super::*` 可能引入 GPUI 的同名测试宏。

   Put the following in `src/acceptance.rs`. The generator registers this test module. Import types explicitly to avoid shadowing Rust's test attribute.

```rust
use crate::content::{DAYS, SESSIONS};
use crate::model::Agenda;

#[test]
fn opening_session_survives_a_filter() {
    let mut plan = Agenda::new(SESSIONS, DAYS.len()).unwrap();
    let first = plan.selected().unwrap();
    plan.toggle();
    plan.query = "missing-entry".into();
    plan.filter();
    assert!(plan.selected().is_none());
    assert!(plan.contains(first));
    assert_eq!(plan.minutes, u32::from(first.duration()));
}
```

2. 在 [src/replay.rs](../examples/planner/replay.rs) 里找到 `frame("decision", cx)?` 和 `frame("replaced", cx)?` 前的断言。前者检查筛选后的总量，后者检查被替换的 ID。新增动作要先用 `click` 或 `key` 触发，再用 `ensure!` 检查真实状态，最后用 `frame` 保存图像。

   Inspect the assertions before the two frames in the [sample replay](../examples/planner/replay.rs). For a new behavior, dispatch real input, assert the changed and unchanged records, then save the frame. The two named frames require a first-day overlap across two compatible neighbors. Keep that fixture or adapt both the replay and the evidence names.

3. 把以下数组写到工程根目录的 `acceptance.json`。完整测试名可从 `cargo test` 输出复制。图片只写文件名主体，省去目录和扩展名。

   Save this array in `acceptance.json`. Copy the exact name printed by `cargo test` and use the PNG stem without path or extension. At least one test must be specific to this application.

```json
[
  {
    "expect": "Filtering preserves the total, even when a conflict is awaiting a decision",
    "test": "acceptance::opening_session_survives_a_filter",
    "frame": "decision"
  },
  {
    "expect": "One confirmation replaces both overlapping entries",
    "test": "model::tests::touching_slots_fit_and_only_confirmation_replaces_both",
    "frame": "replaced"
  }
]
```

4. 格式化后运行交付检查。打开新目录内的 `evidence.json` 和图片，逐条对照原始需求。缺失的动作和未实测的配置要单列说明。

   Run these commands. Inspect the images and `evidence.json` in the new captures directory. Review every requirement, including any that have no entry yet.

```powershell
cargo fmt
./check.ps1 -Delivery
```

## 每条命令能说明什么 · Scope

| 命令 | 范围 / Evidence |
| --- | --- |
| `./check.ps1` | 依赖、渲染器、格式、编译、测试、Clippy。Source checks can run without a desktop. |
| `./check.ps1 -Native` | 另跑模板流程并检查新截图。Starter smoke test. Quick captures two sizes only. |
| `./check.ps1 -Delivery` | 实际运行测试和原生回放，检查声明的测试已通过、本次对应 PNG 存在且文件头有效。Checks the named tests and fresh PNG headers, then writes the evidence map. |

空数组、仅引用原始模板测试、缺失或忽略的测试、从旧目录借图都会失败。检查器不能判断文本是否描述了真实断言、截图是否美观、需求是否遗漏。核对时打开图片，重走取消、恢复和再次提交，用真实窗口判断拖动与弹动。

The checker rejects empty or starter-only lists, unrun tests, ignored tests and stale frame references. It cannot infer omitted requirements or judge whether the assertions and images prove a claim. Review those by hand. Use a foreground window to judge motion.
