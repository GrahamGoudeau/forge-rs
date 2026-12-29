#!/usr/bin/env python3
"""Card images and colors for the site from Scryfall's public API: reads site/decks.json, writes site/cards.json. Images stay on Scryfall's CDN."""
import json, time, urllib.request
names = sorted({c[1] for d in json.load(open("site/decks.json")) for c in d["cards"]})
out = {}
for i in range(0, len(names), 75):
    body = json.dumps({"identifiers": [{"name": n} for n in names[i:i + 75]]}).encode()
    req = urllib.request.Request("https://api.scryfall.com/cards/collection", body, {"Content-Type": "application/json", "Accept": "application/json", "User-Agent": "forge-rs-site/1.0"})
    data = json.load(urllib.request.urlopen(req))
    for c in data["data"]:
        face = c["card_faces"][0] if "image_uris" not in c else c
        out[c["name"].split(" // ")[0]] = {"img": face["image_uris"]["normal"], "small": face["image_uris"]["small"], "art": face["image_uris"]["art_crop"],
                                            "colors": "".join(c.get("colors", face.get("colors", []))), "type": face["type_line"], "cost": face.get("mana_cost", "")}
    for n in data.get("not_found", []): print("not found:", n)
    time.sleep(0.2)
json.dump(out, open("site/cards.json", "w"), separators=(",", ":"))
print(len(out), "of", len(names), "cards")
