//! I 본드(물가연동 저축채권)를 산 달마다 따라간다: 고정금리는 평생, 반년 물가율은 6개월마다 바뀐다.
//! 고시된 금리표만 보면 '그래서 산 사람은 얼마를 벌었나'가 안 보인다(2026-12-24 I 본드 금리 역사 글).
//! 규칙(TreasuryDirect): 합성 금리 = 고정 + 2×반년 물가율 + 고정×반년 물가율, 0% 아래로 내려가지 않고 소수 둘째 자리(%)로 반올림.
//! 산 달부터 6개월마다 그때 유효한 고시(5월·11월)를 쓰고 반년마다 이자가 원금에 붙는다. 반년 물가율은 재무부 고시값을 그대로 쓴다:
//! CPI로 다시 계산하면 2000년 두 번이 0.06%p 어긋난다(그해 물가가 나중에 고쳐졌다).

use crate::series::Point;
use std::collections::BTreeMap;

/// 달 번호(연×12 + 월-1): 달 더하기·빼기를 정수로
pub fn month(date: &str) -> Option<i32> {
    let y: i32 = date.get(..4)?.parse().ok()?;
    let m: i32 = date.get(5..7)?.parse().ok()?;
    (1..=12).contains(&m).then_some(y * 12 + m - 1)
}

pub fn label(m: i32) -> String { format!("{:04}-{:02}", m / 12, m % 12 + 1) }

/// 날마다의 금리(%) → 달 평균
pub fn monthly(pts: &[Point]) -> BTreeMap<i32, f64> {
    let mut sum: BTreeMap<i32, (f64, usize)> = BTreeMap::new();
    for p in pts { if let Some(m) = month(&p.date) { let e = sum.entry(m).or_default(); e.0 += p.value; e.1 += 1; } }
    sum.into_iter().map(|(m, (s, n))| (m, s / n as f64)).collect()
}

pub struct Model {
    /// 고시 달 → 고정금리(%)
    pub fixed: BTreeMap<i32, f64>,
    /// 고시 달 → 반년 물가율(%)
    pub semi: BTreeMap<i32, f64>,
    pub cpi: BTreeMap<i32, f64>,
}

fn r4(v: f64) -> f64 { (v * 1e4).round() / 1e4 }

/// 그 달에 유효한 고시 달(5월 또는 11월)
pub fn set_for(m: i32) -> i32 {
    match m % 12 { 10 | 11 => m / 12 * 12 + 10, 4..=9 => m / 12 * 12 + 4, _ => (m / 12 - 1) * 12 + 10 }
}

impl Model {
    /// 그 달에 산 채권의 고정금리(%)
    pub fn fixed_on(&self, m: i32) -> Option<f64> { self.fixed.range(..=m).next_back().map(|x| *x.1) }

    /// issue에 산 채권이 at에 시작하는 반년 동안 받는 연 금리(소수)
    pub fn composite(&self, issue: i32, at: i32) -> Option<f64> {
        let (f, s) = (self.fixed_on(issue)? / 100.0, self.semi.range(..=set_for(at)).next_back().or(self.semi.first_key_value())?.1 / 100.0);
        Some(r4(f + 2.0 * s + f * s).max(0.0))
    }

    /// 앞으로 물가가 해마다 infl(%)씩 오른다면 years년 뒤 1달러의 값(전망이 아니라 산수). 첫 반년은 이미 고시된 금리를 받는다.
    pub fn if_inflation(&self, issue: i32, years: i32, infl: f64) -> Option<f64> {
        let (f, s) = (self.fixed_on(issue)? / 100.0, (1.0 + infl / 100.0).sqrt() - 1.0);
        Some((1.0 + self.composite(issue, issue)? / 2.0) * (1.0 + (f + 2.0 * s + f * s).max(0.0) / 2.0).powi(years * 2 - 1))
    }

    /// issue 달 1일에 1달러를 넣었을 때 end 달 1일의 값(중도 해지 벌칙 전)
    pub fn grow(&self, issue: i32, end: i32) -> Option<f64> {
        let (mut v, mut k) = (1.0, 0);
        while issue + k < end {
            let step = 6.min(end - issue - k);
            v *= (1.0 + self.composite(issue, issue + k)? / 2.0).powf(step as f64 / 6.0);
            k += step;
        }
        Some(v)
    }

    /// 두 달 사이 연 물가 상승률. 빠진 달은 앞뒤 달의 기하평균(2025년 10월 조사 중단)
    pub fn inflation(&self, a: i32, b: i32) -> Option<f64> {
        let at = |m: i32| self.cpi.get(&m).copied().or_else(|| Some((self.cpi.get(&(m - 1))? * self.cpi.get(&(m + 1))?).sqrt()));
        Some((at(b)? / at(a)?).powf(12.0 / (b - a) as f64) - 1.0)
    }
}

#[derive(Debug, Clone)]
pub struct Hold {
    pub bought: i32,
    /// 고정금리(%)
    pub fixed: f64,
    /// 같은 달 산 만기 국채 금리 - 고정금리(%): 물가가 해마다 이만큼은 올라야 I 본드가 앞선다
    pub hurdle: f64,
    /// 연 복리 수익(소수): I 본드, 만기까지 든 국채, 1년 국채를 해마다 다시 산 것, 물가
    pub bond: f64,
    pub nominal: f64,
    /// 국채 이자를 제 금리가 아니라 받은 달의 1년물에 다시 넣었을 때(이자 재투자 가정을 바꿔도 결론이 서는지)
    pub nominal_market: f64,
    pub roll: f64,
    pub inflation: Option<f64>,
}

/// 1년물(달 평균 금리 %)을 12달마다 그때 금리로 다시 산다
pub fn roll(one: &BTreeMap<i32, f64>, a: i32, b: i32) -> Option<f64> {
    let (mut v, mut m) = (1.0, a);
    while m < b {
        let step = 12.min(b - m);
        v *= (1.0 + one.get(&m)? / 200.0).powf(step as f64 / 6.0);
        m += step;
    }
    Some(v)
}

/// 은행 예금처럼 연 수익률(APY, %)로 매긴 상품: 한 번 넣고 두기(again=false) 또는 12달마다 그때 금리로 다시 넣기
pub fn deposit(apy: &BTreeMap<i32, f64>, a: i32, b: i32, again: bool) -> Option<f64> {
    let (mut v, mut m) = (1.0, a);
    while m < b {
        let step = if again { 12.min(b - m) } else { b - m };
        v *= (1.0 + apy.get(&m)? / 100.0).powf(step as f64 / 12.0);
        m += step;
    }
    Some(v)
}

/// from부터 산 달마다 years년을 든 결과(끝까지 채운 달만, end까지). 5년이 안 되면 I 본드에서 마지막 석 달 이자를 뺀다.
pub fn holds(m: &Model, nominal: &BTreeMap<i32, f64>, one: &BTreeMap<i32, f64>, from: i32, end: i32, years: i32) -> Vec<Hold> {
    let n = years * 12;
    let yr = |v: f64| v.powf(1.0 / years as f64) - 1.0;
    (from..=end - n).filter_map(|b| {
        let (f, y) = (m.fixed_on(b)?, *nominal.get(&b)?);
        let v = m.grow(b, if years < 5 { b + n - 3 } else { b + n })?;
        let coupons = (1..=years * 2).map(|i| roll(one, b + i * 6, b + n).map(|g| y / 200.0 * g)).sum::<Option<f64>>()?;
        Some(Hold { bought: b, fixed: f, hurdle: y - f, bond: yr(v), nominal: (1.0 + y / 200.0).powi(2) - 1.0, nominal_market: yr(1.0 + coupons), roll: yr(roll(one, b, b + n)?), inflation: m.inflation(b, b + n) })
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model() -> Model {
        // 재무부 고시값
        let semi = [("2008-11", 2.46), ("2009-05", -2.78), ("2021-11", 3.56), ("2022-05", 4.81), ("2022-11", 3.24)];
        let fixed = [("2008-11", 0.7), ("2009-05", 0.1), ("2021-11", 0.0), ("2022-05", 0.0), ("2022-11", 0.4)];
        let map = |v: &[(&str, f64)]| v.iter().map(|(d, v)| (month(d).unwrap(), *v)).collect();
        Model { fixed: map(&fixed), semi: map(&semi), cpi: Default::default() }
    }

    #[test]
    fn composite_rates_match_the_treasury_table() {
        let (m, d) = (model(), |s: &str| month(s).unwrap());
        assert_eq!(m.composite(d("2021-11"), d("2021-11")), Some(0.0712)); // 고시 7.12%
        assert_eq!(m.composite(d("2022-05"), d("2022-05")), Some(0.0962)); // 9.62%
        assert_eq!(m.composite(d("2022-11"), d("2022-11")), Some(0.0689)); // 6.89%
        assert_eq!(m.composite(d("2009-05"), d("2009-05")), Some(0.0)); // 물가가 내려도 0%에서 멈춘다
        assert_eq!(m.composite(d("2008-11"), d("2009-05")), Some(0.0)); // 고정 0.7%도 디플레이션을 못 이겼다
    }

    #[test]
    fn rate_changes_six_months_after_purchase_not_on_the_set_date() {
        let (m, d) = (model(), |s: &str| month(s).unwrap());
        assert_eq!((set_for(d("2022-04")), set_for(d("2022-05")), set_for(d("2022-10")), set_for(d("2022-11"))), (d("2021-11"), d("2022-05"), d("2022-05"), d("2022-11")));
        // 2022년 4월에 산 채권: 첫 반년 7.12%, 10월부터 반년 9.62%
        let v = m.grow(d("2022-04"), d("2023-04")).unwrap();
        assert!((v - 1.0356 * 1.0481).abs() < 1e-9, "{v}");
        assert!((m.grow(d("2022-04"), d("2022-07")).unwrap() - 1.0356_f64.sqrt()).abs() < 1e-9);
    }

    #[test]
    fn steady_inflation_sets_every_half_year_after_the_first() {
        let m = model(); // 2021-11: 고정 0%, 첫 반년 7.12%
        let v = m.if_inflation(month("2021-11").unwrap(), 5, 3.0).unwrap();
        assert!((v - 1.0356 * 1.03f64.powf(4.5)).abs() < 1e-9); // 고정 0%면 나머지 네 해 반은 물가 그대로
        assert!((m.if_inflation(month("2021-11").unwrap(), 5, -4.0).unwrap() - 1.0356).abs() < 1e-9); // 0% 아래로는 안 내려간다
    }

    #[test]
    fn deposits_lock_or_renew() {
        let apy: BTreeMap<i32, f64> = [(24000, 5.0), (24012, 1.0)].into();
        assert!((deposit(&apy, 24000, 24024, false).unwrap() - 1.05_f64.powi(2)).abs() < 1e-12);
        assert!((deposit(&apy, 24000, 24024, true).unwrap() - 1.05 * 1.01).abs() < 1e-12);
        assert!(deposit(&apy, 24000, 24036, true).is_none()); // 다시 넣을 달의 금리가 없으면 결과도 없다
    }

    #[test]
    fn short_holds_lose_three_months_of_interest() {
        let (m, d) = (model(), |s: &str| month(s).unwrap());
        let flat: BTreeMap<i32, f64> = (d("2021-01")..d("2024-01")).map(|k| (k, 2.0)).collect();
        let h = &holds(&m, &flat, &flat, d("2022-04"), d("2023-04"), 1)[0];
        assert!((h.bond - (1.0356 * 1.0481_f64.sqrt() - 1.0)).abs() < 1e-9); // 12달 중 9달 이자만
        assert!((h.roll - (1.01_f64.powi(2) - 1.0)).abs() < 1e-9 && (h.hurdle - 2.0).abs() < 1e-9);
    }
}
