# How accurate the published predictions turned out to be

Every prediction published to the `ephemeris-data` branch of
https://github.com/badriram/open-extended-ephemeris is kept, and graded once its seven days have
passed against what the satellites actually broadcast. Nothing here is a backtest: these are the
files users downloaded, published at the start of the week they are graded on. Updated daily.

Range error is the satellite's contribution to the error of a distance measurement; a position is
off by roughly twice it. Each prediction gets a median and a 95th percentile per half-day of age.
The median and 95% columns are the middle prediction's; the next is the worst prediction's. "Over
stated accuracy" is the share of samples whose error exceeded the accuracy the record itself states.
Consecutive predictions overlap, so they are not independent.

Predictions are kept apart by the method that made them. Method 2, the current one, leaves out
satellites that are about to be moved, have just been, or have too poor a clock, so its figures are
over fewer satellites (the third column). Method 1 published them all.

46 published predictions graded, 0 could not be.

## Method 2, all time

No predictions graded.

## Method 2, last 30 days (predictions whose week ended in them)

No predictions graded.

## Method 1, no longer used

46 predictions graded, starting 2026-12-01T07:14:42Z to 2026-12-24T21:29:42Z (orbit source: CODE 46).

### GPS

| days ahead | predictions | satellites | median | 95% | 95%, worst prediction | worst sample | over stated accuracy |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 0.0-0.5 | 46 | 31.5 | 0.24 m | 0.8 m | 2.1 m | 6.7 m | 1.8% |
| 0.5-1.0 | 46 | 31.5 | 0.34 m | 1.5 m | 4.0 m | 7458.7 m | 2.4% |
| 1.0-1.5 | 46 | 31.5 | 0.45 m | 2.2 m | 7.1 m | 10432.3 m | 1.5% |
| 1.5-2.0 | 46 | 31.5 | 0.60 m | 3.7 m | 10.5 m | 13793.5 m | 2.3% |
| 2.0-2.5 | 46 | 31.5 | 0.79 m | 5.6 m | 17.5 m | 17318.7 m | 1.8% |
| 2.5-3.0 | 46 | 31.5 | 1.04 m | 7.5 m | 20.6 m | 20925.6 m | 2.6% |
| 3.0-3.5 | 46 | 31.5 | 1.39 m | 10.1 m | 24.7 m | 24578.9 m | 2.6% |
| 3.5-4.0 | 46 | 31.5 | 1.72 m | 12.7 m | 30.6 m | 28261.0 m | 3.0% |
| 4.0-4.5 | 46 | 31.5 | 2.11 m | 15.0 m | 37.3 m | 31962.6 m | 3.1% |
| 4.5-5.0 | 46 | 31.5 | 2.40 m | 18.2 m | 46.0 m | 35677.9 m | 3.7% |
| 5.0-5.5 | 46 | 31.5 | 2.79 m | 20.9 m | 55.2 m | 39403.9 m | 3.7% |
| 5.5-6.0 | 46 | 31.5 | 3.11 m | 23.9 m | 66.3 m | 43138.0 m | 4.0% |
| 6.0-6.5 | 46 | 31.5 | 3.64 m | 27.1 m | 77.5 m | 46879.3 m | 4.1% |
| 6.5-7.0 | 46 | 31.5 | 4.11 m | 29.4 m | 89.7 m | 50626.5 m | 4.3% |

### Galileo

| days ahead | predictions | satellites | median | 95% | 95%, worst prediction | worst sample | over stated accuracy |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 0.0-0.5 | 46 | 24.0 | 0.12 m | 0.5 m | 1.7 m | 7.5 m | 1.3% |
| 0.5-1.0 | 46 | 24.0 | 0.17 m | 0.9 m | 5.6 m | 15.5 m | 1.9% |
| 1.0-1.5 | 46 | 24.0 | 0.24 m | 1.2 m | 6.5 m | 16.8 m | 1.0% |
| 1.5-2.0 | 46 | 24.0 | 0.32 m | 1.6 m | 5.7 m | 22.9 m | 1.3% |
| 2.0-2.5 | 46 | 24.0 | 0.37 m | 2.4 m | 7.5 m | 29.6 m | 1.0% |
| 2.5-3.0 | 46 | 24.0 | 0.49 m | 2.9 m | 9.3 m | 37.4 m | 1.3% |
| 3.0-3.5 | 46 | 24.0 | 0.61 m | 3.5 m | 11.2 m | 45.2 m | 1.3% |
| 3.5-4.0 | 46 | 24.0 | 0.72 m | 4.4 m | 14.1 m | 57.4 m | 1.5% |
| 4.0-4.5 | 46 | 24.0 | 0.86 m | 5.2 m | 16.8 m | 72.7 m | 1.5% |
| 4.5-5.0 | 46 | 24.0 | 1.10 m | 5.9 m | 20.8 m | 89.3 m | 1.7% |
| 5.0-5.5 | 46 | 24.0 | 1.79 m | 7.4 m | 24.3 m | 106.4 m | 1.8% |
| 5.5-6.0 | 46 | 24.0 | 2.76 m | 9.0 m | 27.3 m | 123.3 m | 2.2% |
| 6.0-6.5 | 46 | 24.0 | 4.10 m | 11.0 m | 30.1 m | 141.7 m | 2.1% |
| 6.5-7.0 | 46 | 24.0 | 5.64 m | 13.0 m | 33.9 m | 160.8 m | 2.5% |

## Files

- `predictions.csv`: one line per published prediction; `id` is its commit on `ephemeris-data`.
- `methods.csv`: the method that made each graded prediction (those graded before the file began are method 1).
- `grades.csv`: per graded prediction, constellation (G, E) and half-day of age. `expected_samples` minus `samples` is what the satellites did not broadcast.

Broadcasts: International GNSS Service (IGS), via BKG. MIT licence.
