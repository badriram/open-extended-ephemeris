# open-extended-ephemeris

**Fast GPS fixes for devices that are often offline.** A GPS receiver starting cold spends 30-40 s
downloading orbit data from the satellites, with the radio on and the sky in view. Give it that data
and it can fix in a few seconds. Normal orbit data expires after about four hours; this project
**predicts it a week ahead**, for GPS and Galileo. Download one file while you have a network, and
use it for up to seven days without one.

It is for trackers, loggers, LoRa nodes, handhelds and anything else on a battery that wakes up,
needs a position, and may not have a network when it does. The industry calls this **extended
ephemeris** (u-blox AssistNow Offline, MediaTek EPO, Qualcomm XTRA), sold as closed services. As far
as we could find, this is the first open one.

> **Not yet tried on a receiver.** The predictions are checked against what the satellites
> broadcast, but no receiver has been given them yet. An L76K given ordinary, current orbit data
> the same way [cold-starts in about 6 s instead of 41 s](https://github.com/badriram/l76k-at6558-agnss).
> If you try it, please [open an issue](https://github.com/badriram/open-extended-ephemeris/issues) with what you saw.

## Use it

**1. Download the week** while you have a network. The files are renewed four times a day, at links
that do not change:

| file | for |
| --- | --- |
| [`gps-7d-ubx.bin`](https://raw.githubusercontent.com/badriram/open-extended-ephemeris/ephemeris-data/gps-7d-ubx.bin) | u-blox M8, M9 and M10 (GPS and Galileo, ~370 kB) |
| [`gps-7d-casic.bin`](https://raw.githubusercontent.com/badriram/open-extended-ephemeris/ephemeris-data/gps-7d-casic.bin) | AT6558 receivers: Quectel L76K, ATGM336H and others (GPS only, ~215 kB) |
| [`gps-7d.rnx`](https://raw.githubusercontent.com/badriram/open-extended-ephemeris/ephemeris-data/gps-7d.rnx) | everything else, and the `select` command below: RINEX 3.04 (GPS and Galileo, ~2.8 MB) |
| [`gps-7d.json`](https://raw.githubusercontent.com/badriram/open-extended-ephemeris/ephemeris-data/gps-7d.json) | when it was made, when it runs out, and which satellites were left out and why |

**2. Pick the records for now.** The files hold one record per satellite every 2 hours, so do not send
the whole file. For each satellite, send the one whose reference time (toe) is nearest now, and none if
that is more than 2 hours away.

- **On a computer**, `select` does it and writes a file of about 3-5 kB that is ready to send. It needs Rust and a C
  compiler to build:

  ```bash
  cargo build --release
  ./target/release/extended-ephemeris select gps-7d.rnx --format ubx --position LAT,LON --out assist.ubx
  ```

  Use `--format casic` for AT6558 receivers, and `--at 2027-01-03T12:00Z` for another time. Without a
  file name it downloads the newest.
- **On a microcontroller with an AT6558 receiver**, the C function `casic_eph_select()` in
  [l76k-at6558-agnss](https://github.com/badriram/l76k-at6558-agnss) picks them from `gps-7d-casic.bin`.
- **On a microcontroller with a u-blox receiver** there is no ready-made code yet.

**3. Send them to the receiver** over its serial port: the time first, a rough
position if you have one, then the records. `select` puts them in that order. Wait about a second
after the receiver starts: an L76K ignores what arrives sooner.

Fetch a new file whenever there is a network: the newer it is, the better the fix.

## How good it is

After five days offline, orbit and clock errors alone put a first fix typically **about 5 m out, and
20 m or less in 95% of cases**. Once the receiver has tracked the satellites for about 30 s, it
replaces the prediction with their own data.

This is the error in the distance to one satellite, as **median / 95th percentile** (a position is off
by roughly twice it). In brackets is the 95th percentile of the worst prediction:

| days ahead | GPS | Galileo |
| --- | --- | --- |
| 0-0.5 | 0.2 / 0.8 m (2) | 0.1 / 0.8 m (12) |
| 1-1.5 | 0.4 / 2.4 m (5) | 0.2 / 1.5 m (7) |
| 2-2.5 | 0.7 / 4.2 m (11) | 0.4 / 2.5 m (12) |
| 3-3.5 | 1.1 / 6.2 m (16) | 0.7 / 2.9 m (12) |
| 4-4.5 | 1.6 / 7.8 m (20) | 1.0 / 4.2 m (17) |
| 5-5.5 | 2.2 / 9.3 m (22) | 1.9 / 5.5 m (14) |
| 6.5-7 | 3.1 / 10.7 m (27) | 5.2 / 10.2 m (18) |

From 152 predictions published between 18 October and 21 December 2026, graded against what the
satellites actually broadcast over the next seven days, with today's rules for leaving satellites out
applied afterwards ([how it was measured](DETAILS.md#how-the-accuracy-was-measured)). Every new
prediction is graded too, once its week has passed, on the
[accuracy-data branch](https://github.com/badriram/open-extended-ephemeris/tree/accuracy-data).

## Limits

- **A satellite that is moved during the week is wrong by kilometres afterwards.** Most GPS moves are
  announced and those records are left out, but not a move announced after you downloaded, an
  unplanned failure, or a Galileo move.
- A satellite may have no records for part of the week.
- GPS and Galileo only; no BeiDou or GLONASS.

## More

[DETAILS.md](DETAILS.md) has the method, how it was tested, making the files yourself, and all the
options. [`results/`](results/) has every experiment, including the ones that did nothing.

## Licence and credits

MIT. See [LICENSE](LICENSE), except `vendor/erfa` (BSD-3-Clause, see its LICENSE). The published
data carries the MIT licence. It is derived from CODE's orbit predictions (DOI
[10.48620/97774](https://doi.org/10.48620/97774)) and from IGS products, which are credited
below; please credit them too when you use it. CODE publishes its products as open access but
states no licence for them; until it does, treat that part of the provenance as unconfirmed if
licensing matters to you.

The orbits come from [CODE](https://doi.org/10.48620/97774) (Astronomical Institute, University of
Bern) and the [IGS](https://igs.org/), via [BKG](https://igs.bkg.bund.de/).
[All sources](DETAILS.md#credits-and-sources).
