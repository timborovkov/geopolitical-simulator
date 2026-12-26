"""Check data/economy-goods-buildings.json and write its tables into docs/economy-design.md.

Run without arguments to rewrite the tables, or with --check to fail when they are out of date.
"""

import json
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[1]
DATA = ROOT / "data/economy-goods-buildings.json"
PAGE = ROOT / "docs/economy-design.md"
# What a building makes that is not sold: capacity its owner uses.
CAPACITY = {
    "construction": "construction points",
    "trade": "trade capacity",
    "authority": "administration",
    "army": "army strength",
    "navy": "naval strength",
    "air": "air strength",
}
# Buildings that cannot exist at all without a technology.
LATE = {"nuclear_power", "wind_power", "chip_works"}
LIMITS = {
    "": "—",
    "arable": "arable land",
    "town": "people in towns",
    "border": "coast or border",
}
WEALTH = [5, 10, 20, 35, 50, 65, 90]


def load():
    data = json.loads(DATA.read_text(encoding="utf-8"))
    goods = {g["id"]: g for g in data["goods"]}
    jobs = {p["id"]: p for p in data["professions"]}
    makers = {}
    buyers = {}
    for b in data["buildings"]:
        bases = [m for m in b["methods"] if m["group"] == "base"]
        if bases[0]["needs"] and b["id"] not in LATE:
            raise ValueError(f"{b['id']}: the first method must need no technology")
        for m in b["methods"]:
            where = f"{b['id']}: {m['name']}"
            if (set(m["out"]) | set(m["uses"])) - set(goods) - set(CAPACITY):
                raise ValueError(f"{where} names an unknown good")
            if set(m["posts"]) - set(jobs):
                raise ValueError(f"{where} names an unknown profession")
            if m["group"] == "base":
                if sum(m["posts"].values()) != data["posts_per_level"]:
                    raise ValueError(f"{where} does not fill a level")
                if sum(m["out"].values()) <= sum(m["uses"].values()):
                    raise ValueError(f"{where} loses money at base prices")
            for g in (g for g, v in m["out"].items() if v > 0):
                makers.setdefault(g, []).append(b["name"])
            for g in (g for g, v in m["uses"].items() if v > 0):
                buyers.setdefault(g, []).append(b["name"])
    for n in data["needs"]:
        for g in n["goods"]:
            buyers.setdefault(g, []).insert(0, "Homes")
    for g in goods:
        if g not in makers or g not in buyers:
            raise ValueError(f"{g}: needs a maker and a buyer")
    return data, goods, jobs, makers, buyers


def some(names, most):
    names = list(dict.fromkeys(names))
    more = len(names) - most
    return ", ".join(names[:most]) + (f" and {more} more" if more > 0 else "")


def tables():
    data, goods, jobs, makers, buyers = load()

    def amounts(d):
        name = lambda g: goods[g]["name"].lower() if g in goods else CAPACITY[g]
        return ", ".join(f"{name(g)} {v / 10:g}" for g, v in d.items()) or "—"

    out = {}
    rows = [
        "| Good | Group | Unit | Base price, $ | Crosses borders | Made by | Bought by |",
        "|---|---|---|---:|---|---|---|",
    ]
    for g in goods.values():
        rows.append(
            f"| {g['name']} | {g['group']} | {g['unit']} | {g['price']:,} "
            f"| {'yes' if g['traded'] else 'no'} "
            f"| {some(makers[g['id']], 3)} | {some(buyers[g['id']], 4)} |"
        )
    out["goods"] = rows
    rows = [
        "| Building | Limit | Method | Makes | Uses | Posts | Technology |",
        "|---|---|---|---|---|---|---|",
    ]
    for b in data["buildings"]:
        limit = LIMITS.get(b["limit"], b["limit"].replace("deposit:", "deposit of ").replace("_", " "))
        first = True
        for m in b["methods"]:
            if m["group"] == "automation":
                continue
            posts = ", ".join(
                f"{jobs[p]['name'].split(' and ')[0].lower()} {n}" for p, n in m["posts"].items()
            )
            name = m["name"] if m["group"] == "base" else f"*Second line:* {m['name']}"
            rows.append(
                f"| {b['name'] if first else ''} | {limit if first else ''} | {name} "
                f"| {amounts(m['out'])} | {amounts(m['uses'])} | {posts or '—'} "
                f"| {m['needs'].replace('_', ' ') or '—'} |"
            )
            first = False
    out["buildings"] = rows
    rows = [
        "| Profession | Kind of work | Schooling needed, ‰ | Pay against a labourer |",
        "|---|---|---:|---:|",
    ]
    for p in jobs.values():
        pay = f"{p['pay'] / 800:.1f}" if p["pay"] else "—"
        rows.append(f"| {p['name']} | {p['kind']} | {p['schooling'] or '—'} | {pay} |")
    out["professions"] = rows
    rows = [
        "| Need | Goods that can meet it (usual share, %) | "
        + " | ".join(f"Wealth {w}" for w in WEALTH)
        + " |",
        "|---|---|" + "---:|" * len(WEALTH),
    ]
    for n in data["needs"]:
        can = ", ".join(f"{goods[g]['name'].lower()} {w}" for g, w in n["goods"].items())
        rows.append(f"| {n['name']} | {can} | " + " | ".join(f"{v:,}" for v in n["spend"]) + " |")
    sums = [sum(n["spend"][s] for n in data["needs"]) for s in range(len(WEALTH))]
    rows.append("| **All** | | " + " | ".join(f"**{v:,}**" for v in sums) + " |")
    out["needs"] = rows
    return out


def main():
    page = PAGE.read_text(encoding="utf-8")
    new = page
    for name, rows in tables().items():
        start, end = f"<!-- table:{name} -->\n", f"<!-- end:{name} -->"
        head, rest = new.split(start)
        new = head + start + "\n" + "\n".join(rows) + "\n\n" + end + rest.split(end, 1)[1]
    if "--check" not in sys.argv:
        PAGE.write_text(new, encoding="utf-8")
    elif new != page:
        raise SystemExit("docs/economy-design.md is out of date: run scripts/build_economy_tables.py")
    else:
        print("Economy tables OK")


if __name__ == "__main__":
    main()
