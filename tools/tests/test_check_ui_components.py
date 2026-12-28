"""Tests of `tools/check_ui_components.py`."""

from pathlib import Path

import check_ui_components as ui

SOURCE = """
// egui::Button::new in a comment does not count
fn page(ui: &mut Ui) {
    ui.add(egui::Button::new("x"));
    ui.button("y");
    let c = Color32::from_rgb(1, 2, 3);
    let t = Color32::TRANSPARENT;
    ui.add_space(6.0);
    ui.label(RichText::new("z").size(9.5).color(c));
    ui.add_space(tokens::GAP);
}

#[cfg(test)]
mod tests {
    fn t(ui: &mut Ui) {
        ui.button("only a test");
    }
}
"""


def tree(tmp_path: Path, text: str = SOURCE) -> Path:
    for rel in (
        "crates/nord-gui/src/modern_ui/page.rs",
        "crates/nord-gui/src/modern_ui/components/chip.rs",
        "crates/nord-gui/src/modern_ui/page_tests.rs",
    ):
        path = tmp_path / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
    (tmp_path / "crates/nord-plugin/src").mkdir(parents=True)
    (tmp_path / "tools").mkdir()
    return tmp_path


def test_counts_only_app_code_outside_the_components(tmp_path: Path) -> None:
    page = "crates/nord-gui/src/modern_ui/page.rs"
    assert ui.count(tree(tmp_path)) == {
        (page, "widget"): 2,
        (page, "colour"): 1,
        (page, "size"): 2,
    }


def test_more_fails_and_fewer_asks_for_a_lower_baseline(tmp_path: Path) -> None:
    root = tree(tmp_path)
    assert ui.main(["--write"], root) == 0
    assert ui.main([], root) == 0
    page = root / "crates/nord-gui/src/modern_ui/page.rs"
    page.write_text(SOURCE.replace('ui.button("y");', 'ui.button("y");\n ui.button("w");'))
    assert ui.main([], root) == 1
    page.write_text(SOURCE.replace('ui.button("y");', ""))
    assert ui.main([], root) == 1
    assert ui.main(["--write"], root) == 0


def test_a_baseline_line_may_not_grow() -> None:
    old = ui.parse("2 widget a.rs\n# comment\n")
    assert ui.grown(old, ui.parse("1 widget a.rs\n")) == []
    assert ui.grown(old, ui.parse("3 widget a.rs\n1 size a.rs\n")) == [
        "a.rs: size 0 -> 1",
        "a.rs: widget 2 -> 3",
    ]
