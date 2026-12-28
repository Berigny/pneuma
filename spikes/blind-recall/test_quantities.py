import os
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

    def test_quantities_cannot_be_colour_labels(self):
        for label in ("Several Litres", "Seven Pints", "Some Pints", "Seven Furlongs",
                      "Seven-Pints", "Seven  Litres", "Seven ML", "7ml", "Seven Gallons",
                      "Several litres", "A Litre", "Three Feet", "Litres"):
            with self.subTest(label=label):
                self.assertIs(measurement("badge colour", label), False)
        self.assertIsNone(measurement("badge colour", "Dark Green"))
        self.assertIsNone(measurement("cart", "Four Wheeled"))

    def test_compound_colours_need_positive_support(self):
        for value in ("A Furlong", "Single Furlong", "Twelve Leagues", "Vague Cubits",
                      "Two Red", "Bright Miles", "Dark Unknown", "One Hundred"):
            self.assertIs(measurement("badge colour", value), False)
        for value in ("Dark Green", "Navy Blue", "Burnt Orange", "Pale Grey", "Jet Black", "Off White", "Ice Blue"):
            self.assertIsNone(measurement("badge colour", value))

    def test_code_is_not_a_measurement(self):
        import chat_decision
        import delivery
        from scoped import Trial
        for value in ("7B", "007", "Seven", "12Z"):
            text = f"My locker code is {value}."
            rows = chat_decision.proposals([text], 1)
            answer = delivery.confirm("What is my locker code?", rows, ["0"], trial=Trial.COMBINED)
            self.assertEqual(answer["value"], value)
        self.assertIs(measurement("badge colour", "7B"), False)
        self.assertIs(measurement("vessel volume", "7B"), False)

    def test_title_case_cannot_override_an_invalid_measurement(self):
        for label in ("Several Litres", "Seven Pints", "Seven Widgets", "Several  Litres", "A Furlong", "Single Furlong"):
            with self.subTest(label=label):
                self.check_reads(label)

    def check_reads(self, label, post=None):
        from checked_read import Index, read, record
        from scoped import Trial
        texts = [f"My badge colour for Kite in Bay is {label}.",
                 "My mug capacity for Crane in Loft is seven litres."]
        index, pairs = Index(), []
        if post is None:
            for i, text in enumerate(texts):
                pair = (str(i), f"r{i}")
                index.record(pair, text)
                pairs.append(pair)

            def post(path, payload):
                ids = payload["selected"]
                return dict(available=len(texts), opened=len(ids),
                            records=[dict(id=key, text=texts[int(key)]) for key in ids])
        else:
            for text in texts:
                record(post, index, pairs, text, "Recorded.")
        for full in (True, False):
            for trial in (Trial.QUANTITIES, Trial.COMBINED):
                output, _, _, _ = read(post, "What is my badge colour for Kite in Bay?",
                                       index, pairs, complete=full, trial=trial)
                self.assertIsNone(output)

    if os.environ.get("PNEUMA_EARLY_TRIAL"):
        def test_reviewer_counterexamples_in_disposable_vaults(self):
            import early_chat
            for label in ("Several Litres", "Seven Pints", "A Furlong", "Single Furlong"):
                with early_chat.vault(os.environ["PNEUMA_EARLY_TRIAL"]) as post:
                    self.check_reads(label, post)
                    post("/end-session", {"session_id": "synthetic"})

    def test_nonquantities_keep_their_existing_checks(self):
        for field, text in (("badge code", "Seven"), ("shirt size", "Small"),
                            ("card colour", "Dark Green"), ("locker code", "007"), ("bowl capacity", None)):
            self.assertIsNone(measurement(field, text))
