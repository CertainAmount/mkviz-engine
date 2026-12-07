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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::series::parse;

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
}
