# Published predictions graded to seven days, and a small backtest

The October backtests ([results](2026-10-18-code-pipeline.md)) covered two start dates and stopped
at day 5. This grades 31 of the predictions that were actually published between 2026-10-18 and
2026-12-21, out to day 7, and adds a separate backtest of eight December starts. **At five days the
typical median is close to October's; the 95th percentile is clearly worse (GPS about 19 m
against 12 m, Galileo 13 m against 7 m), and in some weeks single satellites were wrong by
kilometres.** Nothing in the model was changed.

Both use `extended-ephemeris grade`'s comparison and range error, through `extended-ephemeris
record`. This is a one-off look back. The record that grows by itself is on the
[accuracy-data branch](https://github.com/badriram/open-extended-ephemeris/tree/accuracy-data) and
starts with predictions published from 2026-12-01, so the last of these are in it too.

## Predictions as published

These are not a backtest: they are the files users downloaded, made before the days they are
graded on. `ephemeris-data` keeps only the latest, but GitHub's log of pushes names every earlier
commit and still served them. Of the 152 whose week had passed, every fifth was taken, oldest
first (31, fixed before grading any). Truth is BKG's merged broadcast file of each day,
2026-10-18 to 2026-12-28. All 31 could be graded; at least 96% of the expected samples
were there in every half-day.

The first of the 31 came from the IGS orbit, before the switch to CODE, and is left out here. For
the other 30, the middle prediction, and in brackets the best and worst:

| days | GPS median | GPS 95% | over | Galileo median | Galileo 95% | over |
| --- | --- | --- | --- | --- | --- | --- |
| 0-0.5 | 0.25 (0.20-0.29) | 0.8 (0.6-1.9) | 1.3% | 0.12 (0.09-0.38) | 1.2 (0.3-9.3) | 2.7% |
| 1.0-1.5 | 0.45 (0.33-0.70) | 2.5 (1.5-6.1) | 1.7% | 0.26 (0.15-0.88) | 3.3 (0.6-23.4) | 2.3% |
| 2.0-2.5 | 0.75 (0.52-1.50) | 5.5 (2.9-18.9) | 2.2% | 0.43 (0.27-1.69) | 5.3 (1.0-56.5) | 2.0% |
| 3.0-3.5 | 1.20 (0.80-2.38) | 8.9 (4.8-41.0) | 2.8% | 0.67 (0.38-2.78) | 7.3 (1.5-91.3) | 2.1% |
| 4.0-4.5 | 1.75 (0.95-3.58) | 15.1 (6.5-60.2) | 3.4% | 0.98 (0.63-4.10) | 10.8 (2.3-151.6) | 2.3% |
| 4.5-5.0 | 2.12 (1.14-4.40) | 18.8 (7.5-70.8) | 4.2% | 1.24 (0.80-4.81) | 13.1 (3.0-182.1) | 2.5% |
| 5.0-5.5 | 2.43 (1.41-5.33) | 20.8 (8.7-82.5) | 4.3% | 1.85 (1.22-5.85) | 15.2 (4.0-214.5) | 2.4% |
| 5.5-6.0 | 2.95 (1.50-6.11) | 24.3 (9.5-94.4) | 4.5% | 2.81 (1.94-7.07) | 17.4 (5.1-251.0) | 2.8% |
| 6.0-6.5 | 3.29 (1.70-7.17) | 27.2 (10.6-107.1) | 4.5% | 4.03 (2.87-8.17) | 20.8 (6.8-288.1) | 2.7% |
| 6.5-7.0 | 3.62 (1.89-7.91) | 29.7 (11.6-120.8) | 4.7% | 5.46 (4.03-10.02) | 23.0 (9.1-326.6) | 3.0% |

Metres. "Over" is the share of samples above the accuracy the record states. Weeks overlap (a new
start about every two days), so these are not 30 independent trials.

### What the tail is

- **Satellites that were moved: kilometres.** In 13 of the 31, one GPS satellite was wrong by more
  than 1 km, up to 121 km: G08 (starts 18 to 22 October), G18 (24 to 28 October), G12 (5 to
  9 November) and G06 (28 November and 2 December). Each was flagged unhealthy for some hours in
  the days graded, and its clock rate was the same afterwards, which points to an orbit manoeuvre.
  The file served to users is wrong for that satellite until a newer one is downloaded. Most such moves
  are announced days ahead, and are now left out ([results](2026-12-29-withholding.md)).
- **Poor clocks: tens to hundreds of metres, up to 2.4 km.** E09 was the worst Galileo satellite in
  most weeks until it was set unhealthy on 17 November and dropped out of the predictions. E04 and
  G03 are among the worst in nearly every week, and are still predicted.

With about 32 GPS and 24 Galileo satellites, one bad satellite is 3-4% of the samples and two pass the 95th percentile,
so it moves with how many satellites misbehave that week.

## Backtest from CODE's old files

CODE's bucket keeps about 17 days of its 5-day predictions, so only eight daily starts had a
full week behind them: 06:00 GPS time on 14 to 21 December, all in one overlapping fortnight. Method:

- Orbit and Earth rotation from the file named for the day before, which starts at 00:00 on the start day;
  `--prediction-start` 05:54:42Z, as in October.
- Broadcasts from BKG for the six days before, and the start day's cut to what had been sent by the
  start: GPS records with a clock time up to 2 h after it, Galileo up to it.
- `--eop none`, because only the latest Bulletin A is kept and it holds later measurements.
- One doubt: the bucket's dates show files being written again after they first appear, so it cannot
  be proved that these are byte for byte what a run saw. Repeating the published prediction of
  2026-12-21 01:34 from them gave medians and 95th percentiles within about 0.1 m.

| days | GPS median / 95% / worst | over | Galileo median / 95% / worst | over |
| --- | --- | --- | --- | --- |
| 0-0.5 | 0.23 / 0.8 / 6.1 | 0.8% | 0.11 / 0.5 / 4.1 | 1.3% |
| 2.0-2.5 | 0.68 / 4.6 / 30.3 | 0.8% | 0.32 / 2.0 / 18.7 | 0.7% |
| 4.5-5.0 | 1.75 / 17.3 / 76.3 | 3.5% | 1.13 / 6.2 / 53.2 | 2.1% |
| 5.0-5.5 | 1.97 / 19.7 / 87.7 | 3.8% | 1.80 / 8.2 / 62.6 | 1.9% |
| 5.5-6.0 | 2.47 / 22.6 / 100.2 | 4.3% | 2.71 / 9.2 / 73.5 | 2.6% |
| 6.0-6.5 | 2.95 / 25.8 / 114.5 | 4.4% | 3.91 / 11.1 / 85.7 | 2.3% |
| 6.5-7.0 | 3.61 / 29.9 / 128.9 | 4.6% | 5.68 / 13.9 / 97.9 | 2.6% |

The middle of the eight for median and 95%; the worst is over all. No satellite was moved in that
fortnight, so there are no kilometres, but the GPS 95th percentile is just as far above October's.

## Against October

| | October, two starts | published, 30 | backtest, 8 |
| --- | --- | --- | --- |
| GPS, 4.5-5 days | 1.81 / 12.2 m | 2.12 / 18.8 m | 1.75 / 17.3 m |
| Galileo, 4.5-5 days | 1.47 / 6.9 m | 1.24 / 13.1 m | 1.13 / 6.2 m |
| GPS, 6.5-7 days | not graded | 3.62 / 29.7 m | 3.61 / 29.9 m |
| Galileo, 6.5-7 days | not graded | 5.46 / 23.0 m | 5.68 / 13.9 m |

(October's 4.5-5 day figures are from one start.) CODE's orbit ends about five days out, or up to a day less,
and after that Galileo's median grows faster than GPS's.
