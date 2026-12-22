//! 실제로 적용되는 최저임금: 주마다 연방과 주 중 높은 쪽을 그 주의 일자리 수(비농업 고용)로 가중 평균하고, 물가로 고쳐 오늘 달러로.
//! 연방 최저임금 하나만 보면 '1949년 이후 최저'이지만, 대부분의 일자리에는 주가 정한 더 높은 바닥이 적용된다(2026-12-22 최저임금 역사 글).

use std::collections::BTreeMap;

pub struct State {
    pub name: String,
    /// 해 -> 그해 1월 1일의 주 최저임금(없으면 연방만)
    pub rates: BTreeMap<i32, f64>,
    /// "YYYY-MM" -> 일자리 수
    pub jobs: BTreeMap<String, f64>,
}

#[derive(Debug, Clone)]
pub struct Row {
    pub year: i32,
    pub month: String,
    pub federal: f64,
    pub average: f64,
    pub federal_real: f64,
    pub average_real: f64,
    pub above: usize,
    pub jobs_above: f64,
    pub average_above: f64,
    pub at_peak: Vec<String>,
}

/// 그 달 또는 그 앞의 마지막 값, 앞이 없으면 첫 값
fn upto(m: &BTreeMap<String, f64>, k: &str) -> Option<f64> {
    m.range(..=k.to_string()).next_back().or_else(|| m.iter().next()).map(|(_, v)| *v)
}

/// 물가로 고친 달별 값(물가의 마지막 달 달러). 물가가 없는 달은 뺀다.
pub fn real(fed: &BTreeMap<String, f64>, cpi: &BTreeMap<String, f64>) -> Vec<(String, f64)> {
    let last = cpi.values().next_back().copied().unwrap_or(1.0);
    fed.iter().filter_map(|(k, v)| cpi.get(k).map(|c| (k.clone(), v * last / c))).collect()
}

/// years: 볼 해들. at: 해 -> 달(기본 01. 주 자료가 2월 기준인 1968·1972년은 02). peak: 견줄 실질 값.
pub fn rows(fed: &BTreeMap<String, f64>, cpi: &BTreeMap<String, f64>, states: &[State], years: std::ops::RangeInclusive<i32>, at: &BTreeMap<i32, u32>, peak: f64) -> Vec<Row> {
    let last = cpi.values().next_back().copied().unwrap_or(1.0);
    years.filter_map(|y| {
        let month = format!("{y}-{:02}", at.get(&y).copied().unwrap_or(1));
        let f = upto(fed, &month)?;
        let k = last / upto(cpi, &month)?;
        // 주 값이 끊긴 해(자료가 연방과 같아 멈춘 주)는 앞 해 값을 이어 쓴다
        let each: Vec<(&State, f64, f64, f64)> = states.iter().map(|s| {
            let own = s.rates.range(..=y).next_back().map_or(0.0, |(_, v)| *v);
            (s, own.max(f), own, upto(&s.jobs, &month).unwrap_or(0.0))
        }).collect();
        let total: f64 = each.iter().map(|e| e.3).sum();
        if total <= 0.0 { return None; }
        let above: Vec<_> = each.iter().filter(|e| e.2 > f + 1e-6).collect();
        let ja: f64 = above.iter().map(|e| e.3).sum();
        let average = each.iter().map(|e| e.1 * e.3).sum::<f64>() / total;
        Some(Row {
            year: y, federal: f, average, federal_real: f * k, average_real: average * k, above: above.len(), jobs_above: ja / total,
            average_above: if ja > 0.0 { above.iter().map(|e| e.1 * e.3).sum::<f64>() / ja } else { f },
            // 반올림한 센트로 견준다(15.715와 15.72를 가르지 않게)
            at_peak: each.iter().filter(|e| (e.1 * k * 100.0).round() >= (peak * 100.0).round()).map(|e| e.0.name.clone()).collect(),
            month,
        })
    }).collect()
}

/// 인상과 인상 사이: (오른 달, 새 값, 그때 실질 값, 다음 인상 바로 앞 달의 실질 값, 묶인 달 수). 마지막은 지금까지.
pub fn freezes(fed: &BTreeMap<String, f64>, cpi: &BTreeMap<String, f64>) -> Vec<(String, f64, f64, f64, i32)> {
    let r = real(fed, cpi);
    let mi = |k: &str| k[..4].parse::<i32>().unwrap_or(0) * 12 + k[5..7].parse::<i32>().unwrap_or(1);
    let mut out: Vec<(String, f64, f64, f64, i32)> = Vec::new();
    for (k, v) in &r {
        let nominal = fed[k];
        match out.last_mut() {
            Some(l) if (l.1 - nominal).abs() < 1e-9 => { l.3 = *v; l.4 = mi(k) - mi(&l.0) + 1; }
            _ => out.push((k.clone(), nominal, *v, *v, 1)),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn m(x: &[(&str, f64)]) -> BTreeMap<String, f64> { x.iter().map(|(k, v)| (k.to_string(), *v)).collect() }

    #[test]
    fn weights_the_higher_floor_by_jobs() {
        let fed = m(&[("2000-01", 5.0), ("2001-01", 5.0), ("2001-02", 6.0)]);
        let cpi = m(&[("2000-01", 100.0), ("2001-01", 125.0), ("2001-02", 125.0)]);
        let st = vec![
            State { name: "AA".into(), rates: [(2000, 4.0), (2001, 9.0)].into(), jobs: m(&[("2000-01", 100.0)]) },
            State { name: "BB".into(), rates: BTreeMap::new(), jobs: m(&[("2000-01", 300.0)]) },
        ];
        let r = rows(&fed, &cpi, &st, 2000..=2001, &BTreeMap::new(), 6.25);
        assert_eq!((r[0].above, r[0].average), (0, 5.0)); // 연방보다 낮은 주 값은 연방이 이긴다
        assert!((r[0].average_real - 6.25).abs() < 1e-9 && r[0].at_peak.len() == 2);
        assert_eq!(r[1].above, 1);
        assert!((r[1].average - 6.0).abs() < 1e-9 && (r[1].jobs_above - 0.25).abs() < 1e-9 && r[1].average_above == 9.0);
        assert_eq!(r[1].at_peak, vec!["AA".to_string()]);
        // 달을 바꾸면 그달의 연방 값
        assert_eq!(rows(&fed, &cpi, &st, 2001..=2001, &[(2001, 2)].into(), 1.0)[0].federal, 6.0);
    }

    #[test]
    fn a_freeze_runs_until_the_month_before_the_next_raise() {
        let fed = m(&[("2000-11", 5.0), ("2000-12", 5.0), ("2001-01", 6.0)]);
        let cpi = m(&[("2000-11", 100.0), ("2000-12", 110.0), ("2001-01", 110.0)]);
        let f = freezes(&fed, &cpi);
        assert_eq!(f.len(), 2);
        assert!((f[0].2 - 5.5).abs() < 1e-9 && (f[0].3 - 5.0).abs() < 1e-9 && f[0].4 == 2);
        assert_eq!(f[1].4, 1);
    }
}
