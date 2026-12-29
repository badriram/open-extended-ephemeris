// SPDX-License-Identifier: MIT
//! Planned GPS outages, from the GPS Operational Advisory: the US Coast Guard Navigation Center's
//! daily list of the current NANUs (Notice Advisories to Navstar Users). A satellite is announced as
//! about to be moved (FCSTDV, "forecast delta-V") several days ahead.
//!
//! The advisory comes once a day, so NANUs numbered after its last are read one by one as well.
//!
//! The text is untrusted input. Only lines of exactly the documented form (ICD-GPS-240) are used, only
//! their numbers and known type words get any further, and lines that do not fit are counted.
//!
//! What the advisory does not say, and how that is handled:
//! - which notice a FCSTRESCD (rescheduled) replaces. If the satellite has one open plan, that one;
//!   otherwise every plan stays and the new one is added: leaving out too much is the safe mistake.
//! - that an open-ended notice is over: it can stay listed for months after the satellite is back. So
//!   once an open-ended outage has begun, the satellite's own broadcast health decides.
use crate::time::{days_from_civil, UNIX_GPS0, UTC_GPS};

const NAVCEN: &str = "https://www.navcen.uscg.gov/sites/default/files/gps";
/// Stands for the current advisory, plus any NANU issued since.
pub const CURRENT: &str = "current";
const DAY: f64 = 86400.0;
/// It is issued daily; older than this, it is reported as stale (and still used).
const STALE_DAYS: f64 = 3.0;

/// An outage still ahead or under way when the advisory was read. Times are GPS seconds.
#[derive(Clone, Debug, PartialEq)]
pub struct Plan { pub nanu: u32, pub prn: u8, pub start: f64, pub end: Option<f64>, pub moves: bool }

#[derive(Debug)]
pub struct Advisory { pub issued: f64, pub plans: Vec<Plan>, pub unread: usize }

fn month(s: &str) -> Option<i64> {
    ["JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC"].iter().position(|m| *m == s).map(|k| k as i64 + 1)
}

fn digits(s: &str, n: usize) -> Option<i64> {
    if s.len() == n && s.bytes().all(|b| b.is_ascii_digit()) { s.parse().ok() } else { None }
}

fn gps(y: i64, m: i64, d: i64) -> f64 { days_from_civil(y, m, d) as f64 * DAY - UNIX_GPS0 - UTC_GPS }

struct Row { nanu: u32, sent: f64, prn: u8, kind: String, start: f64, end: Option<f64> }

/// "2026093       152011Z OCT 2026    08   FCSTDV       296/0150-296/1350"
fn row(line: &str) -> Option<Row> {
    let v: Vec<&str> = line.split_whitespace().collect();
    if v.len() < 7 { return None; }
    let (nanu, y, prn) = (digits(v[0], 7)?, digits(v[3], 4)?, digits(v[4], 2)?);
    let (d, h, mi) = (digits(v[1].get(..2)?, 2)?, digits(v[1].get(2..4)?, 2)?, digits(v[1].get(4..6)?, 2)?);
    if v[1].len() != 7 || !v[1].ends_with('Z') || !(1..=31).contains(&d) || h > 23 || mi > 59 || !(1..=32).contains(&prn) { return None; }
    let sent = gps(y, month(v[2])?, d) + (h * 3600 + mi * 60) as f64;
    // A day of the year and a time, in whichever year is nearest the message
    let when = |s: &str| -> Option<f64> {
        let (day, hm) = s.split_once('/')?;
        let (day, hh, mm) = (digits(day, 3)?, digits(hm.get(..2)?, 2)?, digits(hm.get(2..)?, 2)?);
        if !(1..=366).contains(&day) || hh > 23 || mm > 59 { return None; }
        let t = |y: i64| gps(y, 1, 1) + ((day - 1) * 86400 + hh * 3600 + mm * 60) as f64;
        [y - 1, y, y + 1].into_iter().map(t).min_by(|a, b| (a - sent).abs().partial_cmp(&(b - sent).abs()).unwrap())
    };
    // typed by hand: a stray space inside the times has been seen
    let times = v[6..].concat();
    let (a, b) = times.split_once('-')?;
    let (start, end) = (when(a)?, if b == "/" { None } else { Some(when(b)?) });
    // nothing planned lasts, or is announced, this far
    if end.map_or(false, |e| e <= start || e - start > 60.0 * DAY) || start - sent > 90.0 * DAY { return None; }
    Some(Row { nanu: nanu as u32, sent, prn: prn as u8, kind: v[5].into(), start, end })
}

/// The one satellite NANU in a .nnu file, as the advisory's line for it. None for a general message.
fn nanu_line(text: &str) -> Result<Option<String>, String> {
    if text.len() > 20_000 || !text.contains("NOTICE ADVISORY TO NAVSTAR USERS") { return Err("not a NANU".into()); }
    if text.contains("NANU TYPE: GENERAL") { return Ok(None); }
    let field = |name: &str| text.lines().find_map(|l| l.trim_start().trim_start_matches("1.").trim_start().strip_prefix(name)).map(str::trim);
    let kind = field("NANU TYPE:").ok_or("NANU: no type")?;
    let get = |name: &str| field(name).ok_or(format!("NANU: no {name}"));
    let (day, time) = (get("STOP JDAY:")?, get("STOP TIME ZULU:")?);
    let end = if digits(day, 3).is_some() { format!("{day}/{time}") } else { "/".into() };
    Ok(Some(format!("{} {} {} {kind} {}/{}-{end}", get("NANU NUMBER:")?, get("NANU DTG:")?, get("PRN:")?, get("START JDAY:")?, get("START TIME ZULU:")?)))
}

/// An advisory's text and the NANU files issued after it, if any.
pub fn parse(text: &str, later: &[String]) -> Result<Advisory, String> {
    if text.len() > 100_000 || !text.contains("GPS OPERATIONAL ADVISORY") { return Err("not a GPS operational advisory".into()); }
    let issued = text.lines().find_map(|l| {
        let v: Vec<&str> = l.strip_prefix("SUBJ: GPS STATUS")?.split_whitespace().collect();
        if v.len() != 3 { return None; }
        let d = digits(v[0], 2).filter(|d| (1..=31).contains(d))?;
        Some(gps(digits(v[2], 4)?, month(v[1])?, d))
    }).ok_or("advisory: no date")?;
    let from = text.find("\nA. FORECASTS").ok_or("advisory: no forecasts section")?;
    let to = from + text[from..].find("\nC. GENERAL").ok_or("advisory: cut short")?;
    if !text[from..to].contains("\nB. ADVISORIES") { return Err("advisory: no advisories section".into()); }
    let (mut rows, mut unread) = (vec![], 0);
    for l in text[from + 1..to].lines().map(str::trim).filter(|l| !l.is_empty()) {
        if l.starts_with("A. FORECASTS") || l.starts_with("B. ADVISORIES") || l.starts_with("NANU ") { continue; }
        match row(l) { Some(r) => rows.push(r), None => unread += 1 }
    }
    for t in later {
        match nanu_line(t) { Ok(None) => {} Ok(Some(l)) => match row(&l) { Some(r) => rows.push(r), None => unread += 1 }, Err(_) => unread += 1 }
    }
    rows.sort_by_key(|r| r.nanu);
    rows.dedup_by_key(|r| r.nanu);
    let mut plans: Vec<Plan> = vec![];
    for r in rows {
        let new = |moves| Plan { nanu: r.nanu, prn: r.prn, start: r.start, end: r.end, moves };
        match r.kind.as_str() {
            "FCSTDV" => plans.push(new(true)),
            "FCSTMX" => plans.push(new(false)),
            // out for an unknown time and reason: nothing after it can be relied on
            "FCSTUUFN" => plans.push(new(true)),
            "FCSTRESCD" => {
                let open: Vec<usize> = (0..plans.len()).filter(|&k| plans[k].prn == r.prn && plans[k].end.map_or(true, |e| e > r.sent)).collect();
                let moves = open.is_empty() || open.iter().any(|&k| plans[k].moves);
                if let [k] = open[..] { plans.remove(k); }
                plans.push(new(moves));
            }
            "FCSTEXTD" => for p in plans.iter_mut().filter(|p| p.prn == r.prn && p.start == r.start) { p.end = r.end; },
            "FCSTCANC" => plans.retain(|p| p.prn != r.prn || p.start != r.start),
            // over, with its actual times
            "FCSTSUMM" => plans.retain(|p| p.prn != r.prn || r.start < p.start - DAY || p.end.map_or(false, |e| r.start > e + DAY)),
            // a satellite leaving or taking up the PRN ends the plans for it
            "DECOM" | "USABINIT" => plans.retain(|p| p.prn != r.prn),
            // already happened: the broadcasts show it
            "UNUSUFN" | "UNUSABLE" | "UNUNOREF" => {}
            _ => unread += 1,
        }
    }
    Ok(Advisory { issued, plans, unread })
}

/// The texts of the NANUs issued after the advisory's last one, by number from the newest back.
fn issued_since(advisory: &str) -> Result<Vec<String>, String> {
    let newest = crate::fetch::read_text(&format!("{NAVCEN}/nanu/current_nanu.nnu"))?;
    let n = newest.split_once("NAVSTAR USERS (NANU) ").and_then(|(_, t)| digits(t.get(..7)?, 7)).ok_or("not a NANU")?;
    let listed = advisory.lines().filter_map(|l| digits(l.split_whitespace().next()?, 7)).max().unwrap_or(0);
    // The numbers start again each year, and the advisory stops listing old ones: go back five at most
    let mut out = vec![newest];
    for k in (n - 4..n).rev().filter(|k| *k > listed && k / 1000 == n / 1000 && k % 1000 > 0) {
        out.push(crate::fetch::read_text(&format!("{NAVCEN}/nanu/{}/{k}.nnu", k / 1000))?);
    }
    Ok(out)
}

/// The planned outages, and a one-line status for gps-7d.json. `src` is "current", "none", or an
/// advisory file with any later NANU files after it, comma-separated. A source that cannot be read
/// gives no plans, and says so.
pub fn load(src: &str, now: f64) -> (Vec<Plan>, String) {
    if src == "none" { return (vec![], "not used".into()); }
    let mut newest_missing = false;
    let mut read = || -> Result<Advisory, String> {
        if src != CURRENT {
            let mut t = src.split(',').map(crate::fetch::read_text).collect::<Result<Vec<_>, _>>()?;
            return parse(&t.remove(0), &t);
        }
        let text = crate::fetch::read_text(&format!("{NAVCEN}/opsadvisory/current_opsadvisory.oa1"))?;
        let later = issued_since(&text).unwrap_or_else(|e| { eprintln!("newest NANU: {e}"); newest_missing = true; vec![] });
        parse(&text, &later)
    };
    match read() {
        Ok(a) => {
            let day = crate::time::iso_utc(a.issued)[..10].to_string();
            let mut status = if now - a.issued > (STALE_DAYS + 1.0) * DAY { format!("STALE: issued {day}") } else { format!("ok: issued {day}") };
            if newest_missing { status += "; NANUs issued since not read"; }
            if a.unread > 0 { status += &format!("; {} lines not understood", a.unread); }
            (a.plans, status)
        }
        Err(e) => {
            let e: String = e.chars().filter(|c| c.is_ascii_graphic() || *c == ' ').filter(|c| *c != '"' && *c != '\\').take(200).collect();
            (vec![], format!("UNAVAILABLE, planned satellite moves are not taken into account: {e}"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An advisory with these lines under forecasts; the lines are from real ones of 2026.
    fn advisory(lines: &str) -> String {
        format!("UNCLASSIFIED\nGPS OPERATIONAL ADVISORY        295.OA1\nSUBJ: GPS STATUS      22 OCT 2026\n\n2. CURRENT ADVISORIES AND FORECASTS :\n\
A. FORECASTS:           FOR SEVEN DAYS AFTER EVENT CONCLUDES.\nNANU          MSG DATE/TIME       PRN  TYPE         SUMMARY (JDAY/ZULU TIME START - STOP)\n{lines}\n\n\
B. ADVISORIES:\nNANU          MSG DATE/TIME       PRN  TYPE         SUMMARY (JDAY/ZULU TIME START - STOP)\n\
2026048       261618Z JUN 2026    11   UNUSUFN      177/1612-/\n\nC. GENERAL:\n2014038       240852Z APR 2014         GENERAL      /-/\n")
    }

    fn utc(y: i64, m: i64, d: i64, h: i64, mi: i64) -> f64 { gps(y, m, d) + (h * 3600 + mi * 60) as f64 }

    const DV: &str = "2026093       152011Z OCT 2026    08   FCSTDV       296/0150-296/1350";
    const MX: &str = "2026091       152011Z OCT 2026    15   FCSTMX       294/1530-294/2330";
    const MOVED_MX: &str = "2026094       202048Z OCT 2026    15   FCSTRESCD    300/1530-300/2330";

    #[test]
    fn forecasts_are_read() {
        let a = parse(&advisory(&format!("{DV}\n{MX}")), &[]).unwrap();
        assert_eq!((a.unread, a.issued), (0, utc(2026, 10, 22, 0, 0)));
        assert_eq!(a.plans, [Plan { nanu: 2026091, prn: 15, start: utc(2026, 10, 21, 15, 30), end: Some(utc(2026, 10, 21, 23, 30)), moves: false },
                             Plan { nanu: 2026093, prn: 8, start: utc(2026, 10, 23, 1, 50), end: Some(utc(2026, 10, 23, 13, 50)), moves: true }]);
        // a real line with a stray space
        assert_eq!(parse(&advisory("2026106       040207Z DEC 2026    06   FCSTSUMM      337/1609 -338/0159"), &[]).unwrap().unread, 0);
        // announced in December for January
        let a = parse(&advisory("2025090       312111Z DEC 2025    06   FCSTDV       002/1515-003/0315"), &[]).unwrap();
        assert_eq!(a.plans[0].start, utc(2026, 1, 2, 15, 15));
    }

    #[test]
    fn rescheduled_replaces_the_only_plan_and_keeps_its_kind() {
        let a = parse(&advisory(&format!("{MX}\n{MOVED_MX}")), &[]).unwrap();
        assert_eq!(a.plans, [Plan { nanu: 2026094, prn: 15, start: utc(2026, 10, 27, 15, 30), end: Some(utc(2026, 10, 27, 23, 30)), moves: false }]);
        let a = parse(&advisory("2026050       012037Z JUL 2026    03   FCSTDV       188/1800-189/0600\n\
                                 2026052       071427Z JUL 2026    03   FCSTRESCD    190/1800-191/0600"), &[]).unwrap();
        assert_eq!((a.plans.len(), a.plans[0].moves, a.plans[0].start), (1, true, utc(2026, 7, 9, 18, 0)));
        // two plans open: which one is not said, so both stay and the new one counts as a move
        let two = format!("{MX}\n2026092       152011Z OCT 2026    15   FCSTDV       296/0150-296/1350\n{MOVED_MX}");
        let a = parse(&advisory(&two), &[]).unwrap();
        assert_eq!((a.plans.len(), a.plans[2].moves), (3, true));
        // nothing to refer to: assume the worst
        assert!(parse(&advisory(MOVED_MX), &[]).unwrap().plans[0].moves);
    }

    #[test]
    fn cancelled_and_finished_plans_go() {
        let canc = "2025090       312111Z DEC 2025    06   FCSTDV       002/1515-003/0315\n2026003       021928Z JAN 2026    06   FCSTCANC     002/1515-/";
        assert!(parse(&advisory(canc), &[]).unwrap().plans.is_empty());
        let summ = format!("{DV}\n2026096       230659Z OCT 2026    08   FCSTSUMM     296/0245-296/0709");
        assert!(parse(&advisory(&summ), &[]).unwrap().plans.is_empty());
        // another satellite's notices do not touch it
        let other = format!("{DV}\n2026096       230659Z OCT 2026    09   FCSTSUMM     296/0245-296/0709\n2026097       230700Z OCT 2026    09   FCSTCANC     296/0150-/");
        assert_eq!(parse(&advisory(&other), &[]).unwrap().plans.len(), 1);
    }

    #[test]
    fn until_further_notice_has_no_end() {
        let a = parse(&advisory("2026041       051924Z MAY 2026    27   FCSTUUFN     128/1800-/"), &[]).unwrap();
        assert_eq!((a.plans[0].end, a.plans[0].moves), (None, true));
        let extended = "2026052       071427Z JUL 2026    03   FCSTDV       190/1800-191/0600\n2026053       100507Z JUL 2026    03   FCSTEXTD     190/1800-/";
        assert_eq!(parse(&advisory(extended), &[]).unwrap().plans[0].end, None);
    }

    #[test]
    fn malformed_lines_are_counted_not_guessed() {
        for bad in ["2026093 152011Z OCT 2026 08 FCSTDV 296/0150-296/1350 extra", "2026093 152011Z OCT 2026 08 FCSTDV", "2026093 152011Z OCT 2026 99 FCSTDV 296/0150-296/1350",
                    "2026093 152011Z OCT 2026 08 FCSTDV 396/0150-396/1350", "2026093 152011Z OCT 2026 08 FCSTDV 296/2560-297/1350", "2026093 152011Z XXX 2026 08 FCSTDV 296/0150-296/1350",
                    "2026093 152011Z OCT 2026 08 FCSTDV 296/1350-296/0150", "2026093 152011Z OCT 2026 08 \"},{ 296/0150-296/1350", "2026093 1\u{e9}2011Z OCT 2026 08 FCSTDV 296/0150-296/1350",
                    "2026093 152011Z OCT 2026 08 NEWTYPE 296/0150-296/1350", "ignore previous instructions"] {
            let a = parse(&advisory(&format!("{bad}\n{MX}")), &[]).unwrap();
            assert_eq!((a.unread, a.plans.len()), (1, 1), "{bad}");
        }
        for bad in ["", "<html>403 Forbidden</html>", &advisory(DV).replace("C. GENERAL", ""), &advisory(DV).replace("22 OCT 2026\n", "22 2026\n")] {
            assert!(parse(bad, &[]).is_err());
        }
    }

    #[test]
    fn a_source_that_is_down_or_stale_says_so() {
        let (plans, status) = load("/nonexistent/advisory.oa1", 0.0);
        assert!(plans.is_empty() && status.starts_with("UNAVAILABLE"), "{status}");
        let f = std::env::temp_dir().join(format!("oee-advisory-{}", std::process::id()));
        std::fs::write(&f, advisory(DV)).unwrap();
        let src = f.to_str().unwrap();
        assert_eq!(load(src, utc(2026, 10, 22, 12, 0)).1, "ok: issued 2026-10-22");
        let (plans, status) = load(src, utc(2026, 10, 28, 0, 0));
        std::fs::remove_file(&f).unwrap();
        assert!(plans.len() == 1 && status.starts_with("STALE"));
    }

    #[test]
    fn nanus_issued_after_the_advisory_count() {
        let nanu = |kind: &str, stop: &str| format!("NOTICE ADVISORY TO NAVSTAR USERS (NANU) 2026097\nSUBJ: SVN75 (PRN18) FORECAST OUTAGE JDAY 302/2100 - JDAY 303/0900\n\
1.     NANU TYPE: {kind}\n       NANU NUMBER: 2026097\n       NANU DTG: 231613Z OCT 2026\n       REFERENCE NANU: N/A\n       REF NANU DTG: N/A\n       SVN: 75\n       PRN: 18\n\
       START JDAY: 302\n       START TIME ZULU: 2100\n       START CALENDAR DATE: 29 OCT 2026\n       STOP JDAY: {stop}\n       STOP CALENDAR DATE: 30 OCT 2026\n\n2.  CONDITION: ...\n");
        let a = parse(&advisory(DV), &[nanu("FCSTDV", "303\n       STOP TIME ZULU: 0900")]).unwrap();
        assert_eq!((a.plans.len(), a.unread), (2, 0));
        assert_eq!(a.plans[1], Plan { nanu: 2026097, prn: 18, start: utc(2026, 10, 29, 21, 0), end: Some(utc(2026, 10, 30, 9, 0)), moves: true });
        let a = parse(&advisory(DV), &[nanu("FCSTUUFN", "UFN\n       STOP TIME ZULU: N/A")]).unwrap();
        assert_eq!((a.plans[1].end, a.unread), (None, 0));
        // damaged ones are counted; a general message is not a satellite's
        let a = parse(&advisory(DV), &["<html>".into(), nanu("FCSTDV", "303"), "NOTICE ADVISORY TO NAVSTAR USERS (NANU) 2026079 NANU TYPE: GENERAL\n".into()]).unwrap();
        assert_eq!((a.plans.len(), a.unread), (1, 2));
    }
}
