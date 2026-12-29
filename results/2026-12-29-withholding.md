# Leaving out satellites that are about to move, have moved, or have a poor clock

Grading published predictions ([results](2026-12-29-published-predictions.md)) showed GPS satellites
wrong by kilometres. This tests three rules for not publishing such records, by applying them to the
153 predictions published from 2026-10-18 to 2026-12-21, each with only what was available when it was
made. **The number with a GPS satellite more than 1 km out falls from 67 of 152 to 5, and the typical
95th percentile at 6.5-7 days from 30 to 11 m for GPS and from 21 to 10 m for Galileo.** All 5 left
were made before the move was announced. Medians hardly change. The price is satellites: by day 7
there are 28.5 GPS ones instead of 31.5, and 22.8 Galileo instead of 24.6.

(152 are from CODE's orbit and are the ones tabulated; the first, from the IGS orbit, is not. The
earlier page looked at every fifth prediction and counted 13 of 31.)

## Are moves announced?

Yes. The US Coast Guard's Navigation Center (NAVCEN) publishes the GPS operators' notices, NANUs. A
move is a FCSTDV ("forecast delta-V"), and NAVCEN describes planned-maintenance notices as sent
[72 hours ahead](https://navcen.uscg.gov/node/173). All four satellites behind the kilometre errors had one:

| satellite | notice | written (UTC) | on the server | planned start | ahead | unusable, actually |
| --- | --- | --- | --- | --- | --- | --- |
| G08 | [2026093](https://www.navcen.uscg.gov/sites/default/files/gps/nanu/2026/2026093.nnu) | 15 Oct 20:11 | 15 Oct 23:30 | 23 Oct 01:50 | 7.2 days | 23 Oct 02:45-07:09 |
| G18 | [2026097](https://www.navcen.uscg.gov/sites/default/files/gps/nanu/2026/2026097.nnu) | 23 Oct 16:13 | 23 Oct 17:22 | 29 Oct 21:00 | 6.2 days | 29 Oct 21:31 - 30 Oct 03:04 |
| G12 | [2026101](https://www.navcen.uscg.gov/sites/default/files/gps/nanu/2026/2026101.nnu) | 6 Nov 19:49 | 6 Nov 22:52 | 10 Nov 20:45 | 4.0 days | 10 Nov 20:57 - 11 Nov 03:33 |
| G06 | [2026105](https://www.navcen.uscg.gov/sites/default/files/gps/nanu/2026/2026105.nnu) | 25 Nov 16:57 | 25 Nov 17:30 | 3 Dec 16:00 | 8.0 days | 3 Dec 16:09 - 4 Dec 01:59 |

"On the server" is the file's modification time there, the latest it can have appeared.

It is not only these four. In all the NANUs of 2026 (106), the 25 moves carried out as first planned were announced
3.3 to 8.0 days ahead and **none began early**: the outage started 1 to 55 minutes after the planned
time and ended hours before the planned end. One more was put off by two days, and one was cancelled.

So a seven-day prediction made more than about six days before a move will usually not know of it.
Of the 70 cases of a satellite more than 1 km out in one prediction:

| | cases | |
| --- | --- | --- |
| announced in time | 59 | |
| caught afterwards, by its broadcasts | 3 | G08 on 23 and 24 October, G12 on 10 November |
| missed | 8 | all G12, 4 to 6 November, before the notice was out |

In three of the 8 the clock rule below happened to remove the records for another reason, which leaves 5.

## The rules

1. **Announced moves.** Each run reads NAVCEN's daily
   [Operational Advisory](https://www.navcen.uscg.gov/gps-nanus-almanacs-opsadvisories-sof), which lists current notices,
   and any NANU numbered after its last. Records stop two hours before the planned start, which is
   as far as a record reaches, so none is used past it. No further margin: no move began early.
   The satellite comes back by itself, when it is in CODE's orbit again and agrees with its
   broadcasts: that took 3 to 4 days here, and the predictions
   after it were ordinary ones.
2. **Announced maintenance.** Only the records of the outage are left out (its clock and orbit are
   the same afterwards).
3. **Already moved, or unhealthy.** The newest broadcast says unhealthy, or is more than 30 m from the
   prediction. In 8,548 comparisons the two after G08's move were 5.5 and 4.1 km out, E09 with its
   failing clock up to 126 m, and nothing else above 8 m.
4. **Poor clocks.** A satellite's own clock error, from predicting its last 1.5 days from the 3.5
   before, was already used to state a worse accuracy. One try often comes out well by luck, so it is
   now the worst of five, ending 0 to 2 days back (correlation with the error five days later: GPS
   0.51 instead of 0.30, Galileo 0.76 instead of 0.67). Records that then state worse than 60 m are
   left out, but never below 24 GPS or 18 Galileo satellites at any time.

Two traps in the notices: open-ended ones stay in the advisory for months after the satellite is back
(in October it still listed three healthy satellites), so once such an outage has begun the
broadcasts decide; and a "rescheduled" line does not say what it replaces, so if there is any doubt
both dates are respected. NAVCEN's machine-readable outage file (`current_sof.sof`) would have been
simpler, but on 2026-12-29 it was a month old and still listed G06's move as ahead.

If the advisory cannot be read, the prediction is published without it and `gps-7d.json` says so in
`planned_outages`. Everything left out is listed there in `withheld`, with the reason.

## Before and after

Median / 95th percentile of the middle prediction, then the worst prediction's 95th percentile and
the worst sample, metres:

| | before | rules 1-3 | all four |
| --- | --- | --- | --- |
| GPS 0-0.5 days | 0.24 / 0.8, 2, 18123 | 0.24 / 0.8, 2, 10 | 0.24 / 0.8, 2, 10 |
| GPS 2-2.5 | 0.74 / 5.0, 25, 59300 | 0.74 / 4.7, 11, 31 | 0.72 / 4.2, 11, 27 |
| GPS 4.5-5 | 1.93 / 17.8, 74, 118874 | 1.92 / 13.8, 32, 25377 | 1.86 / 8.4, 20, 25377 |
| GPS 6.5-7 | 3.52 / 29.9, 2227, 167415 | 3.44 / 23.7, 71, 71093 | 3.13 / 10.7, 27, 71093 |
| Galileo 0-0.5 | 0.12 / 1.1, 13, 198 | 0.12 / 0.8, 13, 155 | 0.12 / 0.8, 12, 77 |
| Galileo 2-2.5 | 0.46 / 5.9, 72, 665 | 0.45 / 4.6, 72, 408 | 0.43 / 2.5, 12, 220 |
| Galileo 4.5-5 | 1.29 / 13.5, 210, 1575 | 1.29 / 11.1, 210, 989 | 1.22 / 4.7, 19, 494 |
| Galileo 6.5-7 | 5.45 / 21.4, 351, 2647 | 5.45 / 19.3, 351, 1649 | 5.23 / 10.2, 18, 679 |
| predictions with a GPS satellite over 1 km | 67 of 152 | 8 | 5 |
| ... with a Galileo one (always E09's clock) | 21 | 14 | 0 |
| over the stated accuracy, GPS, by day | 1.5-4.6% | 0.2-0.9% | 0.2-0.9% |

The second column already has the new stated accuracy, hence its last line. Per prediction, 0.4
satellites on average are left out entirely (at most 2) and 5.4 for part of the week (at most 9),
4% of all records. Some of the gain in the percentiles is simply that the worst are no longer counted;
the next section asks whether a receiver gains.

The eight December backtests, run again through the whole pipeline (no move in them; before, after):
GPS at 6.5-7 days 3.61 / 29.9 and 3.41 / 11.2 m, Galileo 5.68 / 13.9 and 5.30 / 9.3 m; worst samples
129 and 64 m, 98 and 29 m.

## Leave poor clocks out, or only mark them down?

A missing satellite can hurt a first fix more than a poor one. So first fixes were computed at 24
places round the world, four times a day, from each prediction's orbit and clock errors alone (no atmosphere, no noise, 10°
mask), once with all satellites weighted equally and once by stated accuracy. "No fix" is under four
satellites or a PDOP over 10. On the seventh day (age 6-7 days):

| | median / 95% error | over 100 m | no fix |
| --- | --- | --- | --- |
| GPS only, equal weights: before | 13.4 / 12177 m | 13.9% | 0.02% |
| ... rules 1-3 | 11.6 / 67 m | 2.3% | 0.02% |
| ... all four | 6.8 / 28 m | 1.0% | 0.29% |
| GPS only, weighted: rules 1-3 | 6.0 / 23 m | 1.3% | 0.02% |
| ... all four | 5.9 / 22 m | 0.9% | 0.29% |
| GPS + Galileo, weighted: rules 1-3 | 10.5 / 315 m | 12.3% | 0% |
| ... all four | 7.5 / 22 m | 2.1% | 0% |

- **For GPS, marking down is nearly enough if the receiver uses it.** Leaving out then adds almost
  nothing. We do not know whether AT6558 receivers do; if they do not, leaving out halves the error.
- **For Galileo, marking down does not work:** its accuracy field cannot say anything worse than 6 m,
  and every record is past that from day 2.
- **The cost** is no fix from predictions alone at 0.3% of places and times on the last day for GPS-only
  receivers (0.1% on day 5), which then wait the usual 30 s for the satellites' own data. A real receiver would also reject some gross errors by itself, so
  the "before" lines are pessimistic.

Hence both, with a high limit. 60 m was chosen on the first half of the predictions from 20 to
100 m: at 40 m GPS-only no-fixes doubled (1.1% against 0.5% on days 6-7 of that half), at 30 m they passed 4%;
at 100 m Galileo's tail was twice as long. The second half, not used to choose, agrees: GPS 6.5-7 days
27.7 to 10.6 m, Galileo 12.9 to 10.6 m, and predictions with a satellite over 100 m out from 23 of 65 to none.

The rule names no satellites. It mostly finds E04, G03, G27, G29 and E09, and lets G03 and E04 stay
for the days they are good. It also takes the last day or so of clocks that merely had one bad day.

## What this does not catch

- A move announced after the prediction was made. **A file already downloaded cannot be corrected:**
  only a newer one has the satellite left out.
- Failures nobody planned: G21 was unusable for four hours on 22 November without notice.
- Galileo moves. The European GNSS Service Centre has equivalent notices (NAGUs), but we found
  them only as web pages, with no daily list like the advisory. None was behind an error here. To do.

## Limits of this test

- Four moves in ten weeks, all of them ordinary. The timing rule rests on the 25 of 2026.
- The rules were applied to the published files by `extended-ephemeris withhold`, the same code as in a run.
  Broadcasts were cut to what the satellites had sent by then, but BKG's own delay of up to an hour or so is not modelled, which
  matters only to rule 3.
- NAVCEN's archive lacks two of the daily advisories (23 October, 8 December); the one before was used.
