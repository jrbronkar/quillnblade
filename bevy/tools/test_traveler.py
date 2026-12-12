"""Verify the runtime traveler exports using only the Python standard library."""
import json
import struct
import unittest
from pathlib import Path

FIXTURE = Path(__file__).resolve().parents[1] / "assets" / "characters"


class TravelerContract(unittest.TestCase):
    def test_sprite_strip(self):
        for name in ("traveler", "sable", "tern", "bram", "mira"):
            with self.subTest(name=name):
                self.check_strip((FIXTURE / f"{name}.png").read_bytes())

    def check_strip(self, data):
        self.assertEqual(data[:8], b"\x89PNG\r\n\x1a\n")
        self.assertEqual(struct.unpack_from(">IIBB", data, 16), (216, 22, 8, 6))

    def test_model_pose_timeline_and_palette(self):
        for name in ("traveler", "sable", "tern", "bram", "mira"):
            with self.subTest(name=name):
                self.check_model((FIXTURE / f"{name}.glb").read_bytes())

    def check_model(self, data):
        self.assertEqual(struct.unpack_from("<4sII", data), (b"glTF", 2, len(data)))
        size, tag = struct.unpack_from("<I4s", data, 12)
        self.assertEqual(tag, b"JSON")
        spec = json.loads(data[20:20 + size])
        self.assertEqual(len(spec["scenes"]), 1)
        self.assertEqual(len(spec["animations"]), 1)
        self.assertTrue(spec["animations"][0]["channels"])
        for sampler in spec["animations"][0]["samplers"]:
            track = spec["accessors"][sampler["input"]]
            self.assertEqual(track["min"], [0])
            self.assertAlmostEqual(track["max"][0], 1.1, places=5)
        materials = {mat["name"]: mat["pbrMetallicRoughness"]["baseColorFactor"]
                     for mat in spec["materials"]}
        for name, rgb in (("Ochre", (208, 152, 54)), ("River", (47, 161, 157))):
            for baked, channel in zip(materials[name], rgb):
                self.assertAlmostEqual(baked, ((channel / 255 + .055) / 1.055) ** 2.4,
                                       places=5)


if __name__ == "__main__":
    unittest.main()
