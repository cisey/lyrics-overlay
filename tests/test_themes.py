import unittest
from test_core import lo


class TestThemePalettes(unittest.TestCase):
    def test_theme_ids_and_shape(self):
        old = {"dark", "amoled", "midnight", "blue", "forest", "sunset", "neon", "light", "paper"}
        new = {"mist", "sage", "lavender", "rose"}
        self.assertEqual(set(lo.THEMES), old | new)
        self.assertEqual(set(k for k, t in lo.THEMES.items() if t.get("light")), {"light", "paper"} | new)
        self.assertEqual(len(set(lo.THEMES[k]["accent"] for k in new)), 4)
        self.assertEqual(len(set(lo.THEMES[k]["bg"] for k in new)), 4)

    def test_light_text_controls_and_lyric_contrast(self):
        for name, theme in lo.THEMES.items():
            if not theme.get("light"):
                continue
            for fg, bg in (("text", "top"), ("text", "entry"), ("text", "button"),
                           ("text", "button_active"), ("info", "top"), ("info", "bg")):
                with self.subTest(theme=name, fg=fg, bg=bg):
                    self.assertGreaterEqual(lo.contrast_ratio(theme[fg], theme[bg]), 4.5)
            for color in lo.COLORS:
                for transparent in (False, True):
                    bg = "#ffffff" if transparent else theme["bg"]
                    with self.subTest(theme=name, color=color, transparent=transparent):
                        values = [lo.lyric_color(theme, color, d, transparent) for d in range(3)]
                        self.assertGreaterEqual(lo.contrast_ratio(bg, values[0]), 4.5)
                        self.assertGreaterEqual(lo.contrast_ratio(bg, values[1]), 5.5)
                        self.assertGreaterEqual(lo.contrast_ratio(bg, values[2]), 4.5)
                        self.assertGreater(lo.contrast_ratio(bg, values[1]), lo.contrast_ratio(bg, values[2]))

    def test_dark_rendering_and_color_choices_unchanged(self):
        for theme in lo.THEMES.values():
            if theme.get("light"):
                continue
            for color, (_, dark, _) in lo.COLORS.items():
                for transparent in (False, True):
                    self.assertEqual(lo.lyric_color(theme, color, 0, transparent),
                                     theme["accent"] if dark is None else dark)
                    for dist in (1, 2):
                        if transparent:
                            expected = lo.mix_colors("#000000", theme["text"], 0.85 if dist == 1 else 0.6)
                        else:
                            expected = lo.mix_colors(theme["bg"], theme["passive"], 1.0 if dist == 1 else 0.6)
                        self.assertEqual(lo.lyric_color(theme, color, dist, transparent), expected)


if __name__ == "__main__":
    unittest.main()
