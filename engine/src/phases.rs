//! 침체를 앞·중·뒤로 나눈 금리 움직임(2026-12-25 불황과 대출 금리 글): 시작 앞 고점 → 시작 → 끝 → 끝난 뒤 저점을 달 평균으로 잰다.
//! 시작은 NBER 정점 달(침체 표시 바로 앞 달), 끝은 저점 달(침체 표시 마지막 달). 분기 자료는 시작 달까지의 마지막 값과 끝 달부터의 첫 값을 쓴다(석 달 안).

use std::collections::BTreeMap;

pub type At = (i32, f64); // (달 번호, 값)

#[derive(Debug, Clone)]
pub struct Phase {
    pub start: i32,
    pub end: i32,
    pub high_before: At,
    pub at_start: At,
    pub high_in: At,
    pub low_in: At,
    pub at_end: At,
    pub low_after: At,
}

impl Phase {
    pub fn before(&self) -> f64 { self.at_start.1 - self.high_before.1 }
    pub fn during(&self) -> f64 { self.at_end.1 - self.at_start.1 }
    pub fn after(&self) -> f64 { self.low_after.1 - self.at_end.1 }
    pub fn total(&self) -> f64 { self.low_after.1 - self.high_before.1 }
}

/// 침체 표시(0/1)의 이어진 구간 → (정점 달, 저점 달). 계열 첫 달부터 켜져 있던 구간은 시작을 모르므로 뺀다.
pub fn spans(flag: &BTreeMap<i32, f64>) -> Vec<(i32, i32)> {
    let mut out = Vec::new();
    let mut run: Option<Option<i32>> = None; // 켜진 구간의 바로 앞 달(계열 첫 달부터 켜져 있으면 None)
    let mut prev: Option<i32> = None;
    for (&m, &v) in flag {
        match (v >= 0.5, run) {
            (true, None) => run = Some(prev),
            (false, Some(start)) => { if let (Some(a), Some(b)) = (start, prev) { out.push((a, b)); } run = None; }
            _ => {}
        }
        prev = Some(m);
    }
    out
}

/// before·after: 시작 앞으로 몇 달까지 고점을, 끝난 뒤 몇 달까지 저점을 찾나. 앞 침체의 끝과 다음 침체의 시작은 넘지 않는다.
pub fn phases(rate: &BTreeMap<i32, f64>, rec: &[(i32, i32)], before: i32, after: i32) -> Vec<Phase> {
    let max = |a: i32, b: i32| rate.range(a..=b).map(|(m, v)| (*m, *v)).fold(None::<At>, |x, y| if x.map_or(true, |x| y.1 > x.1) { Some(y) } else { x });
    let min = |a: i32, b: i32| rate.range(a..=b).map(|(m, v)| (*m, *v)).fold(None::<At>, |x, y| if x.map_or(true, |x| y.1 < x.1) { Some(y) } else { x });
    rec.iter().enumerate().filter_map(|(i, &(s, e))| {
        let at_start = rate.range(s - 2..=s).next_back().map(|(m, v)| (*m, *v))?;
        let at_end = rate.range(e..=e + 2).next().map(|(m, v)| (*m, *v))?;
        let lo = (s - before).max(if i > 0 { rec[i - 1].1 } else { i32::MIN });
        let hi = (e + after).min(rec.get(i + 1).map_or(i32::MAX, |n| n.0));
        Some(Phase {
            start: s, end: e, at_start, at_end,
            high_before: max(lo, s)?, high_in: max(s, e).unwrap_or(at_start), low_in: min(s, e).unwrap_or(at_start), low_after: min(at_end.0, hi.max(at_end.0))?,
        })
    }).collect()
}

/// 침체와 같은 길이(달 수)의 보통 구간들의 변화: 처음부터 끝까지 침체 달이 하나도 없는 구간만(서로 겹친다).
/// "침체라서 내렸나, 그 길이면 원래 그만큼 움직이나"를 가르는 견줄 대상.
pub fn usual(rate: &BTreeMap<i32, f64>, flag: &BTreeMap<i32, f64>, months: i32) -> Vec<f64> {
    rate.iter().filter_map(|(&s, v)| {
        let end = rate.get(&(s + months))?;
        (!in_recession(flag, s, s + months)).then_some(end - v)
    }).collect()
}

fn in_recession(flag: &BTreeMap<i32, f64>, a: i32, b: i32) -> bool { flag.range(a..=b).any(|(_, v)| *v >= 0.5) }

/// s달보다 points 이상 낮은 달이 처음 온 것은 몇 달 뒤인가(within달 안에 없으면 None)
pub fn first_drop(rate: &BTreeMap<i32, f64>, s: i32, points: f64, within: i32) -> Option<i32> {
    let v = rate.get(&s)?;
    (1..=within).find(|k| rate.get(&(s + k)).map_or(false, |x| *x <= v - points + 1e-9))
}

/// 침체가 하나도 끼지 않은 달들 가운데 within달 안에 points 이상 낮아진 달: (전체, 낮아진 수). 뒤 within달이 자료에 다 있는 달만.
pub fn drop_odds(rate: &BTreeMap<i32, f64>, flag: &BTreeMap<i32, f64>, points: f64, within: i32, from: i32) -> (usize, usize) {
    let v: Vec<bool> = rate.keys().filter(|s| **s >= from && rate.contains_key(&(**s + within)) && !in_recession(flag, **s, **s + within)).map(|s| first_drop(rate, *s, points, within).is_some()).collect();
    (v.len(), v.iter().filter(|x| **x).count())
}

/// 한 달에 몇 %p씩 내렸나, 고점·저점을 고르지 않고: 시작 앞 n달, 침체 달들, 끝난 뒤 n달을 여러 침체에서 더해 달 수로 나눈다.
pub fn pace(rate: &BTreeMap<i32, f64>, rows: &[Phase], n: i32) -> Option<[f64; 3]> {
    let d = |a: i32, b: i32| Some(rate.get(&b)? - rate.get(&a)?);
    let (mut s, mut months) = ([0.0; 3], 0);
    for p in rows {
        s[0] += d(p.start - n, p.start)?;
        s[1] += d(p.start, p.end)?;
        s[2] += d(p.end, p.end + n)?;
        months += p.end - p.start;
    }
    let k = (rows.len() as i32 * n) as f64;
    (!rows.is_empty() && months > 0).then(|| [s[0] / k, s[1] / months as f64, s[2] / k])
}

/// 전체 하락 가운데 앞·중·뒤의 몫(여러 침체를 더해서). 오른 토막은 그만큼 뺀다.
pub fn shares(rows: &[Phase]) -> Option<(f64, f64, f64)> {
    let t: f64 = rows.iter().map(Phase::total).sum();
    (t < 0.0).then(|| (rows.iter().map(Phase::before).sum::<f64>() / t, rows.iter().map(Phase::during).sum::<f64>() / t, rows.iter().map(Phase::after).sum::<f64>() / t))
}

/// from부터 달마다의 변화를, 침체와 그 앞뒤 n달 안의 달과 나머지 달로 나눠 더한다: (가까운 달 수, 합), (나머지 달 수, 합).
/// 고점·저점을 고르지 않고 "금리는 언제 내렸나"를 답한다.
pub fn near(rate: &BTreeMap<i32, f64>, rec: &[(i32, i32)], n: i32, from: i32, to: i32) -> ((usize, f64), (usize, f64)) {
    let (mut a, mut b) = ((0, 0.0), (0, 0.0));
    for (m, v) in rate.range(from + 1..=to) {
        let Some(prev) = rate.get(&(m - 1)) else { continue };
        let side = if rec.iter().any(|(s, e)| *m > s - n && *m <= e + n) { &mut a } else { &mut b };
        side.0 += 1;
        side.1 += v - prev;
    }
    (a, b)
}

/// 집을 사려고 months달 기다린 모든 경우(from~to에 시작): 같은 집 월 상환액의 변화(비율)를, 기다리는 동안 침체 달이 있었나로 나눈다.
/// 돌려주는 값: (침체가 온 경우의 변화들, 오지 않은 경우의 변화들)
pub fn waits(rate: &BTreeMap<i32, f64>, price: &BTreeMap<i32, f64>, flag: &BTreeMap<i32, f64>, months: i32, from: i32, to: i32, pay: &dyn Fn(f64) -> f64) -> (Vec<f64>, Vec<f64>) {
    let (mut rec, mut none) = (vec![], vec![]);
    for (&a, p0) in price.range(from..=to) {
        let (Some(p1), Some(r0), Some(r1)) = (price.get(&(a + months)), rate.get(&a), rate.get(&(a + months))) else { continue };
        let change = p1 * pay(*r1) / (p0 * pay(*r0)) - 1.0;
        if in_recession(flag, a, a + months) { rec.push(change) } else { none.push(change) }
    }
    (rec, none)
}

/// 고점에서 저점까지 걸린 달 가운데 앞·중·뒤의 몫. 하락의 몫(shares)과 나란히 놓으면 "그 시간만큼만 내렸나"가 보인다.
pub fn time_shares(rows: &[Phase]) -> Option<(f64, f64, f64)> {
    let sum = |f: &dyn Fn(&Phase) -> i32| rows.iter().map(|p| f(p)).sum::<i32>() as f64;
    let (b, d, a) = (sum(&|p| p.start - p.high_before.0), sum(&|p| p.end - p.start), sum(&|p| p.low_after.0 - p.end));
    let t = b + d + a;
    (t > 0.0).then(|| (b / t, d / t, a / t))
}

/// 한 시작 달마다(1월만, 2월만, …) 겹치지 않는 창으로 잰 drop_odds의 가장 낮은 값과 높은 값: 겹치는 창이 결과를 만들었는지 본다(within이 12일 때 뜻이 있다)
pub fn drop_odds_by_month(rate: &BTreeMap<i32, f64>, flag: &BTreeMap<i32, f64>, points: f64, within: i32) -> Option<(f64, f64)> {
    let v: Vec<f64> = (0..12).filter_map(|k| {
        let one: BTreeMap<i32, f64> = rate.iter().filter(|(m, _)| *m % 12 == k).map(|(m, x)| (*m, *x)).collect();
        let hits: Vec<bool> = one.keys().filter(|s| rate.contains_key(&(**s + within)) && !in_recession(flag, **s, **s + within)).map(|s| first_drop(rate, *s, points, within).is_some()).collect();
        (!hits.is_empty()).then(|| hits.iter().filter(|h| **h).count() as f64 / hits.len() as f64)
    }).collect();
    Some((v.iter().cloned().reduce(f64::min)?, v.iter().cloned().reduce(f64::max)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn series(v: &[f64]) -> BTreeMap<i32, f64> { v.iter().enumerate().map(|(i, x)| (i as i32, *x)).collect() }

    #[test]
    fn splits_the_fall_at_the_peak_and_trough_months() {
        // 0부터: 고점 8(2월), 침체 표시 5~7월(정점 4월), 끝난 뒤 저점 4(10월)
        let rate = series(&[7.0, 7.5, 8.0, 7.6, 7.0, 7.2, 6.8, 6.5, 6.0, 5.0, 4.0, 4.5]);
        let flag = series(&[0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0]);
        let rec = spans(&flag);
        assert_eq!(rec, vec![(4, 7)]);
        let p = &phases(&rate, &rec, 24, 60)[0];
        assert_eq!((p.high_before, p.at_start, p.high_in, p.at_end, p.low_after), ((2, 8.0), (4, 7.0), (5, 7.2), (7, 6.5), (10, 4.0)));
        let (a, b, c) = shares(&[p.clone()]).unwrap();
        assert!((p.total() + 4.0).abs() < 1e-9 && (a - 0.25).abs() < 1e-9 && (b - 0.125).abs() < 1e-9 && (c - 0.625).abs() < 1e-9);
        let (x, y, z) = time_shares(&[p.clone()]).unwrap(); // 2달, 3달, 3달
        assert!((x - 0.25).abs() < 1e-9 && (y - 0.375).abs() < 1e-9 && (z - 0.375).abs() < 1e-9);
        // 앞을 1달만 보면 고점은 3월 값, 뒤를 1달만 보면 저점은 8월 값
        let q = &phases(&rate, &rec, 1, 1)[0];
        assert_eq!((q.high_before, q.low_after), ((3, 7.6), (8, 6.0)));
    }

    #[test]
    fn ordinary_stretches_leave_out_every_recession_month() {
        let rate = series(&[7.0, 7.5, 8.0, 7.6, 7.0, 7.2, 6.8, 6.5, 6.0, 5.0, 4.0, 4.5]);
        let flag = series(&[0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0]);
        let u = usual(&rate, &flag, 3); // 0→3, 1→4, 8→11만(5~7월이 끼면 뺀다)
        assert_eq!(u.len(), 3);
        assert!((u[0] - 0.6).abs() < 1e-9 && (u[1] + 0.5).abs() < 1e-9 && (u[2] + 1.5).abs() < 1e-9);
        assert_eq!(first_drop(&rate, 2, 0.5, 3), Some(2)); // 8.0 → 7.0
        assert_eq!(first_drop(&rate, 0, 0.5, 3), None);
        assert_eq!(drop_odds_by_month(&rate, &flag, 0.5, 2), Some((0.0, 1.0))); // 0·1월은 못 내리고 2·8·9월은 내렸다
        assert_eq!(drop_odds(&rate, &flag, 0.5, 2, 0), (5, 3)); // 0·1·2·8·9월: 2월(→7.0), 8월, 9월이 두 달 안에 0.5 이상 낮아졌다
        let p = phases(&rate, &spans(&flag), 24, 60);
        let m = pace(&rate, &p, 2).unwrap(); // 앞 2달 8.0→7.0, 중 3달 7.0→6.5, 뒤 2달 6.5→5.0
        assert!((m[0] + 0.5).abs() < 1e-9 && (m[1] + 0.5 / 3.0).abs() < 1e-9 && (m[2] + 0.75).abs() < 1e-9);
    }

    #[test]
    fn waits_split_by_whether_a_recession_came() {
        let rate = series(&[8.0, 8.0, 8.0, 6.0, 6.0, 6.0, 7.0, 7.0]);
        let flag = series(&[0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0]);
        let price = series(&[100.0, 100.0, 100.0, 100.0, 101.0, 102.0, 103.0, 104.0]);
        // 두 달 기다림: 0→2(그대로), 1→3·2→4·3→5(침체 달이 든다: 내림·내림·오름), 4→6·5→7(오름)
        let (r, n) = waits(&rate, &price, &flag, 2, 0, i32::MAX - 9, &|r| r);
        assert_eq!((r.len(), r.iter().filter(|v| **v < 0.0).count(), n.len(), n.iter().filter(|v| **v < 0.0).count()), (3, 2, 3, 0));
        assert!((r[0] + 0.25).abs() < 1e-9); // 1→3: 8% → 6%, 값은 그대로
        assert_eq!(waits(&rate, &price, &flag, 2, 0, 0, &|r| r).1.len(), 1); // --wait-to
        // 침체 앞뒤 1달(정점 2월, 끝 3월 → 2~4월): 2월 0, 3월 -2, 4월 0. 나머지 1·5·6·7월: 0, 0, +1, 0
        let (a, b) = near(&rate, &spans(&flag), 1, 0, i32::MAX);
        assert_eq!((a, b), ((3, -2.0), (4, 1.0)));
        assert_eq!(near(&rate, &spans(&flag), 1, 0, 5).1, (2, 0.0)); // 5월까지만
    }

    #[test]
    fn neighbours_bound_the_search_and_quarterly_values_are_used() {
        let mut rate = BTreeMap::new();
        for (m, v) in [(1, 9.0), (4, 8.0), (7, 7.0), (10, 6.0), (13, 5.0), (16, 5.5)] { rate.insert(m, v); }  // 석 달마다
        let rec = vec![(2, 5), (12, 14)];
        let r = phases(&rate, &rec, 24, 60);
        assert_eq!((r[0].at_start, r[0].at_end, r[0].low_after), ((1, 9.0), (7, 7.0), (10, 6.0)));  // 다음 침체(12) 뒤 값 5.0은 보지 않는다
        assert_eq!((r[1].high_before, r[1].at_start, r[1].at_end), ((7, 7.0), (10, 6.0), (16, 5.5)));  // 앞 침체가 끝난 5월 뒤만
        assert!(spans(&BTreeMap::from([(0, 1.0), (1, 1.0), (2, 0.0)])).is_empty());  // 시작을 모르는 첫 구간
    }
}
