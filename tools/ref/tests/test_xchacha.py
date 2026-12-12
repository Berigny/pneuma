"""tools/ref/xchacha.py against the published vectors: RFC 8439 section
2.8.2, and draft-irtf-cfrg-xchacha-03 sections 2.2.1 and A.3.1."""

import unittest

from ref import xchacha

KEY = bytes(range(0x80, 0xA0))
AAD = bytes.fromhex("50515253c0c1c2c3c4c5c6c7")
TEXT = (b"Ladies and Gentlemen of the class of '99: If I could offer you only one tip for the future, "
        b"sunscreen would be it.")


class Published(unittest.TestCase):
    def test_rfc8439_2_8_2(self):
        nonce = bytes.fromhex("070000004041424344454647")
        sealed = xchacha.seal(KEY, nonce, AAD, TEXT)
        self.assertEqual(sealed[:16].hex(), "d31a8d34648e60db7b86afbc53ef7ec2")
        self.assertEqual(sealed[-16:].hex(), "1ae10b594f09e26a7e902ecbd0600691")
        self.assertEqual(len(sealed), len(TEXT) + 16)
        self.assertEqual(xchacha.open_(KEY, nonce, AAD, sealed), TEXT)
        # The one-time Poly1305 key of the same section.
        self.assertEqual(xchacha.chacha20_block(KEY, 0, nonce)[:32].hex(),
                         "7bac2b252db447af09b67a55a4e955840ae1d6731075d9eb2a9375783ed553ff")

    def test_hchacha20_2_2_1(self):
        subkey = xchacha.hchacha20(bytes(range(32)), bytes.fromhex("000000090000004a0000000031415927"))
        self.assertEqual(subkey.hex(), "82413b4227b27bfed30e42508a877d73a0f9e4d58a74a853c12ec41326d3ecdc")

    def test_xchacha_a_3_1(self):
        nonce = bytes.fromhex("404142434445464748494a4b4c4d4e4f5051525354555657")
        sealed = xchacha.xseal(KEY, nonce, AAD, TEXT)
        self.assertEqual(sealed[:16].hex(), "bd6d179d3e83d43b9576579493c0e939")
        self.assertEqual(sealed[-16:].hex(), "c0875924c1c7987947deafd8780acf49")
        self.assertEqual(xchacha.xopen(KEY, nonce, AAD, sealed), TEXT)
        # The Poly1305 key the appendix lists.
        subkey = xchacha.hchacha20(KEY, nonce[:16])
        self.assertEqual(xchacha.chacha20_block(subkey, 0, b"\x00" * 4 + nonce[16:])[:32].hex(),
                         "7b191f80f361f099094f6f4b8fb97df847cc6873a8f2b190dd73807183f907d5")


class Refusals(unittest.TestCase):
    NONCE = bytes(24)

    def test_any_altered_byte_fails_to_open(self):
        sealed = xchacha.xseal(KEY, self.NONCE, AAD, b"abc")
        for i in range(len(sealed)):
            bad = bytearray(sealed)
            bad[i] ^= 1
            with self.assertRaises(xchacha.OpenError):
                xchacha.xopen(KEY, self.NONCE, AAD, bytes(bad))
        with self.assertRaises(xchacha.OpenError):
            xchacha.xopen(KEY, self.NONCE, AAD + b"x", sealed)
        with self.assertRaises(xchacha.OpenError):
            xchacha.xopen(KEY, self.NONCE, AAD, sealed[:15])

    def test_lengths_are_checked(self):
        for key, nonce in ((KEY[:31], self.NONCE), (KEY, self.NONCE[:23])):
            with self.assertRaises(ValueError):
                xchacha.xseal(key, nonce, b"", b"")

    def test_empty_and_block_sized_texts_round_trip(self):
        for n in (0, 1, 15, 16, 63, 64, 65, 200):
            text = bytes(range(n % 256)) * (n // 256 + 1)
            text = text[:n]
            sealed = xchacha.xseal(KEY, self.NONCE, b"", text)
            self.assertEqual(xchacha.xopen(KEY, self.NONCE, b"", sealed), text)


if __name__ == "__main__":
    unittest.main()
