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

## All time

39 predictions graded, starting 2026-12-01T07:14:42Z to 2026-12-21T23:14:42Z (orbit source: CODE 39). 0 could not be graded.

### GPS

| days ahead | predictions | median | 95% | 95%, worst prediction | worst sample | over stated accuracy |
| --- | --- | --- | --- | --- | --- | --- |
| 0.0-0.5 | 39 | 0.24 m | 0.8 m | 2.1 m | 6.7 m | 1.5% |
| 0.5-1.0 | 39 | 0.34 m | 1.5 m | 3.0 m | 7458.7 m | 2.2% |
| 1.0-1.5 | 39 | 0.44 m | 2.1 m | 4.8 m | 10432.3 m | 1.1% |
| 1.5-2.0 | 39 | 0.56 m | 3.3 m | 6.7 m | 13793.5 m | 2.1% |
| 2.0-2.5 | 39 | 0.75 m | 5.4 m | 17.5 m | 17318.7 m | 1.6% |
| 2.5-3.0 | 39 | 0.96 m | 7.4 m | 20.6 m | 20925.6 m | 2.6% |
| 3.0-3.5 | 39 | 1.22 m | 9.9 m | 22.8 m | 24578.9 m | 2.6% |
| 3.5-4.0 | 39 | 1.47 m | 12.4 m | 25.3 m | 28261.0 m | 3.1% |
| 4.0-4.5 | 39 | 1.74 m | 14.7 m | 30.1 m | 31962.6 m | 3.2% |
| 4.5-5.0 | 39 | 2.27 m | 17.8 m | 37.3 m | 35677.9 m | 3.8% |
| 5.0-5.5 | 39 | 2.67 m | 19.9 m | 45.7 m | 39403.9 m | 3.9% |
| 5.5-6.0 | 39 | 3.01 m | 23.1 m | 54.2 m | 43138.0 m | 4.1% |
| 6.0-6.5 | 39 | 3.47 m | 26.3 m | 63.5 m | 46879.3 m | 4.3% |
| 6.5-7.0 | 39 | 3.93 m | 29.1 m | 73.0 m | 50626.5 m | 4.5% |

### Galileo

| days ahead | predictions | median | 95% | 95%, worst prediction | worst sample | over stated accuracy |
| --- | --- | --- | --- | --- | --- | --- |
| 0.0-0.5 | 39 | 0.12 m | 0.6 m | 1.7 m | 7.5 m | 1.5% |
| 0.5-1.0 | 39 | 0.16 m | 0.9 m | 5.6 m | 15.5 m | 2.2% |
| 1.0-1.5 | 39 | 0.22 m | 1.3 m | 6.5 m | 16.8 m | 1.2% |
| 1.5-2.0 | 39 | 0.30 m | 1.7 m | 5.7 m | 22.9 m | 1.3% |
| 2.0-2.5 | 39 | 0.37 m | 2.4 m | 7.5 m | 29.6 m | 1.0% |
| 2.5-3.0 | 39 | 0.49 m | 2.9 m | 9.3 m | 37.4 m | 1.2% |
| 3.0-3.5 | 39 | 0.63 m | 3.4 m | 11.2 m | 45.2 m | 1.2% |
| 3.5-4.0 | 39 | 0.77 m | 4.4 m | 14.1 m | 57.4 m | 1.4% |
| 4.0-4.5 | 39 | 0.90 m | 5.0 m | 16.8 m | 72.7 m | 1.4% |
| 4.5-5.0 | 39 | 1.13 m | 5.7 m | 20.8 m | 89.3 m | 1.6% |
| 5.0-5.5 | 39 | 1.88 m | 7.0 m | 24.3 m | 106.4 m | 1.6% |
| 5.5-6.0 | 39 | 2.83 m | 9.0 m | 27.3 m | 123.4 m | 1.9% |
| 6.0-6.5 | 39 | 4.12 m | 10.6 m | 30.1 m | 141.7 m | 1.9% |
| 6.5-7.0 | 39 | 5.73 m | 12.8 m | 33.9 m | 160.8 m | 2.2% |

## Last 30 days (predictions whose week ended in them)

39 predictions graded, starting 2026-12-01T07:14:42Z to 2026-12-21T23:14:42Z (orbit source: CODE 39). 0 could not be graded.

### GPS

| days ahead | predictions | median | 95% | 95%, worst prediction | worst sample | over stated accuracy |
| --- | --- | --- | --- | --- | --- | --- |
| 0.0-0.5 | 39 | 0.24 m | 0.8 m | 2.1 m | 6.7 m | 1.5% |
| 0.5-1.0 | 39 | 0.34 m | 1.5 m | 3.0 m | 7458.7 m | 2.2% |
| 1.0-1.5 | 39 | 0.44 m | 2.1 m | 4.8 m | 10432.3 m | 1.1% |
| 1.5-2.0 | 39 | 0.56 m | 3.3 m | 6.7 m | 13793.5 m | 2.1% |
| 2.0-2.5 | 39 | 0.75 m | 5.4 m | 17.5 m | 17318.7 m | 1.6% |
| 2.5-3.0 | 39 | 0.96 m | 7.4 m | 20.6 m | 20925.6 m | 2.6% |
| 3.0-3.5 | 39 | 1.22 m | 9.9 m | 22.8 m | 24578.9 m | 2.6% |
| 3.5-4.0 | 39 | 1.47 m | 12.4 m | 25.3 m | 28261.0 m | 3.1% |
| 4.0-4.5 | 39 | 1.74 m | 14.7 m | 30.1 m | 31962.6 m | 3.2% |
| 4.5-5.0 | 39 | 2.27 m | 17.8 m | 37.3 m | 35677.9 m | 3.8% |
| 5.0-5.5 | 39 | 2.67 m | 19.9 m | 45.7 m | 39403.9 m | 3.9% |
| 5.5-6.0 | 39 | 3.01 m | 23.1 m | 54.2 m | 43138.0 m | 4.1% |
| 6.0-6.5 | 39 | 3.47 m | 26.3 m | 63.5 m | 46879.3 m | 4.3% |
| 6.5-7.0 | 39 | 3.93 m | 29.1 m | 73.0 m | 50626.5 m | 4.5% |

### Galileo

| days ahead | predictions | median | 95% | 95%, worst prediction | worst sample | over stated accuracy |
| --- | --- | --- | --- | --- | --- | --- |
| 0.0-0.5 | 39 | 0.12 m | 0.6 m | 1.7 m | 7.5 m | 1.5% |
| 0.5-1.0 | 39 | 0.16 m | 0.9 m | 5.6 m | 15.5 m | 2.2% |
| 1.0-1.5 | 39 | 0.22 m | 1.3 m | 6.5 m | 16.8 m | 1.2% |
| 1.5-2.0 | 39 | 0.30 m | 1.7 m | 5.7 m | 22.9 m | 1.3% |
| 2.0-2.5 | 39 | 0.37 m | 2.4 m | 7.5 m | 29.6 m | 1.0% |
| 2.5-3.0 | 39 | 0.49 m | 2.9 m | 9.3 m | 37.4 m | 1.2% |
| 3.0-3.5 | 39 | 0.63 m | 3.4 m | 11.2 m | 45.2 m | 1.2% |
| 3.5-4.0 | 39 | 0.77 m | 4.4 m | 14.1 m | 57.4 m | 1.4% |
| 4.0-4.5 | 39 | 0.90 m | 5.0 m | 16.8 m | 72.7 m | 1.4% |
| 4.5-5.0 | 39 | 1.13 m | 5.7 m | 20.8 m | 89.3 m | 1.6% |
| 5.0-5.5 | 39 | 1.88 m | 7.0 m | 24.3 m | 106.4 m | 1.6% |
| 5.5-6.0 | 39 | 2.83 m | 9.0 m | 27.3 m | 123.4 m | 1.9% |
| 6.0-6.5 | 39 | 4.12 m | 10.6 m | 30.1 m | 141.7 m | 1.9% |
| 6.5-7.0 | 39 | 5.73 m | 12.8 m | 33.9 m | 160.8 m | 2.2% |

## Files

- `predictions.csv`: one line per published prediction; `id` is its commit on `ephemeris-data`.
- `grades.csv`: per graded prediction, constellation (G, E) and half-day of age. `expected_samples` minus `samples` is what the satellites did not broadcast.

Broadcasts: International GNSS Service (IGS), via BKG. MIT licence.
