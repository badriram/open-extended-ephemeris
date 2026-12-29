// SPDX-License-Identifier: MIT
//! Which predicted records not to publish: those a satellite is not expected to live up to. A receiver
//! does without a missing satellite better than with one that is hundreds of metres out.
//!
//! 1. Moves announced ahead (notices.rs): everything from the planned start on. The satellite comes
//!    back by itself once it is in the orbit source again and agrees with its own broadcasts.
//! 2. Other announced outages (maintenance): the records of the outage only.
//! 3. Unhealthy now, by its newest broadcast.
//! 4. Already moved, or its clock already off: the prediction disagrees with its newest broadcast.
//! 5. A poor clock: records whose own stated accuracy is worse than ACCURACY_LIMIT.
use crate::linalg::median;
use crate::notices::Plan;
use crate::predict::{fit_clock_poly, sisre};
use crate::rinex::{read_nav, sat_name, sat_sys, Nav, Navs};
use crate::time::iso_utc;
use std::collections::BTreeMap;

const HOUR: f64 = 3600.0;
const DAY: f64 = 86400.0;
/// A record is fitted to, and may be used for, two hours either side of its reference time.
const REACH: f64 = 2.0 * HOUR;
/// Range error against the newest broadcast that means a satellite is no longer where predicted. In
/// 153 published predictions a moved satellite was 4 km out or more, E09 with its failing clock up to
/// 126 m, and no other satellite more than 8 m.
const JUMP_M: f64 = 30.0;
/// Records stating a worse accuracy than this are left out (results/2026-12-29-withholding.md).
const ACCURACY_LIMIT: f64 = 60.0;
/// ... but never so many that fewer satellites than this are left at any time: GPS, Galileo.
const FLOOR: [usize; 2] = [24, 18];

/// 95th-percentile range error by day of age in the backtest, as metres for the URA index.
const URA_BY_DAY: [f64; 7] = [1.6, 4.3, 7.0, 9.8, 12.3, 15.0, 18.0];

/// How badly a satellite's clock has lately been predicted, metres: fit the clock model to the 3.5
/// days of broadcast clocks (time, clock) before the last 1.5, predict those, take the median error.
/// Done five times, ending now and up to two days ago, and the worst taken: one try often comes out
/// well by luck for a clock that wanders.
pub fn clock_error(clocks: &[(f64, f64)], now: f64) -> Option<f64> {
    let now = clocks.iter().map(|c| c.0).filter(|&t| t <= now).reduce(f64::max)?;
    (0..5).filter_map(|k| {
        let end = now - 0.5 * DAY * k as f64;
        let pts: Vec<(f64, f64)> = clocks.iter().map(|&(t, c)| (t - end, c)).filter(|&(t, _)| t >= -5.0 * DAY && t <= 0.0).collect();
        let (fit, test): (Vec<_>, Vec<_>) = pts.iter().partition(|&&(t, _)| t < -1.5 * DAY);
        if test.len() < 6 { return None; }
        let c = fit_clock_poly(&fit, true)?;
        Some(median(&mut test.iter().map(|&(t, y)| (299792458.0 * (c[0] + c[1] * t + c[2] * t * t - y)).abs()).collect()))
    }).reduce(f64::max)
}

/// The accuracy a record states: the population figure for its age, or more for a satellite whose
/// own clock error, grown with age (as the year of 2025 clocks grew, ~age^1.3) and doubled for a 95th
/// percentile, is larger. Receivers can then weight a poor clock down.
pub fn accuracy(own: Option<f64>, age_days: f64) -> f64 {
    let table = URA_BY_DAY[(age_days.max(0.0) as usize).min(URA_BY_DAY.len() - 1)];
    table.max(own.map_or(0.0, |e| 2.0 * e * (age_days.max(0.25) / 0.75).powf(1.3)))
}

/// The record a satellite sends now, the last of a list. GPS records are for even hours, and one that replaces another
/// within its two hours is given a reference time a few seconds earlier, so the newest is the earliest of the last two hours'.
pub fn newest(recs: &[Nav]) -> Option<&Nav> {
    let slot = |r: &Nav| if r.sys == 'G' { (r.toe_abs / 7200.0).round() } else { r.toe_abs };
    recs.iter().max_by(|a, b| slot(a).total_cmp(&slot(b)).then(b.toe_abs.total_cmp(&a.toe_abs)))
}

/// Records of one satellite left out for one reason.
#[derive(Clone, Debug, PartialEq)]
pub struct Withheld { pub sv: u8, pub from: f64, pub to: f64, pub records: usize, pub reason: String }

/// Remove from `entries` (sorted by time) what should not be published, given the broadcasts known now.
pub fn apply(entries: &mut Vec<(u8, Nav)>, navs: &Navs, plans: &[Plan], now: f64) -> Vec<Withheld> {
    // reasons that take a whole satellite
    let mut whole: BTreeMap<u8, String> = BTreeMap::new();
    for sv in entries.iter().map(|e| e.0).collect::<std::collections::BTreeSet<u8>>() {
        let Some(b) = navs.get(&sv).and_then(|v| newest(v)) else { continue };
        let r = entries.iter().filter(|e| e.0 == sv).map(|e| &e.1)
            .min_by(|x, y| (x.toe_abs - b.toe_abs).abs().total_cmp(&(y.toe_abs - b.toe_abs).abs())).unwrap();
        if b.health != 0.0 { whole.insert(sv, "broadcasting as unhealthy".into()); continue; }
        let t = b.toe_abs.clamp(r.toe_abs - REACH, r.toe_abs + REACH);
        if (b.toe_abs - t).abs() > REACH { continue; }      // no recent broadcast to compare with
        let e = sisre(r, b, t).0;
        if std::env::var("OEE_DEBUG").is_ok() { eprintln!("jump {} {e:.2}", sat_name(sv)); }
        if e > JUMP_M { whole.insert(sv, format!("{e:.0} m from its newest broadcast: moved, or its clock is off")); }
    }
    let planned = |sv: u8, toe: f64| -> Option<String> {
        plans.iter().filter(|p| p.prn == sv).find_map(|p| {
            let under_way = p.start <= now && p.end.map_or(false, |e| now < e);
            // an open-ended outage that has begun: the broadcast health decides
            if p.start <= now && !under_way { return None; }
            let hit = toe + REACH > p.start && (p.moves || p.end.map_or(true, |e| toe - REACH < e));
            hit.then(|| format!("{} from {} (NANU {})", if p.moves { "planned move or long outage" } else { "planned maintenance" }, iso_utc(p.start), p.nanu))
        })
    };
    // satellites left at each time, to keep the clock rule above the floor
    let mut reasons: Vec<Option<String>> = entries.iter().map(|(sv, r)| whole.get(sv).cloned().or_else(|| planned(*sv, r.toe_abs))).collect();
    let mut at: BTreeMap<(char, i64), Vec<usize>> = BTreeMap::new();
    for (k, (sv, r)) in entries.iter().enumerate() {
        if reasons[k].is_none() { at.entry((sat_sys(*sv), r.toe_abs as i64)).or_default().push(k); }
    }
    for ((sys, _), mut ks) in at {
        ks.sort_by(|a, b| entries[*b].1.svacc.total_cmp(&entries[*a].1.svacc));      // worst first
        let spare = ks.len().saturating_sub(FLOOR[(sys == 'E') as usize]);
        for k in ks.into_iter().take(spare).filter(|&k| entries[k].1.svacc > ACCURACY_LIMIT) {
            reasons[k] = Some(format!("poor clock: accuracy worse than {ACCURACY_LIMIT:.0} m"));
        }
    }
    let mut out: BTreeMap<(u8, String), Withheld> = BTreeMap::new();
    for ((sv, r), why) in entries.iter().zip(&reasons) {
        let Some(why) = why else { continue };
        let w = out.entry((*sv, why.clone())).or_insert(Withheld { sv: *sv, from: r.toe_abs, to: r.toe_abs, records: 0, reason: why.clone() });
        w.to = r.toe_abs;
        w.records += 1;
    }
    let mut keep = reasons.iter().map(|r| r.is_none());
    entries.retain(|_| keep.next().unwrap());
    out.into_values().collect()
}

/// For gps-7d.json.
pub fn json(list: &[Withheld]) -> String {
    list.iter().map(|w| format!("{{\"satellite\": \"{}\", \"records\": {}, \"from\": \"{}\", \"to\": \"{}\", \"reason\": \"{}\"}}",
                                sat_name(w.sv), w.records, iso_utc(w.from), iso_utc(w.to), w.reason)).collect::<Vec<_>>().join(", ")
}

/// What was, or could have been, received by `now`: GPS records are sent from two hours before their
/// reference time, Galileo ones from about it.
fn known(navs: Navs, now: f64) -> Navs {
    navs.into_iter().map(|(sv, v)| (sv, v.into_iter().filter(|r| r.toe_abs <= now + if r.sys == 'G' { REACH } else { 0.0 }).collect::<Vec<_>>()))
        .filter(|(_, v)| !v.is_empty()).collect()
}

/// `withhold`: apply today's rules to an older predicted file, with what was known when it was made.
/// How the rules were tested on the published predictions.
pub fn run(args: &[String]) -> Result<(), String> {
    let (mut at, mut out, mut advisory, mut files) = (None, None, String::from("none"), vec![]);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = || it.next().cloned().ok_or(format!("{a} needs a value"));
        match a.as_str() {
            "--at" => at = Some(crate::select::parse_iso(&val()?)?),
            "--out" => out = Some(val()?),
            "--advisory" => advisory = val()?,
            _ => files.push(a.clone()),
        }
    }
    let (Some(now), Some(out), [pred, broadcasts @ ..]) = (at, out, &files[..]) else { return Err("withhold needs --at, --out, a predicted file and broadcasts".into()) };
    let (mut p, mut navs) = (Navs::new(), Navs::new());
    read_nav(&crate::fetch::read_text(pred)?, &mut p)?;
    for f in broadcasts { read_nav(&crate::fetch::read_text(f)?, &mut navs)?; }
    let navs = known(navs, now);
    let mut entries: Vec<(u8, Nav)> = vec![];
    for (sv, recs) in p {
        let clocks: Vec<(f64, f64)> = navs.get(&sv).map_or(vec![], |v| v.iter().map(|r| (r.toc_abs, r.af0)).collect());
        let own = clock_error(&clocks, now);
        entries.extend(recs.into_iter().map(|mut r| { r.svacc = accuracy(own, (r.toe_abs - now) / DAY); (sv, r) }));
    }
    entries.sort_by(|a, b| a.1.toe_abs.total_cmp(&b.1.toe_abs).then(a.0.cmp(&b.0)));
    let (plans, status) = crate::notices::load(&advisory, now);
    let list = apply(&mut entries, &navs, &plans, now);
    std::fs::write(&out, crate::rinex::write_nav(&entries, &["REPLAY of a published prediction with other rules".into()])).map_err(|e| format!("{out}: {e}"))?;
    println!("{{\"advisory\": \"{status}\", \"withheld\": [{}]}}", json(&list));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: f64 = 2442.0 * 604800.0 + 3000.0;

    fn rec(sv: u8, toe: f64, accuracy: f64) -> (u8, Nav) {
        (sv, Nav {
            sys: sat_sys(sv), ds: 517.0, p: [5153.8, 0.01, 0.0, 0.5, 0.94, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            toe_abs: toe, toc_abs: toe, af0: 0.0, af1: 0.0, af2: 0.0, iode: 1.0, iodc: 1.0, svacc: accuracy, health: 0.0, tgd: 0.0, ttx: 0.0,
        })
    }

    /// The toe of the k-th predicted record: every 2 h from the first even hour after now.
    fn toe(k: usize) -> f64 { ((NOW / 7200.0).ceil() + k as f64) * 7200.0 }

    fn week(svs: &[u8]) -> Vec<(u8, Nav)> { (0..84).flat_map(|k| svs.iter().map(move |&sv| rec(sv, toe(k), 5.0))).collect() }

    /// What each satellite broadcasts now: the first predicted record, as `change` makes it.
    fn sky(svs: &[u8], change: impl Fn(u8, &mut Nav)) -> Navs {
        svs.iter().map(|&sv| { let mut r = rec(sv, toe(0), 2.0).1; change(sv, &mut r); (sv, vec![r]) }).collect()
    }

    fn plan(prn: u8, start: f64, end: Option<f64>, moves: bool) -> Plan { Plan { nanu: 2026105, prn, start, end, moves } }

    fn left(entries: &[(u8, Nav)], sv: u8) -> Vec<f64> { entries.iter().filter(|e| e.0 == sv).map(|e| e.1.toe_abs).collect() }

    #[test]
    fn a_planned_move_ends_the_satellites_records() {
        let mut e = week(&[6, 7, 106]);
        let start = toe(30) + 600.0;
        let w = apply(&mut e, &sky(&[6, 7, 106], |_, _| {}), &[plan(6, start, Some(start + 12.0 * HOUR), true)], NOW);
        // the last record kept is not used past its two hours, all before the start
        assert_eq!(left(&e, 6).last(), Some(&toe(29)));
        assert!(toe(29) + REACH <= start && toe(30) + REACH > start);
        assert_eq!((w.len(), w[0].sv, w[0].records, w[0].from, w[0].to), (1, 6, 54, toe(30), toe(83)));
        assert!(w[0].reason.contains("NANU 2026105"));
        // the same number in the other constellation is another satellite
        assert_eq!((left(&e, 7).len(), left(&e, 106).len()), (84, 84));
    }

    #[test]
    fn a_move_under_way_takes_the_satellite_and_a_finished_one_does_not() {
        for (start, end, n) in [(-HOUR, Some(HOUR), 0), (-20.0 * HOUR, Some(-HOUR), 84), (-HOUR, None, 84)] {
            let mut e = week(&[6]);
            apply(&mut e, &sky(&[6], |_, _| {}), &[plan(6, NOW + start, end.map(|x| NOW + x), true)], NOW);
            assert_eq!(left(&e, 6).len(), n);
        }
    }

    #[test]
    fn maintenance_takes_only_its_own_records() {
        let mut e = week(&[15]);
        apply(&mut e, &sky(&[15], |_, _| {}), &[plan(15, toe(10), Some(toe(14)), false)], NOW);
        assert_eq!(e.len(), 84 - 5);
        assert!(e.iter().all(|x| x.1.toe_abs < toe(10) || x.1.toe_abs > toe(14)));
    }

    #[test]
    fn already_moved_or_unhealthy_goes_until_it_agrees_again() {
        let mut e = week(&[8, 9, 10, 109]);
        let w = apply(&mut e, &sky(&[8, 9, 10, 109], |sv, r| match sv {
            8 => r.p[2] += 2e-4,                       // 5 km along its orbit
            9 => r.health = 63.0,
            109 => r.af0 += 60.0 / 299792458.0,        // a clock 60 m off
            _ => r.af0 += 8.0 / 299792458.0,           // an ordinary error
        }), &[], NOW);
        assert_eq!(e.iter().map(|x| x.0).collect::<std::collections::BTreeSet<_>>().into_iter().collect::<Vec<_>>(), [10]);
        assert_eq!(w.len(), 3);
        // the next run, once the prediction follows the new orbit
        let mut e = week(&[8, 9, 109]);
        assert!(apply(&mut e, &sky(&[8, 9, 109], |_, _| {}), &[], NOW).is_empty());
        // nothing recent to compare with: kept
        let mut e = week(&[8]);
        assert!(apply(&mut e, &sky(&[8], |_, r| { r.p[2] += 2e-4; r.toe_abs -= DAY; }), &[], NOW).is_empty());
    }

    #[test]
    fn the_newest_record_is_the_one_that_replaced_the_others() {
        // G12 on 2026-11-10: set unhealthy by a record 16 s before the hour's own
        let mut bad = rec(12, toe(0) - 16.0, 2.0).1;
        bad.health = 63.0;
        assert_eq!(newest(&[bad.clone(), rec(12, toe(0), 2.0).1]).unwrap().health, 63.0);
        assert_eq!(newest(&[bad, rec(12, toe(0), 2.0).1, rec(12, toe(1), 2.0).1]).unwrap().health, 0.0);
    }

    #[test]
    fn poor_clocks_go_when_too_poor_but_never_below_the_floor() {
        let svs: Vec<u8> = (1..=26).collect();
        let build = |poor: usize| -> Vec<(u8, Nav)> {
            (0..84).flat_map(|k| svs.iter().map(move |&sv| rec(sv, toe(k), if (sv as usize) <= poor && k >= 40 { 100.0 + sv as f64 } else { 60.0 }))).collect()
        };
        let mut e = build(1);
        let w = apply(&mut e, &sky(&svs, |_, _| {}), &[], NOW);
        assert_eq!((left(&e, 1).len(), w.len(), w[0].records), (40, 1, 44));      // its early records stay
        // six poor ones of 26: only the two worst can go
        let mut e = build(6);
        apply(&mut e, &sky(&svs, |_, _| {}), &[], NOW);
        assert_eq!((left(&e, 6).len(), left(&e, 5).len(), left(&e, 4).len()), (40, 40, 84));
        assert!((0..84).all(|k| e.iter().filter(|x| x.1.toe_abs == toe(k)).count() >= FLOOR[0]));
    }

    #[test]
    fn a_clock_is_judged_by_its_worst_recent_try() {
        let clocks = |f: &dyn Fn(f64) -> f64| -> Vec<(f64, f64)> { (0..=84).map(|k| -7.0 * DAY + 7200.0 * k as f64).map(|t| (NOW + t, f(t / DAY) / 299792458.0)).collect() };
        // a quadratic is what the model expects
        assert!(clock_error(&clocks(&|d| 1e4 + 500.0 * d + 2.0 * d * d), NOW).unwrap() < 1e-3);
        // a rate change of 20 m a day two and a half days ago: a poor clock, and not for ever
        let e = clock_error(&clocks(&|d| if d > -2.5 { 20.0 * (d + 2.5) } else { 0.0 }), NOW).unwrap();
        assert!(e > 10.0, "{e}");
        assert!(clock_error(&clocks(&|_| 0.0)[..5], NOW).is_none());
        assert_eq!(accuracy(None, 6.5), 18.0);
        assert_eq!(accuracy(Some(0.1), 0.5), 1.6);
        assert!((accuracy(Some(e), 0.75) - 2.0 * e).abs() < 1e-9);
    }
}
