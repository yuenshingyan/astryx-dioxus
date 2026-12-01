import unittest

from build_astryx_closure_queues import AGENTS, MAX_REQUIREMENTS, generate


def entry(ident, count=0):
    return {"id": ident, "title": ident, "kind": "component", "open": True,
            "tasks": [{"id": f"{ident}:{i:02}", "text": f"Check feature {i}."}
                      for i in range(1, count + 1)]}


class ClosurePlanTests(unittest.TestCase):
    def plan(self, entries, previous=None):
        return generate(entries, {item["id"]: "agent-02" for item in entries},
                        previous or {agent: [] for agent in AGENTS}, set(), {}, "", "fixture")

    def test_requirements_are_bounded_and_kept_under_their_existing_owner(self):
        queues = self.plan([entry("TableHeader", 10)])
        tasks = queues["agent-02"]
        self.assertTrue(all(len(task["requirements"]) <= MAX_REQUIREMENTS for task in tasks))
        self.assertEqual(sum(len(task["requirements"]) for task in tasks), 11)
        self.assertTrue(all(not queue for id_, queue in queues.items() if id_ != "agent-02"))
        self.assertIn("src/lib.rs", tasks[0]["paths"])
        self.assertIn("src/table/", tasks[0]["paths"])

    def test_center_has_separate_raster_manual_and_parent_reviews(self):
        tasks = self.plan([entry("Center")])["agent-02"]
        raster, speech, parent = tasks
        self.assertEqual(raster["requirements"], ["Center:raster"])
        self.assertNotIn("hold", raster)
        self.assertTrue(all(path.startswith(("docs/", "tests/")) for path in raster["paths"]))
        self.assertIn("manual screen-reader", speech["hold"])
        self.assertIn("hold", parent)

    def test_parent_review_cannot_start_while_details_are_unchecked(self):
        tasks = self.plan([entry("Calendar", 7)])["agent-02"]
        self.assertEqual([task["requirements"] for task in tasks if "hold" in task],
                         [["Calendar:05"], ["Calendar:parent"]])

    def test_regeneration_preserves_a_result_for_the_same_requirements_only(self):
        items = [entry("TableHeader", 7)]
        queues = self.plan(items)
        task = queues["agent-02"][1]
        task["result"] = {"state": "blocked", "reason": "Missing fixture."}
        regenerated = self.plan(items, queues)
        self.assertEqual(regenerated["agent-02"][1]["result"], task["result"])
        items[0]["tasks"].pop()
        regenerated = self.plan(items, queues)
        self.assertNotIn("result", regenerated["agent-02"][1])


if __name__ == "__main__":
    unittest.main()
