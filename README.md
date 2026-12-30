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

41 published predictions graded, 0 could not be.

## Method 2, all time

No predictions graded.

## Method 2, last 30 days (predictions whose week ended in them)

No predictions graded.

## Method 1, no longer used

41 predictions graded, starting 2026-12-01T07:14:42Z to 2026-12-22T21:39:42Z (orbit source: CODE 41).

### GPS

| days ahead | predictions | satellites | median | 95% | 95%, worst prediction | worst sample | over stated accuracy |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 0.0-0.5 | 41 | 31.5 | 0.24 m | 0.8 m | 2.1 m | 6.7 m | 1.5% |
| 0.5-1.0 | 41 | 31.5 | 0.34 m | 1.5 m | 3.0 m | 7458.7 m | 2.3% |
| 1.0-1.5 | 41 | 31.5 | 0.44 m | 2.1 m | 4.8 m | 10432.3 m | 1.2% |
| 1.5-2.0 | 41 | 31.5 | 0.55 m | 3.3 m | 6.7 m | 13793.5 m | 2.1% |
| 2.0-2.5 | 41 | 31.5 | 0.74 m | 5.1 m | 17.5 m | 17318.7 m | 1.7% |
| 2.5-3.0 | 41 | 31.5 | 0.96 m | 7.4 m | 20.6 m | 20925.6 m | 2.6% |
| 3.0-3.5 | 41 | 31.5 | 1.26 m | 9.9 m | 22.8 m | 24578.9 m | 2.6% |
| 3.5-4.0 | 41 | 31.5 | 1.49 m | 11.6 m | 25.3 m | 28261.0 m | 3.1% |
| 4.0-4.5 | 41 | 31.5 | 1.79 m | 14.3 m | 30.1 m | 31962.6 m | 3.2% |
| 4.5-5.0 | 41 | 31.5 | 2.28 m | 17.0 m | 37.3 m | 35677.9 m | 3.8% |
| 5.0-5.5 | 41 | 31.5 | 2.71 m | 19.7 m | 45.7 m | 39403.9 m | 3.9% |
| 5.5-6.0 | 41 | 31.5 | 3.08 m | 22.6 m | 54.2 m | 43138.0 m | 4.1% |
| 6.0-6.5 | 41 | 31.5 | 3.56 m | 26.2 m | 63.5 m | 46879.3 m | 4.2% |
| 6.5-7.0 | 41 | 31.5 | 3.97 m | 27.7 m | 73.0 m | 50626.5 m | 4.4% |

### Galileo

| days ahead | predictions | satellites | median | 95% | 95%, worst prediction | worst sample | over stated accuracy |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 0.0-0.5 | 41 | 24.0 | 0.12 m | 0.6 m | 1.7 m | 7.5 m | 1.4% |
| 0.5-1.0 | 41 | 24.0 | 0.16 m | 0.9 m | 5.6 m | 15.5 m | 2.1% |
| 1.0-1.5 | 41 | 24.0 | 0.22 m | 1.3 m | 6.5 m | 16.8 m | 1.2% |
| 1.5-2.0 | 41 | 24.0 | 0.31 m | 1.7 m | 5.7 m | 22.9 m | 1.3% |
| 2.0-2.5 | 41 | 24.0 | 0.37 m | 2.4 m | 7.5 m | 29.6 m | 1.0% |
| 2.5-3.0 | 41 | 24.0 | 0.51 m | 2.8 m | 9.3 m | 37.4 m | 1.2% |
| 3.0-3.5 | 41 | 24.0 | 0.62 m | 3.4 m | 11.2 m | 45.2 m | 1.1% |
| 3.5-4.0 | 41 | 24.0 | 0.77 m | 4.2 m | 14.1 m | 57.4 m | 1.3% |
| 4.0-4.5 | 41 | 24.0 | 0.90 m | 4.8 m | 16.8 m | 72.7 m | 1.3% |
| 4.5-5.0 | 41 | 24.0 | 1.12 m | 5.6 m | 20.8 m | 89.3 m | 1.5% |
| 5.0-5.5 | 41 | 24.0 | 1.88 m | 6.9 m | 24.3 m | 106.4 m | 1.6% |
| 5.5-6.0 | 41 | 24.0 | 2.83 m | 8.7 m | 27.3 m | 123.3 m | 1.8% |
| 6.0-6.5 | 41 | 24.0 | 4.12 m | 10.4 m | 30.1 m | 141.7 m | 1.8% |
| 6.5-7.0 | 41 | 24.0 | 5.73 m | 12.5 m | 33.9 m | 160.8 m | 2.1% |

## Files

- `predictions.csv`: one line per published prediction; `id` is its commit on `ephemeris-data`.
- `methods.csv`: the method that made each graded prediction (those graded before the file began are method 1).
- `grades.csv`: per graded prediction, constellation (G, E) and half-day of age. `expected_samples` minus `samples` is what the satellites did not broadcast.

Broadcasts: International GNSS Service (IGS), via BKG. MIT licence.
