//! 변동금리 한도를 '연 날'마다 한 줄로: 여는 날의 가산폭(견적 금리 - 기준 지수)은 계속 가고 지수만 움직인다고 보고, 그 뒤 n년 평균 금리를 그날의 고정금리와 견준다.
//! 견적 금리의 역사만 보면 이미 연 사람이 실제로 낸 금리가 안 보인다(2026-12-23 HELOC 금리 역사 글).

use crate::series::Point;

#[derive(Debug, Clone)]
pub struct Row {
    pub date: String,
    pub day: i64,
    pub quoted: f64,
    /// 견적 금리 - 그날 지수(+ shift)
    pub margin: f64,
    /// 여는 날부터 n년(아직이면 자료 끝)까지 날수로 가중한 평균 금리
    pub paid: f64,
    pub fixed: f64,
    pub complete: bool,
    /// 자료 마지막 날 이 한도의 금리
    pub now: f64,
    /// 그 기간 중 가장 높았던 금리(평균은 중간의 비싼 해를 숨긴다)
    pub peak: f64,
    /// 그 기간 중 고정금리보다 비쌌던 날의 몫
    pub above: f64,
}

/// 그날 또는 그 앞의 마지막 값
fn upto(pts: &[Point], day: i64) -> Option<f64> {
    let i = pts.partition_point(|p| p.day <= day);
    (i > 0).then(|| pts[i - 1].value)
}

/// 날수로 가중한 평균: 값은 다음 값이 나올 때까지 그대로다. [from, to)
fn mean(pts: &[Point], from: i64, to: i64) -> Option<f64> {
    if to <= from { return None; }
    let mut cur = upto(pts, from)?;
    let (mut at, mut sum) = (from, 0.0);
    for p in &pts[pts.partition_point(|p| p.day <= from)..] {
        if p.day >= to { break; }
        sum += cur * (p.day - at) as f64;
        cur = p.value;
        at = p.day;
    }
    Some((sum + cur * (to - at) as f64) / (to - from) as f64)
}

/// [from, to) 동안의 최고값과 line보다 높았던 날의 몫
fn worst(pts: &[Point], from: i64, to: i64, line: f64) -> Option<(f64, f64)> {
    if to <= from { return None; }
    let mut cur = upto(pts, from)?;
    let (mut at, mut hi, mut over) = (from, cur, 0i64);
    for p in &pts[pts.partition_point(|p| p.day <= from)..] {
        if p.day >= to { break; }
        if cur > line { over += p.day - at; }
        cur = p.value;
        at = p.day;
        hi = hi.max(cur);
    }
    if cur > line { over += to - at; }
    Some((hi, over as f64 / (to - from) as f64))
}

/// 오늘 연 한도의 앞날: 해마다 연말 지수 값(path, 예: 연준 전망 + 가산)을 직선으로 잇고 마지막 값에서 멈춘다. n년 평균 지수(하루씩).
pub fn ahead(start: &Point, path: &[(i32, f64)], years: i32) -> Option<f64> {
    let end = years_on(&start.date, years)?;
    let mut knots = vec![(start.day, start.value)];
    knots.extend(path.iter().filter_map(|(y, v)| Some((crate::series::day_number(&format!("{y}-12-31"))?, *v))).filter(|k| k.0 > start.day));
    let at = |d: i64| match knots.iter().position(|k| k.0 > d) {
        Some(0) | None => knots.last().map_or(start.value, |k| k.1),
        Some(i) => { let (a, b) = (knots[i - 1], knots[i]); a.1 + (b.1 - a.1) * (d - a.0) as f64 / (b.0 - a.0) as f64 }
    };
    Some((start.day..end).map(at).sum::<f64>() / (end - start.day) as f64)
}

/// 같은 달·날의 n년 뒤(2월 29일은 28일)
fn years_on(date: &str, n: i32) -> Option<i64> {
    let y: i32 = date.get(..4)?.parse().ok()?;
    let md = if &date[5..10] == "02-29" { "02-28" } else { &date[5..10] };
    crate::series::day_number(&format!("{:04}-{md}", y + n))
}

/// quote: 새 한도 견적, index: 기준 지수(프라임), fixed: 견줄 고정금리. shift: 가산폭을 더하고 빼는 민감도. 1년도 안 된 한도는 뺀다.
pub fn rows(quote: &[Point], index: &[Point], fixed: &[Point], years: i32, shift: f64) -> Vec<Row> {
    let Some(end) = index.last() else { return Vec::new() };
    quote.iter().filter_map(|q| {
        let close = years_on(&q.date, years)?;
        let complete = close <= end.day;
        if !complete && end.day - q.day < 365 { return None; }
        let margin = q.value - upto(index, q.day)? + shift;
        let (to, fixed) = (close.min(end.day), upto(fixed, q.day)?);
        let (hi, above) = worst(index, q.day, to, fixed - margin)?;
        Some(Row { date: q.date.clone(), day: q.day, quoted: q.value + shift, margin, paid: mean(index, q.day, to)? + margin, fixed, complete, now: end.value + margin, peak: hi + margin, above })
    }).collect()
}

/// (주 수, 고정보다 싸게 끝난 주 수, 평균 견적, 평균 가산폭, 평균 낸 금리, 평균 고정, 평균 지금 금리, 평균 최고 금리, 고정보다 비쌌던 날의 몫)
pub fn sum(rows: &[&Row]) -> Option<(usize, usize, [f64; 7])> {
    if rows.is_empty() { return None; }
    let n = rows.len() as f64;
    let m = |f: fn(&Row) -> f64| rows.iter().map(|r| f(r)).sum::<f64>() / n;
    Some((rows.len(), rows.iter().filter(|r| r.paid < r.fixed).count(), [m(|r| r.quoted), m(|r| r.margin), m(|r| r.paid), m(|r| r.fixed), m(|r| r.now), m(|r| r.peak), m(|r| r.above)]))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn p(d: &str, v: f64) -> Point { Point { date: d.into(), day: crate::series::day_number(d).unwrap(), value: v } }

    #[test]
    fn margin_stays_while_the_index_moves() {
        // 지수 5% 1년, 3% 1년: 가산 1이면 평균 약 5%
        let index = [p("2001-01-01", 5.0), p("2002-01-01", 3.0), p("2003-01-01", 7.0)];
        let r = rows(&[p("2001-01-01", 6.0)], &index, &[p("2000-12-28", 5.5)], 2, 0.0);
        assert_eq!(r.len(), 1);
        assert!((r[0].margin - 1.0).abs() < 1e-9 && (r[0].paid - 5.0).abs() < 1e-9 && r[0].complete);
        assert!((r[0].now - 8.0).abs() < 1e-9 && r[0].fixed == 5.5);
        assert_eq!(sum(&[&r[0]]).unwrap().1, 1);
        // 가산폭을 1%p 올리면 진다
        assert!(rows(&[p("2001-01-01", 6.0)], &index, &[p("2000-12-28", 5.5)], 2, 1.0)[0].paid > 5.5);
    }

    #[test]
    fn peak_and_days_above_the_fixed_rate() {
        let index = [p("2001-01-01", 2.0), p("2001-07-02", 6.0), p("2002-01-01", 1.0), p("2003-01-01", 1.0)];
        let r = &rows(&[p("2001-01-01", 3.0)], &index, &[p("2001-01-01", 5.0)], 2, 0.0)[0];
        assert!((r.peak - 7.0).abs() < 1e-9 && r.paid < r.fixed);
        assert!((r.above - 183.0 / 730.0).abs() < 1e-9);
    }

    #[test]
    fn a_path_is_joined_by_straight_lines_and_then_holds() {
        let s = p("2026-12-31", 7.0);
        let one = ahead(&s, &[(2027, 5.0)], 1).unwrap();
        assert!((one - 6.0).abs() < 0.01);
        assert!((ahead(&s, &[(2027, 5.0)], 2).unwrap() - 5.5).abs() < 0.01);
    }

    #[test]
    fn unfinished_lines_average_to_the_last_day_and_new_ones_drop_out() {
        let index = [p("2001-01-01", 4.0), p("2002-07-01", 4.0)];
        let q = [p("2001-01-01", 5.0), p("2002-01-01", 5.0)];
        let r = rows(&q, &index, &[p("2001-01-01", 6.0)], 10, 0.0);
        assert_eq!(r.len(), 1);
        assert!(!r[0].complete && (r[0].paid - 5.0).abs() < 1e-9);
    }

    #[test]
    fn days_weight_the_average_not_the_number_of_readings() {
        let index = [p("2001-01-01", 2.0), p("2001-12-30", 9.0), p("2001-12-31", 9.0), p("2002-01-01", 2.0)];
        let m = mean(&index, index[0].day, index[3].day).unwrap();
        assert!((m - (2.0 * 363.0 + 9.0 * 2.0) / 365.0).abs() < 1e-9);
    }
}
