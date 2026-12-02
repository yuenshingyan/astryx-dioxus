"""Check fresh Stack pattern pixels or localize the archived residuals (read-only)."""
import argparse
from collections import Counter
import hashlib
import json
from pathlib import Path

from stack_patterns import ROOT, difference, png


def verified_path(directory, shot):
    path = directory / shot["path"]
    assert hashlib.sha256(path.read_bytes()).hexdigest() == shot["sha256"], path
    return path


def compare_fresh(directory, published, actual):
    # The published deployment is not the pinned React build. Compare only the
    # two assigned patterns in the captured environment, allowing no new drift.
    print(f'Fresh {actual["browser"]}; published {published["browser"]}', flush=True)
    for name, maximum in (("directions", 0), ("fill", 1)):
        reference, rendered = published["cases"][name], actual["cases"][name]
        assert rendered["clip"] == reference["clip"], (name, rendered["clip"], reference["clip"])
        result = difference(
            verified_path(ROOT, reference["screenshot"]),
            verified_path(directory, rendered["screenshot"]),
        )
        print(f"{name}: {json.dumps(result)}", flush=True)
        assert result["maxChannelError"] <= maximum, (name, maximum, result)


def contains(box, x, y):
    left, top, width, height = box
    return left <= x < left + width and top <= y < top + height


def neighborhood(image, x, y, width, height):
    return {
        image[3 * (row * width + column)]
        for row in range(max(0, y - 1), min(height, y + 2))
        for column in range(max(0, x - 1), min(width, x + 2))
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("capture", nargs="?", type=Path, default=ROOT / "stack-raster")
    parser.add_argument("--fresh", action="store_true", help="Compare fresh Directions and Fill captures")
    args = parser.parse_args()
    published = json.loads((ROOT / "stack-published.json").read_text())
    actual = json.loads((args.capture / "measurements.json").read_text())
    assert actual["viewport"] == published["viewport"]
    assert actual["sourceCapture"] == published["capturedAt"]
    if args.fresh:
        compare_fresh(args.capture, published, actual)
        return
    assert actual["browser"] == published["browser"]
    expected = {
        "directions": {},
        "alignment": {"astryx-button__label": 138, "astryx-button": 72},
        "fill": {"astryx-button__label": 138, "astryx-avatar-fallback": 156},
    }
    for name, counts in expected.items():
        reference, rendered = published["cases"][name], actual["cases"][name]
        assert rendered["clip"] == reference["clip"], name
        width, height, original = png(verified_path(ROOT, reference["screenshot"]))
        actual_width, actual_height, image = png(verified_path(args.capture, rendered["screenshot"]))
        assert (width, height) == (actual_width, actual_height), name
        regions = Counter()
        for index in range(0, len(original), 3):
            before, after = original[index:index + 3], image[index:index + 3]
            if before == after:
                continue
            y, x = divmod(index // 3, width)
            assert before == before[:1] * 3 and after == after[:1] * 3, (name, x, y)
            assert abs(before[0] - after[0]) == 1, (name, x, y)
            assert all(len(neighborhood(data, x, y, width, height)) > 1 for data in (original, image)), (name, x, y)
            owner = next((node["targets"][0] for node in reversed(rendered["nodes"])
                          if node["targets"] and contains(node["box"], x + 0.5, y + 0.5)), None)
            regions[owner] += 1
        assert regions == counts, (name, regions, counts)
        print(f"{name}: {sum(regions.values())} differing pixels; {dict(regions)}")


if __name__ == "__main__":
    main()
