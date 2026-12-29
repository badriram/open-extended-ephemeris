// SPDX-License-Identifier: MIT
//! Grade a predicted RINEX file against what the satellites actually broadcast: for every
//! predicted record, over its central two hours at 15-minute steps, compare with the broadcast
//! record a receiver would have used then. Reported by age (from the first predicted record):
//! signal-in-space range error (median, 95th percentile, worst), median orbit error, and the
//! worst satellites.
use crate::fetch::read_text;
use crate::linalg::{median, percentile};
use crate::predict::sisre;
use crate::rinex::{read_nav, Navs};

/// One comparison: a predicted record at a time within its central two hours, against the
/// broadcast record a receiver would have used then.
#[derive(Clone, Copy)]
pub struct Sample { pub sisre: f64, pub orbit: f64, pub clock: f64, pub over: bool }

/// Every comparison a prediction calls for, with its age in days from the first predicted record.
/// `sample` is None where the satellite broadcast nothing usable, so callers can count the holes.
pub struct Point { pub sv: u8, pub age: f64, pub sample: Option<Sample> }

pub fn compare(p: &Navs, t: &Navs) -> Vec<Point> {
    let t0 = p.values().flatten().map(|r| r.toe_abs).fold(f64::INFINITY, f64::min) - 7200.0;
    let mut points = vec![];
    for (sv, recs) in p {
        let tb = t.get(sv).map_or(&[][..], |v| &v[..]);
        for r in recs {
            for k in 0..8 {
                let tt = r.toe_abs - 3600.0 + 900.0 * k as f64;
                let sample = tb.iter().filter(|b| (b.toe_abs - tt).abs() <= 7200.0)
                    .min_by(|a, b| (a.toe_abs - tt).abs().partial_cmp(&(b.toe_abs - tt).abs()).unwrap())
                    .map(|b| {
                        let (s, d3) = sisre(r, b, tt);
                        let dclk = 299792458.0 * (r.clock(tt) - b.clock(tt));
                        Sample { sisre: s, orbit: d3, clock: dclk.abs(), over: s > r.svacc }
                    });
                points.push(Point { sv: *sv, age: (tt - t0) / 86400.0, sample });
            }
        }
    }
    points
}

/// The samples of one half-day of age. With no samples the statistics are NaN.
pub struct Bin {
    pub from: f64, pub expected: usize, pub samples: usize, pub satellites: usize,
    pub median: f64, pub p95: f64, pub worst: f64, pub orbit: f64, pub clock: f64, pub over: usize,
}

/// Half-day bins, from age 0 to the oldest point.
pub fn bins(points: &[Point]) -> Vec<Bin> {
    let index = |p: &Point| (p.age / 0.5).floor() as usize;
    let n = points.iter().map(|p| index(p) + 1).max().unwrap_or(0);
    (0..n).map(|i| {
        let all: Vec<&Point> = points.iter().filter(|p| index(p) == i).collect();
        let sel: Vec<(u8, Sample)> = all.iter().filter_map(|p| p.sample.map(|s| (p.sv, s))).collect();
        let column = |f: &dyn Fn(&Sample) -> f64| -> Vec<f64> { sel.iter().map(|(_, s)| f(s)).collect() };
        let (mut e, mut o, mut c) = (column(&|s| s.sisre), column(&|s| s.orbit), column(&|s| s.clock));
        let mut bin = Bin {
            from: 0.5 * i as f64, expected: all.len(), samples: sel.len(),
            satellites: sel.iter().map(|(sv, _)| sv).collect::<std::collections::BTreeSet<_>>().len(),
            median: f64::NAN, p95: f64::NAN, worst: f64::NAN, orbit: f64::NAN, clock: f64::NAN,
            over: sel.iter().filter(|(_, s)| s.over).count(),
        };
        if !sel.is_empty() {
            bin.worst = e.iter().cloned().fold(0.0, f64::max);
            (bin.median, bin.p95) = (median(&mut e), percentile(&mut e, 95.0));
            (bin.orbit, bin.clock) = (median(&mut o), median(&mut c));
        }
        bin
    }).collect()
}

pub fn run(pred: &str, truth: &[String]) -> Result<(), String> {
    // "--system E" anywhere among the arguments grades one constellation
    let (mut sys, mut files) = (None, vec![]);
    let mut it = truth.iter();
    while let Some(a) = it.next() {
        if a == "--system" { sys = it.next().and_then(|s| s.chars().next()); } else { files.push(a.clone()); }
    }
    let truth = &files[..];
    let mut p = Navs::new();
    read_nav(&read_text(pred)?, &mut p)?;
    if let Some(c) = sys { p.retain(|sv, _| crate::rinex::sat_sys(*sv) == c); }
    let mut t = Navs::new();
    for f in truth { read_nav(&read_text(f)?, &mut t)?; }
    let points = compare(&p, &t);
    if points.iter().all(|p| p.sample.is_none()) { return Err("no overlap between the prediction and the broadcasts".into()); }
    println!("days      | range error median / 95% / worst | orbit 3D median | clock |median| | over stated accuracy");
    for b in bins(&points).iter().filter(|b| b.samples > 0) {
        println!("{:3.1}-{:3.1}   | {:6.2} / {:6.2} / {:6.1} m        | {:6.2} m        | {:6.2} m       | {:5.1}%",
                 b.from, b.from + 0.5, b.median, b.p95, b.worst, b.orbit, b.clock, 100.0 * b.over as f64 / b.samples as f64);
    }
    let mut worst: std::collections::BTreeMap<u8, f64> = Default::default();
    for p in &points { if let Some(s) = p.sample { let w = worst.entry(p.sv).or_insert(0.0); *w = w.max(s.sisre); } }
    let mut worst: Vec<(u8, f64)> = worst.into_iter().collect();
    worst.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    println!("worst satellites: {}", worst.iter().take(5).map(|(s, v)| format!("{} {v:.1} m", crate::rinex::sat_name(*s))).collect::<Vec<_>>().join(", "));
    Ok(())
}
