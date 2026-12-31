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

44 published predictions graded, 0 could not be.

## Method 2, all time

No predictions graded.

## Method 2, last 30 days (predictions whose week ended in them)

No predictions graded.

## Method 1, no longer used

44 predictions graded, starting 2026-12-01T07:14:42Z to 2026-12-23T21:29:42Z (orbit source: CODE 44).

### GPS

| days ahead | predictions | satellites | median | 95% | 95%, worst prediction | worst sample | over stated accuracy |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 0.0-0.5 | 44 | 31.4 | 0.24 m | 0.8 m | 2.1 m | 6.7 m | 1.7% |
| 0.5-1.0 | 44 | 31.4 | 0.34 m | 1.5 m | 4.0 m | 7458.7 m | 2.4% |
| 1.0-1.5 | 44 | 31.4 | 0.44 m | 2.2 m | 6.2 m | 10432.3 m | 1.4% |
| 1.5-2.0 | 44 | 31.4 | 0.58 m | 3.5 m | 7.1 m | 13793.5 m | 2.2% |
| 2.0-2.5 | 44 | 31.4 | 0.76 m | 5.5 m | 17.5 m | 17318.7 m | 1.8% |
| 2.5-3.0 | 44 | 31.4 | 1.00 m | 7.4 m | 20.6 m | 20925.6 m | 2.6% |
| 3.0-3.5 | 44 | 31.4 | 1.35 m | 9.9 m | 22.8 m | 24578.9 m | 2.6% |
| 3.5-4.0 | 44 | 31.4 | 1.63 m | 12.5 m | 25.3 m | 28261.0 m | 3.0% |
| 4.0-4.5 | 44 | 31.4 | 1.95 m | 14.7 m | 30.1 m | 31962.6 m | 3.1% |
| 4.5-5.0 | 44 | 31.4 | 2.34 m | 18.0 m | 37.3 m | 35677.9 m | 3.7% |
| 5.0-5.5 | 44 | 31.4 | 2.77 m | 20.2 m | 45.7 m | 39403.9 m | 3.8% |
| 5.5-6.0 | 44 | 31.4 | 3.08 m | 23.5 m | 54.2 m | 43138.0 m | 4.0% |
| 6.0-6.5 | 44 | 31.4 | 3.59 m | 26.4 m | 63.5 m | 46879.3 m | 4.2% |
| 6.5-7.0 | 44 | 31.4 | 4.07 m | 29.2 m | 73.0 m | 50626.5 m | 4.3% |

### Galileo

| days ahead | predictions | satellites | median | 95% | 95%, worst prediction | worst sample | over stated accuracy |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 0.0-0.5 | 44 | 24.0 | 0.12 m | 0.5 m | 1.7 m | 7.5 m | 1.3% |
| 0.5-1.0 | 44 | 24.0 | 0.16 m | 0.9 m | 5.6 m | 15.5 m | 2.0% |
| 1.0-1.5 | 44 | 24.0 | 0.23 m | 1.2 m | 6.5 m | 16.8 m | 1.1% |
| 1.5-2.0 | 44 | 24.0 | 0.31 m | 1.7 m | 5.7 m | 22.9 m | 1.2% |
| 2.0-2.5 | 44 | 24.0 | 0.37 m | 2.3 m | 7.5 m | 29.6 m | 0.9% |
| 2.5-3.0 | 44 | 24.0 | 0.50 m | 2.8 m | 9.3 m | 37.4 m | 1.2% |
| 3.0-3.5 | 44 | 24.0 | 0.61 m | 3.4 m | 11.2 m | 45.2 m | 1.1% |
| 3.5-4.0 | 44 | 24.0 | 0.72 m | 4.3 m | 14.1 m | 57.4 m | 1.4% |
| 4.0-4.5 | 44 | 24.0 | 0.86 m | 5.1 m | 16.8 m | 72.7 m | 1.4% |
| 4.5-5.0 | 44 | 24.0 | 1.10 m | 5.8 m | 20.8 m | 89.3 m | 1.6% |
| 5.0-5.5 | 44 | 24.0 | 1.83 m | 7.2 m | 24.3 m | 106.4 m | 1.6% |
| 5.5-6.0 | 44 | 24.0 | 2.80 m | 9.0 m | 27.3 m | 123.3 m | 2.1% |
| 6.0-6.5 | 44 | 24.0 | 4.12 m | 10.8 m | 30.1 m | 141.7 m | 2.0% |
| 6.5-7.0 | 44 | 24.0 | 5.72 m | 12.9 m | 33.9 m | 160.8 m | 2.4% |

## Files

- `predictions.csv`: one line per published prediction; `id` is its commit on `ephemeris-data`.
- `methods.csv`: the method that made each graded prediction (those graded before the file began are method 1).
- `grades.csv`: per graded prediction, constellation (G, E) and half-day of age. `expected_samples` minus `samples` is what the satellites did not broadcast.

Broadcasts: International GNSS Service (IGS), via BKG. MIT licence.
