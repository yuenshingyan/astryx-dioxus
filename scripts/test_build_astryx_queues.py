import unittest

from build_astryx_queues import ITEM_TOOLBAR_CHAT_STYLE, scope


class ScopeTests(unittest.TestCase):
    def test_shared_sheet_is_reserved_by_owners_not_referenced_components(self):
        tracked = {"src/chat/chat_composer_input.rs", "src/layout/layout_footer.rs"}
        styles = {ITEM_TOOLBAR_CHAT_STYLE: ".astryx-chat-composer-input, .astryx-layout-footer__inner {}"}
        chat = scope({"id": "ChatComposerInput", "kind": "component"}, tracked, styles)
        footer = scope({"id": "LayoutFooter", "kind": "component"}, tracked, styles)
        self.assertIn(ITEM_TOOLBAR_CHAT_STYLE, chat)
        self.assertNotIn(ITEM_TOOLBAR_CHAT_STYLE, footer)

    def test_class_prefix_does_not_claim_other_component_styles(self):
        selector = "assets/styles/components/selector.css"
        extra = "assets/styles/components/complex-selector.css"
        styles = {selector: ".astryx-selector__label {}", extra: ".astryx-selector-option {}"}
        paths = scope({"id": "Selector", "kind": "component"}, {"src/selector/component.rs"}, styles)
        self.assertIn(selector, paths)
        self.assertNotIn(extra, paths)


if __name__ == "__main__":
    unittest.main()
