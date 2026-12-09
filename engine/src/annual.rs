//! 해마다 수익률(2026-12-09 S&P 500 연도별 수익률): 가격(연말 종가), 배당 포함(총수익 지수, 없는 구간은 월말 종가 + 연간 배당/12),
//! 물가 뒤(12월 대 12월 소비자물가). 달마다의 총수익 지수도 낸다(독자 계산기). 마지막 해는 지금까지(year to date).
use crate::series::Point;
use std::collections::BTreeMap;

/// 달("YYYY-MM")마다 마지막 관측값.
pub fn month_ends(pts: &[Point]) -> BTreeMap<String, (String, f64)> {
    let mut m = BTreeMap::new();
    for p in pts {
        m.insert(p.date[..7].to_string(), (p.date.clone(), p.value));
    }
    m
}

/// 달마다 총수익 지수(첫 달 = 첫 달 가격). 그 달과 전달 모두 총수익 지수(tr)가 있으면 그 비율, 아니면 (P_t + D_t/12) / P_{t-1}
/// (D는 그달의 연간 배당, Shiller), 둘 다 없으면 가격 비율. 둘째 값은 그 달이 정확한 총수익 지수였는지.
pub fn total_index(price: &BTreeMap<String, (String, f64)>, tr: &BTreeMap<String, (String, f64)>, div: &BTreeMap<String, f64>) -> Vec<(String, f64, bool)> {
    let mut out: Vec<(String, f64, bool)> = Vec::new();
    let mut prev: Option<(&String, f64)> = None;
    for (m, (_, p)) in price {
        let v = match (prev, out.last()) {
            (Some((pm, pp)), Some(last)) => {
                let (g, exact) = match (tr.get(m), tr.get(pm)) {
                    (Some(a), Some(b)) => (a.1 / b.1, true),
                    _ => match div.get(m) {
                        Some(d) => ((p + d / 12.0) / pp, false),
                        None => (p / pp, false),
                    },
                };
                (last.1 * g, exact)
            }
            _ => (*p, false),
        };
        out.push((m.clone(), v.0, v.1));
        prev = Some((m, *p));
    }
    out
}

#[derive(Debug, Clone)]
pub struct Year {
    pub year: i32,
    pub through: String, // 그해 마지막 관측일(지금 해는 최근일)
    pub price: f64,
    pub total: f64,
    pub exact: bool, // 열두 달 모두 정확한 총수익 지수
    pub inflation: Option<f64>,
    pub cpi_through: Option<String>,
    pub real: Option<f64>,
    pub partial: bool,
}

/// 해마다: 전해 12월 마지막 값 대비 그해 마지막 값. cpi는 달 값(12월 대 12월, 지금 해는 최근 달 대 전해 12월).
pub fn years(price: &BTreeMap<String, (String, f64)>, tot: &[(String, f64, bool)], cpi: &BTreeMap<String, f64>) -> Vec<Year> {
    let t: BTreeMap<&str, (f64, bool)> = tot.iter().map(|(m, v, e)| (m.as_str(), (*v, *e))).collect();
    let last_m = price.keys().last().cloned().unwrap_or_default();
    let first_y: i32 = price.keys().next().map_or(0, |m| m[..4].parse().unwrap_or(0));
    let last_y: i32 = last_m.get(..4).and_then(|y| y.parse().ok()).unwrap_or(0);
    let mut out = Vec::new();
    for y in first_y + 1..=last_y {
        let (pm, em) = (format!("{}-12", y - 1), if y == last_y { last_m.clone() } else { format!("{y}-12") });
        let (Some(p0), Some(p1), Some(t0), Some(t1)) = (price.get(&pm), price.get(&em), t.get(pm.as_str()), t.get(em.as_str())) else { continue };
        let exact = (1..=12).filter_map(|k| t.get(format!("{y}-{k:02}").as_str())).all(|x| x.1);
        let c0 = cpi.get(&pm);
        let c1 = if y == last_y { cpi.range(format!("{y}-01")..=em.clone()).last() } else { cpi.get_key_value(&em) };
        let inflation = match (c0, c1) { (Some(a), Some((_, b))) => Some(b / a - 1.0), _ => None };
        let total = t1.0 / t0.0 - 1.0;
        out.push(Year {
            year: y,
            through: p1.0.clone(),
            price: p1.1 / p0.1 - 1.0,
            total,
            exact,
            inflation,
            cpi_through: c1.map(|(m, _)| m.clone()),
            real: inflation.map(|i| (1.0 + total) / (1.0 + i) - 1.0),
            // 12월이어도 마지막 거래일(28일 이후) 전이면 아직 진행 중인 해
            partial: y == last_y && p1.0.as_str() < format!("{y}-12-28").as_str(),
        });
    }
    out
}

/// 연 복리(CAGR): 해마다 수익률의 곱의 n제곱근 - 1.
pub fn cagr(rs: &[f64]) -> Option<f64> {
    if rs.is_empty() { return None; }
    Some(rs.iter().map(|r| 1.0 + r).product::<f64>().powf(1.0 / rs.len() as f64) - 1.0)
}

/// 이어진 n년 구간마다(시작 해를 하나씩 옮기며) 연 복리: (구간 수, 최악(시작 해, 값), 중앙값, 최선(시작 해, 값), 손실 구간 수).
/// (2026-12-09 S&P 연도별: 독자 세 회차가 '10년·20년 묻어 두면'을 물었다. 최근 n년 하나만으로는 시작 해 운을 못 본다)
pub fn rolling(v: &[(i32, f64)], n: usize) -> Option<(usize, (i32, f64), f64, (i32, f64), usize)> {
    if n == 0 || v.len() < n { return None; }
    let rs: Vec<(i32, f64)> = (0..=v.len() - n).map(|i| (v[i].0, cagr(&v[i..i + n].iter().map(|x| x.1).collect::<Vec<_>>()).unwrap())).collect();
    let worst = rs.iter().cloned().fold((0, f64::MAX), |a, b| if b.1 < a.1 { b } else { a });
    let best = rs.iter().cloned().fold((0, f64::MIN), |a, b| if b.1 > a.1 { b } else { a });
    let mut s: Vec<f64> = rs.iter().map(|x| x.1).collect();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let m = s.len();
    let med = if m % 2 == 1 { s[m / 2] } else { (s[m / 2 - 1] + s[m / 2]) / 2.0 };
    Some((m, worst, med, best, rs.iter().filter(|x| x.1 < 0.0).count()))
}

/// 가장 긴 연속(조건을 만족하는 해가 이어진 수)과 그 시작 해.
pub fn longest_run(ys: &[(i32, f64)], f: impl Fn(f64) -> bool) -> (usize, i32) {
    let (mut best, mut start, mut cur, mut s) = (0usize, 0i32, 0usize, 0i32);
    for (y, r) in ys {
        if f(*r) { if cur == 0 { s = *y; } cur += 1; if cur > best { best = cur; start = s; } } else { cur = 0; }
    }
    (best, start)
}

/// 폭 w(소수)의 구간마다 해 목록. 구간 이름은 아래 끝(예: 0.1 → [0.1, 0.2)).
pub fn bins(ys: &[(i32, f64)], w: f64) -> BTreeMap<i64, Vec<i32>> {
    let mut b: BTreeMap<i64, Vec<i32>> = BTreeMap::new();
    for (y, r) in ys { b.entry((r / w).floor() as i64).or_default().push(*y); }
    b
}

#[cfg(test)]
mod tests {
    use super::*;
    fn pt(d: &str, v: f64) -> Point { Point { date: d.into(), day: crate::series::day_number(d).unwrap(), value: v } }

    #[test]
    fn year_from_december_to_december_with_dividends_and_inflation() {
        let price = month_ends(&[pt("2020-12-31", 100.0), pt("2021-06-30", 105.0), pt("2021-12-30", 110.0), pt("2021-12-31", 120.0)]);
        // 총수익 지수 없음 → 배당 D=12(연) → 달마다 1/P: 6월 (105+1)/100, 12월 (120+1)/105
        let div: BTreeMap<String, f64> = [("2021-06".to_string(), 12.0), ("2021-12".to_string(), 12.0)].into();
        let tot = total_index(&price, &BTreeMap::new(), &div);
        let cpi: BTreeMap<String, f64> = [("2020-12".to_string(), 100.0), ("2021-12".to_string(), 103.0)].into();
        let y = &years(&price, &tot, &cpi)[0];
        assert_eq!(y.year, 2021);
        assert!((y.price - 0.20).abs() < 1e-12); // 연말 종가 120(12월 마지막 날)
        let t = 106.0 / 100.0 * 121.0 / 105.0 - 1.0;
        assert!((y.total - t).abs() < 1e-12);
        assert!(!y.exact && !y.partial);
        assert!((y.real.unwrap() - ((1.0 + t) / 1.03 - 1.0)).abs() < 1e-12);
    }

    #[test]
    fn exact_total_return_index_wins_and_latest_year_is_partial() {
        let price = month_ends(&[pt("2024-12-31", 100.0), pt("2025-01-31", 90.0), pt("2025-02-14", 95.0)]);
        let tr = month_ends(&[pt("2024-12-31", 200.0), pt("2025-01-31", 181.0), pt("2025-02-14", 192.0)]);
        let tot = total_index(&price, &tr, &BTreeMap::new());
        let cpi: BTreeMap<String, f64> = [("2024-12".to_string(), 100.0), ("2025-01".to_string(), 100.5)].into();
        let y = &years(&price, &tot, &cpi)[0];
        assert!((y.total - (192.0 / 200.0 - 1.0)).abs() < 1e-12);
        assert!(y.exact && y.partial);
        assert_eq!(y.cpi_through.as_deref(), Some("2025-01")); // 2월 물가가 아직 없으면 1월까지
        assert_eq!(y.through, "2025-02-14");
        let price = month_ends(&[pt("2024-12-31", 100.0), pt("2025-12-08", 110.0)]);
        let tot = total_index(&price, &BTreeMap::new(), &BTreeMap::new());
        assert!(years(&price, &tot, &BTreeMap::new())[0].partial); // 12월 8일까지면 아직 진행 중
    }

    #[test]
    fn cagr_runs_and_bins() {
        assert!((cagr(&[0.5, -0.2]).unwrap() - (1.2f64.sqrt() - 1.0)).abs() < 1e-12);
        let ys = [(2000, -0.1), (2001, -0.13), (2002, -0.23), (2003, 0.26), (2004, 0.09)];
        assert_eq!(longest_run(&ys, |r| r < 0.0), (3, 2000));
        let b = bins(&ys, 0.1);
        assert_eq!(b[&-3], vec![2002]);
        assert_eq!(b[&-2], vec![2001]);
        assert_eq!(b[&-1], vec![2000]);
        assert_eq!(b[&0], vec![2004]);
        assert_eq!(b[&2], vec![2003]);
    }

    #[test]
    fn rolling_windows() {
        let v = vec![(2000, 0.10), (2001, -0.50), (2002, 0.10), (2003, 0.20)];
        let (m, w, _med, b, neg) = rolling(&v, 2).unwrap();
        assert_eq!(m, 3);
        assert_eq!(w.0, 2000); // 1.1*0.5 -> 가장 나쁨
        assert_eq!(b.0, 2002);
        assert_eq!(neg, 2);
        assert!(rolling(&v, 5).is_none());
    }
}
