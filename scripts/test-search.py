"""Exercise the offline component finder, including the paths that agents open."""
import csv
import json
import os
import runpy
import subprocess
import sys
import unittest
from pathlib import Path

FINDER = Path(__file__).with_name("find-ui.py").resolve()
api = runpy.run_path(str(FINDER))


class ComponentSearch(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.index = api["catalog"]()

    def test_all_pages_link_to_the_method_and_are_searchable(self):
        titles = set()
        for page, _ in self.index:
            title = page["page"]
            self.assertNotIn(title, titles)
            titles.add(title)
            code = (api["ROOT"] / page["source"]).read_text(encoding="utf-8")
            self.assertIn(f"fn {page['function']}(", code.splitlines()[page["line"] - 1])
            method = api["method_source"](page)
            self.assertIn(method, code)
            self.assertTrue(method.endswith("    }"))
            for term in [title, *page["api"]]:
                hits = api["search"](self.index, term)
                self.assertIn(title, [p["page"] for p in hits[:3]], term)

    def test_first_result(self):
        for term, want in {
            "直方图": "Histogram", "HistogramBin": "Histogram",
            "DATA TABLE": "Data table", "能排序的表格": "Data table",
            "table sort": "Data table", "分页": "Pagination", "列表详情": "Split view",
            "确认框": "Alerts & notices", "搜索建议": "Autocomplete",
            "Tabs::icon_labels": "Segmented controls", "P99": "Pop-up & popover",
            "UISwitch": "Sliders & switches", "进度条": "Progress & gauges",
            "毛玻璃": "Visual effects", "GraphView": "Graph view",
            "指标卡选中": "Metric cards", "MetricCard::choice": "Metric cards",
            "展开行分隔线": "Data table", "DataTable::detail": "Data table",
            "拾色器": "Color wells", "色块跳动": "Color wells",
            "键帽": "Onscreen keyboard", "首尾行圆角": "Swipe & reorder",
            "滑块留白": "Segmented controls", "Tabs::in_toolbar": "Segmented controls",
            "图片圆角": "Image view", "步进器分界线": "Stepper & rating",
        }.items():
            with self.subTest(term=term):
                self.assertEqual(api["search"](self.index, term)[0]["page"], want)

    def test_first_match_for_the_recorded_queries(self):
        data = api["ROOT"] / "docs/measurements/2026-12-26-finder.csv"
        with data.open(encoding="utf-8", newline="") as file:
            cases = list(csv.DictReader(file))
        self.assertEqual(len({case["query"] for case in cases}), 30)
        for case in cases:
            term = case["query"]
            with self.subTest(term=term):
                self.assertEqual(api["search"](self.index, term)[0]["page"], case["expected"])

    def test_application_links_resolve_to_the_handler_and_replay(self):
        flows = [page["flow"] for page, _ in self.index if "flow" in page]
        self.assertEqual(len(flows), len(api["FLOWS"]))
        for flow in flows:
            at = (api["ROOT"] / flow["source"]).read_text(encoding="utf-8").splitlines()
            self.assertIn("fn " + flow["function"] + "(", at[flow["line"] - 1])
            replay = (api["ROOT"] / flow["replay"]).read_text(encoding="utf-8").splitlines()
            self.assertTrue(replay[flow["replay_line"] - 1].strip())
        entry = api["search"](self.index, "确认替换")[0]["flow"]
        self.assertEqual((entry["template"], entry["function"]), ("planner", "toggle"))

    def test_redirected_output_is_utf8(self):
        result = subprocess.run(
            [sys.executable, "-B", str(FINDER), "FontPicker", "--limit", "1"],
            env={**os.environ, "PYTHONIOENCODING": "gbk"}, capture_output=True, timeout=15,
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("↑ or ↓", result.stdout.decode("utf-8"))

    def test_machine_output_and_missing_input(self):
        def run(*args):
            return subprocess.run([sys.executable, "-B", str(FINDER), *args], capture_output=True,
                                  cwd=FINDER.parent, check=False, timeout=15)
        full = run("--all", "--json")
        self.assertEqual(full.returncode, 0, full.stderr)
        self.assertEqual(json.loads(full.stdout), [e[0] for e in self.index])
        top = run("菜单", "--limit", "1", "--json")
        self.assertEqual(len(json.loads(top.stdout)), 1)
        method = json.loads(run("表格", "--code", "--json").stdout)
        self.assertEqual(len(method), 1)
        self.assertIn("DataTable::new(", method[0]["code"])
        self.assertEqual(run("--all", "--code").returncode, 2)
        unknown = run("zzunknowncontrolxyz", "--json")
        self.assertEqual(unknown.returncode, 1)
        self.assertEqual(json.loads(unknown.stdout), [])
        self.assertEqual(run("--limit", "0", "Slider").returncode, 2)
        self.assertEqual(run().returncode, 2)


if __name__ == "__main__":
    unittest.main()
