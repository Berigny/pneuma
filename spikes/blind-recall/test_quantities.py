import unittest

from quantities import measurement


class Quantities(unittest.TestCase):
    def test_volume_and_case(self):
        for text in ("seven litres", "Seven Litres", "SEVEN LITRES", "1 litre",
                     "7 ml", "42 mL", "0 L", "nine liters", "twenty-one millilitres"):
            with self.subTest(text=text):
                self.assertIs(measurement("mug capacity", text), True)

    def test_other_dimensions(self):
        for field, text in (("shelf width", "one metre"), ("paper weight", "80 gsm"),
                            ("tray depth", "3 cm"), ("mat thickness", "three millimetres"),
                            ("bag mass", "20 kg"), ("cart capacity", "sixty sheets"),
                            ("marker count", "ninety nine pieces")):
            with self.subTest(field=field):
                self.assertIs(measurement(field, text), True)

    def test_whole_expression_and_bounds(self):
        for text in ("7", "1 litres", "four litre", "7ml", "7.5 L", "1e1 L", "7 ML", "００７ ml",
                     "Several Litres", "seven litres now", "seven or nine litres", "about 3 litres",
                     "ninety zero litres", "ten litres?", "7-9 litres", "01 L", "10000 L",
                     "zero one litres", "seven\nlitres", "one hundred litres", "seven cups"):
            with self.subTest(text=text):
                self.assertIs(measurement("jug capacity", text), False)

    def test_dimension_is_checked(self):
        for field, text in (("badge colour", "Seven Litres"), ("tank capacity", "seven metres"),
                            ("tray depth", "three grams"), ("mat weight", "3 mm"),
                            ("cup size", "nine seats"), ("shelf height", "3 mL")):
            self.assertIs(measurement(field, text), False)

    def test_prior_measurements_and_descriptions(self):
        self.assertTrue(measurement("sieve size", "2¼ mm"))
        self.assertTrue(measurement("chart scale", "5⅜ cm"))
        self.assertFalse(measurement("chart scale", "2¼¼ cm"))
        self.assertIsNone(measurement("chair", "Three Legged"))

    def test_nonquantities_keep_their_existing_checks(self):
        for field, text in (("badge code", "Seven"), ("shirt size", "Small"),
                            ("card colour", "Dark Green"), ("locker code", "007"), ("bowl capacity", None)):
            self.assertIsNone(measurement(field, text))
