//! 정책 금리 사이클: 목표금리가 바뀐 날들을 같은 방향끼리 묶는다(올림이 이어지면 인상 사이클, 방향이 바뀌면 새 사이클).
//! "연준이 내리다 다시 올리기 시작한 때"(인상 사이클의 첫 인상) 같은 사건 날짜를 만든다(METHODS.md A2·A5의 사건 정의).

use crate::series::Point;

#[derive(Debug, Clone, PartialEq)]
pub struct Cycle {
    pub up: bool,
    pub start: String,
    pub end: String,
    pub moves: usize,
    /// 사이클의 두 번째 움직임 날짜(첫 인상 뒤 언제 다시 올렸나, 없으면 None)
    pub second: Option<String>,
    pub from: f64,
    pub to: f64,
}

pub fn cycles(pts: &[Point]) -> Vec<Cycle> {
    let mut out: Vec<Cycle> = Vec::new();
    for w in pts.windows(2) {
        let d = w[1].value - w[0].value;
        if d.abs() < 1e-9 {
            continue;
        }
        let up = d > 0.0;
        match out.last_mut() {
            Some(c) if c.up == up => {
                c.end = w[1].date.clone();
                c.moves += 1;
                if c.moves == 2 { c.second = Some(w[1].date.clone()); }
                c.to = w[1].value;
            }
            _ => out.push(Cycle { up, start: w[1].date.clone(), end: w[1].date.clone(), moves: 1, second: None, from: w[0].value, to: w[1].value }),
        }
    }
    out
}

/// 사이클의 계단(2026-12-12 연준 금리 역사: 두 번째 인상 뒤 과거 사이클은 얼마나 더 올렸나): 첫 변화 전 수준에서 몇 %p 움직였나를
/// 첫 변화부터 지난 해(365.25일)마다 계단으로. 변화마다 (그날, 앞 수준)과 (그날, 새 수준) 두 점이라 선이 수직으로 오른다. 첫 점은 (0, 0)
pub fn steps(c: &Cycle, pts: &[Point]) -> Vec<(f64, f64)> {
    use crate::series::day_number;
    let (a, b) = match (day_number(&c.start), day_number(&c.end)) { (Some(a), Some(b)) => (a, b), _ => return vec![] };
    let mut out = vec![(0.0, 0.0)];
    for w in pts.windows(2) {
        if w[1].day < a || w[1].day > b || (w[1].value - w[0].value).abs() < 1e-9 { continue; }
        let t = (w[1].day - a) as f64 / 365.25;
        if t > 0.0 { out.push((t, w[0].value - c.from)); }
        out.push((t, w[1].value - c.from));
    }
    out
}

/// 예금 베타(deposit beta): 사이클 첫 변화 전날부터 마지막 변화 뒤 after일까지 따라가는 금리(은행 CD·저축)가 움직인 폭과
/// 그것이 정책 금리 변화의 몇 배인지. 따라가는 계열이 그 구간을 다 덮지 못하면(끝이 자료 뒤) 마지막 값까지 재고 complete=false.
/// (따라간 시작값, 끝값, 베타, complete). 시작 전 자료가 없으면 None. (2026-12-07 CD 금리 역사: 은행 평균은 연준을 몇 %나 따라오나)
pub fn beta(c: &Cycle, f: &[Point], after: i64) -> Option<(f64, f64, f64, bool)> {
    use crate::series::day_number;
    let a = day_number(&c.start)? - 1;
    let want = day_number(&c.end)? + after;
    let at = |d: i64| f.iter().take_while(|p| p.day <= d).last().map(|p| p.value);
    let f0 = at(a)?;
    let last = f.last()?.day;
    let f1 = at(want.min(last))?;
    let dp = c.to - c.from;
    if dp.abs() < 1e-9 { return None; }
    Some((f0, f1, (f1 - f0) / dp, want <= last))
}

/// 따라가기(2026-12-08 prime rate 역사): 기준 계열(연준 목표금리)이 바뀔 때마다 따라가는 계열(prime)이 같은 방향으로
/// 처음 바뀐 날까지 며칠(기준이 바뀐 날 early일 전부터 window일 안: 연준은 발표 다음 날 효력이라 prime이 하루 먼저 기록되기도 한다), 그 폭. 따라간 적이 없으면 None.
/// 그리고 따라가는 계열의 변화 가운데 앞뒤 window일 안에 기준 변화가 없던 것(혼자 움직인 변화)의 날짜.
pub struct Follow { pub date: String, pub lead_change: f64, pub lag: Option<i64>, pub follow_change: Option<f64> }

fn changes(p: &[Point]) -> Vec<(i64, String, f64)> {
    p.windows(2).filter(|w| (w[1].value - w[0].value).abs() > 1e-9).map(|w| (w[1].day, w[1].date.clone(), w[1].value - w[0].value)).collect()
}

pub fn follow(lead: &[Point], f: &[Point], window: i64, early: i64) -> (Vec<Follow>, Vec<(String, f64)>) {
    let (lc, fc) = (changes(lead), changes(f));
    let (f0, f1) = (f.first().map(|p| p.day).unwrap_or(i64::MAX), f.last().map(|p| p.day).unwrap_or(i64::MIN));
    let rows = lc.iter().filter(|(d, _, _)| *d > f0 && *d <= f1).map(|(d, date, x)| {
        let hit = fc.iter().find(|(e, _, y)| *e >= *d - early && *e - *d <= window && y.signum() == x.signum());
        Follow { date: date.clone(), lead_change: *x, lag: hit.map(|(e, _, _)| e - d), follow_change: hit.map(|(_, _, y)| *y) }
    }).collect();
    let (l0, l1) = (lead.first().map(|p| p.day).unwrap_or(i64::MAX), lead.last().map(|p| p.day).unwrap_or(i64::MIN));
    let alone = fc.iter().filter(|(e, _, _)| *e > l0 + window && *e <= l1)
        .filter(|(e, _, _)| !lc.iter().any(|(d, _, _)| (d - e).abs() <= window)).map(|(_, date, y)| (date.clone(), *y)).collect();
    (rows, alone)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::series::parse;

    #[test]
    fn steps_rise_vertically_from_zero() {
        let pts = parse("date,value\n2026-09-01,3.75\n2026-09-17,4.0\n2026-12-10,4.25\n2026-12-11,4.25\n");
        let c = &cycles(&pts)[0];
        let st = steps(c, &pts);
        assert_eq!(st.len(), 4, "{st:?}");
        assert_eq!(st[0], (0.0, 0.0));
        assert!((st[1].1 - 0.25).abs() < 1e-9 && (st[2].1 - 0.25).abs() < 1e-9 && (st[3].1 - 0.5).abs() < 1e-9 && (st[2].0 - 84.0 / 365.25).abs() < 1e-9, "{st:?}");
    }

    #[test]
    fn groups_moves_by_direction() {
        let p = parse("d,v\n2020-01-01,1\n2020-02-01,1.25\n2020-03-01,1.5\n2020-04-01,1.5\n2020-05-01,1.25\n2020-06-01,1.5\n");
        let c = cycles(&p);
        assert_eq!(c.len(), 3);
        assert_eq!((c[0].up, c[0].moves, c[0].start.as_str(), c[0].end.as_str()), (true, 2, "2020-02-01", "2020-03-01"));
        assert!(!c[1].up && c[2].up && c[2].start == "2020-06-01");
        assert_eq!((c[0].second.as_deref(), c[2].second.as_deref()), (Some("2020-03-01"), None));
    }

    #[test]
    fn beta_measures_share_of_policy_move() {
        let pol = parse("d,v\n2020-01-01,1\n2020-02-01,2\n2020-03-01,3\n");
        let c = &cycles(&pol)[0];
        let f = parse("d,v\n2019-12-15,0.5\n2020-02-15,0.8\n2020-03-15,1.0\n2020-06-01,1.5\n");
        let (f0, f1, b, done) = beta(c, &f, 0).unwrap();
        assert_eq!((f0, f1, done), (0.5, 0.8, true));
        assert!((b - 0.15).abs() < 1e-9);
        let (_, f1, b, done) = beta(c, &f, 365).unwrap();
        assert!(f1 == 1.5 && (b - 0.5).abs() < 1e-9 && !done);
    }
    #[test]
    fn follow_measures_lag_and_lone_moves() {
        let lead = parse("d,v\n2020-01-01,1\n2020-02-01,1.25\n2020-06-01,1\n2020-12-31,1\n");
        let f = parse("d,v\n2019-12-01,4\n2020-02-02,4.25\n2020-04-01,4.5\n2020-06-01,4.25\n2020-12-31,4.25\n");
        let (rows, alone) = follow(&lead, &f, 30, 0);
        assert_eq!(follow(&parse("d,v\n2020-01-01,1\n2020-02-02,1.25\n2020-03-01,1.25\n"), &f, 30, 1).0[0].lag, Some(0));
        assert_eq!(rows.len(), 2);
        assert_eq!((rows[0].lag, rows[0].follow_change), (Some(1), Some(0.25)));
        assert_eq!(rows[1].lag, Some(0));
        assert_eq!(alone, vec![("2020-04-01".to_string(), 0.25)]);
    }
}
