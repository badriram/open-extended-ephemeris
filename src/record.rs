// SPDX-License-Identifier: MIT
//! The accuracy record: grade every published prediction once its seven days have passed, with the
//! comparison and range error of `grade`, and append the result to a history that is only ever
//! added to.
//!
//! In: a list of publications (id, time, whether its files could be fetched), a folder with their
//! files (ID.rnx, ID.json) and the history so far. Out, in the history folder:
//!   predictions.csv  one line per publication: graded, or a gap and why
//!   grades.csv       per graded prediction, constellation and half-day of age
//!   methods.csv      which rules made each graded prediction (predict::METHOD), so that figures from
//!                    before and after a change are never mixed. It came later than the other two:
//!                    predictions graded before it began are method 1.
//!   README.md        the summary, rewritten each time
//! Anything missing is a reason to try again the next day; after GIVE_UP_DAYS it becomes a gap.
use crate::fetch::{brdc_urls, read_text};
use crate::grade::{bins, compare};
use crate::linalg::median;
use crate::predict::METHOD;
use crate::rinex::{read_nav, sat_sys, Navs};
use crate::select::parse_iso;
use crate::time::*;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

const DAY: f64 = 86400.0;
/// Half-day bins from age 0 to 7 days.
const BINS: usize = 14;
/// The least share of the expected samples each half-day must have. A satellite or two out of
/// service is normal; less than this means the broadcast files have holes, and a grade from what
/// is left could flatter the prediction.
const MIN_COVERAGE: f64 = 0.85;
/// Days after a prediction's start at which a problem becomes a gap: ten days of retries.
const GIVE_UP_DAYS: f64 = 18.0;
/// Wait this long after the last day ends, for BKG to complete that day's file.
const SETTLE: f64 = 3.0 * 3600.0;

const PREDICTIONS_HEADER: &str = "id,published,made,prediction_start,orbit_source,orbit_files,gps_satellites,galileo_satellites,status,reason";
const GRADES_HEADER: &str = "id,system,age_from_days,age_to_days,satellites,samples,expected_samples,median_m,p95_m,worst_m,samples_over_stated";

const METHODS_HEADER: &str = "id,method";

pub struct Published { pub id: String, pub time: String, pub state: String }

#[derive(Clone, Default)]
struct Prediction { id: String, published: String, made: String, start: String, source: String, graded: bool, reason: String, method: u32 }

#[derive(Clone)]
struct Grade { id: String, sys: char, bin: usize, satellites: usize, samples: usize, median: f64, p95: f64, worst: f64, over: usize }

/// The history: the files' text exactly as read, plus what was parsed from it.
pub struct History { predictions_csv: String, grades_csv: String, methods_csv: String, predictions: Vec<Prediction>, grades: Vec<Grade> }

impl History {
    pub fn empty() -> History {
        History { predictions_csv: format!("{PREDICTIONS_HEADER}\n"), grades_csv: format!("{GRADES_HEADER}\n"),
                  methods_csv: format!("{METHODS_HEADER}\n"), predictions: vec![], grades: vec![] }
    }

    /// Read and check the whole history. Any damage is an error: it must stop the run, not start a
    /// new history over the old one. `methods_csv` is None in a history from before it.
    pub fn parse(predictions_csv: String, grades_csv: String, methods_csv: Option<String>) -> Result<History, String> {
        let methods_csv = methods_csv.unwrap_or(format!("{METHODS_HEADER}\n"));
        let mut h = History { predictions_csv, grades_csv, methods_csv, ..History::empty() };
        let rows = |text: &str, header: &str, name: &str| -> Result<Vec<Vec<String>>, String> {
            if !text.ends_with('\n') || text.lines().next() != Some(header) { return Err(format!("{name}: damaged or not a history")); }
            let n = header.split(',').count();
            text.lines().skip(1).enumerate().map(|(k, l)| {
                let v: Vec<String> = l.split(',').map(String::from).collect();
                if v.len() == n { Ok(v) } else { Err(format!("{name} line {}: {} fields, not {n}", k + 2, v.len())) }
            }).collect()
        };
        for v in rows(&h.predictions_csv, PREDICTIONS_HEADER, "predictions.csv")? {
            if v[8] != "graded" && v[8] != "gap" { return Err(format!("predictions.csv: status {}", v[8])); }
            h.predictions.push(Prediction { id: v[0].clone(), published: v[1].clone(), made: v[2].clone(), start: v[3].clone(),
                                            source: v[4].clone(), graded: v[8] == "graded", reason: v[9].clone(), method: 1 });
        }
        for v in rows(&h.grades_csv, GRADES_HEADER, "grades.csv")? {
            let num = |k: usize| v[k].parse::<f64>().map_err(|_| format!("grades.csv: {} is not a number", v[k]));
            h.grades.push(Grade { id: v[0].clone(), sys: v[1].chars().next().unwrap_or('?'), bin: (num(2)? * 2.0).round() as usize,
                                  satellites: num(4)? as usize, samples: num(5)? as usize, median: num(7)?, p95: num(8)?, worst: num(9)?, over: num(10)? as usize });
        }
        let mut bins_of: BTreeMap<&str, usize> = BTreeMap::new();
        for g in &h.grades { *bins_of.entry(&g.id).or_default() += 1; }
        let graded: BTreeSet<&str> = h.predictions.iter().filter(|p| p.graded).map(|p| p.id.as_str()).collect();
        if graded.iter().any(|id| bins_of.get(id).map_or(true, |n| n % BINS != 0)) || bins_of.keys().any(|id| !graded.contains(id)) {
            return Err("predictions.csv and grades.csv do not match".into());
        }
        let mut methods: BTreeMap<String, u32> = BTreeMap::new();
        for v in rows(&h.methods_csv, METHODS_HEADER, "methods.csv")? {
            methods.insert(v[0].clone(), v[1].parse().map_err(|_| format!("methods.csv: method {}", v[1]))?);
        }
        // from the first one listed on, every graded prediction is
        let mut listed = 0;
        for p in h.predictions.iter_mut().filter(|p| p.graded) {
            match methods.get(&p.id) { Some(m) => { p.method = *m; listed += 1; } None if listed > 0 => return Err(format!("methods.csv: {} is missing", p.id)), None => {} }
        }
        if listed != methods.len() { return Err("methods.csv and predictions.csv do not match".into()); }
        Ok(h)
    }

    fn add(&mut self, p: Prediction, orbit_files: &str, sats: (usize, usize), grades: Vec<(String, Grade)>) {
        let clean = |s: &str| s.replace([',', '\n', '\r'], ";");
        self.predictions_csv += &format!("{},{},{},{},{},{},{},{},{},{}\n", p.id, p.published, p.made, p.start, p.source, clean(orbit_files),
                                         sats.0, sats.1, if p.graded { "graded" } else { "gap" }, clean(&p.reason));
        if p.graded { self.methods_csv += &format!("{},{}\n", p.id, p.method); }
        for (line, g) in grades { self.grades_csv += &line; self.grades.push(g); }
        self.predictions.push(Prediction { reason: clean(&p.reason), ..p });
    }
}

/// The string value of a key in the flat JSON that `predict` writes.
fn json_str(text: &str, key: &str) -> Option<String> {
    let rest = text.split_once(&format!("\"{key}\":"))?.1.trim_start().strip_prefix('"')?;
    Some(rest.split_once('"')?.0.to_string())
}

/// The "method" number in gps-7d.json; the first method did not write one.
fn method(json: &str) -> Result<u32, String> {
    let Some((_, rest)) = json.split_once("\"method\":") else { return Ok(1) };
    let n: String = rest.trim_start().chars().take_while(|c| c.is_ascii_digit()).collect();
    n.parse().map_err(|_| "gps-7d.json: \"method\" is not a number".into())
}

fn day_of(t: f64) -> i64 { ((t + UNIX_GPS0) / DAY).floor() as i64 }

fn day_name(day: i64) -> String {
    let (y, m, d, ..) = calendar(day as f64 * DAY - UNIX_GPS0);
    format!("{y:04}-{m:02}-{d:02}")
}

/// Grade one prediction. Err is why it cannot be graded now.
fn grade_one(id: &str, rnx: &str, start: f64, now: f64, truth: &mut dyn FnMut(i64) -> Option<Navs>)
             -> Result<((usize, usize), Vec<(String, Grade)>), String> {
    let mut p = Navs::new();
    read_nav(rnx, &mut p).map_err(|e| format!("predicted file: {e}"))?;
    let toes = || p.values().flatten().map(|r| r.toe_abs);
    let (first, last) = (toes().fold(f64::INFINITY, f64::min), toes().fold(f64::NEG_INFINITY, f64::max));
    if !((first - start).abs() <= 4.0 * 3600.0 && last >= start + 7.0 * DAY - 7200.0) {
        return Err("predicted file: does not cover the seven days gps-7d.json gives".into());
    }
    let (d0, d1) = (day_of(first - 3600.0), day_of(last + 3600.0));
    if day_of(now - SETTLE) <= d1 { return Err("its last day is not over yet".into()); }
    let mut t = Navs::new();
    let mut absent = vec![];
    for day in d0..=d1 {
        match truth(day) {
            Some(n) => for (sv, recs) in n { t.entry(sv).or_default().extend(recs); },
            None => absent.push(day_name(day)),
        }
    }
    if !absent.is_empty() { return Err(format!("no broadcast file for {}", absent.join(" "))); }
    let mut rows = vec![];
    let count = |c: char| p.keys().filter(|sv| sat_sys(**sv) == c).count();
    for sys in ['G', 'E'].into_iter().filter(|c| count(*c) > 0) {
        let one: Navs = p.iter().filter(|(sv, _)| sat_sys(**sv) == sys).map(|(sv, r)| (*sv, r.clone())).collect();
        // The last record's central two hours run a little past day 7; the record stops at 7.
        let all = bins(&compare(&one, &t));
        for i in 0..BINS {
            let Some(b) = all.get(i).filter(|b| b.expected > 0) else { return Err(format!("predicted file: nothing for {sys} at day {}", 0.5 * i as f64)) };
            let coverage = b.samples as f64 / b.expected as f64;
            if coverage < MIN_COVERAGE {
                return Err(format!("broadcasts cover only {:.0}% of {sys} at day {:.1}-{:.1}", 100.0 * coverage, b.from, b.from + 0.5));
            }
            if ![b.median, b.p95, b.worst].iter().all(|x| x.is_finite()) { return Err(format!("range error of {sys} is not a number at day {:.1}", b.from)); }
            rows.push((format!("{id},{sys},{:.1},{:.1},{},{},{},{:.3},{:.3},{:.3},{}\n", b.from, b.from + 0.5, b.satellites, b.samples, b.expected,
                               b.median, b.p95, b.worst, b.over),
                       Grade { id: id.into(), sys, bin: i, satellites: b.satellites, samples: b.samples, median: b.median, p95: b.p95, worst: b.worst, over: b.over }));
        }
    }
    Ok(((count('G'), count('E')), rows))
}

/// Grade what can be graded, append it to the history, and return what is still waiting and why.
/// `files` gives a publication's RINEX and JSON; `truth` a day's broadcasts (days since 1970).
pub fn update(h: &mut History, published: &[Published], now: f64, files: &dyn Fn(&str) -> Option<(String, String)>,
              truth: &mut dyn FnMut(i64) -> Option<Navs>) -> Result<Vec<(String, String)>, String> {
    let mut waiting = vec![];
    for q in published {
        if h.predictions.iter().any(|p| p.id == q.id) { continue; }
        let age = (now - parse_iso(&q.time)?) / DAY;
        let mut p = Prediction { id: q.id.clone(), published: q.time.clone(), ..Default::default() };
        let (mut orbit_files, mut repeat) = (String::new(), false);
        let result = match (q.state.as_str(), files(&q.id)) {
            ("kept", Some((rnx, json))) => (|| {
                p.made = json_str(&json, "made").ok_or("gps-7d.json: no \"made\"")?;
                p.start = json_str(&json, "prediction_starts").ok_or("gps-7d.json: no \"prediction_starts\"")?;
                p.method = method(&json)?;
                let orbit = json_str(&json, "orbit").or_else(|| json_str(&json, "igs_orbit")).ok_or("gps-7d.json: no \"orbit\"")?;
                orbit_files = orbit.split(',').map(|f| f.rsplit('/').next().unwrap_or(f)).collect::<Vec<_>>().join(";");
                p.source = if orbit.contains("COD0OPSPRD") { "CODE" } else if orbit.contains("IGS0OPSULT") { "IGS" } else { "other" }.into();
                // the same run's files pushed twice are one prediction
                repeat = h.predictions.iter().any(|x| x.graded && x.made == p.made && x.start == p.start);
                if repeat { return Err("already graded under another id".into()); }
                grade_one(&q.id, &rnx, parse_iso(&p.start)?, now, truth)
            })(),
            ("gone", _) => Err("its files were not kept".to_string()),
            _ => Err("its files could not be fetched".to_string()),
        };
        match result {
            Ok((sats, rows)) => { p.graded = true; h.add(p, &orbit_files, sats, rows); }
            Err(why) if repeat || age > GIVE_UP_DAYS || (q.state == "gone" && age > 1.0) => { p.reason = why; h.add(p, &orbit_files, (0, 0), vec![]); }
            Err(why) => waiting.push((q.time.clone(), why)),
        }
    }
    Ok(waiting)
}

/// One constellation's table over a set of predictions.
fn table(h: &History, ids: &BTreeSet<&str>, sys: char) -> String {
    let mut out = String::from("| days ahead | predictions | satellites | median | 95% | 95%, worst prediction | worst sample | over stated accuracy |\n| --- | --- | --- | --- | --- | --- | --- | --- |\n");
    for i in 0..BINS {
        let g: Vec<&Grade> = h.grades.iter().filter(|g| g.sys == sys && g.bin == i && ids.contains(g.id.as_str())).collect();
        if g.is_empty() { return "No predictions graded.\n".into(); }
        let typical = |f: &dyn Fn(&Grade) -> f64| median(&mut g.iter().map(|x| f(x)).collect());
        let most = |f: &dyn Fn(&Grade) -> f64| g.iter().map(|x| f(x)).fold(0.0, f64::max);
        let (over, n) = g.iter().fold((0, 0), |a, x| (a.0 + x.over, a.1 + x.samples));
        out += &format!("| {:.1}-{:.1} | {} | {:.1} | {:.2} m | {:.1} m | {:.1} m | {:.1} m | {:.1}% |\n", 0.5 * i as f64, 0.5 * (i + 1) as f64, g.len(),
                        g.iter().map(|x| x.satellites as f64).sum::<f64>() / g.len() as f64,
                        typical(&|x| x.median), typical(&|x| x.p95), most(&|x| x.p95), most(&|x| x.worst), 100.0 * over as f64 / n as f64);
    }
    out
}

pub fn summary(h: &History, waiting: &[(String, String)], now: f64) -> String {
    let mut out = String::from("# How accurate the published predictions turned out to be\n\n\
Every prediction published to the `ephemeris-data` branch of\n\
https://github.com/badriram/open-extended-ephemeris is kept, and graded once its seven days have\n\
passed against what the satellites actually broadcast. Nothing here is a backtest: these are the\n\
files users downloaded, published at the start of the week they are graded on. Updated daily.\n\n\
Range error is the satellite's contribution to the error of a distance measurement; a position is\n\
off by roughly twice it. Each prediction gets a median and a 95th percentile per half-day of age.\n\
The median and 95% columns are the middle prediction's; the next is the worst prediction's. \"Over\n\
stated accuracy\" is the share of samples whose error exceeded the accuracy the record itself states.\n\
Consecutive predictions overlap, so they are not independent.\n");
    out += &format!("\nPredictions are kept apart by the method that made them. Method {METHOD}, the current one, leaves out\n\
satellites that are about to be moved, have just been, or have too poor a clock, so its figures are\n\
over fewer satellites (the third column). Method 1 published them all.\n");
    let gaps = h.predictions.iter().filter(|p| !p.graded).count();
    out += &format!("\n{} published predictions graded, {gaps} could not be.\n", h.predictions.len() - gaps);
    let recent = |p: &&Prediction| parse_iso(&p.published).map_or(false, |t| t + 7.0 * DAY >= now - 30.0 * DAY);
    let of = |m: u32| h.predictions.iter().filter(move |p| p.graded && p.method == m);
    let mut sets: Vec<(String, Vec<&Prediction>)> = vec![
        (format!("Method {METHOD}, all time"), of(METHOD).collect()),
        (format!("Method {METHOD}, last 30 days (predictions whose week ended in them)"), of(METHOD).filter(recent).collect())];
    for m in (1..METHOD).rev() { sets.push((format!("Method {m}, no longer used"), of(m).collect())); }
    for (title, graded) in sets {
        out += &format!("\n## {title}\n\n");
        if graded.is_empty() { out += "No predictions graded.\n"; continue; }
        let starts: BTreeSet<&str> = graded.iter().map(|p| p.start.as_str()).collect();
        let mut by: BTreeMap<&str, usize> = BTreeMap::new();
        for p in &graded { *by.entry(&p.source).or_default() += 1; }
        out += &format!("{} predictions graded, starting {} to {} (orbit source: {}).\n", graded.len(),
                        starts.first().unwrap(), starts.last().unwrap(), by.iter().map(|(s, n)| format!("{s} {n}")).collect::<Vec<_>>().join(", "));
        let ids: BTreeSet<&str> = graded.iter().map(|p| p.id.as_str()).collect();
        out += &format!("\n### GPS\n\n{}\n### Galileo\n\n{}", table(h, &ids, 'G'), table(h, &ids, 'E'));
    }
    let gaps: Vec<&Prediction> = h.predictions.iter().filter(|p| !p.graded).collect();
    if !gaps.is_empty() {
        out += "\n## Not graded\n\nThe latest ten; all are in `predictions.csv`.\n\n";
        for p in gaps.iter().rev().take(10) { out += &format!("- published {}: {}\n", p.published, p.reason); }
    }
    let late: Vec<&(String, String)> = waiting.iter().filter(|(t, _)| parse_iso(t).map_or(true, |t| now - t > 9.0 * DAY)).collect();
    if !late.is_empty() {
        out += "\n## Overdue, tried again daily\n\n";
        for (t, why) in late { out += &format!("- published {t}: {why}\n"); }
    }
    out + "\n## Files\n\n\
- `predictions.csv`: one line per published prediction; `id` is its commit on `ephemeris-data`.\n\
- `methods.csv`: the method that made each graded prediction (those graded before the file began are method 1).\n\
- `grades.csv`: per graded prediction, constellation (G, E) and half-day of age. `expected_samples` minus `samples` is what the satellites did not broadcast.\n\n\
Broadcasts: International GNSS Service (IGS), via BKG. MIT licence.\n"
}

/// The broadcasts of one day: from `dir` if the file is there, else from BKG.
fn broadcasts(dir: Option<&str>, day: i64) -> Option<Navs> {
    let (y, ..) = calendar(day as f64 * DAY - UNIX_GPS0);
    brdc_urls(y, day - days_from_civil(y, 1, 1) + 1).iter().find_map(|url| {
        let local = dir.map(|d| format!("{d}/{}", url.rsplit('/').next().unwrap()));
        let text = match local { Some(f) => read_text(&f), None => read_text(url) };
        let mut n = Navs::new();
        read_nav(&text.ok()?, &mut n).ok()?;
        (!n.is_empty()).then_some(n)
    })
}

pub fn run(args: &[String]) -> Result<(), String> {
    let (mut published, mut kept, mut history, mut dir, mut new) = (None, None, None, None, false);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let slot = match a.as_str() {
            "--new" => { new = true; continue; }
            "--published" => &mut published,
            "--kept" => &mut kept,
            "--history" => &mut history,
            "--broadcasts" => &mut dir,
            _ => return Err(format!("record: unknown argument {a}")),
        };
        *slot = Some(it.next().ok_or_else(|| format!("{a} needs a value"))?.clone());
    }
    let (Some(published), Some(kept), Some(history)) = (published, kept, history) else {
        return Err("record needs --published, --kept and --history".into());
    };
    let file = |name: &str| Path::new(&history).join(name);
    const FILES: [&str; 3] = ["predictions.csv", "grades.csv", "methods.csv"];
    let mut h = if new {
        if FILES.iter().any(|f| file(f).exists()) { return Err("--new, but there is a history already".into()); }
        History::empty()
    } else {
        let read = |n: &str| std::fs::read_to_string(file(n)).map_err(|e| format!("{n}: {e} (--new starts a history)"));
        let methods = if file("methods.csv").exists() { Some(read("methods.csv")?) } else { None };
        History::parse(read("predictions.csv")?, read("grades.csv")?, methods)?
    };
    let list = std::fs::read_to_string(&published).map_err(|e| format!("{published}: {e}"))?;
    let list: Vec<Published> = list.lines().map(|l| {
        let v: Vec<&str> = l.split('\t').collect();
        if v.len() == 3 { Ok(Published { id: v[0].into(), time: v[1].into(), state: v[2].into() }) } else { Err(format!("{published}: {l}")) }
    }).collect::<Result<_, _>>()?;
    let files = |id: &str| Some((std::fs::read_to_string(format!("{kept}/{id}.rnx")).ok()?, std::fs::read_to_string(format!("{kept}/{id}.json")).ok()?));
    // each day's file is read once a run, whether or not it could be had
    let mut days: BTreeMap<i64, Option<Navs>> = BTreeMap::new();
    let mut truth = |day: i64| days.entry(day).or_insert_with(|| broadcasts(dir.as_deref(), day)).clone();
    let (now, before) = (now_gps(), (h.predictions.len(), h.predictions.iter().filter(|p| p.graded).count()));
    let waiting = update(&mut h, &list, now, &files, &mut truth)?;
    for (name, text) in [("predictions.csv", &h.predictions_csv), ("grades.csv", &h.grades_csv), ("methods.csv", &h.methods_csv), ("README.md", &summary(&h, &waiting, now))] {
        std::fs::write(file(name), text).map_err(|e| format!("{name}: {e}"))?;
    }
    let graded = h.predictions.iter().filter(|p| p.graded).count() - before.1;
    println!("{graded} graded, {} gaps recorded, {} waiting", h.predictions.len() - before.0 - graded, waiting.len());
    for (t, why) in &waiting { println!("  waiting: published {t}: {why}"); }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rinex::{write_nav, Nav};

    const START: &str = "2026-12-01T00:00:00Z";

    /// A record of a satellite at toe; its clock is off by `clock_m`, and it claims 5 m accuracy.
    fn rec(sys: char, toe: f64, clock_m: f64) -> Nav {
        // one orbit seen from any toe: M0 moves with it, and Omega0 makes up for the week's restart
        let gm = if sys == 'E' { crate::lnav::GM_GAL } else { crate::lnav::GM };
        let m0 = (gm / 5153.8f64.powi(6)).sqrt() * (toe - start());
        let node = -crate::lnav::OMEGA_E * WEEK * ((toe / WEEK).floor() - (start() / WEEK).floor());
        Nav {
            sys, ds: if sys == 'E' { 517.0 } else { 0.0 },
            p: [5153.8, 0.01, m0, 0.5, 0.94, node, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            toe_abs: toe, toc_abs: toe, af0: 1e-4 + clock_m / 299792458.0, af1: 0.0, af2: 0.0, iode: 1.0, iodc: 1.0,
            svacc: 5.0, health: 0.0, tgd: 0.0, ttx: 0.0,
        }
    }

    fn start() -> f64 { parse_iso(START).unwrap() }

    /// A week of records every 2 h, the error growing by 1 m a day.
    fn week() -> Vec<(u8, Nav)> {
        let first = (start() / 7200.0).ceil() * 7200.0;
        (0..84).flat_map(|i| {
            let e = i as f64 / 12.0;
            [(1u8, rec('G', first + 7200.0 * i as f64, e)), (101u8, rec('E', first + 7200.0 * i as f64, e))]
        }).collect()
    }

    fn json() -> String {
        format!("{{\n  \"made\": \"{START}\",\n  \"orbit\": \"https://x/COD0OPSPRD_A.SP3,https://x/COD0OPSPRD_B.SP3\",\n  \"prediction_starts\": \"{START}\",\n}}")
    }

    fn files(_: &str) -> Option<(String, String)> { Some((write_nav(&week(), &[]), json())) }

    /// What the satellites broadcast on a day: the same orbits, with no error.
    fn truth(day: i64) -> Option<Navs> {
        let mut n = Navs::new();
        for (sv, mut r) in week() {
            r.af0 = 1e-4;
            if day_of(r.toe_abs) == day { n.entry(sv).or_default().push(r); }
        }
        Some(n)
    }

    fn publication(id: &str, state: &str) -> Published { Published { id: id.into(), time: START.into(), state: state.into() } }

    fn at(days: f64) -> f64 { start() + days * DAY }

    fn graded() -> History {
        let mut h = History::empty();
        assert!(update(&mut h, &[publication("a", "kept")], at(9.0), &files, &mut truth).unwrap().is_empty());
        h
    }

    #[test]
    fn half_day_bins_from_zero_to_seven() {
        let h = graded();
        assert_eq!(h.grades.len(), 2 * BINS);
        for sys in ['G', 'E'] {
            let g: Vec<&Grade> = h.grades.iter().filter(|g| g.sys == sys).collect();
            assert_eq!(g.iter().map(|g| g.bin).collect::<Vec<_>>(), (0..BINS).collect::<Vec<_>>());
            // 0.5 days is 48 quarter-hours; the first record's two hours start an hour in
            assert_eq!(g[0].samples, 44);
            assert!(g[1..].iter().all(|g| g.samples == 48));
            // the error is the record's age: it passes the stated 5 m on the sixth day
            assert!((g[13].worst - 83.0 / 12.0).abs() < 0.01, "{}", g[13].worst);
            assert!(g.windows(2).all(|w| w[1].median > w[0].median));
            assert_eq!((g[9].over, g[13].over), (0, 48));
        }
        assert!(h.predictions_csv.contains("COD0OPSPRD_A.SP3;COD0OPSPRD_B.SP3,1,1,graded,"));
    }

    #[test]
    fn a_boundary_age_falls_in_the_later_bin() {
        let s = Some(crate::grade::Sample { sisre: 1.0, orbit: 0.0, clock: 0.0, over: false });
        let b = bins(&[0.0, 0.499, 0.5, 1.0].map(|age| crate::grade::Point { sv: 1, age, sample: if age == 1.0 { None } else { s } }));
        assert_eq!(b.iter().map(|b| (b.expected, b.samples)).collect::<Vec<_>>(), [(2, 2), (1, 1), (1, 0)]);
        assert!(b[2].median.is_nan());
    }

    #[test]
    fn never_graded_twice() {
        let mut h = graded();
        let before = (h.predictions_csv.clone(), h.grades_csv.clone());
        let mut asked = false;
        update(&mut h, &[publication("a", "kept")], at(10.0), &files, &mut |d| { asked = true; truth(d) }).unwrap();
        assert_eq!(before, (h.predictions_csv.clone(), h.grades_csv.clone()));
        assert!(!asked);
        // the same run's files under another commit are noted, not counted again
        update(&mut h, &[publication("b", "kept")], at(10.0), &files, &mut truth).unwrap();
        assert_eq!(before.1, h.grades_csv);
        assert!(h.predictions_csv.contains("gap,already graded under another id"));
    }

    #[test]
    fn waits_for_the_week_to_pass() {
        let mut h = History::empty();
        for days in [0.5, 6.9, 7.1] {
            let w = update(&mut h, &[publication("a", "kept")], at(days), &files, &mut truth).unwrap();
            assert_eq!(w.len(), 1, "day {days}");
        }
        assert!(h.predictions.is_empty() && h.grades.is_empty());
    }

    #[test]
    fn missing_broadcasts_wait_then_become_a_gap() {
        let hole = day_of(start()) + 6;
        let nothing = |d: i64| if d == hole { None } else { truth(d) };
        let partial = |d: i64| if d == hole { Some(truth(d)?.into_iter().map(|(sv, r)| (sv, r[..4].to_vec())).collect()) } else { truth(d) };
        for (source, why) in [(&nothing as &dyn Fn(i64) -> Option<Navs>, "no broadcast file for 2026-12-07"), (&partial, "broadcasts cover only")] {
            let mut h = History::empty();
            let w = update(&mut h, &[publication("a", "kept")], at(9.0), &files, &mut |d| source(d)).unwrap();
            assert!(w[0].1.contains(why), "{}", w[0].1);
            assert!(h.predictions.is_empty() && h.grades.is_empty());
            // the next day the file is there
            let mut later = History::empty();
            update(&mut later, &[publication("a", "kept")], at(10.0), &files, &mut truth).unwrap();
            assert_eq!(later.grades.len(), 2 * BINS);
            // it never came
            assert!(update(&mut h, &[publication("a", "kept")], at(18.5), &files, &mut |d| source(d)).unwrap().is_empty());
            assert!(h.grades.is_empty() && !h.predictions[0].graded && h.predictions[0].reason.contains(why));
            assert!(summary(&h, &[], at(18.5)).contains("0 published predictions graded, 1 could not be"));
        }
    }

    #[test]
    fn missing_predictions_are_recorded() {
        let mut h = History::empty();
        let list = [publication("a", "gone"), publication("b", "retry")];
        assert_eq!(update(&mut h, &list, at(9.0), &|_| None, &mut truth).unwrap().len(), 1);
        assert_eq!(h.predictions[0].reason, "its files were not kept");
        update(&mut h, &list, at(19.0), &|_| None, &mut truth).unwrap();
        assert_eq!(h.predictions[1].reason, "its files could not be fetched");
        // a truncated file is a failure, not a grade of what is left
        let cut = |_: &str| Some((write_nav(&week()[..100], &[]), json()));
        let mut h = History::empty();
        assert!(update(&mut h, &[publication("a", "kept")], at(9.0), &cut, &mut truth).unwrap()[0].1.contains("does not cover"));
    }

    #[test]
    fn history_survives_and_damage_stops_the_run() {
        let h = graded();
        let (p, g) = (h.predictions_csv.clone(), h.grades_csv.clone());
        let mut h = History::parse(p.clone(), g.clone(), Some(h.methods_csv.clone())).unwrap();
        update(&mut h, &[publication("a", "kept"), publication("c", "gone")], at(9.0), &files, &mut truth).unwrap();
        assert!(h.predictions_csv.starts_with(&p) && h.predictions_csv.len() > p.len());
        assert_eq!(h.grades_csv, g);
        for (p, g) in [(String::new(), g.clone()), ("404: Not Found".into(), g.clone()), (p.clone(), String::new()),
                       (p.clone(), g[..g.len() - 9].into()), (p.clone(), format!("{GRADES_HEADER}\n")),
                       (format!("{PREDICTIONS_HEADER}\n"), g.clone())] {
            assert!(History::parse(p, g, None).is_err());
        }
    }

    #[test]
    fn methods_are_never_mixed() {
        // a history from before methods.csv: method 1
        let old = graded();
        let mut h = History::parse(old.predictions_csv.clone(), old.grades_csv.clone(), None).unwrap();
        assert_eq!(h.predictions[0].method, 1);
        // the next one says method 2, was made at another time, and has no error at all
        let new = |_: &str| Some((write_nav(&week().into_iter().map(|(sv, mut r)| { r.af0 = 1e-4; (sv, r) }).collect::<Vec<_>>(), &[]),
                                  json().replacen(START, "2026-12-01T00:00:05Z", 1).replace("\"orbit\"", "\"method\": 2,\n  \"orbit\"")));
        update(&mut h, &[publication("n", "kept")], at(9.0), &new, &mut truth).unwrap();
        assert_eq!(h.methods_csv, "id,method\nn,2\n");
        assert_eq!(h.predictions.iter().map(|p| p.method).collect::<Vec<_>>(), [1, 2]);
        let text = summary(&h, &[], at(9.0));
        let (now, before) = text.split_once("## Method 1").unwrap();
        assert!(now.contains("1 predictions graded") && now.contains("| 6.5-7.0 | 1 | 1.0 | 0.00 m |") && !now.contains("| 6.5-7.0 | 1 | 1.0 | 6."), "{now}");
        assert!(before.contains("| 6.5-7.0 | 1 | 1.0 | 6."), "{before}");
        // read back the same; a lost or damaged list is an error
        let (p, g) = (h.predictions_csv.clone(), h.grades_csv.clone());
        assert_eq!(History::parse(p.clone(), g.clone(), Some(h.methods_csv.clone())).unwrap().predictions[1].method, 2);
        for bad in ["", "id,method\nx,2\n", "id,method\na,1\n", "id,method\nn,two\n"] {
            assert!(History::parse(p.clone(), g.clone(), Some(bad.into())).is_err(), "{bad}");
        }
        assert!(method("{\"method\": \"x\"}").is_err());
    }
}
