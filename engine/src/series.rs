//! 시계열: data/macro/*.csv(date,close,...)를 읽는다. 날짜는 일수(1970-01-01 기준)로 바꿔 계산한다.

#[derive(Clone, Debug)]
pub struct Point {
    pub date: String,
    pub day: i64,
    pub value: f64,
}

/// "YYYY-MM-DD" -> 1970-01-01 기준 일수(그레고리력, Howard Hinnant 알고리즘).
pub fn day_number(date: &str) -> Option<i64> {
    let mut it = date.get(..10)?.split('-');
    let y: i64 = it.next()?.parse().ok()?;
    let m: i64 = it.next()?.parse().ok()?;
    let d: i64 = it.next()?.parse().ok()?;
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146097 + doe - 719468)
}

/// CSV 본문 -> 점 목록. 첫 줄은 머리글, 첫 열 날짜, 둘째 열 값. 값이 없거나 숫자가 아니면 건너뛴다.
pub fn parse(text: &str) -> Vec<Point> {
    let mut out: Vec<Point> = text
        .lines()
        .skip(1)
        .filter_map(|l| {
            let mut c = l.split(',');
            let date = c.next()?.trim().to_string();
            let value: f64 = c.next()?.trim().parse().ok()?;
            Some(Point { day: day_number(&date)?, date, value })
        })
        .collect();
    out.sort_by_key(|p| p.day);
    out
}

pub fn load(path: &str) -> Result<Vec<Point>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    let pts = parse(&text);
    if pts.len() < 2 {
        return Err(format!("{path}: 자료가 2개 미만"));
    }
    Ok(pts)
}

/// 잇기(chain-linking): 새 계열이 시작하기 전 구간을 옛 계열로 채우되, 이음 시점의 옛 값이 같은 기간 새 계열 평균과 같도록 비율을 맞춘다.
/// 지수 기준이 다른 두 계열(예: 넓은 달러 지수 1973~2019와 2006~)을 하나의 긴 흐름으로 본다. 겹치는 구간은 새 계열을 쓴다.
pub fn splice(new: &[Point], old: &[Point]) -> Vec<Point> {
    let Some(first) = new.first() else { return old.to_vec() };
    let Some(anchor) = old.iter().filter(|p| p.day <= first.day).last() else { return new.to_vec() };
    // 하루 값이 아니라 이음 달의 평균으로 맞춘다(하루 값 하나로 맞추면 결과가 이음 날의 잡음에 흔들린다)
    // 옛 계열이 이음 날 전에 끝나면 다음 옛 값이 없다: 그때도 새 계열의 첫 한 달(31일)만 본다(2026-12-07: 끝난 FDIC 옛 계열을 이을 때
    // 새 계열 전체 평균으로 비율을 잡아 옛 구간이 약 9배로 부풀었다)
    let next = old.iter().find(|p| p.day > anchor.day).map_or(i64::MAX, |p| p.day).min(first.day + 31);
    let month: Vec<f64> = new.iter().take_while(|p| p.day < next).map(|p| p.value).collect();
    let k = month.iter().sum::<f64>() / month.len() as f64 / anchor.value;
    let mut out: Vec<Point> = old.iter().filter(|p| p.day < first.day).map(|p| Point { value: p.value * k, ..p.clone() }).collect();
    out.extend_from_slice(new);
    out
}

/// 단위가 같은 두 계열을 그대로 잇는다(비율 조정 없음): 새 계열이 시작하기 전의 옛 값만 앞에 붙인다(FDIC 은행 평균 금리 옛·새 방식, %).
pub fn prepend(new: &[Point], old: &[Point]) -> Vec<Point> {
    let Some(first) = new.first() else { return old.to_vec() };
    let mut out: Vec<Point> = old.iter().filter(|p| p.day < first.day).cloned().collect();
    out.extend_from_slice(new);
    out
}

/// 이동 평균(n개, 끝을 포함한 뒤쪽 창). 월별 요금처럼 계절이 큰 계열의 "최근 12달 평균 대 그 전 12달"에 쓴다.
pub fn rolling_mean(pts: &[Point], n: usize) -> Vec<Point> {
    if n <= 1 { return pts.to_vec(); }
    pts.windows(n).map(|w| Point { value: w.iter().map(|p| p.value).sum::<f64>() / n as f64, ..w[n - 1].clone() }).collect()
}

/// 저점 대비 상승: 각 값이 직전 n개(자기 포함) 중 최저보다 몇 % 높은가. 실업수당 청구 4주 평균이 1년 저점에서 20% 오르면 경고처럼
pub fn from_low(pts: &[Point], n: usize) -> Vec<Point> {
    if n == 0 { return pts.to_vec(); }
    pts.windows(n).map(|w| Point { value: w[n - 1].value / w.iter().map(|p| p.value).fold(f64::MAX, f64::min) - 1.0, ..w[n - 1].clone() }).collect()
}

#[cfg(test)]
mod from_low_test {
    use super::*;
    #[test]
    fn rise_over_trailing_low() {
        let pts: Vec<Point> = [100.0, 80.0, 90.0, 96.0].iter().enumerate().map(|(i, v)| Point { date: format!("2000-01-0{}", i + 1), day: i as i64, value: *v }).collect();
        let r = from_low(&pts, 3);
        assert_eq!(r.len(), 2);
        assert!((r[0].value - 0.125).abs() < 1e-9 && (r[1].value - 0.2).abs() < 1e-9);
    }
}

/// 물가 조정: 각 값을 그 시점(그 날 이전 가장 가까운 달)의 물가지수로 나누고 마지막 물가지수로 다시 곱해 '오늘 달러'로 맞춘다.
pub fn deflate(pts: &[Point], cpi: &[Point]) -> Vec<Point> {
    let Some(last) = cpi.last() else { return pts.to_vec() };
    pts.iter().filter_map(|p| {
        let c = cpi.iter().filter(|c| c.day <= p.day).last()?;
        Some(Point { value: p.value / c.value * last.value, ..p.clone() })
    }).collect()
}

/// 집값 부담: 각 시점 집값에서 계약금을 뺀 대출의 월 상환액(그날 이전 가장 가까운 고정금리, 원리금 균등)이
/// 그날 이전 가장 가까운 연 소득의 1/12에서 차지하는 몫. 소득은 연 자료라 다음 발표 전까지 그대로 쓴다.
pub fn afford(price: &[Point], rate: &[Point], income: &[Point], down: f64, years: f64) -> Vec<Point> {
    let at = |s: &[Point], d: i64| s.iter().filter(|p| p.day <= d).last().map(|p| p.value);
    price.iter().filter_map(|p| {
        let (r, inc) = (at(rate, p.day)? / 1200.0, at(income, p.day)?);
        let loan = p.value * (1.0 - down);
        let pay = if r == 0.0 { loan / (years * 12.0) } else { loan * r / (1.0 - (1.0 + r).powf(-years * 12.0)) };
        Some(Point { value: pay / (inc / 12.0), ..p.clone() })
    }).collect()
}

/// 금리 조사 주마다 잰 몫(afford와 같은 계산, 날짜는 금리 계열): 그 주까지 나온 가장 가까운 분기 집값과 연 소득을 쓴다.
/// 분기 첫날 금리 하나로 재면 분기 안 금리 움직임이 빠지고 지금 값이 석 달 늦다(2026-12-03 구매 부담 지수 페이지).
pub fn afford_on_rate(price: &[Point], rate: &[Point], income: &[Point], down: f64, years: f64) -> Vec<Point> {
    let at = |s: &[Point], d: i64| s.iter().filter(|p| p.day <= d).last().map(|p| p.value);
    rate.iter().filter_map(|r| {
        let (pr, inc) = (at(price, r.day)?, at(income, r.day)?);
        let m = r.value / 1200.0;
        let loan = pr * (1.0 - down);
        let pay = if m == 0.0 { loan / (years * 12.0) } else { loan * m / (1.0 - (1.0 + m).powf(-years * 12.0)) };
        Some(Point { value: pay / (inc / 12.0), ..r.clone() })
    }).collect()
}

/// 다른 계열을 뺀 차이(그날 이전 가장 가까운 값). 예: 30년 모기지 금리 - 10년 국채 금리 = 대출자가 국채 위에 더 내는 몫(%p).
pub fn minus(pts: &[Point], by: &[Point]) -> Vec<Point> {
    pts.iter().filter_map(|p| {
        let b = by.iter().filter(|b| b.day <= p.day).last()?.value;
        Some(Point { value: p.value - b, ..p.clone() })
    }).collect()
}

/// 앞 n일 평균을 뺀 차이: 그날 전 n일(그날 제외)의 다른 계열 평균. 주간 조사값(목요일 발표 모기지 금리는 지난 목~수 신청 평균)에서
/// 같은 기간 국채 금리를 빼려고(그날 하나만 빼면 조사가 끝난 뒤 하루의 움직임이 차이로 보인다, 2026-11-14 주장 검증).
pub fn minus_window(pts: &[Point], by: &[Point], n: i64) -> Vec<Point> {
    pts.iter().filter_map(|p| {
        let w: Vec<f64> = by.iter().filter(|b| b.day < p.day && b.day >= p.day - n).map(|b| b.value).collect();
        (!w.is_empty()).then(|| Point { value: p.value - w.iter().sum::<f64>() / w.len() as f64, ..p.clone() })
    }).collect()
}

/// 다른 계열로 나눈 비율(그날 이전 가장 가까운 값). 예: 집값 / 연 소득 = 소득 몇 년 치.
pub fn per(pts: &[Point], by: &[Point]) -> Vec<Point> {
    pts.iter().filter_map(|p| {
        let b = by.iter().filter(|b| b.day <= p.day).last()?.value;
        (b != 0.0).then(|| Point { value: p.value / b, ..p.clone() })
    }).collect()
}

/// lag 행 전 대비 변화율(월간 자료 12 = 1년 전 대비).
pub fn change_over(pts: &[Point], lag: usize) -> Vec<Point> {
    // 달력으로 lag달 전(같은 달의 마지막 값)과 비교한다. 행 수로 세면 빠진 달(2025년 10월 CPI: 정부 셧다운) 하나에 한 달씩 밀렸다(2026-11-06 주장 검증)
    let ym = |d: &str| -> Option<i64> { Some(d.get(..4)?.parse::<i64>().ok()? * 12 + d.get(5..7)?.parse::<i64>().ok()? - 1) };
    let mut by_month: std::collections::HashMap<i64, f64> = std::collections::HashMap::new();
    for p in pts {
        if let Some(k) = ym(&p.date) { by_month.insert(k, p.value); }
    }
    pts.iter()
        .filter_map(|p| {
            let base = *by_month.get(&(ym(&p.date)? - lag as i64))?;
            if base == 0.0 { return None; }
            Some(Point { value: p.value / base - 1.0, ..p.clone() })
        })
        .collect()
}

/// 월별 계열에서 한 달만 빈 곳을 앞뒤 달의 기하평균으로 메운다(BLS가 빠진 CPI 달에 설명하는 근사, gapfill::fill과 같다).
/// 두 달 이상 이어 빈 곳은 메우지 않는다. 메운 점의 날짜는 그 달 1일
pub fn fill_months(pts: &[Point]) -> Vec<Point> {
    let ym = |d: &str| -> Option<i64> { Some(d.get(..4)?.parse::<i64>().ok()? * 12 + d.get(5..7)?.parse::<i64>().ok()? - 1) };
    let mut out: Vec<Point> = Vec::with_capacity(pts.len());
    for p in pts {
        if let (Some(prev), Some(k)) = (out.last().cloned(), ym(&p.date)) {
            if ym(&prev.date) == Some(k - 2) {
                let d = format!("{}-{:02}-01", (k - 1).div_euclid(12), (k - 1).rem_euclid(12) + 1);
                out.push(Point { day: day_number(&d).unwrap_or(prev.day), date: d, value: (prev.value * p.value).sqrt() });
            }
        }
        out.push(p.clone());
    }
    out
}

/// 해마다 묶음: (해, 관측 수, 평균, 최저, 최고). 달력 해 기준, 마지막 해는 진행 중일 수 있다(yearly).
pub fn by_year(pts: &[Point]) -> Vec<(i32, usize, f64, f64, f64)> {
    let mut out: Vec<(i32, usize, f64, f64, f64)> = Vec::new();
    for p in pts {
        let Some(y) = p.date.get(..4).and_then(|v| v.parse::<i32>().ok()) else { continue };
        match out.last_mut() {
            Some(r) if r.0 == y => { r.1 += 1; r.2 += p.value; r.3 = r.3.min(p.value); r.4 = r.4.max(p.value); }
            _ => out.push((y, 1, p.value, p.value, p.value)),
        }
    }
    for r in out.iter_mut() { r.2 /= r.1 as f64; }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn by_year_mean_min_max() {
        let p = parse("date,v\n2024-01-04,6\n2024-06-06,8\n2025-01-02,7\n");
        let y = by_year(&p);
        assert_eq!(y.len(), 2);
        assert_eq!((y[0].0, y[0].1), (2024, 2));
        assert!((y[0].2 - 7.0).abs() < 1e-9 && y[0].3 == 6.0 && y[0].4 == 8.0);
        assert_eq!((y[1].0, y[1].1), (2025, 1));
    }

    #[test]
    fn fill_months_one_gap_only() {
        let p = parse("date,close\n2025-09-01,100\n2025-11-01,121\n2026-02-01,130\n");
        let f = fill_months(&p);
        assert_eq!(f.len(), 4); // 10월만 메우고, 12~1월(두 달 빈 곳)은 두지 않는다
        assert_eq!(f[1].date, "2025-10-01");
        assert!((f[1].value - 110.0).abs() < 1e-9);
        assert!(f[1].day > f[0].day && f[1].day < f[2].day);
    }

    #[test]
    fn days_and_parse() {
        assert_eq!(day_number("1970-01-01"), Some(0));
        assert_eq!(day_number("2000-03-01").unwrap() - day_number("2000-02-28").unwrap(), 2);
        let p = parse("date,close\n2020-01-02,10\n2020-01-01,.\n2019-12-31,9,x\n");
        assert_eq!(p.len(), 2);
        assert_eq!(p[0].date, "2019-12-31");
    }

    #[test]
    fn minus_uses_latest_prior_value() {
        // 주별 모기지 금리 - 그날 이전 가장 가까운 국채 금리
        let m = parse("d,v\n2026-11-05,7.18\n");
        let t = parse("d,v\n2026-11-04,4.84\n2026-11-06,4.86\n");
        let d = minus(&m, &t);
        assert!((d[0].value - 2.34).abs() < 1e-9);
    }

    #[test]
    fn yoy() {
        // 2020-10이 빠져도 2021-01은 2020-01과 비교된다
        let p = parse("d,v\n2020-01-01,100\n2020-02-01,110\n2020-11-01,115\n2021-01-01,120\n2021-02-01,121\n");
        let c = change_over(&p, 12);
        assert_eq!(c.len(), 2);
        assert!((c[0].value - 0.2).abs() < 1e-9 && (c[1].value - 0.1).abs() < 1e-9);
    }

    #[test]
    fn splice_links_at_start_of_new() {
        let old = parse("d,v\n2000-01-01,50\n2000-02-01,100\n2000-03-01,110\n");
        let new = parse("d,v\n2000-02-15,200\n2000-02-20,200\n2000-03-15,220\n");
        let s = splice(&new, &old);
        assert_eq!(s.len(), 5);
        assert!((s[0].value - 100.0).abs() < 1e-9 && (s[1].value - 200.0).abs() < 1e-9 && s[2].value == 200.0);
    }

    #[test]
    fn splice_when_old_ends_before_new_uses_first_month_only() {
        // 옛 계열이 이음 날 전에 끝나면 새 계열 첫 한 달 평균으로만 맞춘다(뒤 값 10은 비율에 들어가지 않는다)
        let old = parse("d,v\n2021-03-01,1\n2021-03-29,0.14\n");
        let new = parse("d,v\n2021-04-01,0.14\n2021-06-01,0.13\n2022-05-01,10\n");
        let s = splice(&new, &old);
        assert!((s[1].value - 0.14).abs() < 1e-9 && (s[0].value - 1.0).abs() < 1e-9);
        let j = prepend(&new, &old);
        assert_eq!((j.len(), j[1].value, j[2].value), (5, 0.14, 0.14));
    }

    #[test]
    fn afford_share_of_income() {
        // 집값 125,000, 계약금 20% -> 대출 100,000, 연 6% 30년 -> 월 599.55, 연 소득 71,946 -> 월 5,995.5의 10%
        let p = parse("d,v\n2020-04-01,125000\n");
        let r = parse("d,v\n2020-03-01,6\n");
        let i = parse("d,v\n2020-01-01,71946\n");
        let a = afford(&p, &r, &i, 0.2, 30.0);
        assert!((a[0].value - 0.1).abs() < 1e-3);
        assert!(afford(&p, &r, &parse("d,v\n2021-01-01,1\n2022-01-01,1\n"), 0.2, 30.0).is_empty());
    }

    #[test]
    fn afford_on_rate_uses_rate_dates() {
        // 금리 두 주: 집값이 나오기 전 주는 빠지고, 뒤 주는 그때까지의 집값·소득으로 10%
        let p = parse("d,v\n2020-04-01,125000\n");
        let r = parse("d,v\n2020-03-05,6\n2020-04-09,6\n");
        let i = parse("d,v\n2020-01-01,71946\n");
        let a = afford_on_rate(&p, &r, &i, 0.2, 30.0);
        assert_eq!(a.len(), 1);
        assert!((a[0].value - 0.1).abs() < 1e-3);
    }

    #[test]
    fn per_divides_by_latest_earlier() {
        let a = per(&parse("d,v\n2020-06-01,10\n2019-06-01,4\n"), &parse("d,v\n2020-01-01,2\n"));
        assert_eq!(a.len(), 1);
        assert!((a[0].value - 5.0).abs() < 1e-9);
    }

    #[test]
    fn deflate_to_latest_dollars() {
        let p = parse("d,v\n2000-01-15,100\n2001-01-15,100\n");
        let c = parse("d,v\n2000-01-01,50\n2001-01-01,100\n");
        let d = deflate(&p, &c);
        assert!((d[0].value - 200.0).abs() < 1e-9 && (d[1].value - 100.0).abs() < 1e-9);
    }

    #[test]
    fn minus_window_averages_days_before() {
        let p = |d: &str, v: f64| Point { date: d.into(), day: day_number(d).unwrap(), value: v };
        let rate = vec![p("2026-11-12", 7.11)];
        let y = vec![p("2026-11-05", 9.0), p("2026-11-06", 4.0), p("2026-11-10", 5.0), p("2026-11-12", 6.0)];
        let g = minus_window(&rate, &y, 7);
        assert!((g[0].value - (7.11 - 6.0)).abs() < 1e-9, "{}", g[0].value); // 11-05~11-11의 9, 4, 5 평균 6. 그날(11-12) 값은 빼지 않는다
    }
}

/// 물속 그림용 월간 계열: 일별 기록 고점 대비 낙폭을 달마다 가장 깊은 값으로(마지막 달은 마지막 날 값), 1 + 낙폭으로 돌려준다.
/// 달 끝 값만 쓰면 달 중간의 기록(2026-10-06)과 바닥(1987-10-19)을 놓쳐 '지금'이 일별 값과 달랐다(2026-11-17)
pub fn monthly_drawdown(pts: &[Point]) -> Vec<Point> {
    let mut peak = f64::MIN;
    let mut out: Vec<Point> = Vec::new();
    for (i, p) in pts.iter().enumerate() {
        peak = peak.max(p.value);
        let v = p.value / peak;
        let last = i + 1 == pts.len();
        match out.last_mut() {
            Some(l) if l.date[..7] == p.date[..7] => { if last { *l = Point { value: v, ..p.clone() }; } else if v < l.value { l.value = v; } }
            _ => out.push(Point { value: v, ..p.clone() }),
        }
    }
    // 그림은 받은 값의 누적 최고를 고점으로 삼는다: 맨 앞에 1(첫날이 첫 고점)을 두어 낙폭 값이 그대로 그려지게
    if let Some(f) = pts.first() { out.insert(0, Point { value: 1.0, day: f.day - 1, ..f.clone() }); }
    out
}

#[cfg(test)]
mod monthly_drawdown_test {
    use super::*;
    #[test]
    fn deepest_in_month_and_latest_last() {
        let p = |d: &str, v: f64| Point { date: d.to_string(), day: day_number(d).unwrap(), value: v };
        let pts = vec![p("2020-01-02", 100.0), p("2020-01-15", 110.0), p("2020-01-31", 105.0), p("2020-02-10", 88.0), p("2020-02-28", 99.0), p("2020-03-02", 90.0), p("2020-03-05", 104.5)];
        let m = monthly_drawdown(&pts);
        assert_eq!(m.len(), 4);
        assert!((m[0].value - 1.0).abs() < 1e-12);            // 맨 앞 고점 1
        assert!((m[1].value - 105.0 / 110.0).abs() < 1e-12);  // 1월: 가장 깊은 값(110 기록 뒤 105)
        assert!((m[2].value - 0.8).abs() < 1e-12);            // 2월: 88/110 (달 끝 99가 아니라 가장 깊은 값)
        assert!((m[3].value - 0.95).abs() < 1e-12);           // 마지막 달: 마지막 날 104.5/110
    }
}
