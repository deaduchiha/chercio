import hashlib
import importlib.util
from pathlib import Path
import tempfile
import unittest

SPEC = importlib.util.spec_from_file_location("builds", Path(__file__).with_name("builds.py"))
builds = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(builds)


def make_match(mid="EUW1_12345", duration=1800, remake=False, queue=420):
    players = []
    # Team 1 has Talon Jungle (91) and Team 2 has Talon Mid (91) to test role separation
    entries = [
        (266, "TOP", 6610, 2517, 3053, 3047, 8010, 8400, True),
        (91, "JUNGLE", 3179, 6699, 2520, 3009, 8021, 8300, True),
        (103, "MIDDLE", 3118, 4645, 3089, 3020, 8112, 8200, True),
        (145, "BOTTOM", 6672, 3124, 3115, 3006, 8008, 8300, True),
        (12, "UTILITY", 3190, 3109, 2524, 3047, 8439, 8300, True),
        (516, "TOP", 3068, 2502, 6665, 3047, 8437, 8300, False),
        (64, "JUNGLE", 6692, 3071, 6333, 3047, 8010, 8300, False),
        (91, "MIDDLE", 6698, 3142, 6694, 3158, 8112, 8200, False),
        (51, "BOTTOM", 6676, 3031, 2523, 3006, 8021, 8200, False),
        (497, "UTILITY", 3190, 3050, 3107, 3047, 8465, 8300, False),
    ]
    for idx, (cid, pos, i0, i1, i2, boots, ks, sec_tree, win) in enumerate(entries):
        players.append(
            {
                "championId": cid,
                "teamPosition": pos,
                "win": win,
                "gameEndedInEarlySurrender": remake if idx == 0 else False,
                "item0": i0,
                "item1": i1,
                "item2": i2,
                "item3": boots,
                "item4": 0,
                "item5": 0,
                "perks": {
                    "styles": [
                        {"style": 8000, "selections": [{"perk": ks}]},
                        {"style": sec_tree, "selections": []},
                    ]
                },
            }
        )
    return {
        "metadata": {"matchId": mid},
        "info": {
            "queueId": queue,
            "mapId": 11,
            "gameType": "MATCHED_GAME",
            "gameVersion": "16.24.123.456",
            "gameDuration": duration,
            "participants": players,
        },
    }


class TestBuildsPipeline(unittest.TestCase):
    def test_project_accepts_valid_and_rejects_invalid(self):
        valid = {3179, 6699, 2520, 6698, 3142, 6694, 6672, 3124, 3115}
        recs = builds.project_builds(make_match(), "EUW1_12345", valid)
        self.assertEqual(len(recs), 3)  # Talon JG, Kai'Sa Bot, Talon Mid
        # Talon Jungle preserves exact order, boots, 3rd item, keystone, and secondary tree
        self.assertEqual(recs[0], [91, 1, 8021, 8300, [3179, 6699, 2520], 3009, 1])
        self.assertEqual(recs[1], [145, 3, 8008, 8300, [6672, 3124, 3115], 3006, 1])
        self.assertEqual(recs[2], [91, 2, 8112, 8200, [6698, 3142, 6694], 3158, 0])

        self.assertEqual(builds.project_builds(make_match(remake=True), "EUW1_12345", valid), [])
        self.assertEqual(builds.project_builds(make_match(duration=600), "EUW1_12345", valid), [])
        self.assertEqual(builds.project_builds(make_match(queue=450), "EUW1_12345", valid), [])

    def test_export_writes_verified_checksum_and_sorted_rows(self):
        valid = {3179, 6699, 2520, 6698, 3142, 6694}
        sample = [builds.project_builds(make_match(), "EUW1_12345", valid)]
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp) / "builds.pack"
            builds.export_builds(out, "EUROPE", sample)
            lines = out.read_text().splitlines()
            checksum, body_lines = lines[0], lines[1:]
            body = ("\n".join(body_lines) + "\n").encode()
            self.assertEqual(checksum, hashlib.sha256(body).hexdigest())
            self.assertEqual(body_lines[0], "CHERCIO_BUILDS2 16.24 EUROPE 1")
            self.assertEqual(body_lines[1], "91 1 1 3179 6699 2520 3009 8021 8300")
            self.assertEqual(body_lines[2], "91 2 1 6698 3142 6694 3158 8112 8200")


if __name__ == "__main__":
    unittest.main()
