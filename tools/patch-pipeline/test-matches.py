"""Synthetic responses only, no network or developer credentials."""
import tempfile
import unittest
from pathlib import Path
import matches as m


def example(mid):
    people = [{"teamPosition": m.ROLES[i % 5], "teamId": 100 if i < 5 else 200,
               "championId": key} for i, key in enumerate(sorted(m.KEYS)[:10])]
    return {"metadata":{"matchId":mid}, "info":{"mapId":11,"gameType":"MATCHED_GAME",
            "queueId":420,"gameDuration":1800,"gameVersion":"16.24.1","participants":people}}


class Tests(unittest.TestCase):
    def test_skip(self):
        for key,value in [("queueId",430),("gameVersion","16.23.1"),("gameDuration",200)]:
            obj=example("EUW1_1")
            obj["info"][key]=value
            self.assertEqual(m.project(obj,"EUW1_1"),[])
        obj=example("EUW1_1")
        obj["info"]["participants"][0]["teamPosition"]="JUNGLE"
        self.assertFalse(m.project(obj,"EUW1_1"))

    def test_throttle_and_cache(self):
        db=m.connect(":memory:")
        t=[0]
        calls=[]
        def wait(seconds):
            t[0]+=seconds
        def fetch(region,mid):
            calls.append(t[0])
            return (None,17) if len(calls)==1 else (example(mid),0)
        def run(mid):
            return m.collect(db,"EUROPE",mid,fetch,lambda:t[0],wait)
        self.assertEqual(run("EUW1_1"),run("EUW1_1"))
        self.assertEqual(calls,[0,17])
        for i in range(2,110):
            run("EUW1_"+str(i))
        self.assertTrue(all(b-a>=1.25 for a,b in zip(calls,calls[1:])))
        self.assertTrue(all(b-a>120 for a,b in zip(calls,calls[100:])))
        with self.assertRaises(ValueError):
            run("NA1_999")
        db.close()

    def test_minimum_and_backup(self):
        with tempfile.TemporaryDirectory() as work:
            p=Path(work)/"matches.pack"
            rows=[m.project(example("EUW1_1"),"EUW1_1")]*100
            m.export(p,"EUROPE",rows)
            original=p.read_bytes()
            with self.assertRaises(ValueError):
                m.export(p,"EUROPE",rows[:99])
            m.export(p,"EUROPE",rows)
            self.assertEqual(p.with_suffix(".previous").read_bytes(),original)


if __name__=="__main__":
    unittest.main()
