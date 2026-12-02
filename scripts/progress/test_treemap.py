import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from treemap import is_measured


def test_measured_cells_count_as_verified():
    assert is_measured("✅ measured 2026-12-02: vanilla-guild-text.json width 80")
    assert is_measured("✅; measured against reference dump vanilla-dm.json")
    assert not is_measured("✅")
    assert not is_measured("✅ coded, not measured")


if __name__ == "__main__":
    test_measured_cells_count_as_verified()
