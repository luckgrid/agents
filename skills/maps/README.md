# maps

Location intelligence from free, open data: geocode and reverse geocode, find
nearby places by category, measure road distance and travel time, get
turn-by-turn directions, timezones and bounding boxes. One bundled Python
script, standard library only, no API key.

Start with [SKILL.md](SKILL.md) for the router, commands and pitfalls.

## Credits

The command surface and the bundled client were ported from a local skill
library copy (26 December 2026); no published repository revision is claimed.
The router text here was rewritten for this repository. Rules are stated in
this repository's words; the client script is kept working as it was, with
only its HTTP User-Agent made neutral (and portable).

| Source | Licence | Version / revision | Ideas taken |
| --- | --- | --- | --- |
| `maps` skill by Mibayy | MIT | 1.2.0 | The eight commands, the 46 category names, the OpenStreetMap/Nominatim, Overpass, OSRM and TimeAPI.io sources, rate-limit and mirror-fallback behavior |
| Luckgrid local skill library | Luckgrid's (local copy, 26 December 2026) | not published | The working client script in `scripts/maps_client.py`; the workflow framing for address and location-pin questions |

`scripts/maps_client.py` is MIT-licensed, by Mibayy. The rest of this folder is
Apache-2.0 like this repository.
