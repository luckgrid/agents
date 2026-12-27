---
name: maps
description: >
  Location intelligence from free open data: geocode a place name, reverse
  geocode coordinates, find nearby places by category, measure road distance
  and travel time, get turn-by-turn directions, timezones and bounding boxes.
  Use for address, POI, routing or location-pin questions; needs Python 3.8+
  and outbound HTTPS, no API key.
license: MIT
compatibility: Python 3.8 or later, standard library only; outbound HTTPS to OpenStreetMap/Nominatim, Overpass API, OSRM and TimeAPI.io. No API key, no package installs, no bundled dependencies.
---

# maps

Look up places, routes and times using OpenStreetMap/Nominatim, the Overpass
API, OSRM and TimeAPI.io. The client lives beside this file at
`scripts/maps_client.py`; run it with the Python interpreter already on the
machine. Nothing is installed and nothing leaves the machine except the
queries to those public services.

## When to use

- A place name needs coordinates, or coordinates need an address.
- Someone asks for restaurants, hospitals, pharmacies, hotels or any other
  nearby service, by coordinates, city, zip code or landmark.
- A driving, walking or cycling distance, travel time or route is wanted.
- A location pin (a message carrying latitude and longitude) needs nearby
  places.
- A timezone or a bounding box for a named area is wanted, or POIs must be
  searched inside a rectangle.

## Prerequisites

Python 3.8+ with the standard library only. The script is in this skill folder:

```bash
MAPS="<skill folder>/scripts/maps_client.py"
```

## Commands

| Command | Does | Example |
| --- | --- | --- |
| `search` | Geocode a place name | `python "$MAPS" search "Eiffel Tower"` |
| `reverse` | Coordinates to a full address breakdown | `python "$MAPS" reverse 48.8584 2.2945` |
| `nearby` | POIs by category around coordinates or `--near "<place>"` | `python "$MAPS" nearby --near "Times Square" --category cafe --limit 10` |
| `distance` | Road distance and duration; `--mode driving\|walking\|cycling` | `python "$MAPS" distance "Paris" --to "Lyon" --mode walking` |
| `directions` | Numbered turn-by-turn steps between two places | `python "$MAPS" directions "Big Ben" --to "Tower Bridge" --mode walking` |
| `timezone` | Timezone name, UTC offset and current local time | `python "$MAPS" timezone 48.8584 2.2945` |
| `area` | Bounding box, width/height in km and approximate area | `python "$MAPS" area "Manhattan, New York"` |
| `bbox` | POIs inside `S W N E` coordinates | `python "$MAPS" bbox 40.75 -74.00 40.77 -73.98 restaurant --limit 20` |

`nearby` accepts either `LAT LON` or `--near "<address>"`, and one positional
category or repeated `--category` flags (merged into one query). Options
include `--radius` (metres, default 500) and `--limit` (default 10). The
script's `nearby --help` lists all 46 categories (restaurant, cafe, bar,
hospital, pharmacy, hotel, guest_house, camp_site, supermarket, atm,
gas_station, parking, museum, park, school, university, bank, police,
fire_station, library, airport, train_station, bus_stop, church, mosque,
synagogue, dentist, doctor, cinema, theatre, gym, swimming_pool, post_office,
convenience_store, bakery, bookshop, laundry, car_wash, car_rental,
bicycle_rental, taxi, veterinary, zoo, playground, stadium, nightclub).

Results carry `name`, `address`, `lat`/`lon`, `distance_m`, `maps_url`,
`directions_url` and, when mapped, `cuisine`, `hours`, `phone` and `website`.
`distance` and `directions` take the destination with `--to`, not as a
positional argument.

## Working from a location pin

Extract the `latitude:` and `longitude:` values from the message and pass them
straight in:

```bash
python "$MAPS" nearby 36.17 -115.14 cafe --radius 1500
```

Present results as a numbered list with name, distance and `maps_url` so the
link is tappable. For "open now?" questions read `hours`; when it is missing or
unclear, verify with a web search — OpenStreetMap hours are community-maintained.

## Workflow examples

- "Italian restaurants near the Colosseum": `nearby --near "Colosseum Rome" --category restaurant --radius 500`.
- "What's near this pin?": `nearby LAT LON cafe --radius 1500`.
- "Walk from the hotel to the conference centre": `directions "Hotel Name" --to "Conference Center" --mode walking`.
- "Restaurants in downtown Seattle": `area "Downtown Seattle"`, then `bbox S W N E restaurant --limit 30`.

## Hard rules

- Use only the public services named above; no API key exists and none may be
  faked. Do not install packages to make the script work.
- Keep the Nominatim rate limit (at most one request per second); the script
  already sleeps between requests.
- Do not present stale or missing opening hours as current; say what the data
  shows and verify when it matters.
- A failure prints a JSON error and exits non-zero; report it and stop rather
  than inventing coordinates or distances.

## Pitfalls

- `nearby` requires latitude/longitude or `--near "<address>"` — one of the two.
- A bare zip code can be ambiguous worldwide; add city, state or country.
- OSRM routing coverage is best for Europe and North America.
- Overpass can be slow at peak times; the script falls back from
  `overpass-api.de` to `overpass.kumi.systems`.
- `distance` and `directions` reject a positional destination; use `--to`.

## Verification

```bash
python "$MAPS" search "Statue of Liberty"        # lat ~40.689, lon ~-74.044
python "$MAPS" nearby --near "Times Square" --category restaurant --limit 3
```
