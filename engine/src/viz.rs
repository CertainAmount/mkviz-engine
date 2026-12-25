//! 비주얼 엔진: 분석 결과를 '프레임'(정해진 꼴의 그림 틀)에 채워 SVG로 낸다(Grammar of Graphics: 데이터 → 위치·색 매핑 → 표시).
//! 지각 연구(Cleveland & McGill 1984): 비교는 같은 축 위의 위치로. 기억(Borkin 외 2013): 강조는 하나(지금 사례)만.
//! 프레임은 이 파일에 함수 하나씩 더한다. 폭 600 viewBox, 글자 12 이상, 사이트 팔레트(METHODS.md B4·B5).

use crate::series::{Point, day_number};
use std::fmt::Write;

const W: f64 = 480.0; // 지침 §4-2: 휴대폰 폭에서 글자가 줄지 않게(600이면 7px까지 줄었다, 2026-11-06)
const H: f64 = 280.0;
const L: f64 = 44.0;
const R: f64 = 16.0;
const T: f64 = 14.0;
const B: f64 = 26.0;
const BLUE: &str = "#2563eb";
const GRAY: &str = "#94a3b8";
const SHADE: &str = "#e2e8f0";
const INK: &str = "#475569";

fn head(title: &str) -> String {
    format!(
        "<svg viewBox=\"0 0 {W} {H}\" width=\"{W}\" height=\"{H}\" style=\"width:100%;max-width:560px;height:auto\" role=\"img\" xmlns=\"http://www.w3.org/2000/svg\" font-family=\"system-ui,sans-serif\" font-size=\"16\"><title>{}</title>",
        title.replace('&', "&amp;").replace('<', "&lt;")
    )
}

fn pct(v: f64) -> String {
    let r = (v * 100.0).round();
    format!("{}%", if r == 0.0 { 0.0 } else { r }) // -0% 대신 0%
}

/// 고점 대비 하락폭(물속 그림): 0선 아래로 얼마나 잠겼는지. 기준선(예: -10%, -20%)과 flag(경기침체) 음영.
pub fn underwater(pts: &[Point], lines: &[f64], flag: &[Point], marks_in: &[(i64, f64)], title: &str) -> String {
    underwater_real(pts, &[], lines, flag, marks_in, title)
}

/// 물속 그림 + 물가를 뺀 같은 계열의 하락선(real, 비우면 없음). 명목 값은 기록 근처인데 실질로는 잠기는 '조용한 하락'을 한눈에(2026-12-14 집값 폭락 역사)
pub fn underwater_real(pts: &[Point], real: &[Point], lines: &[f64], flag: &[Point], marks_in: &[(i64, f64)], title: &str) -> String {
    let mut peak = f64::MIN;
    let dd: Vec<(i64, f64)> = pts.iter().map(|p| { peak = peak.max(p.value); (p.day, p.value / peak - 1.0) }).collect();
    let mut rpeak = f64::MIN;
    let rd: Vec<(i64, f64)> = real.iter().map(|p| { rpeak = rpeak.max(p.value); (p.day, p.value / rpeak - 1.0) }).collect();
    let (x0, x1) = (dd[0].0 as f64, dd.last().unwrap().0 as f64);
    let lo = dd.iter().chain(rd.iter()).map(|d| d.1).fold(0.0, f64::min).min(-0.1);
    let lo = (lo * 10.0).floor() / 10.0;
    let x = |d: f64| L + (d - x0) / (x1 - x0).max(1.0) * (W - L - R);
    let y = |v: f64| T + (0.0 - v) / (0.0 - lo) * (H - T - B);
    let mut s = head(title);
    // 경기침체 음영(월간 flag가 1인 달)
    for f in flag.iter().filter(|f| f.value >= 1.0 && f.day as f64 >= x0 && f.day as f64 <= x1) {
        let _ = write!(s, "<rect x=\"{:.1}\" y=\"{T}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"{SHADE}\"/>", x(f.day as f64), (x(f.day as f64 + 31.0) - x(f.day as f64)).max(1.0), H - T - B);
    }
    let mut v = 0.0;
    while v >= lo - 1e-9 {
        let _ = write!(s, "<line x1=\"{L}\" x2=\"{}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"#e5e7eb\"/><text x=\"{}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\">{}</text>", W - R, y(v), y(v), L - 6.0, y(v) + 4.0, pct(v));
        v -= 0.2;
    }
    for &t in lines {
        let _ = write!(s, "<line x1=\"{L}\" x2=\"{}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{INK}\" stroke-dasharray=\"4 3\"/>", W - R, y(-t), y(-t));
        if ((t * 100.0).round() as i64) % 20 != 0 {
            let _ = write!(s, "<text x=\"{}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\">{}</text>", L - 6.0, y(-t) + 4.0, pct(-t));
        }
    }
    let mut path = format!("M{:.1},{:.1}", x(x0), y(0.0));
    for (d, v) in &dd {
        let _ = write!(path, "L{:.1},{:.1}", x(*d as f64), y(*v));
    }
    let _ = write!(path, "L{:.1},{:.1}Z", x(x1), y(0.0));
    let _ = write!(s, "<path d=\"{path}\" fill=\"{BLUE}\" fill-opacity=\"0.25\" stroke=\"{BLUE}\" stroke-width=\"1.2\"/>");
    if !rd.is_empty() {
        let mut rp = String::new();
        for (i, (d, v)) in rd.iter().filter(|p| p.0 as f64 >= x0 && p.0 as f64 <= x1).enumerate() {
            let _ = write!(rp, "{}{:.1},{:.1}", if i == 0 { "M" } else { "L" }, x(*d as f64), y(*v));
        }
        // 범례: 아래 가운데(긴 역사에서 왼쪽 아래는 옛 깊은 하락선이 지나간다), 색만으로 구분하지 않게 채움/선 모양도 다르다
        let lx = L + (W - L - R) * 0.45;
        let _ = write!(s, "<path d=\"{rp}\" fill=\"none\" stroke=\"#0f172a\" stroke-width=\"1.6\"/><rect x=\"{:.1}\" y=\"{:.1}\" width=\"14\" height=\"10\" fill=\"{BLUE}\" fill-opacity=\"0.25\" stroke=\"{BLUE}\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">Before inflation</text><line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"#0f172a\" stroke-width=\"1.6\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">After inflation</text>",
            lx, H - B - 46.0, lx + 20.0, H - B - 37.0, lx, lx + 14.0, H - B - 19.0, H - B - 19.0, lx + 20.0, H - B - 15.0);
    }
    // 기준선(가장 얕은 lines)보다 깊었던 하락마다 바닥 아래에 그 해를 적는다(그림만 떼어 봐도 어느 하락인지 읽히게)
    let cut = lines.iter().cloned().fold(f64::MAX, f64::min);
    if cut < f64::MAX {
        let mut seg: Option<(i64, f64)> = None;
        let mut marks: Vec<(i64, f64)> = vec![];
        for &(d, v) in dd.iter().chain(std::iter::once(&(i64::MAX, 0.0))).filter(|_| marks_in.is_empty()) {
            if v < 0.0 {
                if seg.map_or(true, |m| v < m.1) { seg = Some((d, v)); }
            } else if let Some(m) = seg.take() {
                if m.1 <= -cut { marks.push(m); }
            }
        }
        if !marks_in.is_empty() {
            // 원래 해상도(일별)의 하락 기록에서 받은 바닥: 그림은 월평균이라도 숫자는 본문 표와 같게
            marks = marks_in.iter().filter(|m| m.1 <= -cut).cloned().collect();
        }
        // 이름표가 겹치면(가로 44 이내) 뒤의 것을 한 줄 아래로 내린다(지금 진행 중인 하락도 빠지지 않게)
        let mut placed: Vec<(f64, f64)> = vec![];
        for (d, v) in marks {
            // 실질선을 겹치면 바닥 아래는 그 선이 지나가는 자리라(2026-12-14 콜드 리드: '1896 -21%'가 선과 겹침) 음영 안쪽, 바닥 바로 위에 둔다
            let year = pts.iter().filter(|p| p.day <= d).last().or(pts.first()).map(|p| &p.date[..4]).unwrap_or("");
            let label = format!("{year} {}", pct(v));
            let tw = label.chars().count() as f64 * 7.6;
            let cx = x(d as f64).clamp(L + 30.0, W - R - 30.0);
            let (mut lx, mut ly, mut anchor) = (cx, (y(v) + 18.0).min(H - B - 4.0), "middle");
            if !rd.is_empty() {
                // 실질선을 겹치면 어디에 두어도 선을 가렸다(2026-12-14 콜드 리드 세 번: '1896 -21%'·'2012 -26%'가 선과 기준선에 걸림).
                // 바닥 둘레 여러 자리 중 두 선·기준선과 가장 덜 겹치는 자리를 고른다
                let segs: Vec<((f64, f64), (f64, f64))> = [&dd, &rd].iter().flat_map(|ser| ser.windows(2).map(|w| ((x(w[0].0 as f64), y(w[0].1)), (x(w[1].0 as f64), y(w[1].1)))).collect::<Vec<_>>()).collect();
                let hits = |bx: f64, by: f64| -> usize {
                    let (x0b, x1b, y0b, y1b) = (bx - 3.0, bx + tw + 3.0, by - 15.0, by + 4.0);
                    let mut n = lines.iter().filter(|&&t| y(-t) > y0b && y(-t) < y1b).count() * 5;
                    for &((ax, ay), (bx2, by2)) in &segs {
                        if ax.max(bx2) < x0b || ax.min(bx2) > x1b { continue; }
                        let k = (((bx2 - ax).abs().max((by2 - ay).abs())) / 3.0).ceil().max(1.0) as usize;
                        n += (0..=k).filter(|&i| { let f = i as f64 / k as f64; let (px, py) = (ax + (bx2 - ax) * f, ay + (by2 - ay) * f); px > x0b && px < x1b && py > y0b && py < y1b }).count();
                    }
                    n
                };
                let by = y(v);
                let cands = [(cx - tw / 2.0, by - 8.0), (cx - tw / 2.0, by + 20.0), (cx + 8.0, by + 5.0), (cx - 8.0 - tw, by + 5.0), (cx + 8.0, by - 10.0), (cx - 8.0 - tw, by - 10.0), (cx + 8.0, by + 22.0), (cx - 8.0 - tw, by + 22.0)];
                let best = cands.iter().filter(|c| c.0 >= L && c.0 + tw <= W - R && c.1 >= T + 14.0 && c.1 <= H - B - 4.0)
                    .min_by_key(|c| hits(c.0, c.1)).cloned().unwrap_or((cx - tw / 2.0, by - 8.0));
                lx = best.0; ly = best.1; anchor = "start";
            }
            while placed.iter().any(|&(px, py)| (lx - px).abs() < 70.0 && (ly - py).abs() < 16.0) { ly += 17.0; }
            placed.push((lx, ly));
            // 바닥이 든 달(달 첫 관측일 ≤ 바닥일인 마지막 점): 1987-12-04 바닥이 다음 달 점을 집어 1988로 적혔다
            // 해와 깊이를 함께(그림만 봐도 '얼마나'가 읽히게, 주석 연구: Borkin 외 2016)
            let _ = write!(s, "<text x=\"{lx:.1}\" y=\"{ly:.1}\" text-anchor=\"{anchor}\" fill=\"{INK}\" font-size=\"14\"{}>{label}</text>", if rd.is_empty() { "" } else { " stroke=\"#fff\" stroke-width=\"4\" paint-order=\"stroke\"" });
        }
    }
    // 지금 위치: 마지막 점에 점과 'Now'(독자가 '지금은 어디냐'를 바로 찾게)
    if let Some(&(d, v)) = dd.last() {
        if v < 0.0 {
            // 깊은 하락의 오른쪽 끝은 촘촘한 선 위라 흰 테두리를 둘러도 글자가 깨져 보였다(2026-11-24 콜드 리드 두 독자).
            // 점 바로 왼쪽, 0% 아래 빈 띠에 선이 올라오지 않으면 'Now'와 깊이를 두 줄로 그 띠에 두고 점까지 선을 긋는다
            let wide = 6.0 + 8.0 * pct(v).chars().count().max(3) as f64;  // 굵은 14px 글자 너비 어림
            let free = y(v) - T >= 50.0 && dd.iter().filter(|p| x(p.0 as f64) >= x(d as f64) - wide).all(|p| y(p.1) - T > 38.0);
            let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"5\" fill=\"{BLUE}\" stroke=\"#fff\" stroke-width=\"2\"/>", x(d as f64), y(v));
            if free {
                let xe = x(d as f64) - 6.0;
                let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{INK}\"/><text text-anchor=\"end\" fill=\"{INK}\" font-weight=\"600\" font-size=\"14\"><tspan x=\"{xe:.1}\" y=\"{:.1}\">Now</tspan><tspan x=\"{xe:.1}\" y=\"{:.1}\">{}</tspan></text>",
                    x(d as f64), x(d as f64), T + 4.0, y(v) - 6.0, T + 16.0, T + 32.0, pct(v));
            } else {
                let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-weight=\"600\" font-size=\"14\" stroke=\"#fff\" stroke-width=\"4\" paint-order=\"stroke\">Now {}</text>", x(d as f64) - 8.0,
                    // 0% 선 가까이면 점 아래에(위에 두면 기준선·선과 겹쳤다, 2026-11-17 콜드 리드), 흰 테두리로 선 위에서도 읽히게
                    if y(v) - T < 30.0 { y(v) + 22.0 } else { y(v) - 10.0 }, pct(v));
            }
        }
    }
    let (ya, yb) = (&pts[0].date[..4], &pts.last().unwrap().date[..4]);
    let _ = write!(s, "<text x=\"{L}\" y=\"{}\" fill=\"{INK}\">{ya}</text><text x=\"{}\" y=\"{}\" text-anchor=\"end\" fill=\"{INK}\">{yb}</text></svg>", H - 6.0, W - R, H - 6.0);
    s
}

/// 사건 뒤 경로 겹치기: 각 사건일을 0으로 맞춘 뒤 days일까지의 변화. 지난 사례는 회색, 마지막(지금) 사례만 파랑.
/// diff: 비율 대신 수준 차이(금리 %p). labels: 선마다 끝에 붙일 이름(시작 연도 등, 비우면 없음).
pub fn paths_with(pts: &[Point], starts: &[String], days: i64, title: &str, diff: bool, labels: &[String]) -> String {
    let lines: Vec<Vec<(f64, f64)>> = starts
        .iter()
        .filter_map(|d| {
            let s = day_number(d)?;
            let i = pts.iter().position(|p| p.day >= s)?;
            let w: Vec<&Point> = pts[i..].iter().take_while(|p| p.day - pts[i].day <= days).collect();
            // 선 하나에 구간 60개 안팎(파일을 작게). 구간마다 최고·최저를 둘 다 남겨 꼭대기·바닥이 깎이지 않게(2000년 3월 고점이 사라졌다)
            let step = (w.len() / 60).max(1);
            let v = |p: &Point| if diff { p.value - pts[i].value } else { p.value / pts[i].value - 1.0 };
            let mut out: Vec<(f64, f64)> = vec![(0.0, 0.0)]; // 출발점은 늘 0
            for chunk in w.chunks(step) {
                let hi = chunk.iter().max_by(|a, b| a.value.partial_cmp(&b.value).unwrap()).unwrap();
                let lo = chunk.iter().min_by(|a, b| a.value.partial_cmp(&b.value).unwrap()).unwrap();
                let mut two = [hi, lo];
                two.sort_by_key(|p| p.day);
                for p in two { if out.last().map_or(true, |l| l.0 != (p.day - pts[i].day) as f64) { out.push(((p.day - pts[i].day) as f64, v(p))); } }
            }
            if let Some(last) = w.last() { if out.last().map_or(true, |l| l.0 != (last.day - pts[i].day) as f64) { out.push(((last.day - pts[i].day) as f64, v(last))); } }
            Some(out)
        })
        .collect();
    let all: Vec<f64> = lines.iter().flatten().map(|p| p.1).collect();
    let (mut lo, mut hi) = (all.iter().cloned().fold(0.0, f64::min), all.iter().cloned().fold(0.0, f64::max));
    let unit = if diff { 2.0 } else { 10.0 }; // diff: 0.5%p 눈금
    lo = (lo * unit).floor() / unit;
    hi = (hi * unit).ceil() / unit;
    let right = if labels.is_empty() { R } else { R + 76.0 }; // 끝 이름표 + 값 두 줄 자리
    let lm = if hi >= 9.995 || lo <= -0.995 { L + 18.0 } else if hi >= 0.995 { L + 10.0 } else { L }; // 1000%·100% 눈금 글자가 잘리지 않게
    let x = |d: f64| lm + d / days as f64 * (W - lm - right);
    let y = |v: f64| T + (hi - v) / (hi - lo).max(0.01) * (H - T - B);
    let mut s = head(title);
    // 눈금 6개 이하(휴대폰에서 숫자가 겹치지 않게)
    let step = [0.05, 0.1, 0.2, 0.25, 0.5, 1.0, 2.0, 5.0].into_iter().map(|st| if diff { st * 10.0 } else { st }).find(|st| (hi - lo) / st <= 5.0).unwrap_or(1.0);
    let fmt = |v: f64| if diff { if v.abs() < 1e-9 { "0".to_string() } else { format!("{:+.1}", v) } } else { pct(v) };
    let mut v = (lo / step).ceil() * step; // 눈금은 0을 지나게
    while v <= hi + 1e-9 {
        let _ = write!(s, "<line x1=\"{lm}\" x2=\"{}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\"/><text x=\"{}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\">{}</text>", W - right, y(v), y(v), if v.abs() < 1e-9 { INK } else { "#e5e7eb" }, lm - 6.0, y(v) + 4.0, fmt(v));
        v += step;
    }
    // 끝 이름표(이름 + 값, 두 줄) 자리: 끝이 가까운 선끼리 세로로 34px 이상 벌린다(1980·2011이 한 자리에 겹쳤다, 2026-11-24 금 그림)
    let mut spots: Vec<(usize, f64, f64)> = lines.iter().enumerate().filter_map(|(k, ln)| ln.last().map(|e| (k, x(e.0), y(e.1)))).collect();
    spots.sort_by(|a, b| a.2.partial_cmp(&b.2).unwrap());
    for i in 1..spots.len() {
        for j in 0..i {
            if (spots[i].1 - spots[j].1).abs() < 60.0 && spots[i].2 - spots[j].2 < 34.0 { spots[i].2 = spots[j].2 + 34.0; }
        }
    }
    let spot = |k: usize| spots.iter().find(|s| s.0 == k).map(|s| s.2);
    for (k, ln) in lines.iter().enumerate() {
        let last = k + 1 == lines.len();
        let d: Vec<String> = ln.iter().map(|(a, b)| format!("{:.1},{:.1}", x(*a), y(*b))).collect();
        let _ = write!(s, "<polyline points=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{}\" stroke-opacity=\"{}\"/>", d.join(" "), if last { BLUE } else { GRAY }, if last { 2.5 } else { 1.0 }, if last { 1.0 } else { 0.6 });
        if let (Some(l), Some(end)) = (labels.get(k), ln.last()) {
            // 끝 이름표에 값까지(그림만 봐도 '얼마나'가 읽히게)
            let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"{}\" font-size=\"15\" font-weight=\"600\">{}</text><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"14\">{}</text>",
                           x(end.0) + 6.0, spot(k).unwrap_or(y(end.1)) - 2.0, if last { BLUE } else { INK }, l, x(end.0) + 6.0, spot(k).unwrap_or(y(end.1)) + 15.0, if end.1 > 0.0 { format!("+{}", fmt(end.1)) } else { fmt(end.1) });
        }
    }
    // 선이 하나면 꼭대기와 바닥에 값을 단다(그림만 봐도 '얼마나 올랐다 얼마나 빠졌나'가 읽히게)
    if lines.len() == 1 {
        let ln = &lines[0];
        // 바닥 = 전체 최저, 꼭대기 = 그 바닥 앞의 최고(오른 뒤 빠진 모양을 짚는다)
        let low = ln.iter().cloned().fold((0.0, f64::MAX), |a, p| if p.1 < a.1 { p } else { a });
        let top = ln.iter().filter(|p| p.0 < low.0).cloned().fold((0.0, f64::MIN), |a, p| if p.1 > a.1 { p } else { a });
        if top.1 > f64::MIN {
            let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"4\" fill=\"{BLUE}\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"14\" font-weight=\"600\">Peak +{}</text>",
                           x(top.0), y(top.1), x(top.0) + 8.0, y(top.1) + 5.0, fmt(top.1));
        }
        if low.1 < f64::MAX {
            let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"4\" fill=\"{BLUE}\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"14\" font-weight=\"600\">Low {}</text>",
                           x(low.0), y(low.1), x(low.0), y(low.1) + 20.0, fmt(low.1));
        }
    }
    let _ = write!(s, "<text x=\"{lm}\" y=\"{}\" fill=\"{INK}\">0</text><text x=\"{}\" y=\"{}\" text-anchor=\"end\" fill=\"{INK}\">{}</text></svg>", H - 6.0, W - right, H - 6.0, if days % 365 == 0 || days > 730 { let y = (days as f64 / 365.25).round() as i64; format!("{} year{}", y, if y > 1 { "s" } else { "" }) } else { format!("{days} days") });
    s
}

#[cfg(test)]
mod val_label_test {
    #[test]
    fn dollars_and_suffix() {
        assert_eq!(super::val_label(3901.4, "$", 1), "$3,901");
        assert_eq!(super::val_label(5318.4, "$", 2), "$5,318");
        assert_eq!(super::val_label(7.28, "%", 2), "7.28%");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::series::parse;

    #[test]
    fn frames_are_valid_small_svg() {
        let p = parse("d,v\n2000-01-01,100\n2000-06-01,70\n2001-01-01,110\n");
        let u = underwater(&p, &[0.1, 0.2], &parse("d,v\n2000-03-01,1\n"), &[], "t");
        let r = underwater_real(&p, &p, &[0.1, 0.2], &[], &[], "t");
        assert!(r.contains("After inflation") && !u.contains("After inflation"));
        assert!(u.starts_with("<svg") && u.ends_with("</svg>") && u.contains("-20%") && u.contains("<rect"));
        let q = paths_with(&p, &["2000-01-01".into()], 400, "t", false, &[]);
        assert!(q.contains("polyline") && q.len() < 20_000);
        let st = stack(&[("Now".into(), 4.84, 2.34)], Some(1.67), ["Treasury", "Gap"], "t");
        assert!(st.contains("7.18%") && st.contains("6.51% with the usual gap") && st.contains("+2.34"));
        let g = grid(&[6.0, 7.0], &[-0.1, 0.0], &[vec![0.25, 0.28], vec![0.29, 0.33]], 0.30, Some((1, 1)), "t");
        let sv = savings(&[(0.0, 0.0), (1.0, 208.0)], &[("Usual gap".into(), 0.67, 140.0)], 7.18, "t");
        assert!(sv.contains("$140 a month") && sv.contains("Usual gap") && sv.contains("7.18%"));
        assert!(g.contains("Today") && g.contains("-10%") && g.contains("33%") && g.contains("stroke-width=\"2.5\""));
    }
}

/// 역사 속 위치 띠: 전체 기간 값의 10~90% 범위(띠)와 중앙값(점선), 시계열 선, 지금 점 강조.
pub fn band(pts: &[Point], title: &str, as_pct: bool, suffix: &str) -> String {
    let mut vals: Vec<f64> = pts.iter().map(|p| p.value).collect();
    vals.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let q = |f: f64| vals[((vals.len() - 1) as f64 * f) as usize];
    // 극단값 몇 개(2020년 청구 건수 600만)가 나머지를 납작하게 만들지 않게 0.5~99.5% 범위로 자르고, 넘는 값은 가장자리에 붙인다
    let (lo, hi) = (q(0.005).min(pts.last().unwrap().value), q(0.995).max(pts.last().unwrap().value));
    let pad = (hi - lo) * 0.05;
    let (lo, hi) = (lo - pad, hi + pad);
    let (x0, x1) = (pts[0].day as f64, pts.last().unwrap().day as f64);
    let x = |d: f64| L + (d - x0) / (x1 - x0).max(1.0) * (W - L - R);
    let y = |v: f64| T + (hi - v.clamp(lo, hi)) / (hi - lo).max(1e-9) * (H - T - B);
    let lab = |v: f64| if as_pct { pct(v) } else if v.abs() >= 1000.0 { format!("{:.0}k", v / 1000.0) } else { format!("{:.1}{suffix}", v) };
    let mut s = head(title);
    let _ = write!(s, "<rect x=\"{L}\" y=\"{:.1}\" width=\"{}\" height=\"{:.1}\" fill=\"{SHADE}\"/>", y(q(0.9)), W - L - R, y(q(0.1)) - y(q(0.9)));
    let _ = write!(s, "<line x1=\"{L}\" x2=\"{}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{INK}\" stroke-dasharray=\"4 3\"/>", W - R, y(q(0.5)), y(q(0.5)));
    let mut last_y = f64::MIN;
    for v in [q(0.9), q(0.5), q(0.1)] {
        if y(v) - last_y < 14.0 {
            continue; // 눈금 글자가 겹치면 뺀다
        }
        last_y = y(v);
        let _ = write!(s, "<text x=\"{}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\">{}</text>", L - 6.0, y(v) + 4.0, lab(v));
    }
    let step = (pts.len() / 400).max(1);
    let d: Vec<String> = pts.iter().step_by(step).chain(pts.last()).map(|p| format!("{:.1},{:.1}", x(p.day as f64), y(p.value))).collect();
    let _ = write!(s, "<polyline points=\"{}\" fill=\"none\" stroke=\"{GRAY}\" stroke-width=\"1.2\"/>", d.join(" "));
    let l = pts.last().unwrap();
    let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"5\" fill=\"{BLUE}\"/>", x(l.day as f64), y(l.value));
    let _ = write!(s, "<text x=\"{L}\" y=\"{}\" fill=\"{INK}\">{}</text><text x=\"{}\" y=\"{}\" text-anchor=\"end\" fill=\"{INK}\">{}</text></svg>", H - 6.0, &pts[0].date[..4], W - R, H - 6.0, &l.date[..4]);
    s
}

/// 추적기 그림(데이터 페이지, 2026-11-13): 긴 역사 위의 지금. 선(월말 값), 모든 관측의 가운데 80% 띠와 중앙값 점선, 이름 붙은 고점 몇 개,
/// 지금 점과 값. 띠(--mid, 기본 가운데 80%)·중앙값은 그리는 월말 값이 아니라 모든 관측(rank와 같은 기준)으로 잰다. 범례는 그림 안 한 줄(note).
/// 값 표기: suffix가 "$"면 달러 앞 기호·천 단위 쉼표·정수(금값 그림), 아니면 소수 d자리 + suffix
pub fn val_label(v: f64, suffix: &str, d: usize) -> String {
    if suffix != "$" { return format!("{:.*}{suffix}", d, v); }
    // 100달러 아래(휘발유 갤런당)는 센트까지: $3.64. 그 위(금값)는 정수와 쉼표: $3,901
    if v.abs() < 100.0 { return format!("{}${:.*}", if v < 0.0 { "-" } else { "" }, d.max(2), v.abs()); }
    let n = format!("{:.0}", v.abs());
    let mut out = String::new();
    for (i, c) in n.chars().enumerate() { if i > 0 && (n.len() - i) % 3 == 0 { out.push(','); } out.push(c); }
    format!("{}${out}", if v < 0.0 { "-" } else { "" })
}

pub fn tracker(all: &[Point], drawn: &[Point], title: &str, suffix: &str, peaks: usize, years: &[String], note: &str, mid: f64, now_label: &str, decimals: usize) -> String {
    tracker_since(all, drawn, title, suffix, peaks, years, note, mid, now_label, decimals, None)
}

/// tracker + since: 그 날짜 이후 자료만의 중앙값을 그날부터 오른쪽 끝까지 짧은 점선으로(두 잣대가 왜 갈리는지 그림 안에서, 2026-12-13 설계 리뷰)
pub fn tracker_since(all: &[Point], drawn: &[Point], title: &str, suffix: &str, peaks: usize, years: &[String], note: &str, mid: f64, now_label: &str, decimals: usize, since: Option<&str>) -> String {
    let (qa, qb) = ((1.0 - mid) / 2.0, 1.0 - (1.0 - mid) / 2.0); // 음영: 가운데 mid 몫(0.5면 사분위 범위)
    const HALO: &str = "stroke=\"#fff\" stroke-width=\"4\" paint-order=\"stroke\"";
    let mut vals: Vec<f64> = all.iter().map(|p| p.value).collect();
    vals.sort_by(|a, b| a.partial_cmp(b).unwrap());
    // 분위수는 두 이웃 값 사이를 잇는다(짝수 개 자료의 중앙값이 아래쪽 값으로 기울지 않게, 본문 중앙값 팩트와 같은 값)
    let q = |f: f64| { let x = (vals.len() - 1) as f64 * f; let (i, w) = (x.floor() as usize, x - x.floor()); vals[i] + (vals[(i + 1).min(vals.len() - 1)] - vals[i]) * w };
    let now = all.last().unwrap();
    let lab = |v: f64| val_label(v, suffix, decimals);
    let left = ([q(qb), q(0.5), q(qa)].iter().map(|v| lab(*v).chars().count()).max().unwrap_or(4) as f64 * 8.4 + 12.0).max(L);
    let top = if note.is_empty() { T } else { T + 22.0 };
    let (lo, hi) = (vals[0].min(now.value), vals[vals.len() - 1].max(now.value));
    let pad = (hi - lo) * 0.06;
    let (lo, hi) = (lo - pad, hi + pad * 2.0); // 위 여백: 고점 이름표 자리
    let (x0, x1) = (drawn[0].day as f64, now.day as f64);
    let x = |d: f64| left + (d - x0) / (x1 - x0).max(1.0) * (W - left - R);
    let y = |v: f64| top + (hi - v) / (hi - lo).max(1e-9) * (H - top - B);
    let mut s = head(title);
    if !note.is_empty() {
        let _ = write!(s, "<text x=\"2\" y=\"{:.1}\" font-size=\"13\" fill=\"{INK}\">{}</text>", T + 2.0, note.replace('&', "&amp;")); // 그림 위 제목과 같은 왼쪽 선
    }
    let _ = write!(s, "<rect x=\"{left}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"{SHADE}\"/>", y(q(qb)), W - left - R, y(q(qa)) - y(q(qb)));
    let _ = write!(s, "<line x1=\"{left}\" x2=\"{}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{INK}\" stroke-dasharray=\"4 3\"/>", W - R, y(q(0.5)), y(q(0.5)));
    // 그림 안 이름표: 점선과 음영이 무엇인지(2026-12-08 콜드 리드: "5.37%가 뭔지 몰랐다")
    // 띠 이름의 단위는 자료 간격으로(월간 물가에 'days'가 붙었다, 2026-12-11)
    let gap = match (all.first().and_then(|p| day_number(&p.date)), all.last().and_then(|p| day_number(&p.date))) { (Some(a), Some(b)) if all.len() > 1 => (b - a) as f64 / (all.len() - 1) as f64, _ => 1.0 };
    let unit = if gap > 60.0 { "quarters" } else if gap > 20.0 { "months" } else if gap > 5.0 { "weeks" } else { "days" };
    // 띠 이름표 자리: 선이 가장 덜 지나가는 가로 위치(2026-12-12 콜드 리드: 물가 뺀 금리 그림에서 선 위에 앉아 글자가 뭉개졌다)
    let crossing = |bx: f64| drawn.iter().filter(|p| {
        let (px, py) = (x(p.day as f64), y(p.value));
        px > bx - 4.0 && px < bx + 140.0 && ((py > y(q(0.5)) - 19.0 && py < y(q(0.5)) + 1.0) || (py > y(q(qb)) + 1.0 && py < y(q(qb)) + 20.0))
    }).count();
    let bx = [0.66, 0.36, 0.06, 0.5, 0.2].iter().map(|f| left + f * (W - left - R)).min_by_key(|bx| crossing(*bx)).unwrap_or(left + 0.66 * (W - left - R));
    // 어디에 두어도 선이 지나가면(월별 물가 뺀 금리처럼 띠 안을 선이 꽉 채울 때) 그림 안 이름표 대신 왼쪽 위에 범례 한 줄(2026-12-12 콜드 리드 두 번: 글자가 뭉개졌다)
    let legend = crossing(bx) > 12;
    let bx = if legend { -1000.0 } else { bx };
    if legend {
        let (lx, ly) = (W - R - 150.0, top + 12.0);  // 오른쪽 위 두 줄: 고점 이름표(가운데 위)와 겹치지 않게
        let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{INK}\" stroke-dasharray=\"4 3\"/><text x=\"{:.1}\" y=\"{:.1}\" font-size=\"12\" fill=\"{INK}\">Median</text><rect x=\"{:.1}\" y=\"{:.1}\" width=\"18\" height=\"10\" fill=\"{SHADE}\"/><text x=\"{:.1}\" y=\"{:.1}\" font-size=\"12\" fill=\"{INK}\">Middle {:.0}% of {unit}</text>",
            lx, lx + 18.0, ly - 4.0, ly - 4.0, lx + 24.0, ly, lx, ly + 9.0, lx + 24.0, ly + 18.0, mid * 100.0);
    } else {
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"12\" fill=\"{INK}\" {HALO}>Median</text><text x=\"{:.1}\" y=\"{:.1}\" font-size=\"12\" fill=\"{INK}\" {HALO}>Middle {:.0}% of {unit}</text>", bx, y(q(0.5)) - 5.0, bx, y(q(qb)) + 15.0, mid * 100.0);
    }
    let mut since_box: Option<(f64, f64, f64, f64)> = None;
    if let Some(sd) = since {
        let mut sv: Vec<f64> = all.iter().filter(|p| p.date.as_str() >= sd).map(|p| p.value).collect();
        sv.sort_by(|a, b| a.partial_cmp(b).unwrap());
        if let (Some(day), false) = (day_number(sd), sv.is_empty()) {
            let xm = (sv.len() - 1) as f64 * 0.5;
            let m = sv[xm.floor() as usize] + (sv[(xm.floor() as usize + 1).min(sv.len() - 1)] - sv[xm.floor() as usize]) * (xm - xm.floor());
            let xs = x(day as f64).max(left);
            let _ = write!(s, "<line x1=\"{xs:.1}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{BLUE}\" stroke-width=\"1.5\" stroke-dasharray=\"5 3\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" font-size=\"12\" fill=\"{BLUE}\" {HALO}>Median since {} {}</text>", W - R, y(m), y(m), xs - 4.0, y(m) + 4.0, &sd[..4], lab(m));
            // 이름표는 선 시작점 왼쪽(그 뒤 해들은 선이 이 높이를 오가 글자가 뭉개졌다)
            since_box = Some((xs, W - R, y(m) - 8.0, y(m) + 8.0)); // '지금' 이름표가 이 선을 피하게
        }
    }
    let mut last_y = f64::MIN;
    for v in [q(qb), q(0.5), q(qa)] {
        if y(v) - last_y < 14.0 { continue; }
        last_y = y(v);
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" font-size=\"14\" fill=\"{INK}\">{}</text>", left - 6.0, y(v) + 4.0, lab(v));
    }
    let step = (drawn.len() / 500).max(1);
    let d: Vec<String> = drawn.iter().step_by(step).chain(std::iter::once(now)).map(|p| format!("{:.1},{:.1}", x(p.day as f64), y(p.value))).collect();
    let _ = write!(s, "<polyline points=\"{}\" fill=\"none\" stroke=\"{GRAY}\" stroke-width=\"1.3\"/>", d.join(" "));
    // 고점: 큰 값부터, 서로 6년 넘게 떨어진 것만(같은 사건의 이웃 달을 겹쳐 세지 않게), 지금과 2년 안은 뺀다(지금 점이 말한다)
    let mut order: Vec<&Point> = drawn.iter().collect();
    order.sort_by(|a, b| b.value.partial_cmp(&a.value).unwrap());
    let mut picked: Vec<&Point> = Vec::new();
    for p in order {
        if picked.len() >= peaks { break; }
        if (now.day - p.day) < 730 || picked.iter().any(|k| (k.day - p.day).abs() < 6 * 365) { continue; }
        picked.push(p);
    }
    if !years.is_empty() {  // 이름 붙일 해를 고르면(글이 말하는 사건) 그해 최고값에 단다: 자동 고점이 이웃 해를 고르는 일을 막는다
        // "low:2021"은 그해 최저값에, 이름표는 점 아래에
        picked = years.iter().filter_map(|yr| {
            let (low, yr) = match yr.strip_prefix("low:") { Some(y) => (true, y), None => (false, yr.as_str()) };
            // 이름표 값은 줄여 그린 점(달마다)이 아니라 원 자료에서 고른다: 주간 자료의 2022 최고가 달 표본보다 높았다(2026-11-26 휘발유)
            let it = all.iter().filter(|p| p.date.starts_with(yr));
            if low { it.min_by(|a, b| a.value.partial_cmp(&b.value).unwrap()) } else { it.max_by(|a, b| a.value.partial_cmp(&b.value).unwrap()) }
        }).collect();
    }
    let lows: Vec<bool> = years.iter().map(|y| y.starts_with("low:")).collect();
    let mut boxes: Vec<(f64, f64, f64, f64)> = Vec::new(); // 이름표 자리: '지금' 이름표가 겹치면 점 아래로 내린다
    // 띠 이름표(Median, Middle …)도 자리로 센다: 지금 값이 중앙값 근처면 'Now'가 그 위에 앉았다(2026-12-12 연준 4.14%)
    boxes.push((bx, bx + 6.5 * 7.0, y(q(0.5)) - 17.0, y(q(0.5)) - 2.0));
    if let Some(b) = since_box { boxes.push(b); }
    boxes.push((bx, bx + 20.0 * 7.0, y(q(qb)) + 3.0, y(q(qb)) + 18.0));
    for (i, p) in picked.iter().enumerate() {
        let px = x(p.day as f64).clamp(left + 18.0, W - R - 18.0);
        let py = if lows.get(i).copied().unwrap_or(false) { y(p.value) + 18.0 } else { y(p.value) - 7.0 };
        let half = (5 + lab(p.value).chars().count()) as f64 * 3.6;
        boxes.push((px - half, px + half, py - 13.0, py + 2.0));
        let _ = write!(s, "<text x=\"{px:.1}\" y=\"{py:.1}\" text-anchor=\"middle\" font-size=\"13\" fill=\"{INK}\" {HALO}>{} {}</text>", &p.date[..4], lab(p.value));
    }
    let (nx, ny) = (x(now.day as f64), y(now.value));
    let nw = (now_label.chars().count() + 1 + lab(now.value).chars().count()) as f64 * 9.0;
    let hit = |ty: f64| boxes.iter().any(|&(a, b, c, d)| a < nx - 9.0 && b > nx - 9.0 - nw && c < ty + 2.0 && d > ty - 14.0);
    // 위·아래 중 이름표와 겹치지 않고 선을 덜 가리는 쪽(이름표 칸 안에 들어오는 선의 점 수)
    // 선분 사이도 잰다(점만 세면 점 사이를 지나는 선 위에 이름표가 앉았다, 2026-12-05)
    let cover = |ty: f64| drawn.windows(2).flat_map(|w| (0..4).map(move |k| { let t = k as f64 / 4.0; (w[0].day as f64 * (1.0 - t) + w[1].day as f64 * t, w[0].value * (1.0 - t) + w[1].value * t) }))
        .filter(|&(d, v)| { let (px, py) = (x(d), y(v)); px > nx - 13.0 - nw && px < nx + 4.0 && py > ty - 20.0 && py < ty + 8.0 }).count() + if hit(ty) { 1000 } else { 0 };
    let span: Vec<f64> = drawn.iter().filter(|p| x(p.day as f64) > nx - 9.0 - nw).map(|p| y(p.value)).collect();
    let (top_y, bot_y) = (span.iter().cloned().fold(ny, f64::min), span.iter().cloned().fold(ny, f64::max));
    let ty = [ny - 9.0, ny + 22.0, bot_y + 18.0, top_y - 6.0, top_y - 24.0].into_iter().filter(|t| *t > T + 14.0 && *t < H - B - 2.0)
        .min_by_key(|t| cover(*t)).unwrap_or(ny - 9.0);
    // 이름표가 점에서 멀리 떨어지면(빈자리가 아래·위에만 있을 때) 점까지 가는 가는 선(독자: 'Now 3.9%'가 선 아래 엉뚱한 자리, 2026-11-26)
    if (ty - ny).abs() > 30.0 {
        let ly = if ty > ny { ty - 15.0 } else { ty + 4.0 };
        let _ = write!(s, "<line x1=\"{:.1}\" y1=\"{ly:.1}\" x2=\"{nx:.1}\" y2=\"{ny:.1}\" stroke=\"#0f172a\" stroke-width=\"1\"/>", nx - 12.0);
    }
    let _ = write!(s, "<circle cx=\"{nx:.1}\" cy=\"{ny:.1}\" r=\"5\" fill=\"{BLUE}\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" font-size=\"14\" font-weight=\"600\" fill=\"#0f172a\" {HALO}>{now_label} {}</text>", nx - 9.0, ty, lab(now.value));
    // 가로축: 10년마다 눈금 글자, 양 끝 연도와 겹치면 뺀다
    let (y0, y1): (i32, i32) = (drawn[0].date[..4].parse().unwrap_or(0), now.date[..4].parse().unwrap_or(0));
    let _ = write!(s, "<text x=\"{left}\" y=\"{}\" font-size=\"14\" fill=\"{INK}\">{y0}</text><text x=\"{}\" y=\"{}\" text-anchor=\"end\" font-size=\"14\" fill=\"{INK}\">{y1}</text>", H - 6.0, W - R, H - 6.0);
    let mut yr = (y0 / 10 + 1) * 10;
    while yr < y1 {
        let dx = x(crate::series::day_number(&format!("{yr}-01-01")).unwrap_or(0) as f64);
        if dx - left > 64.0 && W - R - dx > 64.0 {  // 왼쪽 끝 연도는 왼쪽 정렬이라 글자 폭(약 36) + 가운데 정렬 반 폭(약 18) + 여백(2026-12-08 "1962 1970" 겹침)
            let _ = write!(s, "<text x=\"{dx:.1}\" y=\"{}\" text-anchor=\"middle\" font-size=\"14\" fill=\"{INK}\">{yr}</text>", H - 6.0);
        }
        yr += 10;
    }
    s.push_str("</svg>");
    s
}

/// 최근 그림(데이터 페이지 맨 위, 2026-11-13): 최근 N개 관측의 선, 그 기간의 최저·최고와 지금에 점과 값, 첫·가운데·끝 달 눈금.
/// '좋아지나 나빠지나'를 매주 보는 독자용(콜드 리드: 추적기라면 최근 흐름이 먼저 보여야 한다).
/// line: 기준선(값, 이름) 하나를 점선으로(예: 3% 대출 금리). 기간이 1년을 넘으면 최저·최고 이름표에 해를 붙인다(10년 그림에서 "Jan"만으로는 몇 년인지 몰랐다).
pub fn recent(pts: &[Point], title: &str, suffix: &str, decimals: usize, now_label: &str, line: Option<(f64, &str)>) -> String {
    const HALO: &str = "stroke=\"#fff\" stroke-width=\"4\" paint-order=\"stroke\"";
    const MON: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let lab = |v: f64| val_label(v, suffix, decimals);
    let mo = |d: &str| format!("{} {}", MON[d[5..7].parse::<usize>().unwrap_or(1) - 1], &d[..4]);
    let lo = pts.iter().min_by(|a, b| a.value.partial_cmp(&b.value).unwrap()).unwrap();
    let hi = pts.iter().max_by(|a, b| a.value.partial_cmp(&b.value).unwrap()).unwrap();
    let now = pts.last().unwrap();
    let (vmin, vmax) = (lo.value, hi.value);
    let pad = (vmax - vmin).max(0.1) * 0.25;
    let (top, right) = (T + 4.0, 16.0);
    // 눈금 값: 선이 글자를 덮어 '4.00%'가 안 읽혔다(2026-12-14 콜드 리드). 값은 그림 왼쪽 여백에 두고 선은 그 오른쪽부터 그린다
    let grid: Vec<f64> = {
        let span = vmax - vmin + 2.0 * pad;
        let raw = span / 4.0;
        let mag = 10f64.powf(raw.log10().floor());
        let step = [1.0, 2.0, 2.5, 5.0, 10.0].iter().map(|m| m * mag).find(|st| *st >= raw).unwrap_or(10.0 * mag);
        let mut v = ((vmin - pad) / step).ceil() * step;
        let mut g = vec![];
        while v <= vmax + pad + 1e-9 { g.push(v); v += step; }
        g
    };
    let left = 16.0 + grid.iter().map(|&v| val_label(v + 0.0, suffix, decimals.min(2)).chars().count()).max().unwrap_or(0) as f64 * 6.5 + 6.0;
    let (x0, x1) = (pts[0].day as f64, now.day as f64);
    let x = |d: f64| left + (d - x0) / (x1 - x0).max(1.0) * (W - left - right - 70.0);
    let y = |v: f64| top + (vmax + pad - v) / (vmax - vmin + 2.0 * pad) * (H - top - B - 10.0);
    let mut s = head(title);
    if let Some((v, name)) = line {
        let ly = y(v);
        // 이름 자리: 오른쪽 위 → 오른쪽 아래 → 왼쪽 위 → 왼쪽 아래 중 선(자료)과 겹치지 않는 첫 자리(근원 물가 선이 이름을 지나갔다, 2026-11-26)
        let w = name.chars().count() as f64 * 7.0;
        let xr = W - right - 70.0;
        // 점 사이 선분도 잰다(점만 보면 선분이 이름을 지나갔다)
        let hits = |xa: f64, xb: f64, yb: f64| pts.windows(2).map(|w2| (0..=12).filter(|&k| {
            let f = k as f64 / 12.0;
            let (px, py) = (x(w2[0].day as f64 + (w2[1].day - w2[0].day) as f64 * f), y(w2[0].value + (w2[1].value - w2[0].value) * f));
            px >= xa - 6.0 && px <= xb + 6.0 && py >= yb - 16.0 && py <= yb + 5.0
        }).count()).sum::<usize>();
        // 네 자리가 모두 막히면 선을 따라 30씩 옮겨 가며 위·아래 빈자리를 찾는다
        let mut spots = vec![(xr, ly - 6.0, "end"), (xr, ly + 16.0, "end"), (left, ly - 6.0, "start"), (left, ly + 16.0, "start")];
        let mut sx = left + 30.0;
        while sx + w < xr { spots.push((sx, ly - 6.0, "start")); spots.push((sx, ly + 16.0, "start")); sx += 30.0; }
        // 빈자리가 없으면 겹침이 가장 적은 자리(앞쪽 후보 우선)
        let (lx, lyy, anchor) = spots.iter().cloned().min_by_key(|&(sx, sy, a)| { let (xa, xb) = if a == "end" { (sx - w, sx) } else { (sx, sx + w) }; hits(xa, xb, sy) }).unwrap_or(spots[0]);
        let _ = write!(s, "<line x1=\"{left}\" x2=\"{:.1}\" y1=\"{ly:.1}\" y2=\"{ly:.1}\" stroke=\"#eb6834\" stroke-width=\"1.5\" stroke-dasharray=\"4 3\"/><text x=\"{lx:.1}\" y=\"{lyy:.1}\" text-anchor=\"{anchor}\" font-size=\"13\" fill=\"#eb6834\" {HALO}>{}</text>", xr, name.replace('&', "&amp;"));
    }
    // 흐린 가로 눈금과 값(독자가 세로축이 없다고 짚었다, 2026-11-26 물가 추적기): 왼쪽 안쪽에 작게
    for &v in &grid {
        let gy = y(v);
        let _ = write!(s, "<line x1=\"{left}\" x2=\"{:.1}\" y1=\"{gy:.1}\" y2=\"{gy:.1}\" stroke=\"#eef2f7\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" font-size=\"11\" fill=\"#94a3b8\">{}</text>", W - right - 70.0, left - 6.0, gy + 4.0, val_label(v + 0.0, suffix, decimals.min(2)));
    }
    let long = true; // 이름표에 늘 연도(독자: 'Low 2.3% (Apr)'가 어느 해인지 모름, 2026-11-26)
    let d: Vec<String> = pts.iter().map(|p| format!("{:.1},{:.1}", x(p.day as f64), y(p.value))).collect();
    let _ = write!(s, "<polyline points=\"{}\" fill=\"none\" stroke=\"{GRAY}\" stroke-width=\"2\"/>", d.join(" "));
    for (p, name, below) in [(lo, "Low", true), (hi, "High", false)] {
        if std::ptr::eq(p, now) { continue; }
        let (px, py) = (x(p.day as f64), y(p.value));
        let ty = if below { py + 22.0 } else { py - 10.0 };
        // 왼쪽·오른쪽 끝 가까운 점은 이름표가 잘렸다(2026-11-18 곡선 그림 'Low … (Dec 2024)'): 끝에서는 안쪽으로 붙인다
        let (anchor, tx) = if px < 100.0 { ("start", (px - 6.0).max(4.0)) } else if px > W - 170.0 { ("end", px + 6.0) } else { ("middle", px) };
        let _ = write!(s, "<circle cx=\"{px:.1}\" cy=\"{py:.1}\" r=\"4\" fill=\"{INK}\"/><text x=\"{tx:.1}\" y=\"{ty:.1}\" text-anchor=\"{anchor}\" font-size=\"14\" fill=\"{INK}\" {HALO}>{name} {} ({})</text>", lab(p.value), if long { mo(&p.date) } else { mo(&p.date)[..3].to_string() });
    }
    let (nx, ny) = (x(now.day as f64), y(now.value));
    let _ = write!(s, "<circle cx=\"{nx:.1}\" cy=\"{ny:.1}\" r=\"6\" fill=\"{BLUE}\"/><text x=\"{:.1}\" y=\"{:.1}\" font-size=\"15\" font-weight=\"600\" fill=\"#0f172a\">{}</text><text x=\"{:.1}\" y=\"{:.1}\" font-size=\"15\" font-weight=\"600\" fill=\"#0f172a\">{}</text>", nx + 10.0, ny - 2.0, now_label.replace('&', "&amp;"), nx + 10.0, ny + 16.0, lab(now.value));
    let mid = &pts[pts.len() / 2];
    for (p, anchor) in [(&pts[0], "start"), (mid, "middle"), (now, "end")] {
        let px = if anchor == "end" { W - right } else { x(p.day as f64) };
        let _ = write!(s, "<text x=\"{px:.1}\" y=\"{}\" text-anchor=\"{anchor}\" font-size=\"14\" fill=\"{INK}\">{}</text>", H - 6.0, mo(&p.date));
    }
    s.push_str("</svg>");
    s
}

/// 사례 점 그림: 사례마다 점 하나(가로 = 시작 연도, 세로 = 깊이). 기준선 하나, 지금 사례만 파랑(Cleveland & McGill: 같은 축 위 위치).
/// marks: 이름을 붙일 점(날, 깊이, 해). 기준선·지금 점·가장 깊은 점에 이름표: 그림만 봐도 읽히게(2026-11-17 콜드 리드 두 명이 '이름 없는 점'을 짚음)
pub fn dots(items: &[(i64, f64, bool)], line: f64, first_year: &str, last_year: &str, title: &str, marks: &[(i64, f64, String)]) -> String {
    let lo = items.iter().map(|i| i.1).fold(0.0, f64::min);
    let lo = (lo * 10.0).floor() / 10.0;
    let (x0, x1) = (items.iter().map(|i| i.0).min().unwrap_or(0) as f64, items.iter().map(|i| i.0).max().unwrap_or(1) as f64);
    let x = |d: f64| L + 6.0 + (d - x0) / (x1 - x0).max(1.0) * (W - L - R - 12.0);
    let y = |v: f64| T + (0.0 - v) / (0.0 - lo).max(1e-9) * (H - T - B);
    let mut s = head(title);
    let mut v = 0.0;
    while v >= lo - 1e-9 {
        let _ = write!(s, "<line x1=\"{L}\" x2=\"{}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"#e5e7eb\"/><text x=\"{}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\">{}</text>", W - R, y(v), y(v), L - 6.0, y(v) + 4.0, pct(v));
        v -= 0.2;
    }
    let _ = write!(s, "<line x1=\"{L}\" x2=\"{}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{INK}\" stroke-dasharray=\"4 3\"/>", W - R, y(-line), y(-line));
    let halo = "stroke=\"#fff\" stroke-width=\"4\" paint-order=\"stroke\"";
    let _ = write!(s, "<text x=\"{}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\" {halo}>Bear market: {}% down</text>", L + 4.0, y(-line) + 16.0, (line * 100.0).round());
    for &(d, v, now) in items {
        let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{}\" fill=\"{}\" fill-opacity=\"{}\"/>", x(d as f64), y(v), if now { 6 } else { 4 }, if now { BLUE } else { GRAY }, if now { 1.0 } else { 0.8 });
        if now {
            let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{BLUE}\" font-weight=\"600\" font-size=\"14\" {halo}>This drop so far {}</text>", x(d as f64) - 10.0, y(v) - 8.0, pct(v));
        }
    }
    for (d, v, yr) in marks {
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\" {halo}>{yr} {}</text>", (x(*d as f64) + 8.0).min(W - R - 70.0), y(*v) + 4.0, pct(*v));
    }
    let _ = write!(s, "<text x=\"{L}\" y=\"{}\" fill=\"{INK}\">{first_year}</text><text x=\"{}\" y=\"{}\" text-anchor=\"end\" fill=\"{INK}\">{last_year}</text></svg>", H - 6.0, W - R, H - 6.0);
    s
}

/// 사분면 점 그림(quad): 달마다 (x의 n개월 변화, y의 n개월 변화율) 한 점, 0 선 두 개, x의 ±at 점선,
/// 네 칸마다 점 수, 마지막 점(지금)은 파란 점과 이름표. xlab/ylab은 축 이름(축 끝에 짧게).
pub fn quad(pts: &[(String, f64, f64)], at: f64, xlab: &str, ylab: &str, xunit: &str, title: &str) -> String {
    let (xs, ys): (Vec<f64>, Vec<f64>) = pts.iter().map(|p| (p.1, p.2)).unzip();
    let ext = |v: &[f64]| v.iter().fold(0.0f64, |a, b| a.max(b.abs()));
    let (xm, ym) = ((ext(&xs) * 10.0).ceil() / 10.0, (ext(&ys) * 10.0).ceil() / 10.0);
    let (left, top, bot) = (L + 8.0, T + 18.0, B + 10.0);
    let x = |v: f64| left + (v + xm) / (2.0 * xm) * (W - left - R);
    let y = |v: f64| top + (ym - v) / (2.0 * ym) * (H - top - bot);
    let halo = "stroke=\"#fff\" stroke-width=\"4\" paint-order=\"stroke\"";
    let mut s = head(title);
    for v in [-ym, -ym / 2.0, 0.0, ym / 2.0, ym] {
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\">{}</text>", left - 6.0, y(v) + 4.0, if v > 0.0 { format!("+{}", pct(v)) } else { pct(v) });
    }
    let _ = write!(s, "<line x1=\"{left}\" x2=\"{}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{INK}\"/><line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{top}\" y2=\"{:.1}\" stroke=\"{INK}\"/>", W - R, y(0.0), y(0.0), x(0.0), x(0.0), H - bot);
    for a in [-at, at] {
        let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{top}\" y2=\"{:.1}\" stroke=\"{INK}\" stroke-dasharray=\"4 3\"/>", x(a), x(a), H - bot);
    }
    let n = pts.len().saturating_sub(1);
    for p in &pts[..n] {
        let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"2.6\" fill=\"{GRAY}\" fill-opacity=\"0.7\"/>", x(p.1), y(p.2));
    }
    // 점선 바깥 두 칸의 점 수와 오른 몫(왼쪽: x가 at 넘게 내린 달, 오른쪽: at 넘게 오른 달)
    let side = |f: &dyn Fn(f64) -> bool| { let v: Vec<f64> = pts[..n].iter().filter(|p| f(p.1)).map(|p| p.2).collect(); (v.len(), v.iter().filter(|&&g| g > 0.0).count()) };
    let (ln, lu) = side(&|v| v <= -at);
    let (rn, ru) = side(&|v| v >= at);
    let _ = write!(s, "<text x=\"{:.1}\" y=\"{}\" fill=\"{INK}\" font-size=\"13\" {halo}>{lu} of {ln} up</text>", left + 4.0, top - 4.0);
    let _ = write!(s, "<text x=\"{:.1}\" y=\"{}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\" {halo}>{ru} of {rn} up</text>", W - R - 2.0, top - 4.0);
    if let Some(p) = pts.last() {
        let (cx, cy) = (x(p.1), y(p.2));
        let anchor = if cx > W / 2.0 { "end" } else { "start" };
        let dx = if cx > W / 2.0 { -10.0 } else { 10.0 };
        let _ = write!(s, "<circle cx=\"{cx:.1}\" cy=\"{cy:.1}\" r=\"6\" fill=\"{BLUE}\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"{anchor}\" fill=\"#0f172a\" font-weight=\"600\" font-size=\"14\" {halo}>Now</text>", cx + dx, cy + 5.0);
    }
    let _ = write!(s, "<text x=\"{left}\" y=\"{}\" fill=\"{INK}\" font-size=\"13\">{xlab} \u{2190} fell</text><text x=\"{}\" y=\"{}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\">rose \u{2192} {}{xunit}</text>", H - 6.0, W - R, H - 6.0, if at > 0.0 { format!("dashed \u{b1}{at} ") } else { String::new() });
    let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"12\" {halo}>{ylab}</text></svg>", left + 4.0, y(0.0) - 6.0);
    s
}

/// 사례 줄 그림: 사례마다 한 줄(위에서 아래로), 같은 가로축(변화율) 위에 도중 최저점·첫 시점·둘째 시점을 점으로.
/// 최저점에서 끝 점까지 옅은 선이 '도중에 빠졌다가 어디서 끝났나'를 보여 준다. 세로 점선은 기저율(B5: 같은 축 위치, A5: 평소와 견준다).
/// rows: (이름, 도중 최저, 첫 시점 값, 둘째 시점 값). names: [최저, 첫 시점, 둘째 시점] 범례 이름.
pub fn cases(rows: &[(String, f64, f64, Option<f64>)], base: f64, names: [&str; 3], title: &str) -> String {
    const ORANGE: &str = "#eb6834";
    // 왼쪽 이름표 길이에 맞춘 여백("Facebook 2012"가 잘렸다)
    let left = (rows.iter().map(|r| r.0.chars().count()).max().unwrap_or(4) as f64 * 8.6 + 12.0).max(56.0);
    let (rh, top) = (24.0, 62.0);
    let h = top + rh * rows.len() as f64 + 30.0;
    let vals: Vec<f64> = rows.iter().flat_map(|r| [r.1.min(0.0), r.2, r.3.unwrap_or(0.0)]).collect();
    let lo = (vals.iter().cloned().fold(0.0, f64::min) * 10.0).floor() / 10.0;
    // 튀는 값 하나가 나머지를 한쪽에 몰지 않게: 가장 큰 값이 둘째의 두 배를 넘으면 축을 둘째 근처에서 끊고 그 점은 끝에 실제 값과 함께 둔다
    let mut sorted = vals.clone();
    sorted.sort_by(|a, b| b.partial_cmp(a).unwrap());
    let cap = match sorted.as_slice() { [a, b, ..] if *a > 0.5 && *a > 2.0 * b.max(0.05) => Some(b.max(0.05)), _ => None };
    let hi = (cap.unwrap_or(sorted.first().copied().unwrap_or(0.0).max(0.0)) * 10.0 + 1.0).floor() / 10.0;
    let x = |v: f64| left + (v.min(hi) - lo) / (hi - lo).max(0.01) * (W - left - R);
    let mut s = head(title).replacen(&format!("0 0 {W} {H}\" width=\"{W}\" height=\"{H}\""), &format!("0 0 {W} {h}\" width=\"{W}\" height=\"{h}\""), 1);
    // 범례: 표시는 색, 글자는 잉크색. 이름이 빈 항목은 뺀다, 간격은 이름 길이로
    let mut lx = left;
    for (c, n) in [ORANGE, BLUE, GRAY].iter().zip(names).filter(|(_, n)| !n.is_empty()) {
        let _ = write!(s, "<circle cx=\"{}\" cy=\"18\" r=\"6\" fill=\"{c}\"/><text x=\"{}\" y=\"24\" fill=\"{INK}\">{}</text>", lx + 6.0, lx + 16.0, n.replace('&', "&amp;"));
        lx += 16.0 + n.chars().count() as f64 * 8.6 + 20.0;
    }
    // 눈금은 6개 이하(휴대폰에서 숫자가 겹치지 않게)
    let step = [0.05, 0.1, 0.2, 0.25, 0.5, 1.0].into_iter().find(|st| (hi - lo) / st <= 5.0).unwrap_or(1.0);
    let mut v = (lo / step).ceil() * step;
    while v <= hi + 1e-9 {
        let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{}\" y2=\"{}\" stroke=\"{}\"/><text x=\"{:.1}\" y=\"{}\" text-anchor=\"middle\" fill=\"{INK}\">{}</text>",
                       x(v), x(v), top - 8.0, h - 26.0, if v.abs() < 1e-9 { INK } else { "#e5e7eb" }, x(v), h - 8.0, pct(v));
        v += step;
    }
    if !base.is_nan() {
    let base_label = if names[1].chars().count() <= 12 { format!("typical {}", names[1]) } else { "median".to_string() };
    let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{}\" y2=\"{}\" stroke=\"{BLUE}\" stroke-dasharray=\"4 3\"/><text x=\"{:.1}\" y=\"{}\" fill=\"{INK}\" font-size=\"13\">{}</text>", x(base), x(base), top - 8.0, h - 26.0, x(base) + 4.0, top - 12.0, base_label);
    }
    for (k, (name, w, a, b)) in rows.iter().enumerate() {
        let y = top + rh * k as f64 + rh / 2.0;
        let ends = [w.min(0.0), *a, b.unwrap_or(*a)];
        let (l, r) = (ends.iter().cloned().fold(f64::MAX, f64::min), ends.iter().cloned().fold(f64::MIN, f64::max));
        let _ = write!(s, "<text x=\"{}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\">{}</text><line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{y:.1}\" y2=\"{y:.1}\" stroke=\"#cbd5e1\" stroke-width=\"2\"/>",
                       left - 8.0, y + 5.0, name.replace('&', "&amp;"), x(l), x(r));
        let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{y:.1}\" r=\"5\" fill=\"{ORANGE}\" stroke=\"#fff\" stroke-width=\"2\"/>", x(w.min(0.0)));
        if let Some(b) = b {
            let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{y:.1}\" r=\"5\" fill=\"{GRAY}\" stroke=\"#fff\" stroke-width=\"2\"/>", x(*b));
        }
        let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{y:.1}\" r=\"6\" fill=\"{BLUE}\" stroke=\"#fff\" stroke-width=\"2\"/>", x(*a));
        if *a > hi {
            let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"14\" font-weight=\"600\">+{} →</text>", x(*a) - 10.0, y + 5.0, pct(*a));
        }
    }
    s.push_str("</svg>");
    s
}

/// 그림문자(ISOTYPE) 그림: 묶음마다 단위 점 total개(10개씩 줄), 그중 filled개를 칠한다. "100달러 중 17달러가 남는다"처럼
/// 비율을 셀 수 있는 물건으로 보여 준다(Haroz·Kosara·Franconeri 2015: 그림문자는 정확도를 해치지 않고 기억·몰입을 높인다).
/// groups: (이름, 칠할 수, 전체 수, 큰 글씨 값). 두 묶음까지 나란히, 그 이상은 아래로.
pub fn pictogram(groups: &[(String, usize, usize, String)], title: &str) -> String {
    let (cell, cols) = (18.0, 10usize);
    let per_row = if groups.len() <= 2 { groups.len().max(1) } else { 2 };
    let gw = cell * cols as f64;
    let rows_per = groups.iter().map(|g| g.2.div_ceil(cols)).max().unwrap_or(1) as f64;
    let gh = 44.0 + rows_per * cell + 30.0;
    let h = 8.0 + gh * groups.len().div_ceil(per_row) as f64;
    let gap = (W - gw * per_row as f64) / (per_row as f64 + 1.0);
    let mut s = head(title).replacen(&format!("0 0 {W} {H}\" width=\"{W}\" height=\"{H}\""), &format!("0 0 {W} {h}\" width=\"{W}\" height=\"{h}\""), 1);
    for (k, (name, filled, total, big)) in groups.iter().enumerate() {
        let x0 = gap + (k % per_row) as f64 * (gw + gap);
        let y0 = 8.0 + (k / per_row) as f64 * gh;
        let color = if k == 0 { BLUE } else { "#eb6834" };
        let _ = write!(s, "<text x=\"{x0:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"28\" font-weight=\"700\">{}</text>", y0 + 28.0, big.replace('&', "&amp;"));
        for i in 0..*total {
            let (cx, cy) = (x0 + (i % cols) as f64 * cell + cell / 2.0, y0 + 44.0 + (i / cols) as f64 * cell + cell / 2.0);
            let _ = write!(s, "<circle cx=\"{cx:.1}\" cy=\"{cy:.1}\" r=\"6.5\" fill=\"{}\"/>", if i < *filled { color } else { SHADE });
        }
        let _ = write!(s, "<text x=\"{x0:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"15\">{}</text>", y0 + 44.0 + rows_per * cell + 22.0, name.replace('&', "&amp;"));
    }
    s.push_str("</svg>");
    s
}

/// 세로 시간선: 사건마다 해·점·굵은 한 줄·결과 한두 줄. 점 색은 결과의 성격(좋음 초록·중간 노랑·나쁨 주황)이고 글자가 그 뜻을 함께 말한다.
/// 사례 결말이 제각각인 이야기(거래소 사고 뒤 이용자 돈)를 표보다 순서대로 읽히게. items: (해, 사건, 결과, 성격 good|mixed|bad).
pub fn timeline(items: &[(String, String, String, String)], title: &str) -> String {
    timeline_with(items, None, title)
}

/// timeline에 점 색 범례(good·mixed·bad 이름)를 맨 아래 한 줄로(2026-12-02 바이낸스 독자: '점 색 뜻이 없다')
pub fn timeline_with(items: &[(String, String, String, String)], legend: Option<[&str; 3]>, title: &str) -> String {
    fn wrap(t: &str, n: usize) -> Vec<String> {
        let mut out: Vec<String> = vec![String::new()];
        for w in t.split_whitespace() {
            if out.last().unwrap().len() + w.len() + 1 > n && !out.last().unwrap().is_empty() { out.push(String::new()); }
            let l = out.last_mut().unwrap();
            if !l.is_empty() { l.push(' '); }
            l.push_str(w);
        }
        out
    }
    // 왼쪽 이름표(해·날짜) 길이에 맞춰 여백을 넓힌다("Sept. 15", "Summer"가 잘렸다)
    let lw = items.iter().map(|i| i.0.chars().count()).max().unwrap_or(4) as f64 * 9.0 + 10.0;
    let (xl, xd, xt) = (lw.max(52.0), lw.max(52.0) + 22.0, lw.max(52.0) + 40.0);
    let narrow = ((xt - 92.0) / 8.0) as usize;
    let blocks: Vec<(Vec<String>, Vec<String>)> = items.iter().map(|i| (wrap(&i.1, 40 - narrow.min(12)), wrap(&i.2, 46 - narrow.min(12)))).collect();
    let hs: Vec<f64> = blocks.iter().map(|(a, b)| 12.0 + a.len() as f64 * 20.0 + b.len() as f64 * 19.0 + 14.0).collect();
    let body_h = 16.0 + hs.iter().sum::<f64>();
    let h = body_h + if legend.is_some() { 34.0 } else { 0.0 };
    let mut s = head(title).replacen(&format!("0 0 {W} {H}\" width=\"{W}\" height=\"{H}\""), &format!("0 0 {W} {h}\" width=\"{W}\" height=\"{h}\""), 1);
    let _ = write!(s, "<line x1=\"{xd}\" x2=\"{xd}\" y1=\"20\" y2=\"{:.1}\" stroke=\"#e2e8f0\" stroke-width=\"2\"/>", body_h - 14.0);
    let mut y = 16.0;
    for ((year, _, _, tone), ((a, b), bh)) in items.iter().zip(blocks.iter().zip(&hs)) {
        let c = match tone.as_str() { "good" => "#1baf7a", "bad" => "#eb6834", _ => "#eda100" };
        let _ = write!(s, "<text x=\"{xl}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-weight=\"600\">{}</text><circle cx=\"{xd}\" cy=\"{:.1}\" r=\"7\" fill=\"{c}\" stroke=\"#fff\" stroke-width=\"3\"/>",
                       y + 16.0, year.replace('&', "&amp;"), y + 11.0);
        let mut ty = y + 16.0;
        for l in a { let _ = write!(s, "<text x=\"{xt}\" y=\"{ty:.1}\" fill=\"#0f172a\" font-weight=\"600\">{}</text>", l.replace('&', "&amp;")); ty += 20.0; }
        for l in b { let _ = write!(s, "<text x=\"{xt}\" y=\"{ty:.1}\" fill=\"{INK}\" font-size=\"15\">{}</text>", l.replace('&', "&amp;")); ty += 19.0; }
        y += bh;
    }
    if let Some(names) = legend {
        let mut lx = xd - 6.0;
        for (c, n) in ["#1baf7a", "#eda100", "#eb6834"].iter().zip(names.iter()) {
            let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"6\" fill=\"{c}\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"14\">{}</text>", lx + 6.0, h - 18.0, lx + 16.0, h - 13.0, n.replace('&', "&amp;"));
            lx += 30.0 + n.chars().count() as f64 * 7.5;
        }
    }
    s.push_str("</svg>");
    s
}

#[cfg(test)]
mod timeline_legend_test {
    #[test]
    fn legend_names_each_tone() {
        let it = vec![("2019".to_string(), "a".to_string(), "b".to_string(), "good".to_string())];
        let s = super::timeline_with(&it, Some(["Paid in full", "Partly or late", "Long wait"]), "t");
        assert!(s.contains("Paid in full") && s.contains("Long wait") && !super::timeline(&it, "t").contains("Paid in full"));
    }
}

/// 달력 열지도: 해(줄) × 달(칸), 칸 색은 그해 평균 대비(아래 파랑, 위 주황, 0 근처 회색: 발산 색은 두 색 + 회색 가운데).
/// 맨 아래 줄은 달별 중앙값과 숫자. 계절이 해마다 되풀이되는지 한눈에(달력 열지도: Van Wijk & Van Selow 1999).
pub fn calendar(years: &[(i32, [f64; 12])], typical: &[f64], scale: f64, title: &str) -> String {
    let (left, top, cw) = (62.0, 30.0, (W - 62.0 - R) / 12.0);
    let rh = 11.0;
    let h = top + rh * years.len() as f64 + 10.0 + 30.0 + 26.0;
    let mut s = head(title).replacen(&format!("0 0 {W} {H}\" width=\"{W}\" height=\"{H}\""), &format!("0 0 {W} {h}\" width=\"{W}\" height=\"{h}\""), 1);
    let color = |v: f64| {
        let t = (v / scale).clamp(-1.0, 1.0);
        let (r0, g0, b0) = (241.0, 245.0, 249.0);
        let (r1, g1, b1) = if t < 0.0 { (37.0, 99.0, 235.0) } else { (235.0, 104.0, 52.0) };
        let a = t.abs();
        format!("rgb({:.0},{:.0},{:.0})", r0 + (r1 - r0) * a, g0 + (g1 - g0) * a, b0 + (b1 - b0) * a)
    };
    for (k, m) in ["J", "F", "M", "A", "M", "J", "J", "A", "S", "O", "N", "D"].iter().enumerate() {
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"14\">{m}</text>", left + cw * (k as f64 + 0.5), top - 10.0);
    }
    for (r, (y, dev)) in years.iter().enumerate() {
        let yy = top + rh * r as f64;
        if y % 5 == 0 || r == 0 || r + 1 == years.len() {
            let _ = write!(s, "<text x=\"{}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"12\">{y}</text>", left - 6.0, yy + 9.5);
        }
        for (k, v) in dev.iter().enumerate() {
            let _ = write!(s, "<rect x=\"{:.1}\" y=\"{yy:.1}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"{}\"/>", left + cw * k as f64 + 1.0, cw - 2.0, rh - 1.5, color(*v));
        }
    }
    let ty = top + rh * years.len() as f64 + 10.0;
    let _ = write!(s, "<text x=\"{}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"12\" font-weight=\"600\">Typical</text>", left - 6.0, ty + 19.0);
    for (k, v) in typical.iter().enumerate() {
        let x = left + cw * k as f64 + 1.0;
        let _ = write!(s, "<rect x=\"{x:.1}\" y=\"{ty:.1}\" width=\"{:.1}\" height=\"28\" rx=\"3\" fill=\"{}\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{}\" font-size=\"12\" font-weight=\"600\">{}</text>",
                       cw - 2.0, color(*v), x + (cw - 2.0) / 2.0, ty + 19.0, if (v / scale).abs() > 0.5 { "#fff" } else { "#0f172a" }, if *v > 0.0 { format!("+{}", pct(*v)) } else { pct(*v) });
    }
    let ly = ty + 28.0 + 20.0;
    let _ = write!(s, "<rect x=\"{left}\" y=\"{:.1}\" width=\"14\" height=\"10\" fill=\"{}\"/><text x=\"{}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">Cheaper than that year's average</text><rect x=\"{}\" y=\"{:.1}\" width=\"14\" height=\"10\" fill=\"{}\"/><text x=\"{}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">Pricier</text>",
                   ly - 9.0, color(-scale), left + 20.0, ly, left + 260.0, ly - 9.0, color(scale), left + 280.0, ly);
    s.push_str("</svg>");
    s
}

/// 게이지: 반원 위 바늘 하나로 "지금은 역사 범위의 어디"(백분위). 양끝에 최저·최고 값과 해, 가운데 큰 글씨로 지금 값과 백분위.
/// 위치 하나를 길게 설명하는 대신 한눈에(작은 다이얼은 정확한 비교보다 '대략 어디'를 말할 때만 쓴다).
pub fn gauge(rank: f64, now_label: &str, lo_label: &str, hi_label: &str, title: &str) -> String {
    let (cx, cy, r) = (W / 2.0, 180.0, 150.0);
    let h = 262.0;
    let mut s = head(title).replacen(&format!("0 0 {W} {H}\" width=\"{W}\" height=\"{H}\""), &format!("0 0 {W} {h}\" width=\"{W}\" height=\"{h}\""), 1);
    let pt = |f: f64, rr: f64| { let a = std::f64::consts::PI * (1.0 - f); (cx + rr * a.cos(), cy - rr * a.sin()) };
    // 세 구간(하위 3분의 1 파랑, 가운데 회색, 상위 3분의 1 주황)
    for (a, b, c) in [(0.0, 1.0 / 3.0, "#bfdbfe"), (1.0 / 3.0, 2.0 / 3.0, "#e2e8f0"), (2.0 / 3.0, 1.0, "#fed7aa")] {
        let (x0, y0) = pt(a, r);
        let (x1, y1) = pt(b, r);
        let _ = write!(s, "<path d=\"M{x0:.1},{y0:.1} A{r},{r} 0 0 1 {x1:.1},{y1:.1}\" fill=\"none\" stroke=\"{c}\" stroke-width=\"26\"/>");
    }
    let (nx, ny) = pt(rank.clamp(0.0, 1.0), r - 6.0);
    let _ = write!(s, "<line x1=\"{cx}\" y1=\"{cy}\" x2=\"{nx:.1}\" y2=\"{ny:.1}\" stroke=\"#0f172a\" stroke-width=\"3\" stroke-linecap=\"round\"/><circle cx=\"{cx}\" cy=\"{cy}\" r=\"7\" fill=\"#0f172a\"/>");
    let _ = write!(s, "<text x=\"{cx}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"#0f172a\" font-size=\"22\" font-weight=\"700\">{}</text>", cy + 64.0, now_label.replace('&', "&amp;"));
    let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"14\">{}</text><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"14\">{}</text>",
                   cx - r, cy + 26.0, lo_label.replace('&', "&amp;"), cx + r, cy + 26.0, hi_label.replace('&', "&amp;"));
    s.push_str("</svg>");
    s
}

/// 작은 그림 여러 개(small multiples): 사례마다 작은 선 하나, 모두 같은 축(고점 = 0에서 days일). 칸마다 해·바닥 값·끝 값.
/// 사례끼리 모양을 나란히 견준다(Tufte 1983: 같은 틀 안에서 바뀌는 것만 보이게). 마지막 칸(지금)은 파랑.
pub fn multiples(cases: &[(String, Vec<(f64, f64)>)], days: f64, title: &str) -> String {
    let cols = 2usize;
    let (cw, chh, gap) = ((W - 16.0) / cols as f64, 120.0, 10.0);
    let rows = cases.len().div_ceil(cols);
    let h = rows as f64 * (chh + gap) + 8.0;
    let lo = cases.iter().flat_map(|c| c.1.iter().map(|p| p.1)).fold(0.0, f64::min).max(-1.0);
    let hi = cases.iter().flat_map(|c| c.1.iter().map(|p| p.1)).fold(0.0, f64::max).min(1.0); // 튀는 사례 하나(+639%)가 나머지를 납작하게 만들지 않게 위는 +100%에서 자른다(끝 값 글자는 실제 값)
    let mut s = head(title).replacen(&format!("0 0 {W} {H}\" width=\"{W}\" height=\"{H}\""), &format!("0 0 {W} {h}\" width=\"{W}\" height=\"{h}\""), 1);
    for (k, (name, pts)) in cases.iter().enumerate() {
        let (x0, y0) = (8.0 + (k % cols) as f64 * cw, 4.0 + (k / cols) as f64 * (chh + gap));
        let (px0, px1, py0, py1) = (x0 + 6.0, x0 + cw - 50.0, y0 + 26.0, y0 + chh - 10.0);
        let x = |d: f64| px0 + d / days * (px1 - px0);
        let y = |v: f64| py0 + (hi - v.clamp(lo, hi)) / (hi - lo).max(0.01) * (py1 - py0);
        let now = k + 1 == cases.len();
        let c = if now { BLUE } else { INK };
        let _ = write!(s, "<text x=\"{px0:.1}\" y=\"{:.1}\" fill=\"{c}\" font-size=\"15\" font-weight=\"600\">{}</text>", y0 + 16.0, name.replace('&', "&amp;"));
        let _ = write!(s, "<line x1=\"{px0:.1}\" x2=\"{px1:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"#cbd5e1\"/>", y(0.0), y(0.0));
        let d: Vec<String> = pts.iter().map(|(a, b)| format!("{:.1},{:.1}", x(*a), y(*b))).collect();
        let _ = write!(s, "<polyline points=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"2\"/>", d.join(" "), if now { BLUE } else { "#64748b" });
        if let Some(low) = pts.iter().cloned().reduce(|a, b| if b.1 < a.1 { b } else { a }) {
            let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"3\" fill=\"#eb6834\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"12\" text-anchor=\"middle\">{}</text>", x(low.0), y(low.1), x(low.0), (y(low.1) + 15.0).min(py1 + 8.0), pct(low.1));
        }
        if let Some(end) = pts.last() {
            let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"{c}\" font-size=\"13\" font-weight=\"600\">{}{}</text>", px1 + 4.0, y(end.1) + 4.0, if end.1 > 0.0 { "+" } else { "" }, pct(end.1));
        }
    }
    s.push_str("</svg>");
    s
}

/// 띠 점 그림(strip plot): 모든 사례를 한 축 위의 점으로, 강조 묶음은 파랑(이름표), 나머지는 회색. 묶음마다 중앙값 세로선.
/// "이 묶음이 나머지보다 높은가"를 개별 점과 함께 보여 준다(평균 막대 두 개보다 분포가 보인다, Weissgerber 외 2015).
pub fn strip(rows: &[(String, f64, bool)], names: [&str; 2], axis: Option<&str>, title: &str) -> String {
    let (top, left, rr) = (26.0, 16.0, R + 8.0);
    // 가로축 이름(선택): 점이 무엇을 재는지 그림만 보고 알게(2026-11-11 콜드 리드 두 독자: '0%~10%가 무엇인지 모르겠다')
    let h = if axis.is_some() { 222.0 } else { 200.0 };
    let tick_y = 190.0;
    let vals: Vec<f64> = rows.iter().map(|r| r.1).collect();
    let lo = (vals.iter().cloned().fold(0.0, f64::min) * 20.0).floor() / 20.0;
    let hi = (vals.iter().cloned().fold(0.0, f64::max) * 20.0).ceil() / 20.0;
    let x = |v: f64| left + (v - lo) / (hi - lo).max(0.01) * (W - left - rr);
    let mut s = head(title).replacen(&format!("0 0 {W} {H}\" width=\"{W}\" height=\"{H}\""), &format!("0 0 {W} {h}\" width=\"{W}\" height=\"{h}\""), 1);
    let (yo, yh) = (top + 40.0, top + 110.0); // 회색 줄, 파랑 줄
    let step = [0.02, 0.05, 0.1, 0.2].into_iter().find(|st| (hi - lo) / st <= 6.0).unwrap_or(0.2);
    let signed = lo < 0.0; // 모두 0 이상(오차 크기 등)이면 + 부호를 붙이지 않는다
    let fmt = |v: f64| if hi - lo <= 0.12 { let r = (v * 1000.0).round() / 10.0; format!("{}%", if r == 0.0 { 0.0 } else { r }) } else { pct(v) }; // 좁은 범위는 소수 한 자리
    let mut v = (lo / step).ceil() * step;
    while v <= hi + 1e-9 {
        let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{top}\" y2=\"{:.1}\" stroke=\"{}\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"14\">{}</text>",
                       x(v), x(v), tick_y - 18.0, if v.abs() < 1e-9 { INK } else { "#e5e7eb" }, x(v), tick_y, if v > 0.0 && signed { format!("+{}", pct(v)) } else { pct(v) });
        v += step;
    }
    for (grp, y, c, name) in [(false, yo, GRAY, names[1]), (true, yh, BLUE, names[0])] {
        let g: Vec<f64> = rows.iter().filter(|r| r.2 == grp).map(|r| r.1).collect();
        let _ = write!(s, "<text x=\"{left}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"14\" font-weight=\"600\">{}</text>", y - 22.0, name.replace('&', "&amp;"));
        for r in rows.iter().filter(|r| r.2 == grp) {
            let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{y:.1}\" r=\"6\" fill=\"{c}\" fill-opacity=\"0.75\" stroke=\"#fff\" stroke-width=\"1.5\"><title>{}</title></circle>", x(r.1), r.0);
        }
        if let Some(m) = crate::stats::median(&g) {
            let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{c}\" stroke-width=\"2.5\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\" font-weight=\"600\">median {}{}</text>",
                           x(m), x(m), y - 14.0, y + 14.0, x(m) + 5.0, y + 28.0, if m > 0.0 && signed { "+" } else { "" }, fmt(m));
        }
    }
    if let Some(a) = axis {
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"14\">{}</text>", (left + W - rr) / 2.0, h - 6.0, a.replace('&', "&amp;"));
    }
    s.push_str("</svg>");
    s
}

#[cfg(test)]
mod strip_test {
    use super::*;

    #[test]
    fn groups_and_medians() {
        let r = vec![("VA".into(), 0.12, true), ("PA".into(), 0.12, true), ("TX".into(), 0.03, false), ("CA".into(), -0.04, false)];
        let svg = strip(&r, ["PJM", "Other"], None, "t");
        assert_eq!(svg.matches("<circle").count(), 4);
        assert!(svg.contains("median +12%") && svg.contains("PJM"));
    }
}

#[cfg(test)]
mod multiples_test {
    use super::*;

    #[test]
    fn one_panel_per_case() {
        let c = vec![("2000".to_string(), vec![(0.0, 0.0), (100.0, -0.8), (200.0, -0.5)]), ("Now".to_string(), vec![(0.0, 0.0), (50.0, -0.4)])];
        let svg = multiples(&c, 200.0, "t");
        assert_eq!(svg.matches("<polyline").count(), 2);
        assert!(svg.contains("-80%") && svg.contains(BLUE));
    }
}

#[cfg(test)]
mod gauge_test {
    use super::*;

    #[test]
    fn needle_points_right_for_high_rank() {
        let svg = gauge(0.9, "Now", "Low", "High", "t");
        assert!(svg.contains("Now") && svg.matches("<path").count() == 3);
        // 바늘 끝 x가 가운데보다 오른쪽
        let i = svg.find("x2=\"").unwrap() + 4;
        let x: f64 = svg[i..].split('"').next().unwrap().parse().unwrap();
        assert!(x > W / 2.0);
    }
}

#[cfg(test)]
mod timeline_test {
    use super::*;

    #[test]
    fn one_dot_per_event_with_tone_color() {
        let it = vec![("2014".to_string(), "Mt. Gox collapses".to_string(), "Repayments start in 2024".to_string(), "bad".to_string()),
                      ("2019".to_string(), "Binance hot wallet hack".to_string(), "Covered in full".to_string(), "good".to_string())];
        let svg = timeline(&it, "t");
        assert_eq!(svg.matches("<circle").count(), 2);
        assert!(svg.contains("#eb6834") && svg.contains("#1baf7a") && svg.contains("Mt. Gox"));
    }
}

#[cfg(test)]
mod pictogram_test {
    use super::*;

    #[test]
    fn fills_the_right_number_of_units() {
        let svg = pictogram(&[("Fund".into(), 17, 100, "$17".into()), ("Portfolio".into(), 83, 100, "$83".into())], "t");
        assert_eq!(svg.matches(BLUE).count(), 17);
        assert_eq!(svg.matches("#eb6834").count(), 83);
        assert!(svg.contains("$83") && svg.contains("Portfolio"));
    }
}

#[cfg(test)]
mod cases_test {
    use super::*;

    #[test]
    fn one_row_per_case() {
        let r = vec![("1974".to_string(), -0.12, 0.2, Some(0.3)), ("1986".to_string(), -0.02, 0.1, Some(-0.12))];
        let svg = cases(&r, 0.07, ["Worst dip", "6 months", "1 year"], "t");
        assert_eq!(svg.matches("<circle").count(), 3 + 6);
        assert!(svg.contains("1986") && svg.contains("stroke-dasharray"));
    }
}

#[cfg(test)]
mod more_frames {
    use super::*;
    use crate::series::parse;

    #[test]
    fn band_and_dots() {
        let p = parse("d,v\n2000-01-01,1\n2001-01-01,3\n2002-01-01,2\n");
        assert!(band(&p, "t", false, "%").contains("<circle"));
        let d = dots(&[(0, -0.15, false), (400, -0.3, true)], 0.2, "1971", "2026", "t", &[(0, -0.15, "1971".to_string())]);
        assert!(d.matches("<circle").count() == 2 && d.contains("#2563eb"));
    }
}

/// 반응 경로 그림: 사건(선행 지표가 움직이기 시작한 날)을 0일로 맞추고 후행 지표의 변화 경로를 그룹마다 중앙값 선 + 사분위 띠로.
/// groups: (이름, 색, 사례마다 offsets 길이의 경로). 같은 축에서 오를 때·내릴 때의 모양(빠르기)을 비교한다(B5: 같은 축 위치).
/// end_values: 끝 이름표 아래 값. 표가 같은 값을 다른 표본(날짜 기준)으로 따로 줄 때는 끈다(--no-end-values: 주 단위 끝값 +14%와 표의 2년 +16.2%가 달라 보였다, 2026-11-18)
pub fn response(groups: &[(String, &str, Vec<Vec<f64>>)], offsets: &[i64], title: &str, end_values: bool) -> String {
    let q = |v: &mut Vec<f64>, f: f64| -> f64 { v.sort_by(|a, b| a.partial_cmp(b).unwrap()); v[((v.len() - 1) as f64 * f).round() as usize] };
    // offsets마다 (25%, 50%, 75%)
    let stats: Vec<Vec<(f64, f64, f64)>> = groups.iter().map(|(_, _, paths)| {
        (0..offsets.len()).map(|k| {
            let mut col: Vec<f64> = paths.iter().filter_map(|p| p.get(k).copied()).filter(|x| x.is_finite()).collect();
            if col.is_empty() { (0.0, 0.0, 0.0) } else { (q(&mut col, 0.25), q(&mut col, 0.5), q(&mut col, 0.75)) }
        }).collect()
    }).collect();
    let all: Vec<f64> = stats.iter().flatten().flat_map(|t| [t.0, t.2]).collect();
    let (mut lo, mut hi) = (all.iter().cloned().fold(0.0, f64::min), all.iter().cloned().fold(0.0, f64::max));
    lo = (lo * 20.0).floor() / 20.0;
    hi = (hi * 20.0).ceil() / 20.0;
    let xmax = *offsets.last().unwrap() as f64;
    let x = |d: f64| L + d / xmax * (W - L - R - 84.0);
    let y = |v: f64| T + (hi - v) / (hi - lo).max(0.01) * (H - T - B);
    let mut s = head(title);
    let step = if hi - lo > 0.3 { 0.1 } else { 0.05 };
    let mut v = (lo / step).ceil() * step;
    while v <= hi + 1e-9 {
        let _ = write!(s, "<line x1=\"{L}\" x2=\"{}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\"/><text x=\"{}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\">{}</text>",
                       W - R - 84.0, y(v), y(v), if v.abs() < 1e-9 { INK } else { "#e5e7eb" }, L - 6.0, y(v) + 4.0, pct(v));
        v += step;
    }
    // 끝 이름표 자리: 두 묶음의 끝값이 가까우면 이름표가 겹쳤다(2026-11-18 역전 뒤 주식 그림). 34px 이상 벌린다
    let mut ly: Vec<(usize, f64)> = stats.iter().enumerate().map(|(g, st)| (g, y(st.last().unwrap().1))).collect();
    ly.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
    for k in 1..ly.len() { if ly[k].1 - ly[k - 1].1 < 34.0 { ly[k].1 = ly[k - 1].1 + 34.0; } }
    let label_y = |g: usize| ly.iter().find(|(i, _)| *i == g).map(|t| t.1).unwrap_or(0.0);
    for (g, (name, color, _)) in groups.iter().enumerate() {
        let st = &stats[g];
        let top: Vec<String> = offsets.iter().zip(st).map(|(d, t)| format!("{:.1},{:.1}", x(*d as f64), y(t.2))).collect();
        let bot: Vec<String> = offsets.iter().zip(st).rev().map(|(d, t)| format!("{:.1},{:.1}", x(*d as f64), y(t.0))).collect();
        let _ = write!(s, "<polygon points=\"{} {}\" fill=\"{color}\" fill-opacity=\"0.12\"/>", top.join(" "), bot.join(" "));
        let mid: Vec<String> = offsets.iter().zip(st).map(|(d, t)| format!("{:.1},{:.1}", x(*d as f64), y(t.1))).collect();
        let _ = write!(s, "<polyline points=\"{}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"2.5\"/>", mid.join(" "));
        let last = st.last().unwrap().1;
        let _ = write!(s, "<text x=\"{}\" y=\"{:.1}\" fill=\"{color}\" font-weight=\"600\">{}</text><text x=\"{}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"14\">{}{}</text>",
                       W - R - 80.0, label_y(g) - 4.0, name.replace('&', "&amp;"), W - R - 80.0, label_y(g) + 13.0, if !end_values { "" } else if last > 0.0 { "+" } else { "" }, if end_values { pct(last) } else { String::new() });
    }
    // 띠의 뜻을 그림 안에(두 독자가 띠 범례가 없다고 짚었다, 2026-11-18)
    let _ = write!(s, "<rect x=\"{}\" y=\"{}\" width=\"14\" height=\"10\" fill=\"{INK}\" fill-opacity=\"0.15\"/><text x=\"{}\" y=\"{}\" fill=\"{INK}\" font-size=\"13\">Shaded: middle half of cases</text>", L + 4.0, T + 2.0, L + 22.0, T + 11.0);
    let _ = write!(s, "<text x=\"{L}\" y=\"{}\" fill=\"{INK}\">0</text><text x=\"{}\" y=\"{}\" text-anchor=\"end\" fill=\"{INK}\">{} weeks</text></svg>",
                   H - 6.0, x(xmax), H - 6.0, offsets.last().unwrap() / 7);
    s
}

#[cfg(test)]
mod response_test {
    use super::*;

    #[test]
    fn response_draws_band_and_median() {
        let g = vec![("Drops".to_string(), BLUE, vec![vec![0.0, -0.05, -0.08], vec![0.0, -0.03, -0.06], vec![0.0, -0.04, -0.07]])];
        let svg = response(&g, &[0, 7, 14], "t", true);
        assert!(svg.contains("<polygon") && svg.contains("<polyline") && svg.contains("Drops") && svg.contains("2 weeks"));
    }
}

/// 구간 그림: 선 하나 + 기준선, 기준 이상으로 이어진 구간(spells)을 옅은 띠로 칠하고 띠 위에 길이(몇 년)를 쓴다.
/// "이런 고비가 과거엔 얼마나 갔나"를 한눈에(진행 중인 구간은 파랑 띠 + 'so far'). 짧은 구간(min_days 미만)은 칠하지 않는다.
pub fn spells(pts: &[Point], th: f64, min_days: i64, now: Option<(f64, &str)>, title: &str) -> String {
    let lo = pts.iter().map(|p| p.value).fold(f64::MAX, f64::min).min(th);
    let hi = pts.iter().map(|p| p.value).fold(f64::MIN, f64::max).max(th);
    let (lo, hi) = ((lo * 20.0).floor() / 20.0, (hi * 20.0).ceil() / 20.0);
    let top = T + 22.0; // 띠 위 글자 자리
    let (x0, x1) = (pts[0].day as f64, pts.last().unwrap().day as f64);
    let x = |d: f64| L + (d - x0) / (x1 - x0).max(1.0) * (W - L - R - 34.0);
    let y = |v: f64| top + (hi - v) / (hi - lo).max(1e-9) * (H - top - B);
    let mut s = head(title);
    // 띠 먼저(선 아래)
    let mut i = 0;
    while i < pts.len() {
        if pts[i].value < th { i += 1; continue; }
        let st = i;
        // 1년 안에 다시 넘으면 한 고비로 본다(1986~87년 반년 쉼에 글자 둘이 겹쳤다)
        loop {
            while i < pts.len() && pts[i].value >= th { i += 1; }
            let next = pts[i..].iter().position(|p| p.value >= th).map(|k| i + k);
            match next { Some(k) if pts[k].day - pts[i - 1].day <= 366 => i = k, _ => break }
        }
        let (a, b) = (&pts[st], &pts[i - 1]);
        let ongoing = i == pts.len();
        if b.day - a.day < min_days && !ongoing { continue; }
        let (xa, xb) = (x(a.day as f64), x(b.day as f64).max(x(a.day as f64) + 3.0));
        let fill = if ongoing { "#dbeafe" } else { SHADE };
        let _ = write!(s, "<rect x=\"{xa:.1}\" y=\"{top:.1}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"{fill}\"/>", xb - xa, H - top - B);
        let yrs = (b.day - a.day) as f64 / 365.25;
        // 진행 중 구간은 '기준 위, 언제부터'로(2026-12-08 프라임 글: '35.9 yrs so far'를 콜드 리드 5회 모두 못 읽음)
        let thl = format!("{:.1}", th * 100.0).trim_end_matches(".0").to_string();
        let lab = if ongoing { format!("Above {thl}% since {}", &a.date[..4]) } else { format!("{yrs:.1} yrs") };
        let anchor = if ongoing { "end" } else { "middle" };
        let tx = if ongoing { xb.max(xa + 10.0) + 30.0 } else { (xa + xb) / 2.0 };
        let _ = write!(s, "<text x=\"{tx:.1}\" y=\"{:.1}\" text-anchor=\"{anchor}\" fill=\"{}\" font-size=\"13\">{lab}</text>", top - 6.0, if ongoing { BLUE } else { INK });
    }
    // 눈금(5%p마다, 최대 6개)
    let mut v = lo;
    let step = if (hi - lo) / 0.05 > 6.0 { 0.1 } else { 0.05 };
    while v <= hi + 1e-9 {
        let _ = write!(s, "<line x1=\"{L}\" x2=\"{}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"#eef2f7\"/><text x=\"{}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\">{}</text>", W - R - 34.0, y(v), y(v), L - 6.0, y(v) + 4.0, pct(v));
        v += step;
    }
    let _ = write!(s, "<line x1=\"{L}\" x2=\"{}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{INK}\" stroke-dasharray=\"4 3\"/>", W - R - 34.0, y(th), y(th));
    let d: Vec<String> = pts.iter().map(|p| format!("{:.1},{:.1}", x(p.day as f64), y(p.value))).collect();
    let _ = write!(s, "<polyline points=\"{}\" fill=\"none\" stroke=\"{INK}\" stroke-width=\"2\"/>", d.join(" "));
    // 기준선 값 글자(눈금이 기준을 건너뛰면 선의 뜻이 안 보였다)
    let _ = write!(s, "<text x=\"{}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\" font-weight=\"600\">{}</text>", L - 6.0, y(th) + 4.0, pct(th));
    let l = pts.last().unwrap();
    let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"4\" fill=\"{INK}\"/>", x(l.day as f64), y(l.value));
    // --now: 마지막 자료 뒤 오늘 추정(예: 지난 분기 집값에 이번 주 금리). 속 빈 파랑 점과 값, 마지막 값은 회색 글자로 아래에
    match now {
        Some((v, lab)) => {
            let xn = x(l.day as f64) + 10.0;
            let _ = write!(s, "<circle cx=\"{xn:.1}\" cy=\"{:.1}\" r=\"5\" fill=\"#fff\" stroke=\"{BLUE}\" stroke-width=\"2.5\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{BLUE}\" font-weight=\"600\" font-size=\"14\">{}</text><title>{lab}</title>", y(v), xn + 7.0, y(v) + 5.0, pct(v));
            // 마지막 자료 값 글자는 쓰지 않는다: 두 값이 나란히 있으면 독자가 어느 것이 지금인지 묻는다(2026-11-10 콜드 리드 3명)
        }
        None => { let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"{BLUE}\" font-weight=\"600\" font-size=\"14\">{}</text>", x(l.day as f64) + 7.0, y(l.value) + 5.0, pct(l.value)); }
    }
    let _ = write!(s, "<text x=\"{L}\" y=\"{}\" fill=\"{INK}\" font-size=\"13\">{}</text><text x=\"{:.1}\" y=\"{}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\">{}</text></svg>", H - 6.0, &pts[0].date[..4], W - R - 34.0, H - 6.0, &l.date[..4]);
    s
}

/// 시차 그림: 신호마다 한 줄, 0(신호 시작)에서 사건 시작까지 막대와 몇 달 글자. 사건이 아직 없는 줄은 파랑 'so far'.
/// "보통 얼마 뒤에 왔나"와 "지금은 그 범위를 넘었나"를 같은 가로축 위치로(B5).
/// mark: 사건까지 mark개월 이하였던 막대를 주황으로(예: 1년 안에 침체가 온 신호), axis: 눈금 아래 축 이름
pub fn lead(rows: &[(String, f64, bool)], zero: &str, mark: f64, axis: &str, title: &str) -> String {
    let row = 26.0;
    let legend = mark > 0.0 && rows.iter().any(|r| r.2 && r.1 <= mark);
    let h = T + rows.len() as f64 * row + B + 8.0 + if axis.is_empty() { 0.0 } else { 20.0 } + if legend { 22.0 } else { 0.0 };
    let max = rows.iter().map(|r| r.1).fold(12.0, f64::max);
    let step = if max > 72.0 { 24.0 } else if max > 36.0 { 12.0 } else { 6.0 };
    let xmax = (max / step).ceil() * step;
    // 줄 이름이 해(4자)보다 길면(예: '1984 · 11.6%') 왼쪽 여백을 늘린다
    let l = rows.iter().map(|r| r.0.chars().count()).max().map(|n| n as f64 * 7.6 + 14.0).unwrap_or(52.0).max(52.0);
    let r = 96.0;
    let x = |m: f64| l + m / xmax * (W - l - r);
    let mut s = head(title).replacen(&format!("0 0 {W} {H}\" width=\"{W}\" height=\"{H}\""), &format!("0 0 {W} {h}\" width=\"{W}\" height=\"{h}\""), 1);
    let lg = if legend { 22.0 } else { 0.0 };
    let ax = if axis.is_empty() { 0.0 } else { 20.0 } + lg;
    if !axis.is_empty() {
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\">{}</text>", (l + W - r) / 2.0, h - B + 16.0 - lg, axis.replace('&', "&amp;"));
    }
    let mut v = 0.0;
    while v <= xmax + 1e-9 {
        let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{T}\" y2=\"{:.1}\" stroke=\"#eef2f7\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\">{}</text>",
                       x(v), x(v), h - B - ax, x(v), h - B - ax + 16.0, match v { 0.0 => "0".into(), _ if step < 12.0 => format!("{v} mo"), 12.0 => "1 yr".into(), _ => format!("{} yrs", v / 12.0) });
        v += step;
    }
    // 주황 막대의 뜻을 그림 안에(두 독자가 범례 없이 몰랐다, 2026-11-18): 맨 아래 축 이름 줄 왼쪽
    if legend {
        let _ = write!(s, "<rect x=\"{l}\" y=\"{:.1}\" width=\"12\" height=\"12\" rx=\"2\" fill=\"#ea580c\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">Recession came within {} months</text>", h - 16.0, l + 18.0, h - 6.0, mark);
    }
    for (k, (year, m, done)) in rows.iter().enumerate() {
        let y = T + k as f64 * row + 6.0;
        let color = if !*done { BLUE } else if *m <= mark { "#ea580c" } else { GRAY };
        // 눈금이 해 단위면(긴 기간) 막대 값도 해로: '178 mo'보다 '14.8 yrs'가 읽힌다(2026-11-28 달러 글)
        let unit = |m: f64| if step >= 12.0 { format!("{:.1} yrs", m / 12.0) } else { format!("{:.0} mo", m) };
        let lab = match (*done, m.round()) { (false, _) => format!("{} so far", unit(*m)), (true, z) if z == 0.0 => zero.to_string(), _ => unit(*m) };
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"14\">{year}</text><rect x=\"{l}\" y=\"{y:.1}\" width=\"{:.1}\" height=\"12\" rx=\"2\" fill=\"{color}\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{}\" font-size=\"13\"{}>{lab}</text>",
                       l - 8.0, y + 11.0, (x(*m) - l).max(2.0), x(*m) + 6.0, y + 11.0, if *done { INK } else { BLUE }, if *done { "" } else { " font-weight=\"600\"" });
    }
    s.push_str("</svg>");
    s
}

/// 신호판: 신호마다 한 줄 트랙(0~축 끝), 경고선 눈금과 '지금' 점. 경고선을 넘으면 점이 주황.
/// 서로 다른 단위의 신호를 '경고선까지 얼마나 남았나'라는 같은 위치로 읽게(B5). 값은 엔진 결과를 넣는다.
pub fn board(rows: &[(String, f64, f64, f64, String)], title: &str) -> String {
    let row = 58.0;
    let h = T + rows.len() as f64 * row + 10.0;
    let (l, r) = (16.0, 16.0);
    let mut s = head(title).replacen(&format!("0 0 {W} {H}\" width=\"{W}\" height=\"{H}\""), &format!("0 0 {W} {h}\" width=\"{W}\" height=\"{h}\""), 1);
    for (k, (name, now, trig, max, lab)) in rows.iter().enumerate() {
        let y = T + k as f64 * row + 18.0;
        let x = |v: f64| l + (v / max).clamp(0.0, 1.0) * (W - l - r);
        let over = now >= trig;
        let c = if over { "#ea580c" } else { BLUE };
        let _ = write!(s, "<text x=\"{l}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"14\">{}</text>", y, name.replace('&', "&amp;"));
        let _ = write!(s, "<rect x=\"{l}\" y=\"{:.1}\" width=\"{:.1}\" height=\"6\" rx=\"3\" fill=\"{SHADE}\"/><rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"6\" fill=\"#fed7aa\"/>",
                       y + 12.0, W - l - r, x(*trig), y + 12.0, W - r - x(*trig));
        let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"#ea580c\" stroke-width=\"2\"/>", x(*trig), x(*trig), y + 6.0, y + 24.0);
        let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"7\" fill=\"{c}\" stroke=\"#fff\" stroke-width=\"2\"/>", x(*now), y + 15.0);
        let anchor = if x(*now) > W / 2.0 { "end" } else { "start" };
        let tx = if anchor == "end" { x(*now) - 10.0 } else { x(*now) + 10.0 };
        let _ = write!(s, "<text x=\"{tx:.1}\" y=\"{:.1}\" text-anchor=\"{anchor}\" fill=\"{c}\" font-size=\"13\" font-weight=\"600\">{}</text>", y + 38.0, lab.replace('&', "&amp;"));
    }
    s.push_str("</svg>");
    s
}

#[cfg(test)]
mod lead_test {
    #[test]
    fn lead_marks_short_leads_orange() {
        let svg = super::lead(&[("1990".into(), 8.0, true), ("2000".into(), 30.0, true)], "0 mo", 12.0, "Months", "t");
        assert_eq!(svg.matches("#ea580c").count(), 2); // 막대 하나 + 범례
        assert!(svg.contains(">Months<") && svg.contains("Recession came within 12 months"));
    }
}

#[cfg(test)]
mod board_test {
    #[test]
    fn board_marks_over_trigger_orange() {
        let svg = super::board(&[("A".into(), 0.6, 0.5, 1.0, "over".into()), ("B".into(), 0.1, 0.5, 1.0, "calm".into())], "t");
        assert!(svg.contains("#ea580c\" stroke=\"#fff") && svg.contains("calm"));
    }
}

/// 예상 vs 실제 그림: 실제(진한 선)와 회귀 예상(회색 점선), 그 사이를 옅게 칠하고 끝에 두 값. 학습 기간 끝을 세로 점선으로.
/// '조건으로 보면 이쯤이어야 하는데 실제는 여기'를 같은 축 위치로(B5).
pub fn fit(rows: &[(String, f64, f64)], train_end: &str, labels: (&str, &str), title: &str) -> String {
    let lo = rows.iter().flat_map(|r| [r.1, r.2]).fold(f64::MAX, f64::min);
    let hi = rows.iter().flat_map(|r| [r.1, r.2]).fold(f64::MIN, f64::max);
    let (lo, hi) = ((lo / 10.0).floor() * 10.0, (hi / 10.0).ceil() * 10.0);
    let right = 92.0; // 끝 이름표 자리
    let n = rows.len() as f64;
    let x = |i: usize| L + i as f64 / (n - 1.0).max(1.0) * (W - L - R - right);
    let y = |v: f64| T + (hi - v) / (hi - lo).max(1e-9) * (H - T - B);
    let mut s = head(title);
    let mut v = lo;
    let step = if (hi - lo) / 20.0 > 6.0 { 40.0 } else { 20.0 };
    while v <= hi + 1e-9 {
        let _ = write!(s, "<line x1=\"{L}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"#eef2f7\"/><text x=\"{}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\">{v}</text>", W - R - right, y(v), y(v), L - 6.0, y(v) + 4.0);
        v += step;
    }
    // 차이 띠: 실제 → 예상 다각형
    let up: Vec<String> = rows.iter().enumerate().map(|(i, r)| format!("{:.1},{:.1}", x(i), y(r.1))).collect();
    let dn: Vec<String> = rows.iter().enumerate().rev().map(|(i, r)| format!("{:.1},{:.1}", x(i), y(r.2))).collect();
    let _ = write!(s, "<polygon points=\"{} {}\" fill=\"#fed7aa\" opacity=\"0.55\"/>", up.join(" "), dn.join(" "));
    if let Some(k) = rows.iter().position(|r| r.0.as_str() > train_end) {
        let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{T}\" y2=\"{:.1}\" stroke=\"{GRAY}\" stroke-dasharray=\"2 3\"/>", x(k), x(k), H - B);
    }
    let _ = write!(s, "<polyline points=\"{}\" fill=\"none\" stroke=\"{GRAY}\" stroke-width=\"2\" stroke-dasharray=\"5 3\"/>", dn.iter().rev().cloned().collect::<Vec<_>>().join(" "));
    let _ = write!(s, "<polyline points=\"{}\" fill=\"none\" stroke=\"{INK}\" stroke-width=\"2\"/>", up.join(" "));
    let l = rows.last().unwrap();
    let xe = x(rows.len() - 1) + 7.0;
    let (ya, ye) = (y(l.1), y(l.2));
    let (ya, ye) = if (ya - ye).abs() < 34.0 { if ya > ye { (ye + 34.0, ye) } else { (ya, ya + 34.0) } } else { (ya, ye) };
    let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"4\" fill=\"{BLUE}\"/><text x=\"{xe:.1}\" y=\"{:.1}\" fill=\"{BLUE}\" font-size=\"13\" font-weight=\"600\">{}</text><text x=\"{xe:.1}\" y=\"{:.1}\" fill=\"{BLUE}\" font-size=\"14\" font-weight=\"600\">{:.0}</text>", xe - 7.0, y(l.1), ya - 2.0, labels.0, ya + 14.0, l.1);
    let _ = write!(s, "<text x=\"{xe:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">{}</text><text x=\"{xe:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"14\" font-weight=\"600\">{:.0}</text>", ye - 2.0, labels.1, ye + 14.0, l.2);
    let _ = write!(s, "<text x=\"{L}\" y=\"{}\" fill=\"{INK}\" font-size=\"13\">{}</text><text x=\"{:.1}\" y=\"{}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\">{}</text></svg>", H - 6.0, &rows[0].0[..4], W - R - right, H - 6.0, &l.0[..4]);
    s
}

/// 해마다 막대(0 위·아래): 해마다 평균 수정치처럼 부호가 뜻을 갖는 값. 아래(음수)는 주황, 위는 회색, 경기침체가 있던 해는 음영,
/// 가장 낮은 해 marks개에 '연도 값' 이름표(Cleveland & McGill: 같은 축 위치, 강조는 몇 개만).
pub fn years(rows: &[(i32, f64, bool)], suffix: &str, marks: usize, last: usize, dec: usize, title: &str) -> String {
    years_with(rows, suffix, marks, last, dec, title, "recession years", "recession", "")
}

/// years와 같은 막대, 음영의 뜻만 바꾼다(starts: 기록 근처에서 시작한 해, 2026-12-15 금값 보유 기간)
pub fn years_with(rows: &[(i32, f64, bool)], suffix: &str, marks: usize, last: usize, dec: usize, title: &str, shade: &str, shade_tip: &str, neg: &str) -> String {
    years_noted(rows, suffix, marks, last, dec, title, shade, shade_tip, neg, &[])
}

/// notes: 해마다 까닭 이름표("2016: hold-harmless"). 주면 자동 이름표(가장 큰 하락·상승) 대신 이것만 단다(2026-12-22 Part B 보험료: 막대 위에 원인을 적자는 설계 검토)
pub fn years_noted(rows: &[(i32, f64, bool)], suffix: &str, marks: usize, last: usize, dec: usize, title: &str, shade: &str, shade_tip: &str, neg: &str, notes: &[(i32, String)]) -> String {
    const ORANGE: &str = "#eb6834";
    // 값이 NaN인 해 = 자료 없음(자리만 두고 n/a, 2026-11-30 메모리 가격: 공시에 수치가 없는 해)
    let lo = rows.iter().map(|r| r.1).filter(|v| v.is_finite()).fold(0.0, f64::min);
    let hi = rows.iter().map(|r| r.1).filter(|v| v.is_finite()).fold(0.0, f64::max);
    let step = [1.0, 2.0, 5.0, 10.0, 20.0, 25.0, 50.0, 100.0].into_iter().find(|st| (hi - lo) / st <= 6.0).unwrap_or(200.0);
    let (lo, hi) = ((lo / step).floor() * step, (hi / step).ceil() * step);
    let n = rows.len() as f64;
    // 축 글자(+200% 등)가 길면 왼쪽을 넓힌다(잘렸다)
    let lw = (format!("+{}{suffix}", hi.abs().max(lo.abs())).len() as f64 * 7.5 + 10.0).max(L);
    let bw = (W - lw - R) / n;
    let x = |i: usize| lw + i as f64 * bw;
    let y = |v: f64| T + 16.0 + (hi - v) / (hi - lo).max(1e-9) * (H - T - B - 16.0);
    let plus = if lo < 0.0 { "+" } else { "" }; // 모두 0 이상(횟수)이면 부호가 뜻이 없다: '+12'로 읽혔다(2026-12-05 recession-watch)
    let mut s = head(title);
    if rows.iter().any(|r| r.2) {
        let _ = write!(s, "<rect x=\"{lw:.1}\" y=\"{}\" width=\"12\" height=\"12\" fill=\"{SHADE}\"/><text x=\"{:.1}\" y=\"{}\" fill=\"{INK}\" font-size=\"13\">Shaded: {shade}</text>", T - 8.0, lw + 18.0, T + 2.0);
    }
    // 주황 막대의 뜻도 범례에(설계 검토 2026-12-15: '주황 = 구매력 잃음'이 그림에 없다). 음영 범례 아래 한 줄
    if !neg.is_empty() && rows.iter().any(|r| r.1 < 0.0) {
        // 음영 범례와 같은 줄, 그 뒤에(아래 줄에 두면 그림 위 칸과 겹쳤다)
        let nx = if rows.iter().any(|r| r.2) { lw + 18.0 + (format!("Shaded: {shade}").chars().count() as f64) * 7.0 + 18.0 } else { lw };
        let _ = write!(s, "<rect x=\"{nx:.1}\" y=\"{}\" width=\"12\" height=\"12\" fill=\"{ORANGE}\"/><text x=\"{:.1}\" y=\"{}\" fill=\"{INK}\" font-size=\"13\">{neg}</text>", T - 8.0, nx + 18.0, T + 2.0);
    }
    for (i, r) in rows.iter().enumerate().filter(|(_, r)| r.2) {
        let _ = write!(s, "<rect x=\"{:.1}\" y=\"{}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"{SHADE}\"><title>{} {shade_tip}</title></rect>", x(i), T + 16.0, bw, H - T - B - 16.0, r.0);
    }
    let mut v = lo;
    while v <= hi + 1e-9 {
        let _ = write!(s, "<line x1=\"{lw:.1}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\"/><text x=\"{}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\">{}{v}{suffix}</text>",
                       W - R, y(v), y(v), if v == 0.0 { INK } else { "#eef2f7" }, lw - 6.0, y(v) + 4.0, if v > 0.0 { plus } else { "" });
        v += step;
    }
    for (i, r) in rows.iter().enumerate() {
        if !r.1.is_finite() { let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{GRAY}\" font-size=\"10\">n/a</text>", x(i) + bw / 2.0, y(0.0) - 4.0); continue; }
        let (top, h) = if r.1 >= 0.0 { (y(r.1), y(0.0) - y(r.1)) } else { (y(0.0), y(r.1) - y(0.0)) };
        // --label-last N: 글이 말하는 최근 해를 파랑으로 칠하고 값을 단다(독자: 2025-26이 그림에서 안 보인다, 2026-12-05 recession-watch 세 회차)
        let recent = last > 0 && i + last >= rows.len();
        let _ = write!(s, "<rect x=\"{:.1}\" y=\"{top:.1}\" width=\"{:.1}\" height=\"{h:.1}\" fill=\"{}\"><title>{}: {:.dec$}{suffix}</title></rect>", x(i) + 1.0, (bw - 2.0).max(1.0), if recent { BLUE } else if r.1 < 0.0 { ORANGE } else { GRAY }, r.0, r.1);
    }
    if last > 0 && rows.len() >= last {
        // 최근 해들은 이름표 하나로 묶어 가장 높은 막대 위에 단다(해마다 따로 달면 옆 막대와 겹쳤다, 2026-12-05)
        let rec = &rows[rows.len() - last..];
        // 해마다 한 줄씩 쌓고, 이름표가 가로로 덮는 막대 중 가장 높은 것 위에 단다(한 줄로 길게 쓰면 옆의 높은 막대를 가렸다, 2026-12-05)
        let lines: Vec<String> = rec.iter().map(|r| format!("{}: {:.dec$}{suffix}", r.0, r.1)).collect();
        let tw = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0) as f64 * 8.0;
        let xr = x(rows.len() - 1) + bw;
        let mut top = rows.iter().enumerate().filter(|(i, _)| x(*i) + bw > xr - tw).map(|(_, r)| y(r.1.max(0.0))).fold(f64::MAX, f64::min);
        // 가장 큰 상승 막대의 이름표(아래)와 가로로 겹치면 그 위로 올린다(2021 7.0%와 2026: 3.7%가 겹쳤다, 2026-12-11)
        if let Some(i) = (0..rows.len()).filter(|&i| rows[i].1.is_finite() && rows[i].1 > 0.0 && rows[i].1 > -lo.min(0.0)).max_by(|&a, &b| rows[a].1.partial_cmp(&rows[b].1).unwrap()) {
            let pw = (format!("{} {:.dec$}", rows[i].0, rows[i].1).chars().count() + suffix.chars().count() + 1) as f64 * 8.0;
            if x(i) + bw / 2.0 + pw / 2.0 > xr - tw { top = top.min(y(rows[i].1) - 14.0); }
        }
        for (k, l) in lines.iter().enumerate() {
            let _ = write!(s, "<text x=\"{xr:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{BLUE}\" font-size=\"13\" font-weight=\"600\">{l}</text>", top - 8.0 - (lines.len() - 1 - k) as f64 * 16.0);
        }
    }
    let marks = if notes.is_empty() { marks } else { 0 };
    // 이름표끼리 가로로 겹치면(같은 쪽) 한 줄씩 비켜 쌓는다
    let mut placed: Vec<(f64, f64, f64)> = Vec::new(); // (왼쪽, 오른쪽, y)
    for (yr, note) in notes {
        let Some(i) = rows.iter().position(|r| r.0 == *yr && r.1.is_finite()) else { continue };
        let v = rows[i].1;
        let tw = note.chars().count() as f64 * 7.4;
        let cx = x(i) + bw / 2.0;
        let (anchor, l0) = if cx + tw / 2.0 > W - R { ("end", x(i) + bw - tw) } else if cx - tw / 2.0 < lw { ("start", x(i)) } else { ("middle", cx - tw / 2.0) };
        let up = v >= 0.0;
        // 이름표가 가로로 덮는 막대들 위(아래)로: 옆 막대를 가로지르지 않게
        let under = |k: usize| x(k) + bw > l0 && x(k) < l0 + tw && rows[k].1.is_finite();
        let mut ly = if up { (0..rows.len()).filter(|&k| under(k)).map(|k| y(rows[k].1.max(0.0))).fold(y(v), f64::min) - 6.0 }
                     else { (0..rows.len()).filter(|&k| under(k)).map(|k| y(rows[k].1.min(0.0))).fold(y(v), f64::max) + 15.0 };
        loop {
            let hit = placed.iter().any(|&(a, b, py)| l0 < b + 6.0 && a < l0 + tw + 6.0 && (py - ly).abs() < 15.0);
            if !hit { break; }
            ly += if up { -16.0 } else { 16.0 };
        }
        placed.push((l0, l0 + tw, ly));
        // 이름표가 막대에서 떨어지면 가는 선으로 잇는다
        let (bt, lb) = if up { (y(v), ly + 3.0) } else { (y(v), ly - 12.0) };
        if (bt - lb).abs() > 2.0 { let _ = write!(s, "<line x1=\"{cx:.1}\" x2=\"{cx:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{GRAY}\" stroke-width=\"1\"/>", if up { bt - 2.0 } else { bt + 2.0 }, lb); }
        let ax = match anchor { "end" => x(i) + bw, "start" => x(i), _ => cx };
        let _ = write!(s, "<text x=\"{ax:.1}\" y=\"{ly:.1}\" text-anchor=\"{anchor}\" fill=\"{INK}\" font-size=\"13\" font-weight=\"600\">{}</text>", note.replace('&', "&amp;"));
    }
    let mut low: Vec<usize> = (0..rows.len()).filter(|&i| rows[i].1 < 0.0 && rows[i].1.is_finite()).collect();
    low.sort_by(|&a, &b| rows[a].1.partial_cmp(&rows[b].1).unwrap());
    let mut picked: Vec<usize> = low.into_iter().take(marks).collect();
    picked.sort();
    let mut prev: Option<(f64, f64)> = None; // 앞 이름표 (x, y): 가까우면 한 줄 아래로
    for &i in &picked {
        let r = &rows[i];
        let mut ly = y(r.1) + 15.0;
        if let Some((px, py)) = prev { if x(i) - px < 80.0 && (ly - py).abs() < 15.0 { ly = py + 16.0; } }
        prev = Some((x(i), ly));
        let anchor = if x(i) > W - 70.0 { "end" } else if x(i) < L + 40.0 { "start" } else { "middle" };
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"{anchor}\" fill=\"{INK}\" font-size=\"13\" font-weight=\"600\">{} {:.dec$}{suffix}</text>", x(i) + bw / 2.0, ly, r.0, r.1);
    }
    // 가장 큰 상승이 가장 큰 하락보다 크면 그 막대 위에도 이름표(2026-11-30)
    if let Some(i) = (0..rows.len()).filter(|&i| rows[i].1.is_finite() && rows[i].1 > 0.0).max_by(|&a, &b| rows[a].1.partial_cmp(&rows[b].1).unwrap()) {
        if notes.is_empty() && rows[i].1 > -lo.min(0.0) {
            let anchor = if x(i) > W - 70.0 { "end" } else { "middle" };
            let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"{anchor}\" fill=\"{INK}\" font-size=\"13\" font-weight=\"600\">{} {plus}{:.dec$}{suffix}</text>", if anchor == "end" { x(i) + bw } else { x(i) + bw / 2.0 }, y(rows[i].1) - 6.0, rows[i].0, rows[i].1);
        }
    }
    let (first, last) = (rows[0].0, rows.last().unwrap().0);
    let _ = write!(s, "<text x=\"{lw:.1}\" y=\"{}\" fill=\"{INK}\" font-size=\"13\">{first}</text><text x=\"{:.1}\" y=\"{}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\">{last}</text>", H - 6.0, W - R, H - 6.0);
    // 가운데 10년 눈금(설계 검토 2026-12-15: 1971과 2015 사이 해를 셀 수 없다). 양 끝 글자와 겹치는 눈금은 건너뛴다
    if !neg.is_empty() {
        for (i, r) in rows.iter().enumerate().filter(|(_, r)| r.0 % 10 == 0) {
            let cx = x(i) + bw / 2.0;
            if cx - lw < 50.0 || W - R - cx < 70.0 { continue; }
            let _ = write!(s, "<text x=\"{cx:.1}\" y=\"{}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\">{}</text>", H - 6.0, r.0);
        }
    }
    s.push_str("</svg>");
    s
}

/// 해마다 수익률을 10%p 칸에 쌓은 상자(해 이름표). cols: (칸 아래 끝 소수, 해와 수익률 목록). mean 위치에 점선, near 안 해는 파랑(2026-12-09 S&P 500 연도별 수익률:
/// 평균 근처 해가 얼마나 드문가). 빨강은 손실 해(옅은 주황), 나머지는 옅은 회색. 칸 경계에 -40%…+60% 눈금.
pub fn yearbins(cols: &[(f64, Vec<(i32, f64)>)], w: f64, mean: f64, near: f64, title: &str, note: &str) -> String {
    let (bw, bh, gap) = (0.0, 16.0, 2.0);
    let _ = bw;
    let n = cols.len().max(1) as f64;
    let maxc = cols.iter().map(|c| c.1.len()).max().unwrap_or(1) as f64;
    let top = T + 48.0;
    let h = top + maxc * (bh + gap) + 34.0;
    let cw = (W - L - R) / n;
    let x0 = cols.first().map_or(0.0, |c| c.0);
    let xv = |v: f64| L + (v - x0) / w * cw;
    let base = top + maxc * (bh + gap);
    let mut s = format!("<svg viewBox=\"0 0 {W} {h:.0}\" width=\"{W}\" height=\"{h:.0}\" style=\"width:100%;max-width:560px;height:auto\" role=\"img\" xmlns=\"http://www.w3.org/2000/svg\" font-family=\"system-ui,sans-serif\" font-size=\"16\"><title>{}</title>",
        title.replace('&', "&amp;").replace('<', "&lt;"));
    let _ = write!(s, "<rect x=\"{L}\" y=\"{}\" width=\"12\" height=\"12\" fill=\"{BLUE}\"/><text x=\"{}\" y=\"{}\" fill=\"{INK}\" font-size=\"13\">{}</text>", T - 2.0, L + 18.0, T + 8.0, note.replace('&', "&amp;").replace('<', "&lt;"));
    // 평균 점선과 이름표(맨 위). 상자보다 먼저 그려 해 이름표를 긋지 않게(상자 사이 틈으로 보인다)
    let mx = xv(mean);
    let _ = write!(s, "<line x1=\"{mx:.1}\" x2=\"{mx:.1}\" y1=\"{:.1}\" y2=\"{base:.1}\" stroke=\"{INK}\" stroke-dasharray=\"4 3\"/><text x=\"{mx:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\" font-weight=\"600\">Average year +{:.1}%</text>",
        top - 14.0, top - 18.0, mean * 100.0);
    for (k, (lo, ys)) in cols.iter().enumerate() {
        let cx = L + k as f64 * cw;
        for (i, (y, r)) in ys.iter().enumerate() {
            let yy = base - (i as f64 + 1.0) * (bh + gap);
            let hit = (r - mean).abs() <= near;
            let (fill, ink) = if hit { (BLUE, "#ffffff") } else if *r < 0.0 { ("#fde3d7", INK) } else { (SHADE, INK) };
            let _ = write!(s, "<rect x=\"{:.1}\" y=\"{yy:.1}\" width=\"{:.1}\" height=\"{bh}\" rx=\"2\" fill=\"{fill}\"><title>{y}: {}{:.1}%</title></rect><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{ink}\" font-size=\"11\">{y}</text>",
                cx + 1.5, cw - 3.0, if *r >= 0.0 { "+" } else { "" }, r * 100.0, cx + cw / 2.0, yy + 12.0);
        }
        let _ = lo;
    }
    // 칸 경계 눈금
    for k in 0..=cols.len() {
        let v = x0 + k as f64 * w;
        let r = (v * 100.0).round();
        let lab = if r > 0.0 { format!("+{r:.0}%") } else { format!("{r:.0}%") };
        let _ = write!(s, "<line x1=\"{0:.1}\" x2=\"{0:.1}\" y1=\"{1:.1}\" y2=\"{2:.1}\" stroke=\"{3}\"/><text x=\"{0:.1}\" y=\"{4:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"11\">{lab}</text>",
            L + k as f64 * cw, base, base + 5.0, if r == 0.0 { INK } else { GRAY }, base + 18.0);
    }
    let _ = write!(s, "<line x1=\"{L}\" x2=\"{:.1}\" y1=\"{base:.1}\" y2=\"{base:.1}\" stroke=\"{GRAY}\"/>", W - R);
    let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"12\">Calendar-year return</text></svg>", L + (W - L - R) / 2.0, h - 2.0);
    s
}

#[cfg(test)]
mod yearbins_tests {
    #[test]
    fn yearbins_highlights_years_near_the_mean() {
        let cols = vec![(-0.1, vec![(2000, -0.09)]), (0.0, vec![]), (0.1, vec![(2004, 0.11), (2025, 0.18)])];
        let s = super::yearbins(&cols, 0.1, 0.10, 0.02, "t", "Within 2 points of the average");
        assert!(s.starts_with("<svg") && s.ends_with("</svg>"));
        assert!(s.contains("2004: +11.0%") && s.contains("#2563eb\"><title>2004")); // 평균 근처만 파랑
        assert!(s.contains("#fde3d7\"><title>2000")); // 손실 해
        assert!(s.contains("Average year +10.0%") && s.contains("+20%") && s.contains("-10%"));
    }
}

#[cfg(test)]
mod years_tests {
    #[test]
    fn years_colors_negative_and_marks_lowest() {
        let rows = vec![(2007, 5.0, false), (2008, -73.0, true), (2009, 12.0, true), (2025, -58.0, false)];
        let s = super::years(&rows, "K", 2, 0, 0, "t");
        assert_eq!(s.matches("#eb6834").count(), 2);
        assert!(s.contains("2008 -73K") && s.contains("2025 -58K"));
        assert_eq!(s.matches("recession</title>").count(), 2);
    }

    #[test]
    fn years_label_last_paints_recent_blue() {
        let rows = vec![(2003, 4.0, false), (2008, 12.0, true), (2025, 8.0, false), (2026, 4.0, false)];
        let s = super::years(&rows, "", 0, 2, 0, "t");
        assert!(s.contains(">2025: 8</text>") && s.contains(">2026: 4</text>"));
        assert_eq!(s.matches("fill=\"#2563eb\"><title>").count(), 2);
    }
}

#[cfg(test)]
mod fit_tests {
    #[test]
    fn fit_draws_both_lines_and_end_values() {
        let rows: Vec<(String, f64, f64)> = (0..24).map(|i| (format!("{}-{:02}", 2000 + i / 12, i % 12 + 1), 90.0 - i as f64, 92.0)).collect();
        let s = super::fit(&rows, "2000-12", ("Actual", "Expected"), "t");
        assert_eq!(s.matches("<polyline").count(), 2);
        assert!(s.contains(">67<") && s.contains(">92<") && s.contains("Expected"));
    }
}

/// 쌓은 막대: 시점마다 한 줄, 바탕(파랑) + 나머지(주황) = 전체. 예: 모기지 금리 = 10년 국채 금리 + 금리 차.
/// 두 몫이 같은 0에서 이어져 길이로 비교된다(Cleveland & McGill 1984). typical: 바탕 + 보통 차이 자리에 점선 눈금(그 차이였다면 전체가 어디였나).
/// rows: (이름, 바탕, 나머지). 값은 %p 단위 그대로 글자로(소수 둘째 자리).
/// 10년대 막대: 배당 포함 수익률(파랑 막대), 가격만(주황 세로 눈금, 막대 끝과의 틈이 배당 몫), 물가 뒤(검은 점). 값은 연 복리 소수.
/// (2026-12-09 S&P 연도별: 콜드 리드 '10년대 그림'. stack은 음수 가격(2000년대)을 못 그린다)
pub fn decades(rows: &[(String, f64, f64, Option<f64>)], title: &str) -> String {
    const ORANGE: &str = "#eb6834";
    let (lw, top, rh) = (78.0, T + 40.0, 40.0);
    let h = top + rh * rows.len() as f64 + 30.0;
    let lo = rows.iter().flat_map(|r| [r.1, r.2, r.3.unwrap_or(0.0)]).fold(0.0, f64::min);
    let hi = rows.iter().flat_map(|r| [r.1, r.2, r.3.unwrap_or(0.0)]).fold(0.0, f64::max);
    let (lo, hi) = ((lo * 50.0).floor() / 50.0 - if lo < 0.0 { 0.04 } else { 0.0 }, (hi * 50.0).ceil() / 50.0 + 0.02); // 2점 칸, 값 글자 자리(음수 합계는 왼쪽에)
    let x = |v: f64| lw + (v - lo) / (hi - lo) * (W - lw - 56.0);
    let mut s = format!("<svg viewBox=\"0 0 {W} {h:.0}\" width=\"{W}\" height=\"{h:.0}\" style=\"width:100%;max-width:560px;height:auto\" role=\"img\" xmlns=\"http://www.w3.org/2000/svg\" font-family=\"system-ui,sans-serif\" font-size=\"16\"><title>{}</title>",
        title.replace('&', "&amp;").replace('<', "&lt;"));
    // 범례(색만으로 말하지 않게 글자로)
    let _ = write!(s, "<rect x=\"{lw}\" y=\"{}\" width=\"12\" height=\"12\" fill=\"{BLUE}\"/><text x=\"{}\" y=\"{}\" fill=\"{INK}\" font-size=\"13\">With dividends</text>", T - 2.0, lw + 17.0, T + 8.0);
    let _ = write!(s, "<rect x=\"{}\" y=\"{}\" width=\"3\" height=\"16\" fill=\"{ORANGE}\"/><text x=\"{}\" y=\"{}\" fill=\"{INK}\" font-size=\"13\">Price only</text>", lw + 118.0, T - 4.0, lw + 126.0, T + 8.0);
    let _ = write!(s, "<circle cx=\"{}\" cy=\"{}\" r=\"5\" fill=\"#0f172a\"/><text x=\"{}\" y=\"{}\" fill=\"{INK}\" font-size=\"13\">After inflation</text>", lw + 216.0, T + 4.0, lw + 225.0, T + 8.0);
    let x0 = x(0.0);
    let _ = write!(s, "<line x1=\"{x0:.1}\" x2=\"{x0:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{INK}\"/>", top - 6.0, top + rh * rows.len() as f64);
    let step = if hi - lo > 0.2 { 0.05 } else { 0.02 };
    let mut g = (lo / step).ceil() * step;
    while g <= hi - 0.02 + 1e-9 {
        let xg = x(g);
        let _ = write!(s, "<text x=\"{xg:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"12\">{}{:.0}%</text>", top + rh * rows.len() as f64 + 16.0, if g > 1e-9 { "+" } else { "" }, if g.abs() < 1e-9 { 0.0 } else { g * 100.0 });
        if g.abs() > 1e-9 { let _ = write!(s, "<line x1=\"{xg:.1}\" x2=\"{xg:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{SHADE}\"/>", top - 6.0, top + rh * rows.len() as f64); }
        g += step;
    }
    for (k, (name, price, total, real)) in rows.iter().enumerate() {
        let y0 = top + k as f64 * rh;
        let _ = write!(s, "<text x=\"0\" y=\"{:.1}\" fill=\"#0f172a\" font-size=\"14\">{}</text>", y0 + 18.0, name.replace('&', "&amp;"));
        let (xp, xt) = (x(*price), x(*total));
        // 막대 = 배당 포함, 세로 눈금 = 가격만, 점 = 물가 뒤: 셋이 한 축 위에(음수 10년대도 같은 꼴. 계단 막대는 콜드 리드 R4가 헷갈린다고 했다)
        let _ = write!(s, "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"18\" fill=\"{BLUE}\"/>", xt.min(x0), y0 + 5.0, (xt - x0).abs().max(1.0));
        let _ = write!(s, "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"3\" height=\"28\" fill=\"{ORANGE}\"/>", xp - 1.5, y0);
        let left = real.map_or(xp.min(xt).min(x0), |r| x(r).min(xp).min(xt).min(x0) - 6.0);
        if *total < 0.0 { let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"#0f172a\" font-size=\"14\" font-weight=\"700\">{:.1}%</text>", left - 6.0, y0 + 19.0, total * 100.0); }
        else { let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"#0f172a\" font-size=\"14\" font-weight=\"700\">+{:.1}%</text>", xt.max(xp).max(x0) + 6.0, y0 + 19.0, total * 100.0); }
        if let Some(r) = real {
            let xr = x(*r);
            let _ = write!(s, "<circle cx=\"{xr:.1}\" cy=\"{:.1}\" r=\"5\" fill=\"#0f172a\" stroke=\"#fff\" stroke-width=\"2\"/>", y0 + 14.0);
        }
    }
    s.push_str("</svg>");
    s
}

/// 보유 기간 범위 막대: 줄마다 최악~최선(옅은 막대), 중앙값(진한 눈금), 마지막 해에 끝난 구간(파란 점), 아래 줄에 '손실 구간 k / m'.
/// 값은 % 단위. (2026-12-09 S&P 연도별: windows는 금리용이라 눈금이 1점 간격으로 뭉개졌다)
pub fn holds(rows: &[(String, f64, f64, f64, f64, usize, usize)], now_label: &str, title: &str) -> String {
    let (lw, top, rh) = (78.0, T + 44.0, 58.0);
    let h = top + rh * rows.len() as f64 + 26.0;
    let lo = rows.iter().map(|r| r.1).fold(0.0, f64::min);
    let hi = rows.iter().map(|r| r.2).fold(0.0, f64::max);
    let step = if hi - lo > 40.0 { 20.0 } else { 10.0 };
    let (lo, hi) = ((lo / step).floor() * step, (hi / step).ceil() * step);
    let x = |v: f64| lw + 34.0 + (v - lo) / (hi - lo) * (W - lw - 34.0 - 52.0);
    let mut s = format!("<svg viewBox=\"0 0 {W} {h:.0}\" width=\"{W}\" height=\"{h:.0}\" style=\"width:100%;max-width:560px;height:auto\" role=\"img\" xmlns=\"http://www.w3.org/2000/svg\" font-family=\"system-ui,sans-serif\" font-size=\"16\"><title>{}</title>",
        title.replace('&', "&amp;").replace('<', "&lt;"));
    let _ = write!(s, "<rect x=\"{lw}\" y=\"{}\" width=\"22\" height=\"10\" rx=\"5\" fill=\"{SHADE}\"/><text x=\"{}\" y=\"{}\" fill=\"{INK}\" font-size=\"13\">Worst to best run</text>", T - 1.0, lw + 27.0, T + 8.0);
    let _ = write!(s, "<rect x=\"{}\" y=\"{}\" width=\"3\" height=\"14\" fill=\"#0f172a\"/><text x=\"{}\" y=\"{}\" fill=\"{INK}\" font-size=\"13\">Median</text>", lw + 152.0, T - 3.0, lw + 160.0, T + 8.0);
    let _ = write!(s, "<circle cx=\"{}\" cy=\"{}\" r=\"6\" fill=\"{BLUE}\"/><text x=\"{}\" y=\"{}\" fill=\"{INK}\" font-size=\"13\">{}</text>", lw + 222.0, T + 4.0, lw + 232.0, T + 8.0, now_label.replace('&', "&amp;"));
    let bottom = top + rh * rows.len() as f64 - 14.0;
    let mut g = lo;
    while g <= hi + 1e-9 {
        let xg = x(g);
        let _ = write!(s, "<line x1=\"{xg:.1}\" x2=\"{xg:.1}\" y1=\"{:.1}\" y2=\"{bottom:.1}\" stroke=\"{}\"/>", top - 8.0, if g.abs() < 1e-9 { INK } else { SHADE });
        let _ = write!(s, "<text x=\"{xg:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"12\">{}{:.0}%</text>", bottom + 16.0, if g > 1e-9 { "+" } else { "" }, if g.abs() < 1e-9 { 0.0 } else { g });
        g += step;
    }
    let sg = |v: f64| format!("{}{:.1}%", if v > 0.0 { "+" } else { "" }, v);
    for (k, (name, w, b, med, now, neg, m)) in rows.iter().enumerate() {
        let y0 = top + k as f64 * rh;
        let _ = write!(s, "<text x=\"0\" y=\"{:.1}\" fill=\"#0f172a\" font-size=\"14\">{}</text>", y0 + 15.0, name.replace('&', "&amp;"));
        let (xw, xb) = (x(*w), x(*b));
        let _ = write!(s, "<rect x=\"{xw:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"12\" rx=\"6\" fill=\"{SHADE}\"/>", y0 + 4.0, (xb - xw).max(12.0));
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"12\" stroke=\"#fff\" stroke-width=\"4\" paint-order=\"stroke\">{}</text>", xw - 5.0, y0 + 14.0, sg(*w));
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"12\" stroke=\"#fff\" stroke-width=\"4\" paint-order=\"stroke\">{}</text>", xb + 5.0, y0 + 14.0, sg(*b));
        let xm = x(*med);
        let _ = write!(s, "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"3\" height=\"20\" fill=\"#0f172a\"/>", xm - 1.5, y0);
        let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"6\" fill=\"{BLUE}\" stroke=\"#fff\" stroke-width=\"2\"/>", x(*now), y0 + 10.0);
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"#0f172a\" font-size=\"12\" stroke=\"#fff\" stroke-width=\"4\" paint-order=\"stroke\">median {} · lost money in {neg} of {m} runs</text>", (xw + xb) / 2.0, y0 + 36.0, sg(*med));
    }
    s.push_str("</svg>");
    s
}

pub fn stack(rows: &[(String, f64, f64)], typical: Option<f64>, names: [&str; 2], title: &str) -> String {
    let (rh, top) = (46.0, 40.0);
    let h = top + rh * rows.len() as f64 + 40.0;
    let mut s = head(title).replacen(&format!("0 0 {W} {H}\" width=\"{W}\" height=\"{H}\""), &format!("0 0 {W} {h}\" width=\"{W}\" height=\"{h}\""), 1);
    let lw = 92.0; // 줄 이름 칸
    let max = rows.iter().map(|r| r.1 + r.2).fold(0.0, f64::max).max(rows.iter().map(|r| r.1 + typical.unwrap_or(0.0)).fold(0.0, f64::max));
    let x = |v: f64| lw + v / max * (W - lw - 64.0);
    let orange = "#eb6834";
    // 범례(색만으로 뜻을 말하지 않게 글자로)
    let _ = write!(s, "<rect x=\"{lw}\" y=\"8\" width=\"12\" height=\"12\" rx=\"2\" fill=\"{BLUE}\"/><text x=\"{:.1}\" y=\"19\" fill=\"{INK}\" font-size=\"14\">{}</text>", lw + 17.0, names[0].replace('&', "&amp;"));
    let lx = lw + 30.0 + names[0].len() as f64 * 7.6;
    let _ = write!(s, "<rect x=\"{lx:.1}\" y=\"8\" width=\"12\" height=\"12\" rx=\"2\" fill=\"{orange}\"/><text x=\"{:.1}\" y=\"19\" fill=\"{INK}\" font-size=\"14\">{}</text>", lx + 17.0, names[1].replace('&', "&amp;"));
    for (k, (name, base, gap)) in rows.iter().enumerate() {
        let y0 = top + k as f64 * rh;
        let last = k + 1 == rows.len();
        let _ = write!(s, "<text x=\"0\" y=\"{:.1}\" fill=\"{}\" font-size=\"14\"{}>{}</text>", y0 + 21.0, if last { "#0f172a" } else { INK }, if last { " font-weight=\"700\"" } else { "" }, name.replace('&', "&amp;"));
        let (xa, xb, xc) = (x(0.0), x(*base), x(base + gap));
        let _ = write!(s, "<rect x=\"{xa:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"24\" fill=\"{BLUE}\"/>", y0 + 4.0, (xb - xa - 1.0).max(0.0));
        let _ = write!(s, "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"24\" rx=\"3\" fill=\"{orange}\"/>", xb + 1.0, y0 + 4.0, (xc - xb - 1.0).max(0.0));
        // 몫 글자: 칸이 넓으면 안에 흰 글자, 좁으면 생략(전체 글자가 남는다)
        if xb - xa > 34.0 { let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"#fff\" font-size=\"13\">{base:.2}</text>", xa + 4.0, y0 + 21.0); } // 0.97처럼 짧은 막대도 값이 보이게(2026-11-18)
        if xc - xb > 40.0 { let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"#fff\" font-size=\"13\">+{gap:.2}</text>", xb + 6.0, y0 + 21.0); }
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"#0f172a\" font-size=\"15\" font-weight=\"700\">{:.2}%</text>", xc + 6.0, y0 + 21.0, base + gap);
        if let Some(t) = typical.filter(|_| last) {
            let xt = x(base + t);
            let _ = write!(s, "<line x1=\"{xt:.1}\" x2=\"{xt:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"#0f172a\" stroke-width=\"2\" stroke-dasharray=\"3 3\"/>", y0 + 1.0, y0 + 33.0);
            let _ = write!(s, "<text x=\"{xt:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"#0f172a\" font-size=\"13\">{:.2}% with the usual gap</text>", y0 + 50.0, base + t);
        }
    }
    s.push_str("</svg>");
    s
}

/// 층 막대: 시점마다 전체를 앞에서부터 몫(parts)으로 나누고 끝에 나머지. 줄마다 몫 값, 끝에 전체 %. 마지막 줄 굵게.
/// (2026-12-08 카드 금리 글: 카드 금리 = 프라임 + 손실(대손상각률) + 나머지. stack은 두 몫뿐이라 손실이 나머지에 섞였다)
pub fn layers(rows: &[(String, Vec<f64>)], names: &[String], title: &str) -> String {
    let (rh, top) = (46.0, 40.0);
    let h = top + rh * rows.len() as f64 + 16.0;
    let mut s = head(title).replacen(&format!("0 0 {W} {H}\" width=\"{W}\" height=\"{H}\""), &format!("0 0 {W} {h}\" width=\"{W}\" height=\"{h}\""), 1);
    // 줄 이름 칸: 가장 긴 이름에 맞춘다(2026-12-08 "June 2006"이 잘림)
    let lw = (rows.iter().map(|r| r.0.chars().count()).max().unwrap_or(4) as f64 * 8.2 + 10.0).max(64.0);
    let cols = [BLUE, "#94a3b8", "#eb6834", "#0f766e"];
    let max = rows.iter().map(|r| r.1.iter().sum::<f64>()).fold(0.0, f64::max);
    let x = |v: f64| lw + v / max * (W - lw - 70.0);
    let mut lx = lw;
    for (k, n) in names.iter().enumerate() {
        let _ = write!(s, "<rect x=\"{lx:.1}\" y=\"8\" width=\"12\" height=\"12\" rx=\"2\" fill=\"{}\"/><text x=\"{:.1}\" y=\"19\" fill=\"{INK}\" font-size=\"14\">{}</text>", cols[k % 4], lx + 17.0, n.replace('&', "&amp;"));
        lx += 34.0 + n.len() as f64 * 7.4;
    }
    for (k, (name, parts)) in rows.iter().enumerate() {
        let y0 = top + k as f64 * rh;
        let last = k + 1 == rows.len();
        let _ = write!(s, "<text x=\"0\" y=\"{:.1}\" fill=\"{}\" font-size=\"14\"{}>{}</text>", y0 + 21.0, if last { "#0f172a" } else { INK }, if last { " font-weight=\"700\"" } else { "" }, name.replace('&', "&amp;"));
        let mut acc = 0.0;
        for (j, v) in parts.iter().enumerate() {
            let (xa, xb) = (x(acc), x(acc + v.max(0.0)));
            let _ = write!(s, "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"24\" fill=\"{}\"/>", xa + if j > 0 { 1.0 } else { 0.0 }, y0 + 4.0, (xb - xa - 1.0).max(0.0), cols[j % 4]);
            if xb - xa > 38.0 { let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"#fff\" font-size=\"13\">{v:.2}</text>", xa + 5.0, y0 + 21.0); }
            acc += v.max(0.0);
        }
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"#0f172a\" font-size=\"15\" font-weight=\"700\">{:.2}%</text>", x(acc) + 6.0, y0 + 21.0, parts.iter().sum::<f64>());
    }
    s.push_str("</svg>");
    s
}

/// 격자: 줄 = 금리, 칸 = 집값 변화. 칸마다 월 상환액이 월 소득에서 차지하는 몫(%), line을 넘으면 주황, 아래면 파랑(진하기는 line에서 먼 정도).
/// 지금 칸(now_row, 0% 변화)은 굵은 테두리. 독자가 "무엇이 얼마나 움직여야 하나"를 한 장에서 찾게(세 길: 금리·집값·소득).
pub fn grid(rates: &[f64], changes: &[f64], cells: &[Vec<f64>], line: f64, now: Option<(usize, usize)>, title: &str) -> String {
    let (lw, top, cw, ch) = (64.0, 46.0, ((W - 64.0 - 8.0) / changes.len() as f64).min(84.0), 34.0);
    let h = top + ch * rates.len() as f64 + 34.0;
    let mut s = head(title).replacen(&format!("0 0 {W} {H}\" width=\"{W}\" height=\"{H}\""), &format!("0 0 {W} {h}\" width=\"{W}\" height=\"{h}\""), 1);
    let _ = write!(s, "<text x=\"{lw}\" y=\"16\" fill=\"{INK}\" font-size=\"13\">Home price vs. today →</text><text x=\"0\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">Rate</text>", top - 8.0);
    for (j, c) in changes.iter().enumerate() {
        let lab = if c.abs() < 1e-9 { "Today".to_string() } else { format!("{}{}", if *c > 0.0 { "+" } else { "" }, pct(*c)) };
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\">{lab}</text>", lw + cw * (j as f64 + 0.5), top - 8.0);
    }
    for (i, r) in rates.iter().enumerate() {
        let y0 = top + i as f64 * ch;
        let _ = write!(s, "<text x=\"0\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"14\">{r:.2}%</text>", y0 + 22.0);
        for (j, v) in cells[i].iter().enumerate() {
            let x0 = lw + j as f64 * cw;
            let d = ((v - line).abs() / 0.12).min(1.0);
            let fill = if *v > line { format!("rgba(235,104,52,{:.2})", 0.15 + 0.6 * d) } else { format!("rgba(37,99,235,{:.2})", 0.12 + 0.55 * d) };
            let ink = if d > 0.6 { "#fff" } else { "#0f172a" };
            let _ = write!(s, "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"{fill}\"/>", x0 + 1.0, y0 + 1.0, cw - 2.0, ch - 2.0);
            let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{ink}\" font-size=\"14\">{}</text>", x0 + cw / 2.0, y0 + 22.0, pct(*v));
            if now == Some((i, j)) {
                let _ = write!(s, "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"none\" stroke=\"#0f172a\" stroke-width=\"2.5\"/>", x0 + 1.5, y0 + 1.5, cw - 3.0, ch - 3.0);
            }
        }
    }
    let _ = write!(s, "<text x=\"{lw}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">Orange: payment above {} of income. Blue: below.</text></svg>", h - 10.0, pct(line));
    s
}

/// 절약 곡선: 가로 = 금리가 얼마나 내리나(%p), 세로 = 같은 대출의 월 상환액이 얼마나 줄어드나($).
/// 선 위에 이름 붙은 점(예: 차이가 보통으로, 0.5%p, 1%p)을 찍어 "어느 쪽이 더 크나"를 위치로 견준다(Cleveland & McGill 1984).
/// 첫 점(마크의 첫 번째)은 파랑으로 강조. pts: (하락 %p, 월 절약 $), marks: (이름, 하락 %p, 월 절약 $)
pub fn savings(pts: &[(f64, f64)], marks: &[(String, f64, f64)], now_rate: f64, title: &str) -> String {
    let (x0, x1) = (0.0, pts.last().map_or(1.0, |p| p.0));
    let ymax = pts.iter().map(|p| p.1).fold(0.0, f64::max);
    let step = if ymax > 300.0 { 100.0 } else { 50.0 };
    let ytop = (ymax / step).ceil() * step;
    let (l, r, t, b) = (54.0, 20.0, 18.0, 46.0);
    let x = |v: f64| l + (v - x0) / (x1 - x0) * (W - l - r);
    let y = |v: f64| t + (ytop - v) / ytop * (H - t - b);
    let mut s = head(title);
    let mut v = 0.0;
    while v <= ytop + 1e-9 {
        let _ = write!(s, "<line x1=\"{l}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"#eef2f7\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\">${}</text>", W - r, y(v), y(v), l - 6.0, y(v) + 4.0, v);
        v += step;
    }
    // 가로 눈금: 하락폭과 그때의 금리
    // 눈금은 정수 금리 자리에(7.11, 6.61 같은 눈금은 읽기 어려웠다, 2026-11-18). 하락폭이 1%p 미만이면 예전처럼 0.5%p 간격
    if x1 >= 1.0 {
        let mut r0 = now_rate.floor();
        while now_rate - r0 <= x1 + 1e-9 {
            let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\">{r0:.0}%</text>", x(now_rate - r0), H - b + 18.0);
            r0 -= 1.0;
        }
    } else {
        let mut d = 0.0;
        while d <= x1 + 1e-9 {
            let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\">{:.2}%</text>", x(d), H - b + 18.0, now_rate - d);
            d += 0.5;
        }
    }
    let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\">Mortgage rate (now {now_rate:.2}%) →</text>", (l + W - r) / 2.0, H - 6.0);
    let line: Vec<String> = pts.iter().map(|p| format!("{:.1},{:.1}", x(p.0), y(p.1))).collect();
    let _ = write!(s, "<polyline points=\"{}\" fill=\"none\" stroke=\"{GRAY}\" stroke-width=\"2\"/>", line.join(" "));
    for (k, (name, dx, sv)) in marks.iter().enumerate() {
        let (cx, cy) = (x(*dx), y(*sv));
        let c = if k == 0 { BLUE } else { INK };
        let _ = write!(s, "<circle cx=\"{cx:.1}\" cy=\"{cy:.1}\" r=\"6\" fill=\"{c}\"/>");
        // 강조 점은 선 위 왼쪽, 나머지는 선 아래 오른쪽: 점들이 가까워도 글자가 겹치지 않게(2026-11-10 휴대폰 확인)
        let (anchor, tx, ty) = if k == 0 { ("end", cx - 12.0, cy - 30.0) } else if cx > W - 130.0 { ("end", cx - 14.0, cy + 2.0) } else { ("start", cx + 12.0, cy + 22.0) }; // 오른쪽 끝 이름표가 잘렸다
        let _ = write!(s, "<text x=\"{tx:.1}\" y=\"{ty:.1}\" text-anchor=\"{anchor}\" fill=\"{c}\" font-size=\"15\" font-weight=\"700\">${:.0} a month</text><text x=\"{tx:.1}\" y=\"{:.1}\" text-anchor=\"{anchor}\" fill=\"{c}\" font-size=\"13\">{}</text>",
                       sv, ty + 16.0, name.replace('&', "&amp;"));
    }
    s.push_str("</svg>");
    s
}

/// 옮겨 가는 점(shift): 줄마다 처음 값(빈 점) → 고친 값(채운 점), 뒤에 과거 오차로 본 범위(옅은 띠), 기준선 하나(점선).
/// 두 추정이 고치면 한곳으로 모이는지(또는 갈라지는지)를 한 축 위에서 본다. rows: (이름, 처음, 고친 값, 범위 아래, 위), 단위 %
pub fn shift(rows: &[(String, f64, f64, f64, f64)], refv: f64, ref_label: &str, show_range: bool, title: &str) -> String {
    // 범위 띠는 선택(--range): 두 회차 독자 넷이 띠를 '못 믿을 값'으로 읽었다(2026-11-11)
    let lo = rows.iter().map(|r| if show_range { r.3.min(r.1) } else { r.1.min(r.2) }).fold(refv, f64::min);
    let hi = rows.iter().map(|r| if show_range { r.4.max(r.1) } else { r.1.max(r.2) }).fold(refv, f64::max);
    let (x0, x1) = ((lo * 2.0).floor() / 2.0, (hi * 2.0).ceil() / 2.0);
    let (l, r) = (20.0, 20.0);
    let x = |v: f64| l + (v - x0) / (x1 - x0).max(1e-9) * (W - l - r);
    let top = 62.0;
    let gap = (H - top - 40.0) / rows.len().max(1) as f64;
    // 기준 점선이 글자를 가로지르지 않게 글자 뒤에 흰 테두리(2026-11-11 휴대폰 확인)
    const HALO: &str = "stroke=\"#fff\" stroke-width=\"4\" paint-order=\"stroke\"";
    let mut s = head(title);
    let _ = write!(s, "<defs><marker id=\"shift-arrow\" viewBox=\"0 0 10 10\" refX=\"8\" refY=\"5\" markerWidth=\"6\" markerHeight=\"6\" orient=\"auto\"><path d=\"M0,0L10,5L0,10z\" fill=\"{BLUE}\"/></marker></defs>");
    // 범례: 빈 점·화살표·채운 점·띠가 무엇인지 그림 안에서(2026-11-11 콜드 리드 두 독자: 범례가 없어 기호를 추측했다)
    let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"14\" r=\"5\" fill=\"#fff\" stroke=\"{GRAY}\" stroke-width=\"2\"/><text x=\"{:.1}\" y=\"19\" fill=\"{INK}\" font-size=\"14\">first fill</text><circle cx=\"{:.1}\" cy=\"14\" r=\"6\" fill=\"{BLUE}\"/><text x=\"{:.1}\" y=\"19\" fill=\"{INK}\" font-size=\"14\">after its usual miss</text>",
                   l + 6.0, l + 16.0, l + 98.0, l + 109.0);
    if show_range {
        let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"14\" y2=\"14\" stroke=\"{SHADE}\" stroke-width=\"10\" stroke-linecap=\"round\"/><text x=\"{:.1}\" y=\"19\" fill=\"{INK}\" font-size=\"14\">past misses</text>", l + 280.0, l + 300.0, l + 310.0);
    }
    let mut v = x0;
    while v <= x1 + 1e-9 {
        let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{top}\" y2=\"{:.1}\" stroke=\"#eef2f7\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\">{v:.1}%</text>", x(v), x(v), H - 34.0, x(v), H - 16.0);
        v += 0.5;
    }
    let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{INK}\" stroke-dasharray=\"4 4\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\">{} {refv:.2}%</text>",
                   x(refv), x(refv), top - 8.0, H - 34.0, x(refv), top - 12.0, ref_label.replace('&', "&amp;"));
    // 값 글자는 기준선 한쪽에만: 기준선보다 크면 오른쪽으로, 작으면 왼쪽으로 펼친다(가운데 정렬은 선을 가로질렀다, 2026-11-11 휴대폰 확인)
    let side = |v: f64, at: f64| if v >= refv { ("start", (at - 6.0).max(x(refv) + 5.0)) } else { ("end", (at + 6.0).min(x(refv) - 5.0)) };
    for (i, (name, raw, fixed, rlo, rhi)) in rows.iter().enumerate() {
        let y = top + gap * (i as f64 + 0.62);
        let _ = write!(s, "<text x=\"{l}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"14\" font-weight=\"600\" {HALO}>{}</text>", y - 30.0, name.replace('&', "&amp;"));
        if show_range { let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{y:.1}\" y2=\"{y:.1}\" stroke=\"{SHADE}\" stroke-width=\"10\" stroke-linecap=\"round\"><title>past range {rlo:.2}% to {rhi:.2}%</title></line>", x(*rlo), x(*rhi)); }
        let dir = if fixed >= raw { 1.0 } else { -1.0 };
        let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{y:.1}\" y2=\"{y:.1}\" stroke=\"{BLUE}\" stroke-width=\"2\" marker-end=\"url(#shift-arrow)\"/>", x(*raw) + dir * 7.0, x(*fixed) - dir * 8.0);
        let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{y:.1}\" r=\"6\" fill=\"#fff\" stroke=\"{GRAY}\" stroke-width=\"2\"><title>as filled {raw:.2}%</title></circle>", x(*raw));
        let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{y:.1}\" r=\"7\" fill=\"{BLUE}\"><title>corrected {fixed:.2}%</title></circle>", x(*fixed));
        // 고친 값은 점 위, 처음 값은 점 아래: 0.1%p(약 20px) 떨어져도 글자가 겹치지 않게
        let ((fa, fx), (ra, rx)) = (side(*fixed, x(*fixed)), side(*raw, x(*raw)));
        let _ = write!(s, "<text x=\"{fx:.1}\" y=\"{:.1}\" text-anchor=\"{fa}\" fill=\"{BLUE}\" font-size=\"15\" font-weight=\"700\" {HALO}>{fixed:.1}%</text><text x=\"{rx:.1}\" y=\"{:.1}\" text-anchor=\"{ra}\" fill=\"{INK}\" font-size=\"14\" {HALO}>{raw:.2}% first fill</text>",
                       y - 13.0, y + 24.0);
    }
    s.push_str("</svg>");
    s
}

/// 계절 칸(season): 품목마다 한 줄, 기준 달 뒤 몇 달을 칸으로. 칸 값은 기준 달 대비 변화(추세를 걷은 중앙값, %).
/// 내린 칸은 파랑이 진할수록 많이 내린 것, 오른 칸은 옅은 회색. 줄마다 가장 싼 달에 테두리. rows: (이름, [값…]), cols: 칸 이름
pub fn season(rows: &[(String, Vec<f64>)], cols: &[&str], note: &str, title: &str) -> String {
    // note: 칸 값이 무엇인지 그림 위 한 줄(2026-11-11 콜드 리드 두 독자: '10월 대비'인 줄 그림만 봐서는 몰랐다)
    let (left, top, rr) = (118.0, if note.is_empty() { 40.0 } else { 66.0 }, 12.0);
    let cw = (W - left - rr) / cols.len().max(1) as f64;
    let ch = 34.0;
    let h = top + ch * rows.len() as f64 + 28.0;
    let mut s = head(title).replacen(&format!("0 0 {W} {H}\" width=\"{W}\" height=\"{H}\""), &format!("0 0 {W} {h}\" width=\"{W}\" height=\"{h}\""), 1);
    let lo = rows.iter().flat_map(|r| r.1.iter().copied()).fold(0.0, f64::min);
    if !note.is_empty() {
        let _ = write!(s, "<text x=\"{:.1}\" y=\"20\" fill=\"{INK}\" font-size=\"14\">{}</text>", 8.0, note.replace('&', "&amp;"));
    }
    for (j, c) in cols.iter().enumerate() {
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"14\" font-weight=\"600\">{}</text>", left + cw * (j as f64 + 0.5), top - 12.0, c);
    }
    for (i, (name, vals)) in rows.iter().enumerate() {
        let y = top + ch * i as f64;
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"14\">{}</text>", left - 8.0, y + ch / 2.0 + 5.0, name.replace('&', "&amp;"));
        // 가장 싼 달: 최솟값과 0.05%p 안쪽이면 같이 표시(반올림하면 같은 두 칸 중 하나만 테두리면 헷갈린다, 2026-11-12 콜드 리드)
        let min = vals.iter().copied().fold(f64::MAX, f64::min);
        let is_best = |v: f64| v < 0.0 && v - min < 0.05;
        for (j, v) in vals.iter().enumerate() {
            let x = left + cw * j as f64;
            // 내린 정도를 같은 파랑의 진하기로(한 색상 단계, 0이 흰색에 가깝게)
            let a = if *v < 0.0 { 0.12 + 0.78 * (v / lo.min(-1e-9)).min(1.0) } else { 0.0 };
            let fill = if *v < 0.0 { format!("fill=\"{BLUE}\" fill-opacity=\"{a:.2}\"") } else { "fill=\"#f1f5f9\"".to_string() };
            let ink = if a > 0.5 { "#fff" } else { INK };
            let _ = write!(s, "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"4\" {fill} stroke=\"#fff\" stroke-width=\"2\"><title>{} {}: {:+.1}%</title></rect>", x, y, cw, ch, name, cols[j], v);
            if is_best(*v) {
                let _ = write!(s, "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"4\" fill=\"none\" stroke=\"#0f172a\" stroke-width=\"2\"/>", x + 2.0, y + 2.0, cw - 4.0, ch - 4.0);
            }
            let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{ink}\" font-size=\"14\" font-weight=\"{}\">{}{:.1}%</text>", x + cw / 2.0, y + ch / 2.0 + 5.0, if is_best(*v) { 700 } else { 400 }, if *v > 0.0 { "+" } else { "" }, v);
        }
    }
    s.push_str("</svg>");
    s
}

/// 손익분기(breakeven): 펀드마다 '금리가 그대로였을 때보다 몇 달러 앞서거나 뒤처지나'(가로 년). 0선을 지나는 해에 점과 이름표.
/// rows: (이름, 손익분기 년, [(년, 차이 달러)])
pub fn breakeven(rows: &[(String, Option<f64>, Vec<(f64, f64)>)], note: &str, title: &str) -> String {
    // note: 시작 금액·무엇과 견주는지 그림 위 한 줄(2026-11-13 콜드 리드: 세로축 달러의 기준이 안 보였다)
    // 범례: 펀드마다 한 줄(색 점 + 이름 + 손익분기 해). 점 옆 긴 이름표는 서로 겹쳤다(2026-11-13)
    let legend = rows.len() as f64 * 20.0;
    let (l, r, t, b) = (58.0, 20.0, if note.is_empty() { 24.0 } else { 44.0 } + legend, 40.0);
    let x1 = rows.iter().flat_map(|r| r.2.last().map(|p| p.0)).fold(1.0, f64::max);
    let lo = rows.iter().flat_map(|r| r.2.iter().map(|p| p.1)).fold(0.0, f64::min);
    let hi = rows.iter().flat_map(|r| r.2.iter().map(|p| p.1)).fold(0.0, f64::max);
    let step = [100.0, 200.0, 250.0, 500.0, 1000.0].into_iter().find(|s| (hi - lo) / s <= 6.0).unwrap_or(2000.0);
    let (y0, y1) = ((lo / step).floor() * step, (hi / step).ceil() * step);
    let x = |v: f64| l + v / x1 * (W - l - r);
    let y = |v: f64| t + (y1 - v) / (y1 - y0).max(1e-9) * (H - t - b);
    let mut s = head(title);
    if !note.is_empty() {
        let _ = write!(s, "<text x=\"8\" y=\"20\" fill=\"{INK}\" font-size=\"14\">{}</text>", note.replace('&', "&amp;"));
    }
    let shades_l = ["#93c5fd", BLUE, "#1e3a8a"];
    for (i, (name, be, _)) in rows.iter().enumerate() {
        let yy = if note.is_empty() { 18.0 } else { 40.0 } + 20.0 * i as f64;
        let c = shades_l[i.min(2)];
        let tail = be.map(|v| format!(": even in {v:.1} years")).unwrap_or_default();
        let _ = write!(s, "<circle cx=\"14\" cy=\"{:.1}\" r=\"5\" fill=\"{c}\"/><text x=\"24\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"14\"><tspan fill=\"{c}\" font-weight=\"700\">{}</tspan>{tail}</text>", yy - 4.0, yy + 1.0, name.replace('&', "&amp;"));
    }
    let mut v = y0;
    while v <= y1 + 1e-9 {
        let lab = if v > 0.0 { format!("+${v:.0}") } else if v < 0.0 { format!("-${:.0}", -v) } else { "$0".into() };
        let _ = write!(s, "<line x1=\"{l}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\">{lab}</text>", W - r, y(v), y(v), if v.abs() < 1e-9 { INK } else { "#eef2f7" }, l - 6.0, y(v) + 4.0);
        v += step;
    }
    let tick = if x1 > 12.0 { 5.0 } else { 2.0 };
    let mut yr = 0.0;
    while yr <= x1 + 1e-9 {
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\">{}</text>", x(yr), H - b + 18.0, if yr == 0.0 { "now".to_string() } else { format!("{yr:.0}") });
        yr += tick;
    }
    let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\">years from now</text>", (l + W - r) / 2.0, H - 6.0);
    let shades = ["#93c5fd", BLUE, "#1e3a8a"];
    for (i, (name, be, pts)) in rows.iter().enumerate() {
        let c = shades[i.min(2)];
        let line: Vec<String> = pts.iter().map(|p| format!("{:.1},{:.1}", x(p.0), y(p.1))).collect();
        let _ = write!(s, "<polyline points=\"{}\" fill=\"none\" stroke=\"{c}\" stroke-width=\"2.5\"><title>{}</title></polyline>", line.join(" "), name.replace('&', "&amp;"));
        if let Some(bx) = be.filter(|v| *v <= x1) {
            let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"5\" fill=\"{c}\"/>", x(bx), y(0.0));
        }
    }
    s.push_str("</svg>");
    s
}

/// 따라잡기 그림(2026-11-15, 채권 펀드 재작성): 하락마다 한 줄, 같은 가로축(년)에 '금리 그대로였을 경로'를 다시 넘기까지 걸린 해(막대)와
/// 그 시작 금리의 듀레이션(손익분기 규칙이 말하는 해, 주황 눈금). 아직 못 넘은 하락은 파랑 막대 '지금까지'. 규칙이 실제보다 느렸나를 위치로(B5)
pub fn catchup(rows: &[(String, f64, f64, bool)], title: &str) -> String {
    let row = 26.0;
    let leg = 42.0;
    let h = T + leg + rows.len() as f64 * row + B + 8.0;
    let max = rows.iter().map(|r| r.1.max(r.2)).fold(1.0, f64::max);
    let xmax = (max / 2.0).ceil() * 2.0;
    let l = rows.iter().map(|r| r.0.chars().count()).max().map(|n| n as f64 * 7.6 + 14.0).unwrap_or(52.0).max(52.0);
    let r = 70.0;
    let x = |v: f64| l + v / xmax * (W - l - r);
    let mut s = head(title).replacen(&format!("0 0 {W} {H}\" width=\"{W}\" height=\"{H}\""), &format!("0 0 {W} {h}\" width=\"{W}\" height=\"{h}\""), 1);
    let _ = write!(s, "<rect x=\"{l}\" y=\"{:.1}\" width=\"18\" height=\"10\" rx=\"2\" fill=\"{GRAY}\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">Years to catch up</text><line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"#ea580c\" stroke-width=\"3\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">Duration rule</text>",
                   T + 2.0, l + 24.0, T + 11.0, l + 160.0, l + 160.0, T, T + 13.0, l + 168.0, T + 11.0);
    let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">Year of the high · 7-year yield then</text>", 2.0, T + 31.0);
    let top = T + leg;
    let mut v = 0.0;
    while v <= xmax + 1e-9 {
        let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{top}\" y2=\"{:.1}\" stroke=\"#eef2f7\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\">{}</text>",
                       x(v), x(v), h - B, x(v), h - B + 16.0, if v == 0.0 { "0".to_string() } else { format!("{v} yrs") });
        v += 2.0;
    }
    for (k, (name, yrs, dur, done)) in rows.iter().enumerate() {
        let y = top + k as f64 * row + 6.0;
        let (c, lab) = if *done { (GRAY, format!("{yrs:.1} yrs")) } else { (BLUE, format!("{yrs:.1} so far")) };
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"14\">{}</text><rect x=\"{l}\" y=\"{y:.1}\" width=\"{:.1}\" height=\"12\" rx=\"2\" fill=\"{c}\"/><line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"#ea580c\" stroke-width=\"3\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{}\" font-size=\"13\"{}>{lab}</text>",
                       l - 8.0, y + 11.0, name.replace('&', "&amp;"), (x(*yrs) - l).max(2.0), x(*dur), x(*dur), y - 3.0, y + 15.0,
                       if (dur - yrs).abs() < 0.9 || yrs > dur { x(yrs.max(*dur)) + 6.0 } else { x(*yrs) + 6.0 }, y + 11.0, if *done { INK } else { BLUE }, if *done { "" } else { " font-weight=\"600\"" });
    }
    s.push_str("</svg>");
    s
}

/// 폭 그림: 줄마다 n개의 동그라미(지표 하나에 하나). 침체마다 시작 달에 이미 꺾인 수(진한 회색)와 3달 뒤까지 꺾인 수(연한 주황),
/// 맨 위 '지금' 줄은 파랑. "지난 침체는 시작할 때 몇 개가 꺾여 있었나"와 지금을 같은 칸 수로 센다(그림문자, Haroz 외 2015)
pub fn breadth(rows: &[(String, usize, Option<usize>, bool)], n: usize, names: [&str; 2], title: &str) -> String {
    const LIGHT: &str = "#f6b89c";
    let (rh, top, left) = (34.0, 48.0, 92.0);
    let h = top + rh * rows.len() as f64 + 8.0;
    let mut s = head(title).replacen(&format!("0 0 {W} {H}\" width=\"{W}\" height=\"{H}\""), &format!("0 0 {W} {h}\" width=\"{W}\" height=\"{h}\""), 1);
    let mut lx = left;
    for (c, nm) in [INK, LIGHT].iter().zip(names) {
        let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"18\" r=\"7\" fill=\"{c}\"/><text x=\"{:.1}\" y=\"23\" fill=\"{INK}\" font-size=\"14\">{}</text>", lx + 7.0, lx + 19.0, nm.replace('&', "&amp;"));
        lx += 19.0 + nm.chars().count() as f64 * 7.6 + 18.0;
    }
    let gap = ((W - left - R) / n.max(1) as f64).min(40.0);
    for (k, (lab, now, later, is_now)) in rows.iter().enumerate() {
        let y = top + rh * k as f64 + rh / 2.0;
        let ink = if *is_now { BLUE } else { INK };
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{ink}\" font-size=\"14\"{}>{}</text>", left - 14.0, y + 5.0, if *is_now { " font-weight=\"600\"" } else { "" }, lab.replace('&', "&amp;"));
        for i in 0..n {
            let fill = if i < *now { if *is_now { BLUE } else { INK } } else if later.map_or(false, |l| i < l) { LIGHT } else { "#fff" };
            let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{y:.1}\" r=\"10\" fill=\"{fill}\" stroke=\"#cbd5e1\" stroke-width=\"1.5\"/>", left + gap * i as f64 + gap / 2.0);
        }
    }
    s.push_str("</svg>");
    s
}

#[cfg(test)]
mod breadth_test {
    #[test]
    fn breadth_fills_now_and_later_circles() {
        let rows = vec![("Now".to_string(), 1, None, true), ("2008".to_string(), 1, Some(3), false)];
        let svg = super::breadth(&rows, 6, ["At the start", "Three months in"], "t");
        assert_eq!(svg.matches("r=\"10\"").count(), 12);
        assert_eq!(svg.matches("#f6b89c").count(), 1 + 2); // 범례 1 + 2008년 줄 2개
        assert!(svg.ends_with("</svg>"));
    }
}

/// 경주 그림: 예측마다 평균 오차 막대 하나(작은 쪽이 위), 가장 작은 막대만 파랑. "어느 짐작이 가장 덜 빗나갔나"를 길이로(B5)
pub fn race(rows: &[(String, f64)], unit: &str, title: &str) -> String {
    let mut r: Vec<&(String, f64)> = rows.iter().collect();
    r.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
    let row = 46.0;
    let h = T + r.len() as f64 * row + 8.0;
    let mut s = head(title).replacen(&format!("0 0 {W} {H}\" width=\"{W}\" height=\"{H}\""), &format!("0 0 {W} {h}\" width=\"{W}\" height=\"{h}\""), 1);
    let max = r.iter().map(|x| x.1).fold(0.0, f64::max).max(1e-9);
    let (x0, x1) = (16.0, W - R - 70.0);
    for (k, (name, v)) in r.iter().enumerate() {
        let y = T + k as f64 * row;
        let w = (v / max * (x1 - x0)).max(2.0);
        let fill = if k == 0 { BLUE } else { GRAY };
        let _ = write!(s, "<text x=\"{x0}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"14\">{}</text><rect x=\"{x0}\" y=\"{:.1}\" width=\"{w:.1}\" height=\"14\" rx=\"3\" fill=\"{fill}\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{}\" font-size=\"14\" font-weight=\"600\">{v:.1}{unit}</text>",
            y + 13.0, name.replace('&', "&amp;"), y + 19.0, x0 + w + 6.0, y + 31.0, if k == 0 { BLUE } else { INK });
    }
    s.push_str("</svg>");
    s
}

#[cfg(test)]
mod race_test {
    #[test]
    fn race_sorts_and_highlights_smallest() {
        let svg = super::race(&[("B".into(), 2.4), ("A".into(), 1.7)], " pts", "t");
        let (a, b) = (svg.find(">A<").unwrap(), svg.find(">B<").unwrap());
        assert!(a < b && svg.contains("1.7 pts") && svg.matches("#2563eb").count() >= 2);
    }
}

/// 사다리 그림: 깊이마다 한 줄, 지난 하락 중 그 깊이까지 간 수(막대 길이 = 몫)와 "k of n". 지금 하락이 이미 지난 깊이는 파랑.
/// "이만큼 빠졌을 때 더 깊어진 적이 얼마나 되나"를 위에서 아래로 줄어드는 막대로(B5)
pub fn ladder(rows: &[(String, usize, bool)], n: usize, title: &str) -> String {
    let row = 46.0;
    let h = T + rows.len() as f64 * row + 8.0;
    let mut s = head(title).replacen(&format!("0 0 {W} {H}\" width=\"{W}\" height=\"{H}\""), &format!("0 0 {W} {h}\" width=\"{W}\" height=\"{h}\""), 1);
    let (x0, x1) = (16.0, W - R - 92.0);
    for (k, (name, c, now)) in rows.iter().enumerate() {
        let y = T + k as f64 * row;
        let w = (*c as f64 / n.max(1) as f64 * (x1 - x0)).max(2.0);
        let (fill, ink) = if *now { (BLUE, BLUE) } else { (GRAY, INK) };
        let _ = write!(s, "<text x=\"{x0}\" y=\"{:.1}\" fill=\"{ink}\" font-size=\"14\">{}</text><rect x=\"{x0}\" y=\"{:.1}\" width=\"{w:.1}\" height=\"14\" rx=\"3\" fill=\"{fill}\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{ink}\" font-size=\"14\" font-weight=\"600\">{c} of {n}</text>",
            y + 13.0, name.replace('&', "&amp;"), y + 19.0, x0 + w + 6.0, y + 31.0);
    }
    s.push_str("</svg>");
    s
}

#[cfg(test)]
mod ladder_test {
    #[test]
    fn ladder_marks_reached_rungs_blue() {
        let rows = vec![("Fell 5% or more".to_string(), 74, true), ("10% or more".to_string(), 26, false)];
        let svg = super::ladder(&rows, 74, "t");
        assert!(svg.contains("74 of 74") && svg.contains("26 of 74"));
        assert_eq!(svg.matches("fill=\"#2563eb\"").count(), 3); // 파랑 줄의 이름·막대·값
        assert!(svg.ends_with("</svg>"));
    }
}

/// 운명 그림: 깊이마다 한 묶음, 그 깊이를 찍은 해를 연도 칸으로 늘어놓고 손실로 끝난 해는 진한 칸, 이익으로 끝난 해는 옅은 칸,
/// 짚을 해(highlight)는 파랑 테두리. "이만큼 빠진 해가 결국 어떻게 끝났나"를 숫자 대신 실제 해로(2026-12-11 T59 손실 해)
pub fn fates(rows: &[(String, Vec<(i32, bool)>)], highlight: &[i32], names: [&str; 2], title: &str) -> String {
    let (tw, th, gap, x0) = (40.0, 22.0, 4.0, 16.0);
    let per = ((W - x0 - R + gap) / (tw + gap)).floor().max(1.0) as usize;
    let lines: Vec<usize> = rows.iter().map(|r| (r.1.len() + per - 1) / per.max(1)).collect();
    let top = 44.0;
    let h = top + rows.iter().zip(&lines).map(|(_, n)| 30.0 + *n as f64 * (th + gap) + 12.0).sum::<f64>();
    let mut s = head(title).replacen(&format!("0 0 {W} {H}\" width=\"{W}\" height=\"{H}\""), &format!("0 0 {W} {h}\" width=\"{W}\" height=\"{h}\""), 1);
    let mut lx = x0;
    for (fill, nm) in [INK, SHADE].iter().zip(names) {
        let _ = write!(s, "<rect x=\"{lx:.1}\" y=\"10\" width=\"14\" height=\"14\" rx=\"3\" fill=\"{fill}\"/><text x=\"{:.1}\" y=\"22\" fill=\"{INK}\" font-size=\"14\">{}</text>", lx + 20.0, nm.replace('&', "&amp;"));
        lx += 20.0 + nm.chars().count() as f64 * 7.4 + 18.0;
    }
    let mut y = top;
    for ((lab, yrs), n) in rows.iter().zip(&lines) {
        let _ = write!(s, "<text x=\"{x0}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"14\" font-weight=\"600\">{}</text>", y + 18.0, lab.replace('&', "&amp;"));
        for (k, (yr, down)) in yrs.iter().enumerate() {
            let (cx, cy) = (x0 + (k % per) as f64 * (tw + gap), y + 30.0 + (k / per) as f64 * (th + gap));
            let (fill, ink) = if *down { (INK, "#fff") } else { (SHADE, INK) };
            let ring = if highlight.contains(yr) { format!(" stroke=\"{BLUE}\" stroke-width=\"2.5\"") } else { String::new() };
            let _ = write!(s, "<rect x=\"{cx:.1}\" y=\"{cy:.1}\" width=\"{tw}\" height=\"{th}\" rx=\"4\" fill=\"{fill}\"{ring}/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{}\" font-size=\"12\"{}>{yr}</text>",
                cx + tw / 2.0, cy + 15.5, if highlight.contains(yr) { BLUE } else { ink }, if highlight.contains(yr) { " font-weight=\"700\"" } else { "" });
        }
        y += 30.0 + *n as f64 * (th + gap) + 12.0;
    }
    s.push_str("</svg>");
    s
}

#[cfg(test)]
mod fates_test {
    #[test]
    fn fates_wraps_years_and_marks_down_and_highlight() {
        let yrs: Vec<(i32, bool)> = (1951..1971).map(|y| (y, y % 4 == 0)).collect();
        let svg = super::fates(&[("Down 5%".to_string(), yrs)], &[1960], ["Ended down", "Ended up"], "t");
        assert_eq!(svg.matches("rx=\"4\"").count(), 20);
        assert_eq!(svg.matches("rx=\"4\" fill=\"#475569\"").count(), 5); // 손실 해 1952·56·60·64·68(범례는 rx 3)
        assert!(svg.contains("stroke=\"#2563eb\"") && svg.ends_with("</svg>"));
    }
}

/// 경보 기간 그림: 신호마다 한 줄, 켜진 달은 진한 칸, 침체 달은 세로 음영. 월 문자열(YYYY-MM) 기준, from~to
pub fn lights(rows: &[(String, Vec<String>)], rec: &[String], from: &str, to: &str, title: &str) -> String {
    let idx = |m: &str| -> f64 { let y: f64 = m[..4].parse().unwrap_or(0.0); let mo: f64 = m[5..7].parse().unwrap_or(1.0); y * 12.0 + mo - 1.0 };
    let (a, b) = (idx(from), idx(to) + 1.0);
    let (x0, x1) = (16.0, W - R);
    let x = |m: &str| x0 + (idx(m) - a) / (b - a).max(1.0) * (x1 - x0);
    let mw = (x1 - x0) / (b - a).max(1.0);
    let short = b - a < 120.0; // 짧은 기간 그림은 막대 아래 날짜 줄 자리를 둔다
    let (top, rh) = (T + 8.0, if short { 72.0 } else { 52.0 });
    let h = top + rh * rows.len() as f64 + 70.0;
    let mut s = head(title).replacen(&format!("0 0 {W} {H}\" width=\"{W}\" height=\"{H}\""), &format!("0 0 {W} {h}\" width=\"{W}\" height=\"{h}\""), 1);
    for m in rec {
        // 침체 음영은 다른 그림보다 진하게: 막대와 겹쳐 옅으면 읽히지 않았다(2026-11-17 콜드 리드)
        let _ = write!(s, "<rect x=\"{:.1}\" y=\"{top}\" width=\"{:.2}\" height=\"{:.1}\" fill=\"#cbd5e1\"/>", x(m), mw.max(0.6), rh * rows.len() as f64);
    }
    for (k, (name, ms)) in rows.iter().enumerate() {
        let y = top + rh * k as f64;
        let _ = write!(s, "<text x=\"{x0}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"14\">{}</text>", y + 16.0, name.replace('&', "&amp;"));
        let _ = write!(s, "<line x1=\"{x0}\" x2=\"{x1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"#e5e7eb\"/>", y + 34.0, y + 34.0);
        // 빈 줄은 '없음'을 글로(침체 줄이 비어 있으면 그 빈칸이 결론이다, 2026-11-18)
        if ms.is_empty() {
            let _ = write!(s, "<text x=\"{x0}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\" font-style=\"italic\">None in this period</text>", y + 39.0);
        }
        // 이어진 달은 한 막대로(달마다 칸을 그리면 줄무늬로 쪼개져 보였다)
        let mut i = 0;
        while i < ms.len() {
            let mut j = i;
            while j + 1 < ms.len() && idx(&ms[j + 1]) - idx(&ms[j]) == 1.0 { j += 1; }
            let _ = write!(s, "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.2}\" height=\"14\" rx=\"2\" fill=\"{BLUE}\"/>", x(&ms[i]), y + 27.0, (mw * (j - i + 1) as f64).max(2.0));
            // 기간이 짧은 그림(10년 미만)에서 긴 막대엔 처음·끝 달 이름(두 측정의 날짜 차이를 그림으로, 2026-11-18)
            if short && j - i >= 6 {
                const MON: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
                let lab = |m: &str| format!("{} {}", MON[m[5..7].parse::<usize>().unwrap_or(1) - 1], &m[..4]);
                let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">{} to {}</text>", x(&ms[i]), y + 58.0, lab(&ms[i]), lab(&ms[j]));
            }
            i = j + 1;
        }
    }
    // 10년 눈금과 음영 설명
    let yb = top + rh * rows.len() as f64 + 20.0;
    let (ya, yz): (i32, i32) = (from[..4].parse().unwrap_or(0), to[..4].parse().unwrap_or(0));
    let every = if yz - ya < 10 { 1 } else { 10 }; // 짧은 기간은 해마다 눈금
    for yr in (ya..=yz).filter(|y| y % every == 0 && format!("{y}-01").as_str() >= from) {
        let m = format!("{yr}-01");
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{yb:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"14\">{yr}</text>", x(&m));
    }
    if !rec.is_empty() {
        let _ = write!(s, "<rect x=\"{x0}\" y=\"{:.1}\" width=\"12\" height=\"12\" fill=\"#cbd5e1\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">Recessions</text>", yb + 12.0, x0 + 18.0, yb + 22.0);
    }
    s.push_str("</svg>");
    s
}

#[cfg(test)]
mod lights_test {
    #[test]
    fn lights_draws_on_months_and_recessions() {
        let rows = vec![("Curve".to_string(), vec!["2000-01".to_string(), "2000-02".to_string()]), ("Claims".to_string(), vec!["2000-03".to_string()])];
        let svg = super::lights(&rows, &["2000-03".to_string()], "2000-01", "2000-12", "t");
        assert_eq!(svg.matches("fill=\"#2563eb\"").count(), 2); // 1~2월은 한 막대
        assert!(svg.contains("Claims") && svg.ends_with("</svg>"));
    }
}

/// 필요 국채 그림: 목표 금리마다 한 줄. 띠 = 금리 차가 넓을 때~좁을 때(가운데 80%) 필요한 10년 국채, 점 = 보통 금리 차일 때,
/// 세로 점선 = 지금 10년 국채. 줄 아래에 '그만큼 낮았던 주의 몫'. rows: (이름, 넓은 차 필요값, 보통, 좁은 차, 몫)
pub fn need(rows: &[(String, f64, f64, f64, f64)], now: f64, title: &str) -> String {
    const HALO: &str = "stroke=\"#fff\" stroke-width=\"4\" paint-order=\"stroke\"";
    let (top, rh) = (T + 30.0, 66.0);
    let h = top + rh * rows.len() as f64 + 50.0;
    let mut s = head(title).replacen(&format!("0 0 {W} {H}\" width=\"{W}\" height=\"{H}\""), &format!("0 0 {W} {h}\" width=\"{W}\" height=\"{h}\""), 1);
    let lo = rows.iter().map(|r| r.1).fold(0.0_f64, f64::min).floor();
    let hi = (now.max(rows.iter().map(|r| r.3).fold(0.0, f64::max)) + 0.5).ceil();
    let (x0, x1) = (16.0, W - R);
    let x = |v: f64| x0 + (v - lo) / (hi - lo).max(0.1) * (x1 - x0);
    let bottom = top + rh * rows.len() as f64;
    for k in (lo as i64)..=(hi as i64) {
        let xv = x(k as f64);
        let _ = write!(s, "<line x1=\"{xv:.1}\" x2=\"{xv:.1}\" y1=\"{top}\" y2=\"{bottom:.1}\" stroke=\"#f1f5f9\"/><text x=\"{xv:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\">{k}%</text>", bottom + 18.0);
    }
    for (k, (name, wide, mid, tight, share)) in rows.iter().enumerate() {
        let y = top + rh * k as f64;
        let _ = write!(s, "<text x=\"{x0}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"14\" font-weight=\"600\">{}</text>", y + 14.0, name.replace('&', "&amp;"));
        let (a, b) = (x(*wide), x(*tight));
        let _ = write!(s, "<rect x=\"{a:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"10\" rx=\"5\" fill=\"#bfdbfe\"/><circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"6\" fill=\"{BLUE}\" stroke=\"#fff\" stroke-width=\"2\"><title>{name}: 10-year near {mid:.1}%</title></circle>",
            y + 22.0, (b - a).max(2.0), x(*mid), y + 27.0);
        let _ = write!(s, "<text x=\"{x0}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\" {HALO}>needs the 10-year near {mid:.1}% · that low in {:.0}% of weeks</text>", y + 52.0, share * 100.0);
    }
    // 범례: 점 = 보통 금리 차, 띠 = 넓은 차~좁은 차(두 독자가 띠 뜻을 몰랐다, 2026-11-18)
    let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"5\" fill=\"{BLUE}\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">typical markup</text><rect x=\"{:.1}\" y=\"{:.1}\" width=\"22\" height=\"8\" rx=\"4\" fill=\"#bfdbfe\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">wide to narrow markup</text>",
        x0 + 5.0, bottom + 34.0, x0 + 14.0, bottom + 38.0, x0 + 128.0, bottom + 30.0, x0 + 156.0, bottom + 38.0);
    let xn = x(now);
    let _ = write!(s, "<line x1=\"{xn:.1}\" x2=\"{xn:.1}\" y1=\"{:.1}\" y2=\"{bottom:.1}\" stroke=\"#eb6834\" stroke-width=\"2\" stroke-dasharray=\"4 3\"/><text x=\"{xn:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"#eb6834\" font-size=\"13\" font-weight=\"600\">10-year now {now:.1}%</text></svg>",
        top - 12.0, top - 16.0);
    s
}

#[cfg(test)]
mod need_fig_test {
    #[test]
    fn need_draws_rows_and_now_line() {
        let rows = vec![("3% mortgage".to_string(), 0.5, 1.3, 1.9, 0.05), ("6% mortgage".to_string(), 3.5, 4.3, 4.9, 0.6)];
        let svg = super::need(&rows, 5.1, "t");
        assert!(svg.contains("3% mortgage") && svg.contains("10-year now 5.1%") && svg.contains("that low in 5% of weeks"));
        assert!(svg.ends_with("</svg>"));
    }
}

/// 재역전 그림: 사례마다 한 줄, 첫 역전 달부터 n달. 뒤집힌 달은 파랑, 아닌 달은 옅은 회색, 침체 시작 달에 주황 눈금과 이름.
/// rows: (이름, 달마다 뒤집혔나, 침체 시작 달 위치(없으면 None)), 자료가 끝난 줄은 짧다.
pub fn rounds(rows: &[(String, Vec<bool>, Option<usize>)], months: usize, title: &str) -> String {
    const ORANGE: &str = "#eb6834";
    let (top, rh) = (T + 6.0, 54.0);
    let h = top + rh * rows.len() as f64 + 44.0;
    let mut s = head(title).replacen(&format!("0 0 {W} {H}\" width=\"{W}\" height=\"{H}\""), &format!("0 0 {W} {h}\" width=\"{W}\" height=\"{h}\""), 1);
    let (x0, x1) = (16.0, W - R);
    let mw = (x1 - x0) / months.max(1) as f64;
    for (k, (name, on, rec)) in rows.iter().enumerate() {
        let y = top + rh * k as f64;
        let _ = write!(s, "<text x=\"{x0}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"14\" font-weight=\"600\">{}</text>", y + 14.0, name.replace('&', "&amp;"));
        for (m, &v) in on.iter().enumerate().take(months) {
            let _ = write!(s, "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.2}\" height=\"14\" fill=\"{}\"/>", x0 + m as f64 * mw, y + 22.0, mw + 0.3, if v { BLUE } else { "#e2e8f0" });
        }
        if let Some(r) = rec {
            let xr = x0 + *r as f64 * mw;
            let anchor = if xr > W - 90.0 { "end" } else { "start" };
            let _ = write!(s, "<line x1=\"{xr:.1}\" x2=\"{xr:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{ORANGE}\" stroke-width=\"3\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"{anchor}\" fill=\"{ORANGE}\" font-size=\"13\" font-weight=\"600\">Recession</text>",
                y + 18.0, y + 40.0, if anchor == "end" { xr - 4.0 } else { xr + 4.0 }, y + 14.0);
        } else if on.len() < months {
            let xe = x0 + on.len() as f64 * mw;
            let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">Now</text>", xe + 4.0, y + 33.0);
        }
    }
    let yb = top + rh * rows.len() as f64 + 4.0;
    let tick = if months > 48 { 12 } else { 6 };
    for m in (0..=months).step_by(tick) {
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{yb:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\">{}</text>", x0 + m as f64 * mw, if m == 0 { "0".to_string() } else { format!("{}y", m / 12) });
    }
    let _ = write!(s, "<rect x=\"{x0}\" y=\"{:.1}\" width=\"12\" height=\"12\" fill=\"{BLUE}\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">Inverted</text><rect x=\"{:.1}\" y=\"{:.1}\" width=\"12\" height=\"12\" fill=\"#e2e8f0\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">Positive</text><text x=\"{x1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\">Years after first inverting</text></svg>",
        yb + 14.0, x0 + 18.0, yb + 24.0, x0 + 90.0, yb + 14.0, x0 + 108.0, yb + 24.0, yb + 24.0);
    s
}

#[cfg(test)]
mod rounds_test {
    #[test]
    fn rounds_marks_inverted_months_and_recession() {
        let rows = vec![("1966".to_string(), vec![true, true, false, true], Some(3)), ("2022".to_string(), vec![true, false], None)];
        let svg = super::rounds(&rows, 4, "t");
        assert_eq!(svg.matches("fill=\"#2563eb\"/>").count(), 4 + 1); // 뒤집힌 달 4칸(두 줄) + 범례
        assert!(svg.contains(">Recession<") && svg.contains(">Now<") && svg.ends_with("</svg>"));
    }
}


/// 하락 기록 그림: 무리(시작 해 묶음)마다 한 줄, 그 무리의 시작 주마다 N년 안 최저 금리를 점으로. 세로 기준선(예: 3%, 5%)과 지금 금리.
/// rows: (이름, 최저값들). 점이 모두 기준선 오른쪽이면 '여기서 그만큼 내려간 적이 없다'가 그림으로 보인다.
pub fn falls(rows: &[(String, Vec<f64>)], lines: &[(f64, String)], now: f64, title: &str) -> String {
    const ORANGE: &str = "#eb6834";
    let (top, rh) = (T + 30.0, 30.0);
    let h = top + rh * rows.len() as f64 + 44.0;
    let mut s = head(title).replacen(&format!("0 0 {W} {H}\" width=\"{W}\" height=\"{H}\""), &format!("0 0 {W} {h}\" width=\"{W}\" height=\"{h}\""), 1);
    let lo = lines.iter().map(|l| l.0).fold(f64::MAX, f64::min).min(rows.iter().flat_map(|r| r.1.iter().cloned()).fold(f64::MAX, f64::min)).floor() - 1.0;
    let hi = now.max(rows.iter().flat_map(|r| r.1.iter().cloned()).fold(0.0, f64::max)).ceil() + 0.5;
    let (x0, x1) = (110.0, W - R);
    let x = |v: f64| x0 + (v - lo) / (hi - lo).max(0.1) * (x1 - x0);
    let bottom = top + rh * rows.len() as f64;
    for k in (lo.ceil() as i64)..=(hi.floor() as i64) {
        let xv = x(k as f64);
        let _ = write!(s, "<line x1=\"{xv:.1}\" x2=\"{xv:.1}\" y1=\"{top}\" y2=\"{bottom:.1}\" stroke=\"#f1f5f9\"/><text x=\"{xv:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\">{k}%</text>", bottom + 18.0);
    }
    for (v, name) in lines {
        let xv = x(*v);
        let _ = write!(s, "<line x1=\"{xv:.1}\" x2=\"{xv:.1}\" y1=\"{:.1}\" y2=\"{bottom:.1}\" stroke=\"{INK}\" stroke-dasharray=\"3 3\"/><text x=\"{xv:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\">{}</text>", top - 8.0, top - 12.0, name.replace('&', "&amp;"));
    }
    let xn = x(now);
    let _ = write!(s, "<line x1=\"{xn:.1}\" x2=\"{xn:.1}\" y1=\"{:.1}\" y2=\"{bottom:.1}\" stroke=\"{ORANGE}\" stroke-width=\"2\"/><text x=\"{xn:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{ORANGE}\" font-size=\"13\" font-weight=\"600\">Now {now:.2}%</text>", top - 8.0, top - 12.0);
    for (k, (name, vals)) in rows.iter().enumerate() {
        let y = top + rh * k as f64 + rh / 2.0;
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"14\" font-weight=\"600\">{}</text>", x0 - 10.0, y + 5.0, name.replace('&', "&amp;"));
        for (j, v) in vals.iter().enumerate() {
            let jitter = ((j * 7919) % 11) as f64 - 5.0; // 같은 값이 겹치지 않게 줄 안에서 위아래로
            let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"3.5\" fill=\"{BLUE}\" fill-opacity=\"0.45\"/>", x(*v), y + jitter);
        }
    }
    let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"4\" fill=\"{BLUE}\" fill-opacity=\"0.6\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">One week like today's: the lowest rate in the five years after it</text></svg>",
        x0 - 96.0, bottom + 36.0, x0 - 88.0, bottom + 40.0);
    s
}

#[cfg(test)]
mod falls_test {
    #[test]
    fn falls_draws_dots_lines_and_now() {
        let rows = vec![("1998-2002".to_string(), vec![5.21, 5.3]), ("1971-72".to_string(), vec![7.23])];
        let svg = super::falls(&rows, &[(3.0, "3%".to_string()), (5.0, "5%".to_string())], 7.11, "t");
        assert_eq!(svg.matches("fill-opacity=\"0.45\"").count(), 3);
        assert!(svg.contains("Now 7.11%") && svg.contains(">1998-2002<") && svg.ends_with("</svg>"));
    }
}


/// 점 띠 그림: 줄(묶음)마다 사례별 값을 점으로, 기준선(0 또는 '보통') 하나, 줄마다 중앙값 표시와 '몇 개 중 몇 개 위'.
/// 한 줄에 점 한 종류만 둔다(점 세 종류×11줄은 읽히지 않았다, 2026-11-18 콜드 리드).
pub fn strips(rows: &[(String, Vec<(String, f64)>)], unit: &str, refline: Option<(f64, &str)>, title: &str) -> String {
    strips_with(rows, unit, refline, "up in", "no change", title)
}

/// strips에 '0보다 큰 사례' 이름을 바꿔 단다(예: 메우기 오차는 "too high in"). 값이 작은 띠(폭 2 미만, %p)는 소수 둘째 자리까지
pub fn strips_with(rows: &[(String, Vec<(String, f64)>)], unit: &str, refline: Option<(f64, &str)>, up_word: &str, zero_word: &str, title: &str) -> String {
    // 줄 이름 아래 점 띠, 0선·기준선은 점 띠 구간에만(이름 글자와 겹쳤다), 범례는 맨 아래 따로(2026-11-18 휴대폰 확인)
    let (top, rh) = (T + 22.0, 76.0);
    let h = top + rh * rows.len() as f64 + 54.0;
    let mut s = head(title).replacen(&format!("0 0 {W} {H}\" width=\"{W}\" height=\"{H}\""), &format!("0 0 {W} {h}\" width=\"{W}\" height=\"{h}\""), 1);
    let all: Vec<f64> = rows.iter().flat_map(|r| r.1.iter().map(|p| p.1)).chain(refline.map(|r| r.0)).chain([0.0]).collect();
    let (mut lo, mut hi) = (all.iter().cloned().fold(f64::MAX, f64::min), all.iter().cloned().fold(f64::MIN, f64::max));
    let pad = (hi - lo).max(1e-9) * 0.06;
    lo -= pad;
    hi += pad;
    let (x0, x1) = (16.0, W - R);
    let x = |v: f64| x0 + (v - lo) / (hi - lo) * (x1 - x0);
    let bottom = top + rh * rows.len() as f64;
    // 반올림해서 0이면 부호 없이 0('-0.0 pt'가 나왔다)
    let dp: usize = if unit != "%" && hi - lo < 2.0 { 2 } else { 1 };
    let fmt = |v: f64| if unit == "%" { let r = (v * 100.0).round(); if r == 0.0 { "0%".to_string() } else { format!("{}{:.0}%", if r > 0.0 { "+" } else { "" }, r) } } else { let k = 10f64.powi(dp as i32); let r = (v * k).round() / k; if r == 0.0 { format!("{:.dp$}{unit}", 0.0) } else { format!("{}{:.dp$}{unit}", if r > 0.0 { "+" } else { "" }, r) } };
    let z = x(0.0);
    let _ = write!(s, "<text x=\"{z:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\">{zero_word}</text>", top - 4.0);
    // 눈금(두 독자가 점 띠에 눈금이 없어 크기를 못 읽었다, 2026-11-18): 둥근 값 4~6개를 맨 아래에
    let span = hi - lo;
    let raw = span / 5.0;
    let mag = 10f64.powf(raw.log10().floor());
    let step = [1.0, 2.0, 2.5, 5.0, 10.0].iter().map(|m| m * mag).find(|st| span / st <= 6.0).unwrap_or(raw);
    let mut t = (lo / step).ceil() * step;
    while t <= hi + 1e-9 {
        let td = if step < 1.0 && unit != "%" { if step < 0.1 { 2 } else { 1 } } else if step.fract().abs() > 1e-9 && unit != "%" { 1 } else { 0 }; // 2.5 걸음이 -8, -2로 찍혔다(2026-12-25)
        let pd = if (step * 100.0).fract().abs() > 1e-9 { 1 } else { 0 };
        let lab = if unit == "%" { format!("{:.pd$}%", t * 100.0) } else { format!("{:.td$}{unit}", if t.abs() < 1e-9 { 0.0 } else { t }) }; // 단위를 눈금에(독자가 단위를 못 읽었다)
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"12\">{lab}</text>", x(t), bottom + 20.0);
        t += step;
    }
    if let Some((v, name)) = refline {
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{BLUE}\" font-size=\"13\">{}</text>", x(v), top - 4.0, name.replace('&', "&amp;"));
    }
    for (k, (name, pts)) in rows.iter().enumerate() {
        let y = top + rh * k as f64;
        let up = pts.iter().filter(|p| if up_word.starts_with("fell") { p.1 < 0.0 } else { p.1 > 0.0 }).count(); // "fell in"이면 내린 사례를 센다
        let mut v: Vec<f64> = pts.iter().map(|p| p.1).collect();
        v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let med = if v.is_empty() { 0.0 } else if v.len() % 2 == 1 { v[v.len() / 2] } else { (v[v.len() / 2 - 1] + v[v.len() / 2]) / 2.0 };
        let _ = write!(s, "<text x=\"{x0}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"14\" font-weight=\"600\">{}</text><text x=\"{x1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\">{up_word} {up} of {} · middle {}</text>",
            y + 16.0, name.replace('&', "&amp;"), y + 16.0, pts.len(), fmt(med));
        let cy = y + 46.0;
        let _ = write!(s, "<line x1=\"{x0}\" x2=\"{x1}\" y1=\"{cy:.1}\" y2=\"{cy:.1}\" stroke=\"#eef2f7\"/><line x1=\"{z:.1}\" x2=\"{z:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{INK}\"/>", cy - 16.0, cy + 16.0);
        if let Some((rv, _)) = refline {
            let xr = x(rv);
            let _ = write!(s, "<line x1=\"{xr:.1}\" x2=\"{xr:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{BLUE}\" stroke-dasharray=\"4 3\"/>", cy - 16.0, cy + 16.0);
        }
        for (j, (lab, val)) in pts.iter().enumerate() {
            let jitter = ((j * 7919) % 9) as f64 - 4.0;
            let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"6\" fill=\"{BLUE}\" fill-opacity=\"0.55\" stroke=\"#fff\"><title>{lab}: {}</title></circle>", x(*val), cy + jitter, fmt(*val));
        }
        let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"#0f172a\" stroke-width=\"3\"/>", x(med), x(med), cy - 12.0, cy + 12.0);
        // 양 끝 점에 해(어느 사례인지 찾을 수 없었다)
        if let (Some(mn), Some(mx)) = (pts.iter().min_by(|a, b| a.1.partial_cmp(&b.1).unwrap()), pts.iter().max_by(|a, b| a.1.partial_cmp(&b.1).unwrap())) {
            for (p, anchor, dx) in [(mn, "start", -6.0), (mx, "end", 6.0)] {
                let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"{anchor}\" fill=\"{INK}\" font-size=\"12\">{}</text>", x(p.1) + dx, cy + 22.0, &p.0[..4.min(p.0.len())]);
            }
        }
    }
    let ly = bottom + 46.0;
    let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"#0f172a\" stroke-width=\"3\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">middle case</text><circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"6\" fill=\"{BLUE}\" fill-opacity=\"0.55\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">one case</text></svg>",
        x0 + 4.0, x0 + 4.0, ly - 10.0, ly + 4.0, x0 + 12.0, ly + 1.0, x0 + 120.0, ly - 3.0, x0 + 130.0, ly + 1.0);
    s
}

#[cfg(test)]
mod strips_test {
    #[test]
    fn strips_counts_up_and_marks_median() {
        let rows = vec![("A".to_string(), vec![("1".to_string(), 1.0), ("2".to_string(), -0.5), ("3".to_string(), 2.0)])];
        let svg = super::strips(&rows, " pt", None, "t");
        assert!(svg.contains("up in 2 of 3") && svg.contains("middle +1.0 pt") && svg.ends_with("</svg>"));
        // 작은 값(메우기 오차): 둘째 자리, 이름 바꿈
        let small = vec![("M".to_string(), vec![("1985-10".to_string(), 0.05), ("2008-10".to_string(), -0.2), ("2005-10".to_string(), 0.51)])];
        let svg = super::strips_with(&small, " pt", None, "too high in", "exact", "t");
        assert!(svg.contains("too high in 2 of 3") && svg.contains("middle +0.05 pt"), "{svg}");
    }
}


/// 사건 전후 그림: 사건일을 0으로 맞춰 앞 before일부터 뒤 after일까지, 사건일 값 대비 변화(수준 차이). 사례마다 옅은 선, 중앙값 굵은 선, 0일 세로선.
/// '움직임이 사건 전에 일어났나 뒤에 일어났나'를 한 그림으로(2026-11-19 연준 첫 인하와 대출 금리).
pub fn around(paths: &[(String, Vec<(f64, f64)>)], before: f64, after: f64, unit: &str, event_label: &str, title: &str, highlight: &[(String, String)]) -> String {
    let all: Vec<f64> = paths.iter().flat_map(|p| p.1.iter().map(|q| q.1)).collect();
    let (mut lo, mut hi) = (all.iter().cloned().fold(0.0_f64, f64::min), all.iter().cloned().fold(0.0_f64, f64::max));
    let pad = (hi - lo).max(0.1) * 0.08;
    lo -= pad;
    hi += pad;
    let (l, r, t, b) = (66.0, 34.0, T + 22.0, 40.0); // 왼쪽 눈금 글자의 부호가 잘렸다
    let x = |d: f64| l + (d + before) / (before + after) * (W - l - r);
    let y = |v: f64| t + (hi - v) / (hi - lo) * (H - t - b);
    let mut s = head(title);
    // 가로 눈금(값)
    let span = hi - lo;
    let step = [0.25, 0.5, 1.0, 2.0].iter().cloned().find(|st| span / st <= 6.0).unwrap_or(2.0);
    let mut v = (lo / step).ceil() * step;
    while v <= hi + 1e-9 {
        let _ = write!(s, "<line x1=\"{l}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\">{}{v:.1}{unit}</text>",
            W - r, y(v), y(v), if v.abs() < 1e-9 { INK } else { "#eef2f7" }, l - 4.0, y(v) + 4.0, if v > 0.0 { "+" } else { "" });
        v += step;
    }
    // 사례 선
    for (_, p) in paths {
        let d: Vec<String> = p.iter().map(|q| format!("{:.1},{:.1}", x(q.0), y(q.1))).collect();
        let _ = write!(s, "<polyline points=\"{}\" fill=\"none\" stroke=\"{GRAY}\" stroke-width=\"1.2\" stroke-opacity=\"0.6\"/>", d.join(" "));
    }
    // 짚을 사례: 주황 선과 끝 이름(예: 예상 못 한 1987 인하)
    for (key, _) in highlight {
        if let Some((_, p)) = paths.iter().find(|p| &p.0 == key) {
            let d: Vec<String> = p.iter().map(|q| format!("{:.1},{:.1}", x(q.0), y(q.1))).collect();
            let _ = write!(s, "<polyline points=\"{}\" fill=\"none\" stroke=\"#eb6834\" stroke-width=\"2\"/>", d.join(" "));
        }
    }
    // 중앙값 선: 30일 간격 칸마다 각 사례의 가장 가까운 값
    let mut med = Vec::new();
    let mut dd = -before;
    while dd <= after + 1e-9 {
        let mut vals: Vec<f64> = paths.iter().filter_map(|p| p.1.iter().min_by(|a, b| (a.0 - dd).abs().partial_cmp(&(b.0 - dd).abs()).unwrap()).filter(|q| (q.0 - dd).abs() <= 20.0).map(|q| q.1)).collect();
        if !vals.is_empty() {
            vals.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let n = vals.len();
            med.push((dd, if n % 2 == 1 { vals[n / 2] } else { (vals[n / 2 - 1] + vals[n / 2]) / 2.0 }));
        }
        dd += 15.0;
    }
    let md: Vec<String> = med.iter().map(|q| format!("{:.1},{:.1}", x(q.0), y(q.1))).collect();
    let _ = write!(s, "<polyline points=\"{}\" fill=\"none\" stroke=\"{BLUE}\" stroke-width=\"3\"/>", md.join(" "));
    // 0일 세로선과 이름
    let x0 = x(0.0);
    let _ = write!(s, "<line x1=\"{x0:.1}\" x2=\"{x0:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{INK}\" stroke-width=\"1.5\" stroke-dasharray=\"4 3\"/><text x=\"{x0:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\" font-weight=\"600\">{}</text>",
        t - 6.0, H - b, t - 10.0, event_label.replace('&', "&amp;"));
    // 가로축: 3달마다 눈금(독자가 '3달 전' 값을 그림에서 찾지 못했다, 2026-11-19)
    let mut m = -(before / 30.4).round() as i64;
    while (m as f64) * 30.4 <= after + 20.0 {
        if m % 3 == 0 && m != 0 {
            let d = (m as f64 * 30.4).clamp(-before, after);
            let lab = if m < 0 { format!("{m} mo") } else { format!("+{m} mo") };
            let anchor = "middle"; // 끝 눈금도 가운데: 오른쪽 여백을 넓혀 +9·+12가 붙지 않게
            let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"#eef2f7\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"{anchor}\" fill=\"{INK}\" font-size=\"13\">{lab}</text>", x(d), x(d), t, H - b, x(d), H - b + 18.0);
        }
        m += 1;
    }
    // 범례
    let ly = H - 8.0;
    let _ = write!(s, "<line x1=\"{l}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{BLUE}\" stroke-width=\"3\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">middle case</text><line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{GRAY}\" stroke-width=\"1.5\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">each cycle</text>",
        l + 18.0, ly - 4.0, ly - 4.0, l + 24.0, ly, l + 120.0, l + 138.0, ly - 4.0, ly - 4.0, l + 144.0, ly);
    let mut lx = l + 240.0;
    for (_, name) in highlight {
        let _ = write!(s, "<line x1=\"{lx:.1}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"#eb6834\" stroke-width=\"2\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">{}</text>", lx + 18.0, ly - 4.0, ly - 4.0, lx + 24.0, ly, name.replace('&', "&amp;"));
        lx += 30.0 + name.len() as f64 * 7.0;
    }
    s.push_str("</svg>");
    s
}

#[cfg(test)]
mod around_test {
    #[test]
    fn around_draws_event_line_and_median() {
        let paths = vec![("a".to_string(), vec![(-90.0, 0.5), (0.0, 0.0), (90.0, 0.1)]), ("b".to_string(), vec![(-90.0, 0.3), (0.0, 0.0), (90.0, -0.1)])];
        let svg = super::around(&paths, 182.0, 365.0, " pt", "First cut", "t", &[("a".to_string(), "Case A".to_string())]);
        assert!(svg.contains(">Case A<") && svg.contains("-3 mo"));
        assert!(svg.contains(">First cut<") && svg.contains("middle case") && svg.ends_with("</svg>"));
    }
}


/// 여러 계열 선 그림(수준): 같은 단위(%)의 계열 2~4개를 한 축에, 끝에 이름, 날짜 하나에 세로 표시(예: 연준 첫 인하일).
/// 기준금리가 내려도 10년 국채·대출 금리가 오른 구간처럼 '따로 움직인다'를 위치로 보이려고(2026-11-19)
pub fn lines(series: &[(String, Vec<(i64, f64)>)], mark: Option<(i64, &str)>, ticks: &[(i64, String)], title: &str) -> String {
    lines_with(series, mark, ticks, &["#2563eb", "#eb6834", "#0f172a", "#16a34a"], title)
}

/// 색을 정해 그리는 선 그림(같은 글의 다른 그림에서 주황이 '금리 오름'처럼 뜻을 맡았으면 겹치지 않게 고른다)
pub fn lines_with(series: &[(String, Vec<(i64, f64)>)], mark: Option<(i64, &str)>, ticks: &[(i64, String)], colors: &[&str], title: &str) -> String {
    lines_band(series, mark, ticks, colors, None, title)
}

/// band: (시작일, 끝일, 이름) 구간을 옅게 칠하고 위에 이름을 적는다
pub fn lines_band(series: &[(String, Vec<(i64, f64)>)], mark: Option<(i64, &str)>, ticks: &[(i64, String)], colors: &[&str], band: Option<(i64, i64, &str)>, title: &str) -> String {
    lines_unit(series, mark, ticks, colors, band, title, false)
}

/// usd_b: 값이 십억 달러(눈금·끝 이름표 "$615B", 눈금 간격은 폭에 맞춰 1·2·5 배수). 아니면 %(수준·변화)
pub fn lines_unit(series: &[(String, Vec<(i64, f64)>)], mark: Option<(i64, &str)>, ticks: &[(i64, String)], colors: &[&str], band: Option<(i64, i64, &str)>, title: &str, usd_b: bool) -> String {
    let colors = if colors.is_empty() { &["#2563eb", "#eb6834", "#0f172a", "#16a34a"][..] } else { colors };
    let all: Vec<f64> = series.iter().flat_map(|s| s.1.iter().map(|p| p.1)).collect();
    let (mut lo, mut hi) = (all.iter().cloned().fold(f64::MAX, f64::min), all.iter().cloned().fold(f64::MIN, f64::max));
    let pad = (hi - lo).max(0.1) * 0.08;
    lo -= pad;
    hi += pad;
    if usd_b && lo > 0.0 { lo = 0.0; } // 돈의 크기는 0에서 재야 두 선의 간격이 비율대로 보인다
    let d0 = series.iter().flat_map(|s| s.1.first().map(|p| p.0)).min().unwrap_or(0);
    let d1 = series.iter().flat_map(|s| s.1.last().map(|p| p.0)).max().unwrap_or(1);
    // 끝 이름표 칸: 가장 긴 "이름 값"에 맞춘다(2026-12-08 "Personal loans 5.15%"가 잘림)
    let longest = series.iter().map(|s| s.0.chars().count() + 8).max().unwrap_or(10) as f64;
    let (l, r, t, b) = (if usd_b { 56.0 } else { 44.0 }, (12.0 + longest * 7.4).max(130.0), T + 22.0, 30.0);
    let x = |d: i64| l + (d - d0) as f64 / (d1 - d0).max(1) as f64 * (W - l - r);
    let y = |v: f64| t + (hi - v) / (hi - lo) * (H - t - b);
    let mut s = head(title);
    // 눈금 간격: 폭이 8%p를 넘으면 2%p마다(1%p마다면 글자가 빽빽했다)
    let step = if usd_b { [10.0, 20.0, 25.0, 50.0, 100.0, 200.0, 250.0, 500.0, 1000.0].iter().cloned().find(|st| (hi - lo) / st <= 6.0).unwrap_or(1000.0) }
        else if hi - lo > 30.0 { [5.0, 10.0, 20.0, 25.0, 50.0].iter().cloned().find(|st| (hi - lo) / st <= 7.0).unwrap_or(50.0) } // 60%p 범위에 2%p 눈금이 빽빽했다(2026-11-29 누가 돈을 대나 그림)
        else if hi - lo > 8.0 { 2.0 } else { 1.0 };
    let mut v = (lo / step).ceil() * step + 0.0;
    if v.abs() < 1e-9 { v = 0.0; }
    while v <= hi + 1e-9 {
        let _ = write!(s, "<line x1=\"{l}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\">{}</text>", W - r, y(v), y(v), if v.abs() < 1e-9 && lo < 0.0 { INK } else { "#eef2f7" }, l - 4.0, y(v) + 4.0, if usd_b { format!("${v:.0}B") } else { format!("{v:.0}%") });
        v += step;
        if v.abs() < 1e-9 { v = 0.0; } // -0% 대신 0%
    }
    if let Some((b0, b1, name)) = band {
        let _ = write!(s, "<rect x=\"{:.1}\" y=\"{t:.1}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"{SHADE}\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\">{}</text>",
                       x(b0), (x(b1) - x(b0)).max(2.0), H - t - b, (x(b0) + x(b1)) / 2.0, t - 6.0, name.replace('&', "&amp;"));
    }
    if let Some((md, name)) = mark {
        let xm = x(md);
        let _ = write!(s, "<line x1=\"{xm:.1}\" x2=\"{xm:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{GRAY}\" stroke-dasharray=\"4 3\"/><text x=\"{xm:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\" font-weight=\"600\">{}</text>", t - 4.0, H - b, t - 8.0, name.replace('&', "&amp;"));
    }
    // 끝 이름표 자리: 겹치면 18px 이상 벌린다
    // 그림 끝보다 한참 먼저 끝나는 계열(시장 CD 2013년까지)은 이름표를 오른쪽 끝이 아니라 그 선의 끝에 단다
    let early = |s: &(String, Vec<(i64, f64)>)| s.1.last().map_or(false, |p| p.0 < d1 - (d1 - d0) / 20);
    let mut ends: Vec<(usize, f64)> = series.iter().enumerate().filter(|(_, s)| !early(s)).filter_map(|(k, s)| s.1.last().map(|p| (k, y(p.1)))).collect();
    ends.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
    for k in 1..ends.len() { if ends[k].1 - ends[k - 1].1 < 18.0 { ends[k].1 = ends[k - 1].1 + 18.0; } }
    for (k, (name, pts)) in series.iter().enumerate() {
        let c = colors[k % colors.len()];
        let d: Vec<String> = pts.iter().map(|p| format!("{:.1},{:.1}", x(p.0), y(p.1))).collect();
        let _ = write!(s, "<polyline points=\"{}\" fill=\"none\" stroke=\"{c}\" stroke-width=\"2.5\"/>", d.join(" "));
        let ly = ends.iter().find(|e| e.0 == k).map(|e| e.1).unwrap_or(0.0);
        let lastv = pts.last().map(|p| p.1).unwrap_or(0.0);
        // 수준(금리 %)은 소수 둘째 자리, 변화(--rebase, 0선이 있는 그림)는 첫째 자리와 부호(설계 검토: -11.62%는 본문 11.6%보다 정밀해 보였다)
        // 부호는 변화 그림(--rebase: 모든 선이 0에서 시작)에만. 수준값이 음수까지 내려가는 그림(순차입 비중)에 '+4.0%'가 붙었다
        let is_change = series.iter().all(|s| s.1.first().map_or(false, |p| p.1.abs() < 1e-9));
        let lab = if usd_b { format!("${lastv:.0}B") } else if !is_change && hi - lo > 30.0 { format!("{lastv:.0}%") } else if is_change && lo < 0.0 && hi > 0.0 { format!("{}{lastv:.1}%", if lastv > 0.0 { "+" } else { "" }) } else { format!("{lastv:.2}%") };
        if early(&series[k]) {
            // 일찍 끝난 선: 끝 점 아래(자리가 없으면 위)에 이름만. 위에 두면 그 앞 해들의 다른 선과 겹쳤다(값은 그 선의 마지막 해라 오른쪽 끝 값들과 섞이지 않게)
            let (ex, ey) = pts.last().map_or((0.0, 0.0), |p| (x(p.0), y(p.1)));
            let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{c}\" font-size=\"13\" font-weight=\"600\">{}</text>", ex - 30.0, if ey + 22.0 < H - b - 4.0 { ey + 22.0 } else { ey - 10.0 }, name.replace('&', "&amp;"));
            continue;
        }
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"{c}\" font-size=\"13\" font-weight=\"600\">{} {lab}</text>", W - r + 6.0, ly + 4.0, name.replace('&', "&amp;"));
    }
    for (d, lab) in ticks {
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\">{lab}</text>", x(*d), H - 8.0);
    }
    s.push_str("</svg>");
    s
}

/// 두 금리와 그 사이 간격(색칠): 위 선(upper)과 아래 선(lower)을 같은 날짜끼리 짝지어, 사이를 칠하고
/// at의 날짜마다 간격을 '+x.x pts' 괄호로 짚는다(개인 대출 대 카드: 간격이 2포인트에서 9포인트로 벌어짐, 2026-12-13)
/// 수준과 간격: 날마다 위 금리(x)와 두 금리 차(y)를 점으로, 시기 묶음마다 색(나머지는 옅은 회색), 지금 점에 이름표.
/// 같은 금리 수준에서 시기마다 간격이 다른지(15년·30년 할인 폭, 2026-12-17) 한 판에 보인다.
pub fn levelgap(pts: &[(i64, f64, f64)], groups: &[(i64, i64, String)], now_label: &str, title: &str) -> String {
    if pts.is_empty() { return format!("{}</svg>", head(title)); }
    let colors = ["#64748b", "#eb6834", BLUE, "#0f172a"];
    let (xlo, xhi) = (pts.iter().map(|p| p.1).fold(f64::MAX, f64::min).floor(), pts.iter().map(|p| p.1).fold(f64::MIN, f64::max).ceil());
    let (ylo, yhi) = (0.0_f64.min(pts.iter().map(|p| p.2).fold(f64::MAX, f64::min)), (pts.iter().map(|p| p.2).fold(f64::MIN, f64::max) * 4.0).ceil() / 4.0 + 0.25);
    let (l, r, t, b) = (52.0, 150.0, T + 34.0, 44.0);
    let x = |v: f64| l + (v - xlo) / (xhi - xlo).max(1e-9) * (W - l - r);
    let y = |v: f64| t + (yhi - v) / (yhi - ylo).max(1e-9) * (H - t - b);
    let mut s = head(title);
    let mut v = (ylo * 4.0).ceil() / 4.0;
    while v <= yhi + 1e-9 {
        let _ = write!(s, "<line x1=\"{l}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"#eef2f7\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\">{v:.2}</text>", W - r, y(v), y(v), l - 4.0, y(v) + 4.0);
        v += 0.25;
    }
    let step = if xhi - xlo > 10.0 { 2.0 } else { 1.0 };
    let mut v = (xlo / step).ceil() * step;
    while v <= xhi + 1e-9 {
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\">{v:.0}%</text>", x(v), H - b + 18.0);
        v += step;
    }
    let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"12\">30-year rate that week</text>", (l + W - r) / 2.0, H - 6.0);
    let _ = write!(s, "<text x=\"{l}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"12\">gap, percentage points</text>", t - 10.0);
    let group_of = |d: i64| groups.iter().position(|g| d >= g.0 && d <= g.1);
    // 회색(묶음 밖)을 먼저, 묶음 점은 위에
    for p in pts.iter().filter(|p| group_of(p.0).is_none()) {
        let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"2\" fill=\"#cbd5e1\"/>", x(p.1), y(p.2));
    }
    for (gi, _) in groups.iter().enumerate() {
        let c = colors[(gi + 1) % colors.len()];
        for p in pts.iter().filter(|p| group_of(p.0) == Some(gi)) {
            let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"2.6\" fill=\"{c}\" fill-opacity=\"0.75\"/>", x(p.1), y(p.2));
        }
    }
    // 이름표: 오른쪽 칸에 묶음 이름과 그 묶음 평균 간격
    let mut ly = t + 8.0;
    for (gi, g) in groups.iter().enumerate() {
        let c = colors[(gi + 1) % colors.len()];
        let vals: Vec<f64> = pts.iter().filter(|p| group_of(p.0) == Some(gi)).map(|p| p.2).collect();
        let avg = if vals.is_empty() { 0.0 } else { vals.iter().sum::<f64>() / vals.len() as f64 };
        let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"5\" fill=\"{c}\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\" font-weight=\"600\">{}</text><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"12\">average gap {avg:.2}</text>", W - r + 16.0, ly - 4.0, W - r + 26.0, ly, g.2.replace('&', "&amp;"), W - r + 26.0, ly + 16.0);
        ly += 42.0;
    }
    if pts.iter().any(|p| group_of(p.0).is_none()) {
    let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"3\" fill=\"#cbd5e1\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"12\">other weeks</text>", W - r + 16.0, ly - 4.0, W - r + 26.0, ly);
    }
    let last = pts[pts.len() - 1];
    let (cx, cy) = (x(last.1), y(last.2));
    // 지금 점은 고리만, 이름표는 오른쪽 칸에: 점 무리 위에 두면 글자가 점과 겹쳤다(2026-12-17 콜드 리드)
    let _ = write!(s, "<circle cx=\"{cx:.1}\" cy=\"{cy:.1}\" r=\"7\" fill=\"none\" stroke=\"{INK}\" stroke-width=\"2.5\"/>");
    let ny = ly + if pts.iter().any(|p| group_of(p.0).is_none()) { 34.0 } else { 0.0 };
    let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"6\" fill=\"none\" stroke=\"{INK}\" stroke-width=\"2.5\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\" font-weight=\"600\">{}</text><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"12\">gap {:.2} at {:.2}%</text>", W - r + 16.0, ny - 4.0, W - r + 26.0, ny, now_label.replace('&', "&amp;"), W - r + 26.0, ny + 16.0, last.2, last.1);
    s.push_str("</svg>");
    s
}

/// 고시마다 새 I 본드의 첫 금리: 고정(파랑, 평생 간다) 위에 물가 몫(회색). 물가가 내려 고정까지 깎이면 0%까지만. rows: (달 번호, 고정, 합성)
pub fn ibond_rates(rows: &[(i32, f64, f64)], title: &str) -> String {
    let Some(last) = rows.last() else { return format!("{}</svg>", head(title)) };
    let (l, r, t, b) = (34.0, 12.0, 52.0, 26.0);
    let hi = rows.iter().map(|x| x.2.max(x.1)).fold(0.0_f64, f64::max).ceil();
    let w = (W - l - r) / rows.len() as f64;
    let x = |i: usize| l + i as f64 * w;
    let y = |v: f64| t + (hi - v) / hi * (H - t - b);
    let mut s = head(title);
    let _ = write!(s, "<rect x=\"{l}\" y=\"9\" width=\"11\" height=\"11\" fill=\"{BLUE}\"/><text x=\"{}\" y=\"19\" fill=\"{INK}\" font-size=\"13\">Fixed rate, for the bond's life</text><rect x=\"{}\" y=\"9\" width=\"11\" height=\"11\" fill=\"#cbd5e1\"/><text x=\"{}\" y=\"19\" fill=\"{INK}\" font-size=\"13\">Inflation part, first six months</text>", l + 16.0, l + 218.0, l + 234.0);
    for v in (0..=hi as i32).step_by(2) {
        let _ = write!(s, "<line x1=\"{l}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"#eef2f7\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\">{v}%</text>", W - r, y(v as f64), y(v as f64), l - 5.0, y(v as f64) + 4.0);
    }
    for (i, (m, f, c)) in rows.iter().enumerate() {
        let f = f.min(*c);
        let _ = write!(s, "<g><title>{}-{:02}: fixed {:.2}%, first rate {:.2}%</title>", m / 12, m % 12 + 1, rows[i].1, c);
        if c > &f { let _ = write!(s, "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"#cbd5e1\"/>", x(i), y(*c), w - 1.2, y(f) - y(*c)); }
        if f > 0.0 { let _ = write!(s, "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"{BLUE}\"/>", x(i), y(f), w - 1.2, y(0.0) - y(f)); }
        s.push_str("</g>");
        if m % 12 == 4 && (m / 12) % 5 == 0 { let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\">{}</text>", x(i) + w / 2.0, H - 8.0, m / 12); }
    }
    let _ = write!(s, "<line x1=\"{l}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{INK}\"/>", W - r, y(0.0), y(0.0));
    // 이름표 셋: 가장 높은 첫 금리, 가장 높은 고정금리, 지금
    let halo = "stroke=\"#fff\" stroke-width=\"4\" paint-order=\"stroke\"";
    let top = |f: &dyn Fn(&(i32, f64, f64)) -> f64| rows.iter().enumerate().fold(0, |a, (i, r)| if f(r) > f(&rows[a]) { i } else { a });
    let (hc, hf) = (top(&|r| r.2), top(&|r| r.1));
    let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"#0f172a\" font-size=\"13\" font-weight=\"600\" {halo}>{:.2}%, {}</text>", x(hc), y(rows[hc].2) - 6.0, rows[hc].2, rows[hc].0 / 12);
    let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"{BLUE}\" font-size=\"13\" font-weight=\"600\" {halo}>{:.2}% fixed, {}</text>", x(hf) - 14.0, y(rows[hf].2) - 6.0, rows[hf].1, rows[hf].0 / 12);
    // 지금 막대는 오른쪽 끝이라 두 줄로 세운다: 한 줄이면 2022년의 높은 막대를 덮는다
    let _ = write!(s, "<text text-anchor=\"end\" fill=\"#0f172a\" font-size=\"13\" font-weight=\"600\" {halo}><tspan x=\"{0:.1}\" y=\"{1:.1}\">Now</tspan><tspan x=\"{0:.1}\" y=\"{2:.1}\">{3:.2}%</tspan></text></svg>", W - 4.0, y(last.2) - 21.0, y(last.2) - 6.0, last.2);
    s
}

/// 산 달마다 한 점: 가로는 산 날 아는 값(국채 금리 - 고정금리), 세로는 끝까지 든 뒤 앞선 몫(연 %포인트). 문턱(cuts) 점선이 나눈 칸마다 앞선 달 수, 지금 값은 세로선.
pub fn hurdle(pts: &[(String, f64, f64)], cuts: &[f64], now: Option<f64>, labels: &[(String, f64, f64)], title: &str) -> String {
    const ORANGE: &str = "#eb6834";
    if pts.is_empty() { return format!("{}</svg>", head(title)); }
    let (l, r, t, b) = (36.0, 10.0, 62.0, 42.0);
    let lo = |f: &dyn Fn(&(String, f64, f64)) -> f64| pts.iter().map(f).fold(f64::MAX, f64::min);
    let hi = |f: &dyn Fn(&(String, f64, f64)) -> f64| pts.iter().map(f).fold(f64::MIN, f64::max);
    let (x0, x1) = (lo(&|p| p.1).min(0.0).floor(), hi(&|p| p.1).max(now.unwrap_or(0.0)).ceil());
    let (y0, y1) = (lo(&|p| p.2).min(0.0).floor(), hi(&|p| p.2).ceil());
    let x = |v: f64| l + (v - x0) / (x1 - x0) * (W - l - r);
    let y = |v: f64| t + (y1 - v) / (y1 - y0) * (H - t - b);
    let halo = "stroke=\"#fff\" stroke-width=\"4\" paint-order=\"stroke\"";
    let mut s = head(title);
    for v in y0 as i32..=y1 as i32 {
        let _ = write!(s, "<line x1=\"{l}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\">{}</text>", W - r, y(v as f64), y(v as f64), if v == 0 { INK } else { "#eef2f7" }, l - 5.0, y(v as f64) + 4.0, if v > 0 { format!("+{v}") } else { v.to_string() });
    }
    for v in x0 as i32..=x1 as i32 {
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\">{v}</text>", x(v as f64), H - b + 17.0);
    }
    let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\">5-year Treasury yield minus the bond's fixed rate, points</text>", (l + W - r) / 2.0, H - 6.0);
    // 칸마다 앞선 달 수(그림 위쪽): 답이 여기서 읽힌다
    let mut edge = vec![x0];
    edge.extend(cuts);
    edge.push(x1);
    for w in edge.windows(2) {
        let v: Vec<f64> = pts.iter().filter(|p| p.1 >= w[0] && p.1 < w[1]).map(|p| p.2).collect();
        let up = v.iter().filter(|g| **g > 0.0).count();
        let c = if up == v.len() { BLUE } else if up == 0 { ORANGE } else { INK };
        let _ = write!(s, "<text x=\"{:.1}\" y=\"32\" text-anchor=\"middle\" fill=\"{c}\" font-size=\"15\" font-weight=\"600\">{up} of {}</text>", (x(w[0]) + x(w[1])) / 2.0, v.len());
    }
    let _ = write!(s, "<text x=\"{l}\" y=\"14\" fill=\"{INK}\" font-size=\"13\">Purchase months when the I bond came out ahead</text>");
    let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"12\">points a year ahead</text>", l + 3.0, t - 7.0);
    for c in cuts {
        let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"20\" y2=\"{:.1}\" stroke=\"{GRAY}\" stroke-dasharray=\"4 3\"/>", x(*c), x(*c), H - b);
    }
    for (m, h, g) in pts {
        let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"3\" fill=\"{}\" fill-opacity=\"0.6\"><title>{m}: {h:.2} points, {g:+.2} a year</title></circle>", x(*h), y(*g), if *g > 0.0 { BLUE } else { ORANGE });
    }
    for (n, lx, ly) in labels {
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\" {halo}>{}</text>", x(*lx), y(*ly), n.replace('&', "&amp;"));
    }
    if let Some(v) = now {
        let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"44\" y2=\"{:.1}\" stroke=\"#0f172a\" stroke-width=\"2\"/><text x=\"{:.1}\" y=\"56\" text-anchor=\"end\" fill=\"#0f172a\" font-size=\"14\" font-weight=\"600\" {halo}>Now {v:.1}</text>", x(v), x(v), H - b, x(v) - 5.0);
    }
    s.push_str("</svg>");
    s
}

/// 달마다 평균 간격 막대, 0 위는 주황(위 이름), 아래는 파랑(아래 이름). --at 날짜에 세로 표시와 글자.
pub fn signbars(months: &[(i64, String, f64)], at: &[(i64, String)], names: (&str, &str), title: &str) -> String {
    if months.is_empty() { return format!("{}</svg>", head(title)); }
    let up = months.iter().filter(|m| m.2 > 0.0).count();
    let down = months.iter().filter(|m| m.2 < 0.0).count();
    let hi = (months.iter().map(|m| m.2).fold(0.0_f64, f64::max) * 4.0).ceil() / 4.0;
    let lo = (months.iter().map(|m| m.2).fold(0.0_f64, f64::min) * 4.0).floor() / 4.0;
    let (l, r, t, b) = (52.0, 24.0, T + 76.0, 30.0);
    let n = months.len() as f64;
    let bw = (W - l - r) / n;
    let x = |i: usize| l + i as f64 * bw;
    let y = |v: f64| t + (hi - v) / (hi - lo).max(1e-9) * (H - t - b);
    let mut s = head(title);
    let mut v = lo;
    while v <= hi + 1e-9 {
        let _ = write!(s, "<line x1=\"{l}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\">{}</text>", W - r, y(v), y(v), if v.abs() < 1e-9 { "#94a3b8" } else { "#eef2f7" }, l - 4.0, y(v) + 4.0, if v > 1e-9 { format!("+{v:.2}") } else { format!("{v:.2}") });
        v += 0.25;
    }
    for (i, m) in months.iter().enumerate() {
        let (y0, y1) = (y(m.2.max(0.0)), y(m.2.min(0.0)));
        let c = if m.2 >= 0.0 { "#eb6834" } else { BLUE };
        let _ = write!(s, "<rect x=\"{:.1}\" y=\"{y0:.1}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"{c}\"><title>{} {:+.2}</title></rect>", x(i) + 0.5, (bw - 1.0).max(0.8), (y1 - y0).max(0.5), m.1, m.2);
    }
    // 해 눈금: 1월 막대 아래
    for (i, m) in months.iter().enumerate() {
        if m.1.ends_with("-01") {
            let yr = &m.1[..4];
            let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"start\" fill=\"{INK}\" font-size=\"13\">{yr}</text>", x(i), H - 8.0);
        }
    }
    // 표시: 그 달 막대 왼쪽 가장자리에 점선, 글자는 그림 위쪽(막대와 겹치지 않게 맨 위 눈금 위)
    for (d, lab) in at {
        let Some(i) = months.iter().rposition(|m| m.0 <= *d) else { continue };
        let xp = x(i);
        let anchor = if xp > W - r - 120.0 { "end" } else { "start" };
        let tx = if anchor == "end" { xp - 4.0 } else { xp + 4.0 };
        let _ = write!(s, "<line x1=\"{xp:.1}\" x2=\"{xp:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{INK}\" stroke-dasharray=\"3 3\"/><text x=\"{tx:.1}\" y=\"{:.1}\" text-anchor=\"{anchor}\" fill=\"{INK}\" font-size=\"12\" font-weight=\"600\">{}</text>", t - 14.0, H - b, t - 18.0, lab.replace('&', "&amp;"));
    }
    // 범례: 위쪽 줄, 색 네모 + 이름 + 달 수
    let total = months.len();
    // 둘째 항목은 아랫줄에(한 줄이면 긴 이름이 겹치거나 잘렸다)
    let x2 = l;
    let _ = write!(s, "<rect x=\"{l}\" y=\"{:.1}\" width=\"12\" height=\"12\" rx=\"2\" fill=\"#eb6834\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">{}: {up} of {total} months</text>", T + 4.0, l + 18.0, T + 14.0, names.0.replace('&', "&amp;"));
    let _ = write!(s, "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"12\" height=\"12\" rx=\"2\" fill=\"{BLUE}\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">{}: {down} of {total} months</text>", x2, T + 24.0, x2 + 18.0, T + 34.0, names.1.replace('&', "&amp;"));
    s.push_str("</svg>");
    s
}

#[cfg(test)]
mod signbars_test {
    #[test]
    fn counts_months_each_side() {
        let m = vec![(1, "2022-01".to_string(), -0.3), (32, "2022-02".to_string(), -0.1), (60, "2022-03".to_string(), 0.2)];
        let svg = super::signbars(&m, &[(59, "Bank failures".into())], ("Jumbo cost more", "Jumbo cost less"), "t");
        assert!(svg.contains("Jumbo cost more: 1 of 3 months"));
        assert!(svg.contains("Jumbo cost less: 2 of 3 months"));
        assert!(svg.contains("Bank failures"));
        assert!(svg.contains("2022-01 -0.30"));
    }
}

#[cfg(test)]
mod levelgap_test {
    #[test]
    fn groups_get_average_and_now_label() {
        let pts = vec![(1, 7.0, 0.4), (2, 7.2, 0.5), (10, 7.1, 0.7), (11, 7.23, 0.72)];
        let svg = super::levelgap(&pts, &[(0, 5, "Before 2010".into()), (9, 20, "Since 2022".into())], "This week", "t");
        assert!(svg.contains("average gap 0.45"));
        assert!(svg.contains("average gap 0.71"));
        assert!(svg.contains("gap 0.72 at 7.23%"));
    }
}

pub fn spread(upper: &(String, Vec<(i64, f64)>), lower: &(String, Vec<(i64, f64)>), at: &[(i64, String)], ticks: &[(i64, String)], title: &str) -> String {
    let lmap: std::collections::HashMap<i64, f64> = lower.1.iter().cloned().collect();
    let pairs: Vec<(i64, f64, f64)> = upper.1.iter().filter_map(|&(d, u)| lmap.get(&d).map(|&l| (d, u, l))).collect();
    if pairs.is_empty() { return format!("{}</svg>", head(title)); }
    let lo = pairs.iter().map(|p| p.2).fold(f64::MAX, f64::min);
    let hi = pairs.iter().map(|p| p.1).fold(f64::MIN, f64::max);
    let (lo, hi) = ((lo - 1.0).floor().max(0.0), (hi + 1.0).ceil());
    let longest = [&upper.0, &lower.0].iter().map(|n| n.chars().count() + 7).max().unwrap_or(10) as f64;
    let (l, r, t, b) = (44.0, (12.0 + longest * 7.4).max(120.0), T + 22.0, 30.0);
    let (d0, d1) = (pairs[0].0, pairs[pairs.len() - 1].0);
    let x = |d: i64| l + (d - d0) as f64 / (d1 - d0).max(1) as f64 * (W - l - r);
    let y = |v: f64| t + (hi - v) / (hi - lo) * (H - t - b);
    let mut s = head(title);
    let step = if hi - lo > 12.0 { 5.0 } else if hi - lo > 6.0 { 2.0 } else { 1.0 };
    let mut v = (lo / step).ceil() * step;
    while v <= hi + 1e-9 {
        let _ = write!(s, "<line x1=\"{l}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"#eef2f7\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\">{v:.0}%</text>", W - r, y(v), y(v), l - 4.0, y(v) + 4.0);
        v += step;
    }
    // 사이 칠: 위 선을 따라 가고 아래 선을 거꾸로 돌아온다
    let mut poly: Vec<String> = pairs.iter().map(|p| format!("{:.1},{:.1}", x(p.0), y(p.1))).collect();
    poly.extend(pairs.iter().rev().map(|p| format!("{:.1},{:.1}", x(p.0), y(p.2))));
    let _ = write!(s, "<polygon points=\"{}\" fill=\"#fde7dc\"/>", poly.join(" "));
    for (pts, c) in [(pairs.iter().map(|p| (p.0, p.1)).collect::<Vec<_>>(), "#eb6834"), (pairs.iter().map(|p| (p.0, p.2)).collect(), BLUE)] {
        let d: Vec<String> = pts.iter().map(|p| format!("{:.1},{:.1}", x(p.0), y(p.1))).collect();
        let _ = write!(s, "<polyline points=\"{}\" fill=\"none\" stroke=\"{c}\" stroke-width=\"2.5\"/>", d.join(" "));
    }
    // 간격 괄호: 그날(없으면 가장 가까운 앞 날짜)의 두 값 사이 세로선과 글자
    for (d, lab) in at {
        let Some(p) = pairs.iter().rev().find(|p| p.0 <= *d).or(pairs.first()) else { continue };
        let xp = x(p.0);
        let (yu, yl) = (y(p.1), y(p.2));
        let text = if lab.is_empty() { format!("+{:.1} pts", p.1 - p.2) } else { lab.replace('&', "&amp;") };
        // 글자는 칠한 칸 가운데, 오른쪽 끝 괄호면 왼쪽으로
        let anchor = if xp > W - r - 60.0 { "end" } else { "start" };
        let tx = if anchor == "end" { xp - 6.0 } else { xp + 6.0 };
        // 칸이 좁으면(50px 미만) 글자를 아래 선 밑 빈 곳에: 칸 안에 두면 위아래 선을 덮었다(2026-12-13)
        // 글자 폭(약 80px) 안에서 아래 선이 가장 낮은 곳 밑으로(선이 오른쪽으로 내려가면 글자를 지나갔다)
        let span = |q: f64| if anchor == "end" { q >= tx - 80.0 && q <= tx } else { q >= tx && q <= tx + 80.0 };
        let floor = pairs.iter().filter(|q| span(x(q.0))).map(|q| y(q.2)).fold(yl, f64::max);
        // 넓으면 글자 폭 안에서 위 선의 가장 낮은 점과 아래 선의 가장 높은 점 사이 빈 칸 가운데: 괄호 높이 가운데에 두면 위 선이 지나갔다(2026-12-13 콜드 리드)
        let tw = text.len() as f64 * 7.0;
        let near = |q: f64| if anchor == "end" { q >= tx - tw && q <= tx } else { q >= tx && q <= tx + tw };
        let ceil = pairs.iter().filter(|q| near(x(q.0))).map(|q| y(q.1)).fold(yu, f64::max);
        let roof = pairs.iter().filter(|q| near(x(q.0))).map(|q| y(q.2)).fold(yl, f64::min);
        let (ty, halo) = if yl - yu < 50.0 { (floor + 18.0, "#fff") } else if roof - ceil >= 15.0 { ((ceil + roof) / 2.0 + 4.0, "#fde7dc") } else { ((yu + yl) / 2.0 + 4.0, "#fde7dc") };
        let _ = write!(s, "<line x1=\"{xp:.1}\" x2=\"{xp:.1}\" y1=\"{yu:.1}\" y2=\"{yl:.1}\" stroke=\"{INK}\" stroke-width=\"1.5\"/><text x=\"{tx:.1}\" y=\"{:.1}\" text-anchor=\"{anchor}\" fill=\"{INK}\" font-size=\"13\" font-weight=\"600\" stroke=\"{halo}\" stroke-width=\"4\" paint-order=\"stroke\">{text}</text>", ty);
    }
    let last = pairs[pairs.len() - 1];
    let (mut yu, mut yl) = (y(last.1) + 4.0, y(last.2) + 4.0);
    if yl - yu < 18.0 { let m = (yu + yl) / 2.0; yu = m - 9.0; yl = m + 9.0; }
    let _ = write!(s, "<text x=\"{:.1}\" y=\"{yu:.1}\" fill=\"#eb6834\" font-size=\"13\" font-weight=\"600\">{} {:.2}%</text>", W - r + 6.0, upper.0.replace('&', "&amp;"), last.1);
    let _ = write!(s, "<text x=\"{:.1}\" y=\"{yl:.1}\" fill=\"{BLUE}\" font-size=\"13\" font-weight=\"600\">{} {:.2}%</text>", W - r + 6.0, lower.0.replace('&', "&amp;"), last.2);
    for (d, lab) in ticks {
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\">{lab}</text>", x(*d), H - 8.0);
    }
    s.push_str("</svg>");
    s
}

#[cfg(test)]
mod tracker_since_test {
    #[test]
    fn since_draws_second_median() {
        let pts: Vec<crate::series::Point> = (0..40).map(|i| crate::series::Point { date: format!("{}-01-01", 1980 + i), day: crate::series::day_number(&format!("{}-01-01", 1980 + i)).unwrap(), value: if i < 20 { 15.0 } else { 10.0 } }).collect();
        let svg = super::tracker_since(&pts, &pts, "t", "%", 1, &[], "", 0.8, "Now", 2, Some("2000-01-01"));
        assert!(svg.contains("Median since 2000 10.00%"));
        assert!(!super::tracker(&pts, &pts, "t", "%", 1, &[], "", 0.8, "Now", 2).contains("Median since"));
    }
}

#[cfg(test)]
mod spread_test {
    #[test]
    fn spread_shades_and_labels_gap() {
        let u = ("Cards".to_string(), vec![(0, 16.0), (100, 15.0), (200, 21.0)]);
        let l = ("Personal loans".to_string(), vec![(0, 14.0), (100, 13.0), (200, 12.0)]);
        let svg = super::spread(&u, &l, &[(0, String::new()), (200, String::new())], &[(0, "1994".into())], "t");
        assert!(svg.contains("+2.0 pts") && svg.contains("+9.0 pts") && svg.contains("<polygon") && svg.contains("Cards 21.00%") && svg.contains("Personal loans 12.00%"));
    }
}

#[cfg(test)]
mod lines_test {
    #[test]
    fn lines_draws_each_series_and_mark() {
        let sers = vec![("Fed".to_string(), vec![(0, 5.5), (100, 4.5)]), ("10-year".to_string(), vec![(0, 3.8), (100, 4.6)])];
        let svg = super::lines(&sers, Some((50, "First cut")), &[(0, "Jun".into())], "t");
        assert!(svg.contains("Fed 4.50%") && svg.contains("10-year 4.60%") && svg.contains(">First cut<") && svg.ends_with("</svg>"));
    }
}


/// 해마다 그해 안의 가장 깊은 하락(그해 최고 종가에서 그 뒤 최저 종가, 막대 아래로)과 그해 등락(점).
/// '조정은 몇 년에 한 번 오나'와 '그래도 그해는 올랐나'를 한 그림에(2026-11-20). line: 짚을 하락 깊이(예: 0.10)
pub fn intrayear(rows: &[(i32, f64, f64)], line: f64, title: &str) -> String {
    let lo = rows.iter().map(|r| r.1.min(r.2)).fold(-0.1_f64, f64::min).min(-line) * 1.08;
    let hi = rows.iter().map(|r| r.2).fold(0.1_f64, f64::max) * 1.08;
    let (l, r, t, b) = (44.0, 16.0, T + 22.0, 46.0);
    let n = rows.len().max(1) as f64;
    let bw = (W - l - r) / n;
    let x = |i: usize| l + i as f64 * bw;
    let y = |v: f64| t + (hi - v) / (hi - lo) * (H - t - b);
    let mut s = head(title);
    for v in [-0.4_f64, -0.2, 0.0, 0.2, 0.4] {
        if v < lo || v > hi { continue; }
        let _ = write!(s, "<line x1=\"{l}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\">{}{:.0}%</text>",
            W - r, y(v), y(v), if v == 0.0 { INK } else { "#eef2f7" }, l - 4.0, y(v) + 4.0, if v > 0.0 { "+" } else { "" }, v * 100.0);
    }
    // 짚는 깊이 선
    let _ = write!(s, "<line x1=\"{l}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{INK}\" stroke-dasharray=\"3 3\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\" font-weight=\"600\">-{:.0}%</text>",
        W - r, y(-line), y(-line), l - 4.0, y(-line) + 4.0, line * 100.0);
    for (i, (_, drop, ret)) in rows.iter().enumerate() {
        let c = if -drop >= 0.20 { "#1e3a8a" } else if -drop >= line { BLUE } else { GRAY }; // 20% 넘은 해는 짙게: 13해를 그림에서 바로 센다(설계 검토 2026-11-20)
        let _ = write!(s, "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"{c}\"/>", x(i) + 0.5, y(0.0), (bw - 1.0).max(1.0), y(*drop) - y(0.0));
        let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"2\" fill=\"#eb6834\"/>", x(i) + bw / 2.0, y(*ret));
    }
    // 마지막 해가 진행 중이면 'so far'(설계 검토: 셈은 1950~2025인데 그림엔 2026이 있다)
    if let Some((yr, _, ret)) = rows.last() {
        if *yr >= 2026 {
            let i = rows.len() - 1;
            let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"12\">{yr} so far</text>", x(i) + bw, y(ret.max(0.0)) - 10.0);
        }
    }
    // 가로축: 10년마다
    for (i, (yr, _, _)) in rows.iter().enumerate() {
        if yr % 10 == 0 {
            let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\">{yr}</text>", x(i) + bw / 2.0, H - b + 16.0);
        }
    }
    let ly = H - 8.0;
    let _ = write!(s, "<rect x=\"{l}\" y=\"{:.1}\" width=\"10\" height=\"10\" fill=\"{BLUE}\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">fell {:.0}%+ within the year</text><circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"4\" fill=\"#eb6834\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">how the year ended</text><rect x=\"{:.1}\" y=\"{:.1}\" width=\"10\" height=\"10\" fill=\"#1e3a8a\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">20%+</text></svg>",
        ly - 10.0, l + 14.0, ly, line * 100.0, l + 214.0, ly - 4.0, l + 222.0, ly, l + 360.0, ly - 10.0, l + 374.0, ly);
    s
}

#[cfg(test)]
mod intrayear_test {
    #[test]
    fn intrayear_marks_deep_years() {
        let rows = vec![(1990, -0.2, -0.06), (1991, -0.06, 0.26)];
        let svg = super::intrayear(&rows, 0.10, "t");
        assert!(svg.contains("#2563eb") && svg.contains("how the year ended") && svg.ends_with("</svg>"));
    }
}


/// 줄마다 이름 하나, 같은 축(%)에 표시 여러 개(예: 평소 1년 변화 · 올해 변화 · 연말 할인 폭). 0 세로선.
/// '할인이 1년 추세보다 작다'를 위치로 보이려고(설계 검토 2026-11-20). 값은 비율(0.097 = 9.7%)
/// unit: "pt"(금리 %p), "yr"(년, 0부터 오른쪽으로: 회복까지 걸린 해), 그 밖은 %
/// 인상(또는 인하) 사이클마다 한 줄: 첫 변화부터 각 변화가 며칠째에 왔나(점), 두 번째 점까지 날 수 이름표.
/// next: 아직 열린 사이클의 다음 회의(빈 원과 이름표). 가로축은 해(0~max_days), 휴대폰 폭에서 줄마다 34px(2026-12-02 연준 두 번째 인상 글)
pub fn moves(rows: &[(String, Vec<f64>, Option<(f64, String)>)], max_days: f64, title: &str) -> String {
    let (l, r, t, b) = (122.0, 24.0, T + 22.0, 40.0);
    let hh = t + b + rows.len() as f64 * 34.0;
    let x = |d: f64| l + d.min(max_days) / max_days * (W - l - r);
    let mut s = head(title).replacen(&format!("viewBox=\"0 0 {W} {H}\" width=\"{W}\" height=\"{H}\""), &format!("viewBox=\"0 0 {W} {hh}\" width=\"{W}\" height=\"{hh}\""), 1);
    let mut yr = 0.0;
    while yr * 365.0 <= max_days + 1.0 {
        let xv = x(yr * 365.0);
        let _ = write!(s, "<line x1=\"{xv:.1}\" x2=\"{xv:.1}\" y1=\"{t}\" y2=\"{:.1}\" stroke=\"{}\"/><text x=\"{xv:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"12\">{}</text>",
            hh - b, if yr == 0.0 { INK } else { "#eef2f7" }, hh - b + 16.0, if yr == 0.0 { "first move".to_string() } else { format!("{yr:.0} yr") });
        yr += 1.0;
    }
    for (i, (name, days, next)) in rows.iter().enumerate() {
        let y = t + 34.0 * (i as f64 + 0.5);
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\">{}</text>", l - 10.0, y + 4.0, name.replace('&', "&amp;"));
        let last = days.iter().cloned().fold(0.0_f64, f64::max).min(max_days);
        let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{y:.1}\" y2=\"{y:.1}\" stroke=\"{SHADE}\" stroke-width=\"2\"/>", x(0.0), x(last));
        for (k, d) in days.iter().enumerate() {
            if *d > max_days { continue; }
            let fill = if k < 2 { BLUE } else { GRAY };
            let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{y:.1}\" r=\"5\" fill=\"{fill}\" stroke=\"#fff\" stroke-width=\"1.5\"/>", x(*d));
        }
        // 두 번째 변화까지 날 수(없으면 '한 번뿐'), 두 번째 점 위에
        match (days.get(1), next) {
            (Some(d2), _) => { let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"11\">{:.0} days</text>", x(*d2) + 7.0, y - 7.0, d2); }
            (None, Some((d, label))) => {
                let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{y:.1}\" y2=\"{y:.1}\" stroke=\"{BLUE}\" stroke-width=\"1.5\" stroke-dasharray=\"3 3\"/><circle cx=\"{:.1}\" cy=\"{y:.1}\" r=\"5\" fill=\"#fff\" stroke=\"{BLUE}\" stroke-width=\"2\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"11\">{}</text>",
                    x(0.0) + 6.0, x(*d) - 6.0, x(*d), x(*d) + 8.0, y - 7.0, label.replace('&', "&amp;"));
            }
            (None, None) => { let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"11\">no second hike</text>", x(0.0) + 10.0, y - 7.0); }
        }
    }
    s.push_str("</svg>");
    s
}

#[cfg(test)]
mod moves_test {
    #[test]
    fn moves_marks_second_gap_and_open_cycle() {
        let rows = vec![("1994".to_string(), vec![0.0, 46.0, 120.0], None),
                        ("1997".to_string(), vec![0.0], None),
                        ("2026".to_string(), vec![0.0], Some((84.0, "Dec. 9?".to_string())))];
        let s = super::moves(&rows, 1100.0, "t");
        assert!(s.contains("46 days") && s.contains("no second hike") && s.contains("Dec. 9?") && s.contains("1 yr"), "{s}");
    }
}

pub fn rowdots(rows: &[(String, Vec<f64>)], marks: &[String], unit: &str, line: Option<(f64, &str)>, title: &str) -> String {
    let points = unit == "pt";
    let years = unit == "yr";
    const C: [&str; 4] = ["#94a3b8", "#2563eb", "#eb6834", "#0f172a"];
    let all: Vec<f64> = rows.iter().flat_map(|r| r.1.iter().cloned()).collect();
    let lo = all.iter().cloned().fold(0.0_f64, f64::min) * 1.1;
    let share = unit == "share";
    let mins = unit == "min"; // 일한 분(2026-12-16 장바구니 worktime): 눈금 1·2·5·10분, 부호 없이 // 몫(0~1, 연준 움직임 중 따라간 몫): 눈금에 + 부호 없이, 기준선까지 축을 넓힌다(2026-12-07 예금 베타)
    let hi = all.iter().cloned().fold(0.0_f64, f64::max).max(line.map_or(0.0, |l| l.0)) * 1.1;
    // 왼쪽 여백은 가장 긴 이름을 따른다(13px 글자 약 7px, 2026-12-16 장바구니 품목 이름이 잘렸다)
    let l = rows.iter().map(|r| r.0.chars().count()).max().unwrap_or(0) as f64 * 7.0 + 16.0;
    let (l, r, t, b) = (l.max(118.0), 20.0, T + 22.0, 52.0);
    let x = |v: f64| l + (v - lo) / (hi - lo).max(1e-9) * (W - l - r);
    // 줄이 많으면(24줄 IPO 표) 줄마다 22px를 지키도록 높이를 늘린다(2026-12-01: 280px에 24줄이면 이름이 겹쳤다)
    let hh = H.max(t + b + rows.len() as f64 * 22.0);
    let rh = (hh - t - b) / rows.len().max(1) as f64;
    let mut s = head(title).replacen(&format!("viewBox=\"0 0 {W} {H}\" width=\"{W}\" height=\"{H}\""), &format!("viewBox=\"0 0 {W} {hh}\" width=\"{W}\" height=\"{hh}\""), 1);
    // points: 값이 %p(금리 변화)일 때 눈금을 1 pt 단위로
    let steps: &[f64] = if mins { &[1.0, 2.0, 5.0, 10.0] } else if points { &[0.5, 1.0, 2.0] } else if years { &[1.0, 2.0, 5.0] } else if share { &[0.1, 0.2, 0.25] } else { &[0.02, 0.05, 0.1] };
    let step = steps.iter().cloned().find(|st| (hi - lo) / st <= 8.0).unwrap_or(steps[steps.len() - 1]);
    let mut v = (lo / step).ceil() * step;
    while v <= hi + 1e-9 {
        let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{t}\" y2=\"{:.1}\" stroke=\"{}\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"12\">{}</text>",
            x(v), x(v), hh - b, if v.abs() < 1e-9 { INK } else { "#eef2f7" }, x(v), hh - b + 14.0,
            if v.abs() < 1e-9 { "0".to_string() } else if years { format!("{v} yr") } else if mins { format!("{v} min") } else if points { format!("{}{} pt", if v > 0.0 { "+" } else { "" }, v) } else { format!("{}{:.0}%", if v > 0.0 && unit != "level" && !share { "+" } else { "" }, v * 100.0) });
        v += step;
    }
    // --line "값|이름": 기준선(예: 중앙값) 점선과 위쪽 이름표. 점 아래에 깔리게 먼저 그린다
    if let Some((v, name)) = line {
        // 오른쪽 끝 가까운 선이면 이름표를 선 왼쪽으로(오른쪽에 두면 잘렸다)
        let right = x(v) + 4.0 + name.len() as f64 * 6.5 > W;
        let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{INK}\" stroke-dasharray=\"4 3\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"{}\" fill=\"{INK}\" font-size=\"12\">{}</text>",
            x(v), x(v), t - 4.0, hh - b, if right { x(v) - 4.0 } else { x(v) + 4.0 }, t - 8.0, if right { "end" } else { "start" }, name.replace('&', "&amp;"));
    }
    for (i, (name, vals)) in rows.iter().enumerate() {
        let y = t + rh * (i as f64 + 0.5);
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\">{}</text>", l - 8.0, y + 4.0, name.replace('&', "&amp;"));
        let (mn, mx) = vals.iter().fold((f64::MAX, f64::MIN), |a, &v| (a.0.min(v), a.1.max(v)));
        let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{y:.1}\" y2=\"{y:.1}\" stroke=\"#e2e8f0\" stroke-width=\"2\"/>", x(mn), x(mx));
        for (k, v) in vals.iter().enumerate() {
            // 년 단위: 겹치는 점이 서로 가리지 않게 뒤 표시일수록 작게(첫 표시는 큰 테두리 원). 같은 값이면 겹친 고리로 보인다
            let (r, fill, stroke) = if years {
                if k == 0 { (7.5, "#fff".to_string(), "#64748b".to_string()) } else { (6.5 - k as f64, C[k % C.len()].to_string(), "#fff".to_string()) }
            } else { (5.0, C[k % C.len()].to_string(), "#fff".to_string()) };
            let sw = if years && k == 0 { 2.5 } else { 1.5 };
            let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{y:.1}\" r=\"{r}\" fill=\"{fill}\" stroke=\"{stroke}\" stroke-width=\"{sw}\"/>", x(*v));
        }
        // 년 단위: 5년 넘는 긴 기다림은 가장 긴 값 오른쪽에 숫자
        if years && mx >= 5.0 {
            let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"12\">{:.0} yr</text>", x(mx) + 14.0, y + 4.0, mx);
        }
    }
    let ly = hh - 10.0;
    // 범례가 오른쪽 끝을 넘으면 왼쪽으로 당긴다(2026-12-16 3% 글: 세 번째 표시 이름이 잘렸다)
    let lw: f64 = marks.iter().map(|m| 26.0 + m.len() as f64 * 7.0).sum();
    let mut lx = l.min(W - 8.0 - lw).max(8.0);
    for (k, m) in marks.iter().enumerate() {
        let (lf, ls) = if years && k == 0 { ("#fff", "#64748b") } else { (C[k % C.len()], "none") };
        let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"5\" fill=\"{lf}\" stroke=\"{ls}\" stroke-width=\"2\"/><text x=\"{:.1}\" y=\"{ly:.1}\" fill=\"{INK}\" font-size=\"13\">{}</text>", lx + 5.0, ly - 4.0, lx + 14.0, m.replace('&', "&amp;"));
        lx += 26.0 + m.len() as f64 * 7.0;
    }
    s.push_str("</svg>");
    s
}

#[cfg(test)]
mod rowdots_test {
    #[test]
    fn dots_draws_rows_and_legend() {
        let rows = vec![("Computers".to_string(), vec![-0.09, 0.097, -0.007])];
        let svg = super::rowdots(&rows, &["Usual year".into(), "This year".into(), "Holiday dip".into()], "", None, "t");
        assert!(svg.contains(">+5%<"));
        let pts = super::rowdots(&[("1994".to_string(), vec![3.0, 1.59, 1.83])], &["Fed".into()], "pt", None, "t");
        assert!(pts.contains(">+1 pt<") && !pts.contains("%<"));
        let yrs = super::rowdots(&[("1973".to_string(), vec![7.5, 3.5, 12.0])], &["Price".into()], "yr", Some((2.0, "Median")), "t");
        assert!(yrs.contains(">10 yr<") && !yrs.contains("%<") && !yrs.contains("+"));
        assert!(yrs.contains(">12 yr<")); // 5년 넘는 줄은 가장 긴 값에 숫자
        let sh = super::rowdots(&[("2022".to_string(), vec![0.92, 0.3, 0.07])], &["T-bill".into()], "share", Some((1.0, "All of the Fed's move")), "t");
        assert!(sh.contains(">100%<") && sh.contains(">40%<") && !sh.contains(">+") && sh.contains("text-anchor=\"end\" fill=\"#"));
        assert!(yrs.contains(">Median<") && yrs.contains("stroke-dasharray"));
        assert!(svg.contains(">Computers<") && svg.contains(">Holiday dip<") && svg.ends_with("</svg>"));
    }
}

/// 침체 뒤 그림: 줄마다 침체 하나. 회색 막대 = 공식 침체(시작→끝), 파랑 막대 = 끝→일자리가 시작 전 고점을 되찾은 달,
/// 주황 눈금 = 실업률이 가장 높았던 달. "공식 끝"과 "일자리로 느끼는 끝"의 차이를 같은 달 축에서 길이로 읽게(B5)
pub fn aftermath(rows: &[(String, f64, Option<f64>, f64)], title: &str) -> String {
    const ORANGE: &str = "#ea580c";
    let (row, leg) = (24.0, 46.0);
    let h = T + leg + rows.len() as f64 * row + B + 8.0;
    let max = rows.iter().map(|r| r.1 + r.2.unwrap_or(0.0)).fold(12.0, f64::max);
    let xmax = (max / 12.0).ceil() * 12.0;
    let (l, r) = (48.0, 34.0);
    let x = |v: f64| l + v / xmax * (W - l - r);
    let mut s = head(title).replacen(&format!("0 0 {W} {H}\" width=\"{W}\" height=\"{H}\""), &format!("0 0 {W} {h}\" width=\"{W}\" height=\"{h}\""), 1);
    let _ = write!(s, "<rect x=\"2\" y=\"{:.1}\" width=\"16\" height=\"10\" rx=\"2\" fill=\"{GRAY}\"/><text x=\"24\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">Recession</text>\
<rect x=\"104\" y=\"{:.1}\" width=\"16\" height=\"10\" rx=\"2\" fill=\"{BLUE}\"/><text x=\"126\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">After the end, until jobs were back</text>\
<line x1=\"2\" x2=\"2\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{ORANGE}\" stroke-width=\"3\"/><text x=\"10\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">Unemployment rate at its peak</text>",
                   T + 2.0, T + 11.0, T + 2.0, T + 11.0, T + 19.0, T + 32.0, T + 30.0);
    let top = T + leg;
    let mut v = 0.0;
    while v <= xmax + 1e-9 {
        let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{top}\" y2=\"{:.1}\" stroke=\"#eef2f7\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\">{}</text>",
                       x(v), x(v), h - B, x(v), h - B + 16.0, if v == 0.0 { "Start".to_string() } else { format!("{} yr", v / 12.0) });
        v += 12.0;
    }
    for (k, (name, months, back, peak)) in rows.iter().enumerate() {
        let y = top + k as f64 * row + 6.0;
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"14\">{}</text><rect x=\"{l}\" y=\"{y:.1}\" width=\"{:.1}\" height=\"12\" rx=\"2\" fill=\"{GRAY}\"/>",
                       l - 8.0, y + 11.0, name.replace('&', "&amp;"), (x(*months) - l - 1.0).max(2.0));
        let end = match back {
            Some(b) => { let _ = write!(s, "<rect x=\"{:.1}\" y=\"{y:.1}\" width=\"{:.1}\" height=\"12\" rx=\"2\" fill=\"{BLUE}\"/>", x(*months) + 1.0, (x(months + b) - x(*months) - 1.0).max(2.0)); months + b }
            None => *months,
        };
        let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{ORANGE}\" stroke-width=\"3\" stroke-linecap=\"round\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">{}</text>",
                       x(*peak), x(*peak), y - 3.0, y + 15.0, x(end.max(*peak)) + 6.0, y + 11.0, back.map_or(String::new(), |b| format!("+{b:.0} mo")));
    }
    s.push_str("</svg>");
    s
}

#[cfg(test)]
mod aftermath_test {
    #[test]
    fn aftermath_draws_two_bars_and_tick_per_row() {
        let rows = vec![("2008".to_string(), 18.0, Some(59.0), 21.0), ("2020".to_string(), 2.0, Some(26.0), 1.0)];
        let svg = super::aftermath(&rows, "t");
        assert_eq!(svg.matches("fill=\"#2563eb\"").count(), 1 + 2);
        assert!(svg.contains(">+59 mo<") && svg.contains(">+26 mo<"));
        assert!(svg.ends_with("</svg>"));
    }
}

/// 가로 막대: 줄마다 이름과 값 하나(%p), 기준선 하나(예: 첫 인상 폭 0.25). 기준을 넘은 막대는 진한 회색, 못 넘은 막대는 연한 회색,
/// 강조 줄(--highlight)은 파랑. "모든 사례에서 얼마나 움직였나"를 선 다발 대신 길이로(독자 3명이 선 그림을 복잡하다고 짚음, 2026-11-21)
/// 양쪽 가로 막대(2026-11-30 메모리 가격): 하락은 0선 왼쪽 주황, 상승은 오른쪽(highlight는 파랑, 그 밖은 회색). 값 이름표는 정수 %.
pub fn diverge(rows: &[(String, f64)], highlight: &str, unit: &str, title: &str) -> String {
    const ORANGE: &str = "#eb6834";
    let (row, top) = (34.0, T + 30.0);
    let h = top + rows.len() as f64 * row + B + 8.0;
    let lo = rows.iter().map(|r| r.1).fold(0.0, f64::min);
    let hi = rows.iter().map(|r| r.1).fold(0.0, f64::max);
    let l = rows.iter().map(|r| r.0.chars().count()).max().map(|n| n as f64 * 7.6 + 14.0).unwrap_or(52.0).max(52.0);
    let (pl, pr) = (l + 52.0, W - 64.0);
    let x = |v: f64| pl + (v - lo) / (hi - lo).max(1e-9) * (pr - pl);
    let mut s = head(title).replacen(&format!("0 0 {W} {H}\" width=\"{W}\" height=\"{H}\""), &format!("0 0 {W} {h}\" width=\"{W}\" height=\"{h}\""), 1);
    let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{INK}\"/>", x(0.0), x(0.0), top - 6.0, h - B);
    for (k, (name, v)) in rows.iter().enumerate() {
        let y = top + k as f64 * row + 8.0;
        let hl = name == highlight;
        let c = if *v < 0.0 { ORANGE } else if hl { BLUE } else { GRAY };
        let (a, b) = if *v < 0.0 { (x(*v), x(0.0)) } else { (x(0.0), x(*v)) };
        let lab = format!("{}{:.0}{unit}", if *v > 0.0 && !unit.starts_with('=') { "+" } else { "" }, v).replace("%=", "%").replacen('=', "", 1);
        let (lx, anchor) = if *v < 0.0 { (a - 6.0, "end") } else { (b + 6.0, "start") };
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{}\" font-size=\"14\"{}>{}</text><rect x=\"{a:.1}\" y=\"{y:.1}\" width=\"{:.1}\" height=\"16\" rx=\"2\" fill=\"{c}\"/><text x=\"{lx:.1}\" y=\"{:.1}\" text-anchor=\"{anchor}\" fill=\"{INK}\" font-size=\"13\" font-weight=\"600\">{}</text>",
            l - 8.0, y + 13.0, if hl { BLUE } else { INK }, if hl { " font-weight=\"600\"" } else { "" }, name.replace('&', "&amp;"), (b - a).max(2.0), y + 13.0, lab.replace('-', "−"));
    }
    s.push_str("</svg>");
    s
}

#[cfg(test)]
mod diverge_test {
    #[test]
    fn diverge_signs() {
        let rows = vec![("After 2014".to_string(), -48.0), ("2026".to_string(), 180.0)];
        let svg = super::diverge(&rows, "2026", "%", "t");
        assert!(svg.contains(">−48%<") && svg.contains(">+180%<") && svg.contains("#eb6834") && svg.contains("#2563eb"));
    }
}

/// 구간 범위(2026-12-01 대출 금리 역사): 줄마다 최근 n년의 최저~최고 막대, 중간값 눈금, 지금 값 점과 '몇 %의 주보다 높음'.
pub fn windows(rows: &[(String, f64, f64, f64, f64, f64)], now_label: &str, suffix: &str, title: &str) -> String {
    const DARK: &str = "#0f172a";
    let lo = rows.iter().map(|r| r.1).fold(f64::MAX, f64::min).floor() - 1.0;
    let hi = rows.iter().map(|r| r.2).fold(f64::MIN, f64::max).ceil();
    let (l, r, t) = (110.0, 60.0, T + 40.0);
    let rh = ((H - t - B - 20.0) / rows.len().max(1) as f64).min(56.0);
    let x = |v: f64| l + (v - lo) / (hi - lo).max(1e-9) * (W - l - r);
    let mut s = head(title);
    let mut v = lo;
    while v <= hi + 1e-9 {
        let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"#eef2f7\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"12\">{v}{suffix}</text>", x(v), x(v), t - 10.0, t + rh * rows.len() as f64, x(v), t + rh * rows.len() as f64 + 16.0);
        v += 1.0;
    }
    for (i, (name, a, b, med, now, rank)) in rows.iter().enumerate() {
        let y = t + rh * (i as f64 + 0.5);
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\">{}</text>", l - 10.0, y + 4.0, name.replace('&', "&amp;"));
        let _ = write!(s, "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"12\" rx=\"6\" fill=\"{SHADE}\"/><line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{GRAY}\" stroke-width=\"2\"/>", x(*a), y - 6.0, x(*b) - x(*a), x(*med), x(*med), y - 9.0, y + 9.0);
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"11\">{a:.2}{suffix}</text><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"11\">{b:.2}{suffix}</text>", x(*a) - 4.0, y + 4.0, x(*b) + 4.0, y + 4.0);
        let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{y:.1}\" r=\"6\" fill=\"{BLUE}\" stroke=\"#fff\" stroke-width=\"1.5\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{DARK}\" font-size=\"12\" font-weight=\"600\">higher than {:.0}% of weeks</text>", x(*now), x(*now), y + 22.0, rank * 100.0);
    }
    let ly = H - 8.0;
    let _ = write!(s, "<circle cx=\"24\" cy=\"{:.1}\" r=\"6\" fill=\"{BLUE}\"/><text x=\"34\" y=\"{ly:.1}\" fill=\"{INK}\" font-size=\"12\">{}</text><rect x=\"150\" y=\"{:.1}\" width=\"22\" height=\"10\" rx=\"5\" fill=\"{SHADE}\"/><text x=\"178\" y=\"{ly:.1}\" fill=\"{INK}\" font-size=\"12\">Lowest to highest week</text><line x1=\"340\" x2=\"340\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{GRAY}\" stroke-width=\"2\"/><text x=\"346\" y=\"{ly:.1}\" fill=\"{INK}\" font-size=\"12\">Median</text>", ly - 4.0, now_label.replace('&', "&amp;"), ly - 9.0, ly - 12.0, ly + 2.0);
    s.push_str("</svg>");
    s
}

/// 비중 쌓은 막대(2026-12-01 FHFA 기존 대출 금리 분포): 열마다 한 시점, 아래부터 구간 순서, 마지막 구간(예: 6% 이상)은 주황, 나머지는 파랑 농도.
pub fn shares(cols: &[(String, Vec<f64>)], names: &[String], title: &str) -> String {
    const ORANGE: &str = "#eb6834";
    let blues = ["#1e3a8a", "#2563eb", "#60a5fa", "#bfdbfe"];
    let (l, r, t, b) = (40.0, 110.0, T + 24.0, 40.0);
    let n = cols.len().max(1) as f64;
    let bw = (W - l - r) / n;
    let y = |v: f64| t + (1.0 - v) * (H - t - b);
    let mut s = head(title);
    for v in [0.0, 0.25, 0.5, 0.75, 1.0] {
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"12\">{}</text>", l - 4.0, y(v) + 4.0, pct(v));
    }
    let k = names.len();
    for (i, (lab, v)) in cols.iter().enumerate() {
        let mut acc = 0.0;
        for (j, share) in v.iter().enumerate() {
            let c = if j + 1 == k { ORANGE } else { blues[j.min(blues.len() - 1)] };
            let _ = write!(s, "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"{c}\"><title>{lab} {}: {}</title></rect>", l + i as f64 * bw + 1.0, y(acc + share), (bw - 2.0).max(1.0), y(acc) - y(acc + share), names[j].replace('&', "&amp;"), pct(*share));
            acc += share;
        }
        if i == 0 || i + 1 == cols.len() || (i % 3 == 0 && cols.len() - i > 2) {
            let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"12\">{}</text>", l + (i as f64 + 0.5) * bw, H - b + 16.0, lab);
        }
    }
    // 오른쪽 이름표: 마지막 열의 구간 가운데에, 값과 함께
    if let Some((_, v)) = cols.last() {
        let mut acc = 0.0;
        for (j, share) in v.iter().enumerate() {
            let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"12\">{} {}</text>", W - r + 6.0, y(acc + share / 2.0) + 4.0, names[j].replace('&', "&amp;"), pct(*share));
            acc += share;
        }
    }
    s.push_str("</svg>");
    s
}

pub fn hbars(rows: &[(String, f64)], line: Option<(f64, String)>, highlight: &str, unit: &str, title: &str) -> String {
    let (row, top) = (30.0, T + 30.0);
    let h = top + rows.len() as f64 * row + B + 8.0;
    let max = rows.iter().map(|r| r.1).fold(line.as_ref().map_or(0.0, |l| l.0), f64::max) * 1.15;
    let l = rows.iter().map(|r| r.0.chars().count()).max().map(|n| n as f64 * 7.6 + 14.0).unwrap_or(52.0).max(52.0);
    let r = 64.0;
    let x = |v: f64| l + v.max(0.0) / max.max(1e-9) * (W - l - r);
    let mut s = head(title).replacen(&format!("0 0 {W} {H}\" width=\"{W}\" height=\"{H}\""), &format!("0 0 {W} {h}\" width=\"{W}\" height=\"{h}\""), 1);
    if let Some((lv, lab)) = &line {
        let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"#ea580c\" stroke-width=\"2\" stroke-dasharray=\"4 3\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">{}</text>",
                       x(*lv), x(*lv), top - 8.0, h - B, x(*lv) + 5.0, top - 12.0, lab.replace('&', "&amp;"));
    }
    for (k, (name, v)) in rows.iter().enumerate() {
        let y = top + k as f64 * row + 8.0;
        let hl = name == highlight;
        let c = if hl { BLUE } else if line.as_ref().map_or(true, |l| *v >= l.0) { INK } else { GRAY };
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{}\" font-size=\"14\"{}>{}</text><rect x=\"{l}\" y=\"{y:.1}\" width=\"{:.1}\" height=\"14\" rx=\"2\" fill=\"{c}\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{}\" font-size=\"13\">{}</text>",
                       l - 8.0, y + 12.0, if hl { BLUE } else { INK }, if hl { " font-weight=\"600\"" } else { "" }, name.replace('&', "&amp;"), (x(*v) - l).max(2.0), x(v.max(line.as_ref().map_or(0.0, |l| l.0))) + 6.0, y + 12.0, if hl { BLUE } else { INK },
                       // unit "share": 0~1 몫을 부호 없는 정수 %로(2026-12-02 해킹 회수율: '+0.43%'로 읽혔다)
                       if unit == "share" { format!("{:.0}%", v * 100.0) } else { format!("+{v:.2}{unit}") });
    }
    s.push_str("</svg>");
    s
}

#[cfg(test)]
mod hbars_test {
    #[test]
    fn hbars_colors_by_line_and_highlight() {
        let rows = vec![("1994".to_string(), 0.22), ("2022".to_string(), 1.26), ("2026".to_string(), 0.48)];
        let svg = super::hbars(&rows, Some((0.25, "The first hike, 0.25".into())), "2026", " pt", "t");
        assert!(svg.contains("fill=\"#94a3b8\"") && svg.contains("fill=\"#2563eb\"") && svg.contains(">+1.26 pt<") && svg.contains("The first hike"));
    }
}

/// 침체 앞·중·뒤 하락 세 칸(2026-12-25): 줄마다 침체, 칸마다 막대(오른쪽 = 내린 폭 %p, 왼쪽 주황 = 오른 폭). 세 칸이 같은 눈금이라 "하락이 어느 때 왔나"가 길이로 보인다.
/// rows: (이름, 앞, 중, 뒤) 변화(내리면 음수). shares: 맨 아래 줄에 칸마다 하락의 몫(since 해부터).
pub fn phases(rows: &[(String, f64, f64, f64)], names: [&str; 3], shares: Option<(f64, f64, f64)>, time: Option<(f64, f64, f64)>, since: Option<i32>, title: &str) -> String {
    const ORANGE: &str = "#eb6834";
    let (row, top, l, gap) = (30.0, 54.0, 66.0, 14.0);
    let pw = (W - l - 2.0 * gap - 6.0) / 3.0; // 칸 폭
    let h = top + rows.len() as f64 * row + if shares.is_none() { 14.0 } else if time.is_some() { 78.0 } else { 48.0 };
    let max = rows.iter().flat_map(|r| [-r.1, -r.2, -r.3]).fold(0.0_f64, f64::max).max(1e-9);
    let rise = rows.iter().flat_map(|r| [r.1, r.2, r.3]).fold(0.0_f64, f64::max);
    let num = 34.0; // 막대 끝 숫자 자리
    let k = (pw - num) / (max + rise);
    let px = |c: usize| l + c as f64 * (pw + gap) + rise * k; // 칸마다 0선
    let mut s = head(title).replacen(&format!("0 0 {W} {H}\" width=\"{W}\" height=\"{H}\""), &format!("0 0 {W} {h}\" width=\"{W}\" height=\"{h}\""), 1);
    for (c, n) in names.iter().enumerate() {
        let on = c == 1;
        let _ = write!(s, "<text x=\"{:.1}\" y=\"20\" fill=\"{}\" font-size=\"14\" font-weight=\"600\">{}</text>", px(c), if on { BLUE } else { INK }, n.replace('&', "&amp;"));
        let _ = write!(s, "<line x1=\"{0:.1}\" x2=\"{0:.1}\" y1=\"{1:.1}\" y2=\"{2:.1}\" stroke=\"#cbd5e1\"/>", px(c), top - 9.0, top + rows.len() as f64 * row);
    }
    let _ = write!(s, "<text x=\"{:.1}\" y=\"37\" fill=\"{INK}\" font-size=\"12\">points the rate fell</text>", px(0));
    for (i, r) in rows.iter().enumerate() {
        let y = top + i as f64 * row;
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"14\">{}</text>", l - 8.0, y + 11.0, r.0);
        for (c, v) in [r.1, r.2, r.3].into_iter().enumerate() {
            let w = (v.abs() * k).max(1.5);
            let (x0, fill) = if v > 0.0 { (px(c) - w, ORANGE) } else { (px(c), if c == 1 { BLUE } else { "#cbd5e1" }) };
            let what = if v > 0.0 { "rose" } else { "fell" };
            let _ = write!(s, "<rect x=\"{x0:.1}\" y=\"{:.1}\" width=\"{w:.1}\" height=\"14\" rx=\"2\" fill=\"{fill}\"><title>{}, {}: {what} {:.2} points</title></rect>", y - 1.0, r.0, names[c].replace('&', "&amp;"), v.abs());
            let label = if v > 0.005 { format!("up {:.1}", v) } else { format!("{:.1}", v.abs()) };
            let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"{}\" font-size=\"13\"{}>{label}</text>", if v > 0.0 { px(c) + 5.0 } else { px(c) + w + 5.0 }, y + 11.0, if v > 0.005 { ORANGE } else if c == 1 { "#0f172a" } else { INK }, if c == 1 { " font-weight=\"600\"" } else { "" });
        }
    }
    if let Some((a, b, c)) = shares {
        let y = top + rows.len() as f64 * row + 14.0;
        let _ = write!(s, "<line x1=\"0\" x2=\"{W}\" y1=\"{0:.1}\" y2=\"{0:.1}\" stroke=\"#cbd5e1\"/>", y - 8.0);
        let _ = write!(s, "<text x=\"0\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">Since</text><text x=\"0\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">{}</text>", y + 6.0, y + 21.0, since.unwrap_or(0));
        for (i, v) in [a, b, c].into_iter().enumerate() {
            let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"{}\" font-size=\"20\" font-weight=\"700\">{:.0}%</text><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">of the drop</text>", px(i), y + 20.0, if i == 1 { BLUE } else { INK }, v * 100.0, px(i) + 48.0, y + 19.0);
        }
        if let Some((a, b, c)) = time {
            for (i, v) in [a, b, c].into_iter().enumerate() {
                let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"14\">{:.0}% of the months</text>", px(i), y + 44.0, v * 100.0);
            }
        }
    }
    s.push_str("</svg>");
    s
}

#[cfg(test)]
mod phases_test {
    #[test]
    fn three_columns_share_one_scale_and_rises_go_left() {
        let rows = vec![("1973-75".to_string(), -0.23, 0.32, -0.23), ("2001".to_string(), -1.56, -0.29, -1.43)];
        let svg = super::phases(&rows, ["Before it began", "During it", "After it ended"], Some((0.355, 0.127, 0.518)), Some((0.295, 0.187, 0.518)), Some(1990), "t");
        assert!(svg.contains(">up 0.3<") && svg.contains(">1.6<") && svg.contains(">13%<") && svg.contains(">19% of the months<") && svg.contains(">1990<") && svg.matches("#eb6834").count() == 2);
        assert!(!super::phases(&rows, ["a", "b", "c"], None, None, None, "t").contains("of the drop"));
    }
}

/// 두 갈래 내기(모자이크, 2026-12-25): 기둥 폭 = 그 갈래가 온 몫, 기둥 안 파랑 높이 = 그중 좋은 결과의 몫. 넓이가 곧 전체에서의 비율이라
/// "좋은 갈래는 확률이 높지만 드물게 온다"가 한눈에 보인다. groups: (이름, 경우 수, 좋은 결과 수), names: (좋은 결과, 나쁜 결과).
pub fn mosaic(groups: &[(String, usize, usize)], names: (&str, &str), unit: &str, title: &str) -> String {
    let (top, ph, gap) = (56.0, 206.0, 6.0);
    let h = top + ph + 34.0;
    let total: usize = groups.iter().map(|g| g.1).sum::<usize>().max(1);
    let w = W - 2.0 - gap * (groups.len() as f64 - 1.0);
    let mut s = head(title).replacen(&format!("0 0 {W} {H}\" width=\"{W}\" height=\"{H}\""), &format!("0 0 {W} {h}\" width=\"{W}\" height=\"{h}\""), 1);
    let mut x = 1.0;
    for (name, n, good) in groups {
        let gw = *n as f64 / total as f64 * w;
        let share = *good as f64 / (*n).max(1) as f64;
        let bh = share * ph; // 좋은 결과는 아래에서 위로
        let narrow = gw < 150.0;
        let (first, rest) = if narrow { name.rsplit_once(' ').unwrap_or((name, "")) } else { (name.as_str(), "") };
        let freq = format!("{:.0}% of {unit}", *n as f64 / total as f64 * 100.0);
        if narrow {
            let _ = write!(s, "<text x=\"{x:.1}\" y=\"14\" fill=\"#0f172a\" font-size=\"14\" font-weight=\"600\">{first}</text><text x=\"{x:.1}\" y=\"31\" fill=\"#0f172a\" font-size=\"14\" font-weight=\"600\">{rest}</text><text x=\"{x:.1}\" y=\"48\" fill=\"{INK}\" font-size=\"13\">{freq}</text>");
        } else {
            let _ = write!(s, "<text x=\"{x:.1}\" y=\"31\" fill=\"#0f172a\" font-size=\"14\" font-weight=\"600\">{first}</text><text x=\"{x:.1}\" y=\"48\" fill=\"{INK}\" font-size=\"13\">{freq}</text>");
        }
        let _ = write!(s, "<rect x=\"{x:.1}\" y=\"{top}\" width=\"{gw:.1}\" height=\"{:.1}\" fill=\"{SHADE}\"><title>{name}: {} of {n} {}</title></rect><rect x=\"{x:.1}\" y=\"{:.1}\" width=\"{gw:.1}\" height=\"{bh:.1}\" fill=\"{BLUE}\"><title>{name}: {good} of {n} {}</title></rect>", ph - bh - 2.0, n - good, names.1, top + ph - bh, names.0);
        for (y0, bh, pct, what, c) in [(top, ph - bh, 1.0 - share, names.1, "#0f172a"), (top + ph - bh, bh, share, names.0, "#fff")] {
            let cy = y0 + bh / 2.0;
            // 좁은 기둥은 첫 낱말만(넓은 기둥이 온 이름을 보인다): 두 줄이 낮은 칸 밖으로 넘쳤다
            let word = if narrow { what.split(' ').next().unwrap_or(what) } else { what };
            let _ = write!(s, "<text x=\"{0:.1}\" y=\"{1:.1}\" fill=\"{c}\" font-size=\"22\" font-weight=\"700\">{2:.0}%</text><text x=\"{0:.1}\" y=\"{3:.1}\" fill=\"{c}\" font-size=\"13\">{word}</text>", x + 9.0, cy + 1.0, pct * 100.0, cy + 18.0);
        }
        x += gw + gap;
    }
    let _ = write!(s, "<text x=\"1\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"12\">Wider column = happened more often. {total} {unit} in all.</text></svg>", top + ph + 22.0);
    s
}

#[cfg(test)]
mod mosaic_test {
    #[test]
    fn widths_follow_how_often_and_heights_the_odds() {
        let svg = super::mosaic(&[("No recession came".into(), 381, 140), ("A recession came".into(), 84, 64)], ("lower payment", "higher payment"), "waits", "t");
        assert!(svg.contains(">82% of waits<") && svg.contains(">18% of waits<") && svg.contains(">63%<") && svg.contains(">76%<") && svg.contains("465 waits in all"));
        assert!(svg.contains(">A recession<") && svg.contains(">came<") && svg.contains(">higher<") && svg.contains(">higher payment<")); // 좁은 기둥은 이름을 두 줄로
    }
}

/// 침체 동안의 변화가 보통 때와 다른가(2026-12-25): 줄마다 침체, 옅은 띠 = 같은 길이의 보통 구간 열 개 중 여덟, 눈금 = 그 중앙값, 점 = 그 침체.
/// 점이 띠 밖이면 주황. rows: (이름, 침체 동안 변화, 띠 아래, 중앙값, 띠 위) %p.
pub fn usual(rows: &[(String, f64, f64, f64, f64)], title: &str) -> String {
    const ORANGE: &str = "#eb6834";
    let (row, top, l, r) = (31.0, 44.0, 66.0, 74.0);
    let h = top + rows.len() as f64 * row + 72.0;
    let lo = rows.iter().map(|x| x.1.min(x.2)).fold(0.0_f64, f64::min) - 0.15;
    let hi = rows.iter().map(|x| x.1.max(x.4)).fold(0.0_f64, f64::max) + 0.1;
    let x = |v: f64| l + (v - lo) / (hi - lo) * (W - l - r);
    let bottom = top + rows.len() as f64 * row;
    let mut s = head(title).replacen(&format!("0 0 {W} {H}\" width=\"{W}\" height=\"{H}\""), &format!("0 0 {W} {h}\" width=\"{W}\" height=\"{h}\""), 1);
    let signed = |v: f64| if v.abs() < 0.05 { "0".to_string() } else { format!("{}{:.1}", if v > 0.0 { "+" } else { "\u{2212}" }, v.abs()) };
    let _ = write!(s, "<text x=\"{:.1}\" y=\"16\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\">Change in</text><text x=\"{:.1}\" y=\"32\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\">recession</text>", W - 4.0, W - 4.0);
    let mut t = lo.ceil();
    while t <= hi {
        let zero = t.abs() < 1e-9;
        let _ = write!(s, "<line x1=\"{0:.1}\" x2=\"{0:.1}\" y1=\"{1:.1}\" y2=\"{2:.1}\" stroke=\"{3}\"/><text x=\"{0:.1}\" y=\"{4:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"12\">{5}</text>", x(t), top - 8.0, bottom, if zero { "#94a3b8" } else { "#eef2f7" }, bottom + 16.0, if zero { "no change".to_string() } else { format!("{}{:.0} pt", if t > 0.0 { "+" } else { "\u{2212}" }, t.abs()) });
        t += 1.0;
    }
    for (i, (n, v, p10, med, p90)) in rows.iter().enumerate() {
        let y = top + i as f64 * row + 10.0;
        let out = v < p10 || v > p90;
        let c = if out { ORANGE } else { BLUE };
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"14\">{n}</text>", l - 8.0, y + 5.0);
        let _ = write!(s, "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"16\" rx=\"3\" fill=\"{SHADE}\"><title>Eight in ten ordinary stretches this long: {} to {} points</title></rect>", x(*p10), y - 8.0, x(*p90) - x(*p10), signed(*p10), signed(*p90));
        let _ = write!(s, "<line x1=\"{0:.1}\" x2=\"{0:.1}\" y1=\"{1:.1}\" y2=\"{2:.1}\" stroke=\"{INK}\" stroke-width=\"2\"/>", x(*med), y - 8.0, y + 8.0);
        // 첫 줄에 띠와 점의 이름을 바로 붙인다(콜드 리드: 범례를 먼저 읽어야 했다). 자리가 모자라면 범례만
        if i == 0 {
            if x(*med).min(x(*v) - 7.0) - x(*p10) > 72.0 { let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"12\">usual range</text>", x(*p10) + 6.0, y + 4.0); }
            if x(*p90) - x(*v).max(x(*med)) > 72.0 { let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"{BLUE}\" font-size=\"12\" font-weight=\"600\">recession</text>", x(*v).max(x(*med)) + 11.0, y + 4.0); }
        }
        let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{y:.1}\" r=\"6.5\" fill=\"{c}\" stroke=\"#fff\" stroke-width=\"1.5\"><title>{n}: {v:+.2} points</title></circle>", x(*v));
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{}\" font-size=\"14\" font-weight=\"600\">{} pt</text>", W - 4.0, y + 5.0, if out { "#c2410c" } else { "#0f172a" }, signed(*v));
    }
    let y = bottom + 40.0;
    let _ = write!(s, "<rect x=\"4\" y=\"{:.1}\" width=\"26\" height=\"12\" rx=\"3\" fill=\"{SHADE}\"/><text x=\"36\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">8 in 10 stretches this long with no recession</text>", y - 10.0, y);
    let _ = write!(s, "<line x1=\"17\" x2=\"17\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{INK}\" stroke-width=\"2\"/><text x=\"36\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">their middle</text>", y + 9.0, y + 23.0, y + 21.0);
    let _ = write!(s, "<circle cx=\"152\" cy=\"{:.1}\" r=\"6\" fill=\"{BLUE}\"/><text x=\"164\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">the recession</text><circle cx=\"272\" cy=\"{:.1}\" r=\"6\" fill=\"{ORANGE}\"/><text x=\"284\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">outside that range</text></svg>", y + 16.0, y + 21.0, y + 16.0, y + 21.0);
    s
}

#[cfg(test)]
mod usual_test {
    #[test]
    fn a_recession_outside_the_ordinary_range_turns_orange() {
        let rows = vec![("1981-82".to_string(), -3.01, -1.22, -0.04, 1.41), ("2001".to_string(), -0.29, -0.87, -0.03, 0.99)];
        let svg = super::usual(&rows, "t");
        assert!(svg.contains(">\u{2212}3.0 pt<") && svg.contains(">\u{2212}0.3 pt<") && svg.contains(">no change<"));
        assert_eq!(svg.matches("#eb6834").count(), 2); // 그 점과 범례
        let wide = super::usual(&[("1973-75".to_string(), 0.32, -1.22, -0.04, 1.41)], "t");
        assert!(wide.contains(">usual range<") && wide.contains(">recession<"));
    }
}

/// 정책 금리가 내린 폭 가운데 따라간 몫: 줄마다 회색 막대(정책이 내린 폭) 안에 파란 막대(따라간 폭), 거꾸로 올랐으면 0 왼쪽 주황 막대, 오른쪽에 몫(%).
/// rows: (이름, 정책 변화, 따라간 변화) 둘 다 내리면 음수.
pub fn passon(rows: &[(String, f64, f64)], names: (&str, &str), title: &str) -> String {
    const ORANGE: &str = "#eb6834";
    let (row, top) = (34.0, 58.0);
    let h = top + rows.len() as f64 * row + 8.0;
    let (l, r) = (100.0, 74.0);
    let max = rows.iter().map(|x| x.1.abs().max(x.2.abs())).fold(0.0_f64, f64::max).max(1e-9);
    let k = (W - l - r) / max;
    let mut s = head(title).replacen(&format!("0 0 {W} {H}\" width=\"{W}\" height=\"{H}\""), &format!("0 0 {W} {h}\" width=\"{W}\" height=\"{h}\""), 1);
    let _ = write!(s, "<rect x=\"{l}\" y=\"9\" width=\"14\" height=\"12\" rx=\"2\" fill=\"#cbd5e1\"/><text x=\"{}\" y=\"20\" fill=\"{INK}\" font-size=\"13\">{}</text><rect x=\"{}\" y=\"9\" width=\"14\" height=\"12\" rx=\"2\" fill=\"{BLUE}\"/><text x=\"{}\" y=\"20\" fill=\"{INK}\" font-size=\"13\">{}</text>", l + 20.0, names.0.replace('&', "&amp;"), l + 130.0, l + 150.0, names.1.replace('&', "&amp;"));
    let _ = write!(s, "<text x=\"{:.1}\" y=\"44\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\">Passed on</text>", W - 4.0);
    for (i, (n, p, f)) in rows.iter().enumerate() {
        let y = top + i as f64 * row;
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"14\">{}</text><rect x=\"{l}\" y=\"{:.1}\" width=\"{:.1}\" height=\"20\" rx=\"2\" fill=\"#cbd5e1\"><title>{}: {:.2} points</title></rect>", l - 40.0, y + 15.0, n, y, p.abs() * k, names.0, p.abs());
        let (x0, w, c) = if *f <= 0.0 { (l, -f * k, BLUE) } else { (l - f * k, f * k, ORANGE) };
        let _ = write!(s, "<rect x=\"{x0:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"10\" rx=\"2\" fill=\"{c}\"><title>{}: {:.2} points</title></rect>", y + 5.0, w.max(1.5), if *f > 0.0 { names.1.replace("fell", "rose") } else { names.1.into() }, f.abs());
        let share = f / p;
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{}\" font-size=\"14\" font-weight=\"600\">{}</text>", W - 4.0, y + 15.0, if share < 0.0 { ORANGE } else { "#0f172a" }, if share < 0.0 { "rose".to_string() } else { pct(share) });
    }
    let _ = write!(s, "<line x1=\"{l}\" x2=\"{l}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{INK}\"/></svg>", top - 6.0, h - 12.0);
    s
}

#[cfg(test)]
mod passon_test {
    #[test]
    fn a_rate_that_rose_goes_left_and_says_so() {
        let svg = super::passon(&[("2001-03".into(), -5.5, -1.92), ("1998".into(), -0.75, 0.29)], ("Fed cut", "Mortgage rate fell"), "t");
        assert!(svg.contains(">35%<") && svg.contains(">rose<") && svg.matches("#eb6834").count() == 2);
    }
}

/// 쿠션 그림(산점도): 해마다 점 하나, 가로 = 그해 이자 쿠션(시작 금리 ÷ 듀레이션, %p), 세로 = 그해 금리 변화(%p).
/// 대각선(상승 = 쿠션) 위쪽에 놓인 해는 값 손실이 한 해 이자를 넘은 해다: 손실 해는 진한 점, 나머지는 회색, 아직 안 끝난 해는 파랑.
/// "채권 펀드는 언제 돈을 잃나"를 규칙 하나(선)와 실제 해들(점)로 한 번에 보인다(Cleveland & McGill: 같은 축 위치 비교)
pub fn cushion(rows: &[(i32, f64, f64, bool, bool)], marks: &[String], title: &str) -> String {
    let (l, r, top) = (52.0, 18.0, T + 26.0);
    let h = H + 40.0;
    let bottom = h - B - 18.0;
    let xmax = (rows.iter().map(|x| x.1).fold(0.5, f64::max) * 2.0).ceil() / 2.0;
    let ymax = rows.iter().map(|x| x.2).fold(0.5, f64::max).ceil().max(xmax.ceil());
    let ymin = rows.iter().map(|x| x.2).fold(-0.5, f64::min).floor();
    let x = |v: f64| l + v / xmax * (W - l - r);
    let y = |v: f64| top + (ymax - v) / (ymax - ymin) * (bottom - top);
    let mut s = head(title).replacen(&format!("0 0 {W} {H}\" width=\"{W}\" height=\"{H}\""), &format!("0 0 {W} {h}\" width=\"{W}\" height=\"{h}\""), 1);
    // 범례
    let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"5\" fill=\"{INK}\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">Fund lost money that year</text><circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"5\" fill=\"{GRAY}\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">Made money</text>",
                   l, T + 6.0, l + 10.0, T + 10.0, l + 214.0, T + 6.0, l + 224.0, T + 10.0);
    // 눈금
    let mut v = ymin;
    while v <= ymax + 1e-9 {
        let _ = write!(s, "<line x1=\"{l}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\">{}</text>",
                       W - r, y(v), y(v), if v == 0.0 { "#cbd5e1" } else { "#eef2f7" }, l - 6.0, y(v) + 4.0, if v > 0.0 { format!("+{v}") } else { format!("{v}") });
        v += 1.0;
    }
    let mut v = 0.0;
    while v <= xmax + 1e-9 {
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\">{}</text>", x(v), bottom + 16.0, v);
        v += if xmax > 2.0 { 1.0 } else { 0.5 };
    }
    let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\">Cushion: starting yield ÷ duration (points)</text>", (l + W - r) / 2.0, bottom + 34.0);
    let _ = write!(s, "<text transform=\"translate(14 {:.1}) rotate(-90)\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\">Change in yield that year (points)</text>", (top + bottom) / 2.0);
    // 대각선: 상승 = 쿠션
    let xe = xmax.min(ymax);
    let _ = write!(s, "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"#ea580c\" stroke-width=\"2\" stroke-dasharray=\"5 4\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"#c2410c\" font-size=\"13\">Rise = cushion</text>",
                   x(0.0), y(0.0), x(xe), y(xe), x(xe) - 4.0, y(xe) - 6.0);
    for (yr, c, ch, loss, full) in rows {
        let (fill, rad) = if !full { (BLUE, 6.0) } else if *loss { (INK, 5.0) } else { (GRAY, 4.0) };
        let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{rad}\" fill=\"{fill}\" stroke=\"#fff\" stroke-width=\"1.5\"/>", x(*c), y(*ch));
        if !full || marks.iter().any(|m| m == &yr.to_string()) {
            let lab = if *full { yr.to_string() } else { format!("{yr} so far") };
            let right = x(*c) < W - r - 90.0;
            let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"{}\" fill=\"{}\" font-size=\"13\" font-weight=\"600\" stroke=\"#fff\" stroke-width=\"4\" paint-order=\"stroke\">{lab}</text>",
                           if right { x(*c) + 9.0 } else { x(*c) - 9.0 }, y(*ch) + 4.0, if right { "start" } else { "end" }, if *full { INK } else { BLUE });
        }
    }
    s.push_str("</svg>");
    s
}

#[cfg(test)]
mod cushion_test {
    #[test]
    fn cushion_colors_losses_and_labels_marks() {
        let rows = vec![(2021, 0.1, 0.8, true, true), (2020, 0.3, -1.2, false, true), (2026, 0.65, -0.3, false, false)];
        let svg = super::cushion(&rows, &["2021".to_string()], "t");
        assert!(svg.contains(">2021<") && svg.contains("2026 so far") && svg.contains("Rise = cushion") && !svg.contains(">2020<"));
    }
}

/// 속도 그림(산점도): 하락마다 점 하나, 가로 = 기록에서 처음 threshold 아래로 닫힌 날까지 걸린 날(빨리 빠졌나), 세로 = 끝난 깊이.
/// deep 선 아래(약세장까지 간 것)는 진한 점, 그 위에서 멈춘 것은 회색, 아직 진행 중인 하락은 파랑(지금까지 깊이).
/// "빨리 빠지면 더 깊이 가나"를 사례 전부로(Cleveland & McGill: 같은 축 위치 비교). marks: 이름표 달 고점 해
pub fn speed(rows: &[(String, f64, f64, bool)], deep: f64, marks: &[String], title: &str) -> String {
    let (l, r, top) = (52.0, 18.0, T + 26.0);
    let h = H + 40.0;
    let bottom = h - B - 18.0;
    let xmax = (rows.iter().map(|x| x.1).fold(30.0, f64::max) / 60.0).ceil() * 60.0;
    let ymin = (rows.iter().map(|x| x.2).fold(-deep, f64::min) * 10.0).floor() / 10.0;
    let x = |v: f64| l + v / xmax * (W - l - r);
    let y = |v: f64| top + v / ymin * (bottom - top);
    let mut s = head(title).replacen(&format!("0 0 {W} {H}\" width=\"{W}\" height=\"{H}\""), &format!("0 0 {W} {h}\" width=\"{W}\" height=\"{h}\""), 1);
    let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"5\" fill=\"{INK}\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">Became a bear market</text><circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"5\" fill=\"{GRAY}\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">Stopped short</text>",
                   l, T + 6.0, l + 10.0, T + 10.0, l + 190.0, T + 6.0, l + 200.0, T + 10.0);
    let mut v = 0.0;
    while v >= ymin - 1e-9 {
        let _ = write!(s, "<line x1=\"{l}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"#eef2f7\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\">{}</text>",
                       W - r, y(v), y(v), l - 6.0, y(v) + 4.0, pct(v));
        v -= 0.1;
    }
    let mut v = 0.0;
    while v <= xmax + 1e-9 {
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\">{}</text>", x(v), bottom + 16.0, v);
        v += 60.0;
    }
    let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\">Days from the record to the first 10% close</text>", (l + W - r) / 2.0, bottom + 34.0);
    let _ = write!(s, "<text transform=\"translate(14 {:.1}) rotate(-90)\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\">How far it fell in the end</text>", (top + bottom) / 2.0);
    let _ = write!(s, "<line x1=\"{l}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"#ea580c\" stroke-width=\"2\" stroke-dasharray=\"5 4\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"#c2410c\" font-size=\"13\">Bear market line</text>",
                   W - r, y(-deep), y(-deep), W - r, y(-deep) - 5.0);
    for (name, d, low, open) in rows {
        let (fill, rad) = if *open { (BLUE, 6.0) } else if *low <= -deep { (INK, 5.0) } else { (GRAY, 4.0) };
        let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{rad}\" fill=\"{fill}\" stroke=\"#fff\" stroke-width=\"1.5\"/>", x(*d), y(*low));
        if *open || marks.iter().any(|m| name.starts_with(m.as_str())) {
            let lab = if *open { format!("{} so far", &name[..4.min(name.len())]) } else { name[..4.min(name.len())].to_string() };
            let right = x(*d) < W - r - 90.0;
            let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"{}\" fill=\"{}\" font-size=\"13\" font-weight=\"600\">{lab}</text>",
                           if right { x(*d) + 9.0 } else { x(*d) - 9.0 }, y(*low) + 4.0, if right { "start" } else { "end" }, if *open { BLUE } else { INK });
        }
    }
    s.push_str("</svg>");
    s
}

#[cfg(test)]
mod speed_test {
    #[test]
    fn speed_marks_open_and_deep() {
        let rows = vec![("2020-02-19".to_string(), 8.0, -0.339, false), ("2015-05-21".to_string(), 95.0, -0.142, false), ("2026-10-06".to_string(), 45.0, -0.116, true)];
        let svg = super::speed(&rows, 0.20, &["2020".to_string()], "t");
        assert!(svg.contains(">2020<") && svg.contains("2026 so far") && !svg.contains(">2015<") && svg.contains("Bear market line"));
    }
}

/// 이자 대 가격(해마다 막대 둘): 파랑 = 그해 번 이자(0에서 위로), 주황 = 가격 하락(0에서 아래로), 회색 = 가격 상승(이자 위에 쌓음),
/// 검은 눈금 = 그해 총수익(둘의 합), 0선 아래 눈금이 손실 난 해. 독자는 눈금을 읽는다(2026-11-23 콜드 리드). 폭포(이자 꼭대기에서 깎기)는 주황이 파랑을 가려 버렸다: "이자와 가격 중 무엇이 이겼나"를 해마다 길이로(Cleveland & McGill).
/// rows: (해, 이자 몫, 가격 몫, 총수익, 해가 다 찼나). marks: 총수익을 이름표로 달 해. 다 차지 않은 해는 'so far'.
pub fn split(rows: &[(i32, f64, f64, f64, bool)], marks: &[String], title: &str) -> String {
    const ORANGE: &str = "#eb6834";
    let (l, r, top) = (40.0, 12.0, T + 30.0);
    let h = H + 30.0;
    let bottom = h - B;
    let hi = rows.iter().map(|x| x.1 + x.2.max(0.0)).fold(0.05, f64::max) * 100.0;
    let lo = rows.iter().map(|x| x.2.min(0.0)).fold(-0.05, f64::min) * 100.0;
    let step = if hi - lo > 40.0 { 10.0 } else { 5.0 };
    let (lo, hi) = ((lo / step).floor() * step, (hi / step).ceil() * step);
    let n = rows.len() as f64;
    let bw = (W - l - r) / n;
    let x = |i: usize| l + i as f64 * bw;
    let y = |v: f64| top + (hi - v * 100.0) / (hi - lo) * (bottom - top);
    let mut s = head(title).replacen(&format!("0 0 {W} {H}\" width=\"{W}\" height=\"{H}\""), &format!("0 0 {W} {h}\" width=\"{W}\" height=\"{h}\""), 1);
    // 범례(색만으로 뜻을 말하지 않게 글자로)
    let items = [(BLUE, "Interest earned"), (ORANGE, "Price drop"), (GRAY, "Price gain")];
    let mut lx = l;
    for (c, name) in items {
        let _ = write!(s, "<rect x=\"{lx:.1}\" y=\"6\" width=\"11\" height=\"11\" rx=\"2\" fill=\"{c}\"/><text x=\"{:.1}\" y=\"16\" fill=\"{INK}\" font-size=\"13\">{name}</text>", lx + 15.0);
        lx += 22.0 + name.len() as f64 * 7.0;
    }
    let _ = write!(s, "<line x1=\"{lx:.1}\" x2=\"{:.1}\" y1=\"11.5\" y2=\"11.5\" stroke=\"#0f172a\" stroke-width=\"2.5\"/><text x=\"{:.1}\" y=\"16\" fill=\"{INK}\" font-size=\"13\">Year's return</text>", lx + 12.0, lx + 16.0);
    let mut v = lo;
    while v <= hi + 1e-9 {
        let _ = write!(s, "<line x1=\"{l}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\">{}{v}%</text>",
                       W - r, y(v / 100.0), y(v / 100.0), if v == 0.0 { INK } else { "#eef2f7" }, l - 5.0, y(v / 100.0) + 4.0, if v > 0.0 { "+" } else { "" });
        v += step;
    }
    for (i, (_, inc, pr, ret, _)) in rows.iter().enumerate() {
        let (bx, w) = (x(i) + 0.6, (bw - 1.2).max(1.0));
        let _ = write!(s, "<rect x=\"{bx:.1}\" y=\"{:.1}\" width=\"{w:.1}\" height=\"{:.1}\" fill=\"{BLUE}\"/>", y(*inc), y(0.0) - y(*inc));
        if *pr < 0.0 {
            let _ = write!(s, "<rect x=\"{bx:.1}\" y=\"{:.1}\" width=\"{w:.1}\" height=\"{:.1}\" fill=\"{ORANGE}\"/>", y(0.0), y(*pr) - y(0.0));
        } else {
            let _ = write!(s, "<rect x=\"{bx:.1}\" y=\"{:.1}\" width=\"{w:.1}\" height=\"{:.1}\" fill=\"{GRAY}\"/>", y(inc + pr), y(*inc) - y(inc + pr));
        }
        let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"#0f172a\" stroke-width=\"2.5\"/>", x(i) - 0.5, x(i) + bw + 0.5, y(*ret), y(*ret));
    }
    for (i, (yr, inc, pr, ret, full)) in rows.iter().enumerate() {
        if !(!full || marks.iter().any(|m| m == &yr.to_string())) { continue; }
        let lab = format!("{yr}{} {}{}", if *full { "" } else { " so far" }, if *ret > 0.0 { "+" } else { "" }, pct(*ret));
        // 다 차지 않은 해(오른쪽 끝)는 이름표가 왼쪽 막대들 위로 뻗으니, 가까운 16해 막대 꼭대기보다 위에 둔다
        let near = rows[i.saturating_sub(16)..=i].iter().map(|x| x.1 + x.2.max(0.0)).fold(0.0, f64::max);
        let ly = if !full { y(near + 0.03) } else if *ret < 0.0 { y(pr.min(0.0)) + 15.0 } else { y(inc + pr.max(0.0)) - 6.0 }; // 이익 난 해는 막대 위, 손실 난 해는 주황 아래(2026-11-23: 주황 아래 '+7%'가 손실로 읽혔다)
        let anchor = if x(i) > W - 90.0 { "end" } else if x(i) < l + 40.0 { "start" } else { "middle" };
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{ly:.1}\" text-anchor=\"{anchor}\" fill=\"{}\" font-size=\"13\" font-weight=\"600\" stroke=\"#fff\" stroke-width=\"4\" paint-order=\"stroke\">{lab}</text>",
                       x(i) + bw / 2.0, if *full { "#0f172a" } else { BLUE });
    }
    // 해마다 막대가 좁아 휴대폰에서 연도를 찾기 어렵다(2026-11-23 콜드 리드): 처음·끝 대신 10년마다 눈금과 연도
    for (i, (yr, ..)) in rows.iter().enumerate() {
        if yr % 10 != 0 { continue; }
        let cx = x(i) + bw / 2.0;
        let _ = write!(s, "<line x1=\"{cx:.1}\" x2=\"{cx:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{INK}\"/><text x=\"{cx:.1}\" y=\"{}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\">{yr}</text>", bottom, bottom + 4.0, h - 6.0);
    }
    s.push_str("</svg>");
    s
}

#[cfg(test)]
mod split_test {
    #[test]
    fn split_draws_parts_and_labels() {
        let rows = vec![(2021, 0.01, -0.05, -0.04, true), (2020, 0.015, 0.05, 0.065, true), (2026, 0.035, -0.054, -0.019, false)];
        let svg = super::split(&rows, &["2021".to_string()], "t");
        assert!(svg.contains("2021 -4%") && svg.contains("2026 so far -2%") && !svg.contains(">2020 "));
        assert!(super::split(&rows, &["2020".to_string()], "t").contains("2020 +7%"));
        assert_eq!(svg.matches("#eb6834").count(), 3); // 범례 1 + 하락 막대 2
    }
}

/// 받쳐 주기 그림: 주식이 기록에서 크게 빠진 하락마다 한 줄(왼쪽 이름 = 해 · 주식 하락폭), 같은 날짜 사이 채권 펀드 총수익을 0에서 뻗는 막대로.
/// 막대 색은 그 사이 금리 방향(내림 파랑, 오름 주황, 범례 글자로도). "주식이 빠질 때 채권은 오르나"와 "언제 아닌가"를 한 장에(2026-11-24 글)
pub fn catch(rows: &[(String, f64, f64, bool)], title: &str) -> String {
    const ORANGE: &str = "#eb6834";
    let (row, top) = (26.0, T + 44.0);
    let h = top + rows.len() as f64 * row + B + 6.0;
    let l = rows.iter().map(|r| r.0.chars().count()).max().map(|n| n as f64 * 7.4 + 12.0).unwrap_or(90.0).max(90.0);
    let r = 50.0;
    let lo = (rows.iter().map(|x| x.1).fold(0.0, f64::min) * 20.0).floor() / 20.0;  // 손실 쪽은 5% 단위로(10% 단위면 왼쪽이 비었다)
    let hi = (rows.iter().map(|x| x.1).fold(0.0, f64::max) * 10.0).ceil() / 10.0;
    let lo = if lo < 0.0 { lo.min(-0.05) } else { 0.0 };
    let x = |v: f64| l + (v - lo) / (hi - lo).max(1e-9) * (W - l - r);
    let mut s = head(title).replacen(&format!("0 0 {W} {H}\" width=\"{W}\" height=\"{H}\""), &format!("0 0 {W} {h}\" width=\"{W}\" height=\"{h}\""), 1);
    // 범례: 색만으로 뜻을 말하지 않게 글자로
    let mut lx = 4.0;
    for (c, name) in [(BLUE, "Yields fell"), (ORANGE, "Yields rose")] {
        let _ = write!(s, "<rect x=\"{lx:.1}\" y=\"6\" width=\"11\" height=\"11\" rx=\"2\" fill=\"{c}\"/><text x=\"{:.1}\" y=\"16\" fill=\"{INK}\" font-size=\"13\">{name}</text>", lx + 15.0);
        lx += 30.0 + name.len() as f64 * 7.0;
    }
    let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"12\">Stock fall</text><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"12\">Bond fund, same days</text>", l - 8.0, top - 10.0, x(0.0) + 4.0, top - 10.0);
    let mut v = (lo * 10.0).ceil() / 10.0;
    while v <= hi + 1e-9 {
        let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"12\">{}{}</text>",
                       x(v), x(v), top - 4.0, h - B, if v.abs() < 1e-9 { INK } else { "#eef2f7" }, x(v), h - 8.0, if v > 1e-9 { "+" } else { "" }, pct(v));
        v += 0.1;
    }
    for (k, (name, b, dy, open)) in rows.iter().enumerate() {
        let y = top + k as f64 * row + 5.0;
        let c = if *dy < 0.0 { BLUE } else { ORANGE };
        let (x0, x1) = (x(b.min(0.0)), x(b.max(0.0)));
        let val = format!("{}{:.1}%", if *b > 0.0 { "+" } else if *b < 0.0 { "-" } else { "" }, (b * 100.0).abs());
        // 손실 값이 왼쪽 이름과 부딪히면 0선 오른쪽에 적는다(2022 · -25% 옆 -12.8%가 붙어 읽혔다)
        let (tx, anchor) = if *b >= 0.0 || x0 - 5.0 - val.len() as f64 * 7.0 < l { (x1.max(x(0.0)) + 5.0, "start") } else { (x0 - 5.0, "end") };
        let w = if *open { " font-weight=\"600\"" } else { "" };
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\"{w}>{}</text><rect x=\"{x0:.1}\" y=\"{y:.1}\" width=\"{:.1}\" height=\"14\" rx=\"2\" fill=\"{c}\"/><text x=\"{tx:.1}\" y=\"{:.1}\" text-anchor=\"{anchor}\" fill=\"{INK}\" font-size=\"12\"{w}>{val}</text>",
                       l - 8.0, y + 12.0, name.replace('&', "&amp;"), (x1 - x0).max(1.5), y + 11.0);
    }
    s.push_str("</svg>");
    s
}

#[cfg(test)]
mod catch_test {
    #[test]
    fn catch_colors_by_yield_direction() {
        let rows = vec![("2008–09 · -57%".to_string(), 0.177, -1.96, false), ("2022 · -25%".to_string(), -0.128, 2.48, false), ("2026 · -12% so far".to_string(), 0.018, -0.21, true)];
        let svg = super::catch(&rows, "t");
        assert!(svg.contains(">+17.7%<") && svg.contains(">-12.8%<") && svg.contains("fill=\"#eb6834\"") && svg.contains("Yields rose") && svg.contains("so far"));
    }
}

/// 반등 작은 그림들: 사례마다 한 칸(두 줄씩), 반등 달 앞뒤 months달의 주 계열(파랑)과 also 계열(주황 점선), 반등 달 세로선.
/// 칸 제목은 해와 'also가 반등 뒤 6달 동안 바뀐 폭'(없으면 'core n/a'). 모든 칸이 같은 세로 눈금이라 크기를 견줄 수 있다.
/// cases: (이름, [(반등 대비 달, 주 값)], [(달, also 값)], 제목 꼬리)
pub fn rebound_grid(cases: &[(String, Vec<(f64, f64)>, Vec<(f64, f64)>, String)], months: f64, names: (&str, &str), unit: &str, title: &str) -> String {
    let cols = 2usize;
    let rows = (cases.len() + cols - 1) / cols;
    let (pw, ph, gap_y, top) = (W / cols as f64, 118.0, 10.0, 30.0);
    let hh = top + rows as f64 * (ph + gap_y) + 4.0;
    let all: Vec<f64> = cases.iter().flat_map(|c| c.1.iter().chain(c.2.iter()).map(|q| q.1)).collect();
    let lo = all.iter().cloned().fold(0.0_f64, f64::min).floor();
    let hi = all.iter().cloned().fold(0.0_f64, f64::max).ceil();
    let mut s = format!("<svg viewBox=\"0 0 {W} {hh}\" width=\"{W}\" height=\"{hh}\" style=\"width:100%;max-width:560px;height:auto\" role=\"img\" xmlns=\"http://www.w3.org/2000/svg\" font-family=\"system-ui,sans-serif\" font-size=\"16\"><title>{}</title>", title.replace('&', "&amp;").replace('<', "&lt;"));
    // 범례(맨 위)
    let _ = write!(s, "<line x1=\"8\" x2=\"30\" y1=\"14\" y2=\"14\" stroke=\"{BLUE}\" stroke-width=\"2.5\"/><text x=\"35\" y=\"18\" fill=\"{INK}\" font-size=\"13\">{}</text><line x1=\"190\" x2=\"212\" y1=\"14\" y2=\"14\" stroke=\"#eb6834\" stroke-width=\"2\" stroke-dasharray=\"4 3\"/><text x=\"217\" y=\"18\" fill=\"{INK}\" font-size=\"13\">{}</text>",
        names.0.replace('&', "&amp;"), names.1.replace('&', "&amp;"));
    let step = if hi - lo > 8.0 { 4.0 } else { 2.0 };
    for (k, (name, a, b, tail)) in cases.iter().enumerate() {
        let (cx, cy) = ((k % cols) as f64 * pw, top + (k / cols) as f64 * (ph + gap_y));
        let (l, r, t, bt) = (cx + 34.0, cx + pw - 8.0, cy + 20.0, cy + ph - 16.0);
        let x = |m: f64| l + (m + months) / (2.0 * months) * (r - l);
        let y = |v: f64| t + (hi - v) / (hi - lo) * (bt - t);
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\"><tspan font-weight=\"700\">{}</tspan> {}</text>", cx + 6.0, cy + 12.0, name, tail.replace('&', "&amp;"));
        let mut v = (lo / step).ceil() * step + 0.0;
        while v <= hi + 1e-9 {
            let _ = write!(s, "<line x1=\"{l:.1}\" x2=\"{r:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"11\">{v:.0}{unit}</text>",
                y(v), y(v), if v.abs() < 1e-9 { "#cbd5e1" } else { "#eef2f7" }, l - 3.0, y(v) + 4.0);
            v += step;
            if v.abs() < 1e-9 { v = 0.0; } // -0% 대신 0%
        }
        let x0 = x(0.0);
        let _ = write!(s, "<line x1=\"{x0:.1}\" x2=\"{x0:.1}\" y1=\"{t:.1}\" y2=\"{bt:.1}\" stroke=\"{INK}\" stroke-dasharray=\"3 3\"/>");
        for (m, lab) in [(-months, format!("-{}y", months / 12.0)), (0.0, "0".to_string()), (months, format!("+{}y", months / 12.0))] {
            let anchor = if m < 0.0 { "start" } else if m > 0.0 { "end" } else { "middle" };
            let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"{anchor}\" fill=\"{INK}\" font-size=\"11\">{lab}</text>", x(m), bt + 13.0);
        }
        let line = |p: &[(f64, f64)]| p.iter().map(|q| format!("{:.1},{:.1}", x(q.0), y(q.1))).collect::<Vec<_>>().join(" ");
        if !b.is_empty() { let _ = write!(s, "<polyline points=\"{}\" fill=\"none\" stroke=\"#eb6834\" stroke-width=\"1.8\" stroke-dasharray=\"4 3\"/>", line(b)); }
        let _ = write!(s, "<polyline points=\"{}\" fill=\"none\" stroke=\"{BLUE}\" stroke-width=\"2.2\"/>", line(a));
        if let Some(last) = a.last() { let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"2.8\" fill=\"{BLUE}\"/>", x(last.0), y(last.1)); }
    }
    s.push_str("</svg>");
    s
}

#[cfg(test)]
mod rebound_grid_tests {
    #[test]
    fn grid_has_one_panel_per_case() {
        let c = vec![("1973".to_string(), vec![(-1.0, 3.0), (0.0, 4.0), (1.0, 6.0)], vec![(0.0, 3.0)], "core +0.6 pt in 6 mo".to_string()),
                     ("2026".to_string(), vec![(0.0, 3.8)], vec![], "no core data".to_string())];
        let s = super::rebound_grid(&c, 24.0, ("Headline", "Core"), "%", "t");
        assert!(s.starts_with("<svg") && s.ends_with("</svg>"));
        assert_eq!(s.matches("font-weight=\"700\"").count(), 2);
        assert!(s.contains("core +0.6 pt in 6 mo") && s.contains("stroke-dasharray=\"4 3\""));
    }
}

/// 화살표 줄: 줄마다 시작 값 → 끝 값 화살표. 내려가면 파랑, 오르면 주황, 열린 줄(--open, 아직 끝나지 않은 사례)은 회색 점선.
/// 끝에 값 글자. 눈금은 수준값 %(부호 없음). 한 줄에 점 셋을 겹치던 그림을 대신한다(물가 반등, 2026-11-26 독자: 색 셋을 읽어야 결론이 보였다)
pub fn arrows(rows: &[(String, f64, f64)], open: &[String], names: (&str, &str), title: &str, decimals: usize) -> String {
    arrows_unit(rows, open, names, title, decimals, false)
}

/// usd_b: 값이 십억 달러(축·값 글자 "$230B"). 아니면 비율(%).
pub fn arrows_unit(rows: &[(String, f64, f64)], open: &[String], names: (&str, &str), title: &str, decimals: usize, usd_b: bool) -> String {
    let all: Vec<f64> = rows.iter().flat_map(|r| [r.1, r.2]).collect();
    let span = all.iter().cloned().fold(0.0_f64, f64::max) - all.iter().cloned().fold(0.0_f64, f64::min);
    let (pl, ph) = if usd_b { (span * 0.03, span * 0.05) } else { (0.01, 0.015) };
    let lo = all.iter().cloned().fold(0.0_f64, f64::min) - pl;
    let hi = all.iter().cloned().fold(0.0_f64, f64::max) + ph;
    let money = |v: f64, d: usize| if v < 0.0 { format!("-${:.*}B", d, -v) } else { format!("${:.*}B", d, v) };
    let (l, r, t, b) = (118.0, 30.0, T + 8.0, 52.0);
    let x = |v: f64| l + (v - lo) / (hi - lo).max(1e-9) * (W - l - r);
    let rh = (H - t - b) / rows.len().max(1) as f64;
    let mut s = head(title);
    s.push_str("<defs><marker id=\"ah-b\" viewBox=\"0 0 10 10\" refX=\"8\" refY=\"5\" markerWidth=\"5\" markerHeight=\"5\" orient=\"auto\"><path d=\"M0,0L10,5L0,10z\" fill=\"#2563eb\"/></marker><marker id=\"ah-o\" viewBox=\"0 0 10 10\" refX=\"8\" refY=\"5\" markerWidth=\"5\" markerHeight=\"5\" orient=\"auto\"><path d=\"M0,0L10,5L0,10z\" fill=\"#eb6834\"/></marker><marker id=\"ah-g\" viewBox=\"0 0 10 10\" refX=\"8\" refY=\"5\" markerWidth=\"5\" markerHeight=\"5\" orient=\"auto\"><path d=\"M0,0L10,5L0,10z\" fill=\"#94a3b8\"/></marker></defs>");
    let steps: &[f64] = if usd_b { &[1.0, 2.0, 5.0, 10.0, 20.0, 25.0, 50.0, 100.0, 200.0, 250.0, 500.0] } else { &[0.02, 0.05] };
    let step = steps.iter().cloned().find(|st| (hi - lo) / st <= 8.0).unwrap_or(*steps.last().unwrap());
    let mut v = (lo / step).ceil() * step;
    while v <= hi + 1e-9 {
        let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{t}\" y2=\"{:.1}\" stroke=\"{}\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"12\">{}</text>",
            x(v), x(v), H - b, if v.abs() < 1e-9 { INK } else { "#eef2f7" }, x(v), H - b + 14.0,
            if usd_b { money(v.round() + 0.0, 0) } else { format!("{:.0}%", (v * 100.0).round() + 0.0) });
        v += step;
    }
    for (i, (name, a, z)) in rows.iter().enumerate() {
        let y = t + rh * (i as f64 + 0.5);
        let is_open = open.iter().any(|o| o == name);
        let (col, mk) = if is_open { ("#94a3b8", "ah-g") } else if z < a { ("#2563eb", "ah-b") } else { ("#eb6834", "ah-o") };
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\">{}</text>", l - 8.0, y + 4.0, name.replace('&', "&amp;"));
        let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{y:.1}\" r=\"3.5\" fill=\"{col}\"/>", x(*a));
        // 아주 짧은 화살표(거의 그대로)는 화살촉만 보이게 최소 길이를 둔다
        let dir = if z >= a { 1.0 } else { -1.0 };
        let x2 = if (x(*z) - x(*a)).abs() < 8.0 { x(*a) + dir * 8.0 } else { x(*z) };
        let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{y:.1}\" y2=\"{y:.1}\" stroke=\"{col}\" stroke-width=\"2.5\"{} marker-end=\"url(#{mk})\"/>", x(*a), x2, if is_open { " stroke-dasharray=\"4 3\"" } else { "" });
        let lab = if usd_b { money(*z, decimals) } else { format!("{:.*}%", decimals, z * 100.0) };
        // 왼쪽으로 끝나는 값 글자가 줄 이름 칸을 넘으면 시작 점 오른쪽에 둔다(0.25%까지 내린 사이클)
        let (tx, anchor) = if dir > 0.0 { (x2 + 8.0, "start") }
            else if x2 - 8.0 - 7.0 * (lab.len() as f64) < l.max(x(0.0)) { (x(*a) + 8.0, "start") } else { (x2 - 8.0, "end") };
        let _ = write!(s, "<text x=\"{tx:.1}\" y=\"{:.1}\" text-anchor=\"{anchor}\" fill=\"{INK}\" font-size=\"12\">{lab}</text>", y + 4.0);
    }
    let ly = H - 10.0;
    // 범례는 두 방향이 다 있을 때만(모두 내린 그림에 'Higher' 주황 범례가 떠 독자 둘이 헷갈림, 2026-11-28)
    let (down, up) = (rows.iter().any(|r| r.2 < r.1), rows.iter().any(|r| r.2 > r.1));
    if down && up {
    let _ = write!(s, "<line x1=\"{l}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"#2563eb\" stroke-width=\"2.5\" marker-end=\"url(#ah-b)\"/><text x=\"{:.1}\" y=\"{ly:.1}\" fill=\"{INK}\" font-size=\"13\">{}</text><line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"#eb6834\" stroke-width=\"2.5\" marker-end=\"url(#ah-o)\"/><text x=\"{:.1}\" y=\"{ly:.1}\" fill=\"{INK}\" font-size=\"13\">{}</text>",
        l + 18.0, ly - 4.0, ly - 4.0, l + 24.0, names.0.replace('&', "&amp;"), l + 150.0, l + 168.0, ly - 4.0, ly - 4.0, l + 174.0, names.1.replace('&', "&amp;"));
    }
    s.push_str("</svg>");
    s
}

#[cfg(test)]
mod arrows_tests {
    #[test]
    fn color_by_direction() {
        let r = vec![("a".to_string(), 0.03, 0.01), ("b".to_string(), 0.04, 0.10), ("c".to_string(), 0.038, 0.039)];
        let s = super::arrows(&r, &["c".to_string()], ("Lower", "Higher"), "t", 1);
        assert!(s.contains("url(#ah-b)") && s.contains("url(#ah-o)") && s.contains("url(#ah-g)"));
        assert!(s.contains("10.0%") && s.contains("stroke-dasharray=\"4 3\""));
    }
}

#[cfg(test)]
mod val_label_cents_test {
    #[test]
    fn small_dollars_show_cents() {
        assert_eq!(super::val_label(3.642, "$", 0), "$3.64");
        assert_eq!(super::val_label(3901.2, "$", 0), "$3,901");
    }
}

/// 흐름 도식(차트가 아닌 그림): 단계 이름(굵게)과 짧은 설명 줄, 단계 사이 화살표와 그 화살표의 짧은 메모(걸리는 시간, 더해지는 것).
/// 상자·카드 없이 글자와 간격, 가는 회색 화살표만(사이트 최소 꼴). 강조는 하나(highlight 단계만 파랑).
/// 3단계 이하는 가로(위 메모, 가운데 점과 화살표, 아래 글자), 4단계 이상이거나 vertical이면 세로(왼쪽 점과 화살표, 오른쪽 글자, 화살표 옆 메모).
pub fn flow(nodes: &[(String, String)], notes: &[String], highlight: &str, vertical: bool, title: &str) -> String {
    fn wrap(t: &str, n: usize) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for w in t.split_whitespace() {
            match out.last_mut() {
                Some(l) if l.chars().count() + w.chars().count() < n => { l.push(' '); l.push_str(w); }
                _ => out.push(w.to_string()),
            }
        }
        out
    }
    let esc = |t: &str| t.replace('&', "&amp;").replace('<', "&lt;");
    let n = nodes.len().max(1);
    let note = |i: usize| notes.get(i).map(String::as_str).unwrap_or("");
    let hl = |i: usize| !highlight.is_empty() && nodes[i].0 == highlight;
    let mut body = format!("<defs><marker id=\"fl-a\" viewBox=\"0 0 10 10\" refX=\"8\" refY=\"5\" markerWidth=\"6\" markerHeight=\"6\" orient=\"auto\"><path d=\"M0,0L10,5L0,10z\" fill=\"{GRAY}\"/></marker></defs>");
    let dot = |s: &mut String, i: usize, x: f64, y: f64| {
        let (c, r) = if hl(i) { (BLUE, 7.0) } else { (GRAY, 6.0) };
        let _ = write!(s, "<circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"{r}\" fill=\"{c}\" stroke=\"#fff\" stroke-width=\"3\"/>");
    };
    let arrow = |s: &mut String, x1: f64, y1: f64, x2: f64, y2: f64| {
        let _ = write!(s, "<line x1=\"{x1:.1}\" y1=\"{y1:.1}\" x2=\"{x2:.1}\" y2=\"{y2:.1}\" stroke=\"{GRAY}\" stroke-width=\"1.5\" marker-end=\"url(#fl-a)\"/>");
    };
    let h;
    if !vertical && n <= 3 {
        // 가로: 단계마다 같은 폭의 칸, 글자는 칸 가운데
        let cw = (W - 16.0) / n as f64;
        let cx = |i: usize| 8.0 + cw * (i as f64 + 0.5);
        let labs: Vec<Vec<String>> = nodes.iter().map(|nd| wrap(&nd.0, ((cw - 10.0) / 9.5) as usize)).collect();
        let subs: Vec<Vec<String>> = nodes.iter().map(|nd| wrap(&nd.1, ((cw - 10.0) / 8.0) as usize)).collect();
        let nls: Vec<Vec<String>> = (0..n - 1).map(|i| wrap(note(i), ((cw - 20.0) / 7.5) as usize)).collect();
        let nh = nls.iter().map(Vec::len).max().unwrap_or(0) as f64 * 17.0;
        let rail = 16.0 + nh + if nh > 0.0 { 6.0 } else { 0.0 };
        for (i, ls) in nls.iter().enumerate() {
            // 메모는 화살표 바로 위, 아래 줄을 화살표에 붙여 쌓는다
            let mx = (cx(i) + cx(i + 1)) / 2.0;
            for (k, l) in ls.iter().enumerate() {
                let _ = write!(body, "<text x=\"{mx:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"14\" font-style=\"italic\">{}</text>", rail - 9.0 - (ls.len() - 1 - k) as f64 * 17.0, esc(l));
            }
            arrow(&mut body, cx(i) + 11.0, rail, cx(i + 1) - 13.0, rail);
        }
        let mut bottom: f64 = rail;
        for i in 0..n {
            dot(&mut body, i, cx(i), rail);
            let mut y = rail + 32.0;
            let fill = if hl(i) { BLUE } else { "#0f172a" };
            for l in &labs[i] { let _ = write!(body, "<text x=\"{:.1}\" y=\"{y:.1}\" text-anchor=\"middle\" fill=\"{fill}\" font-weight=\"600\">{}</text>", cx(i), esc(l)); y += 20.0; }
            for l in &subs[i] { let _ = write!(body, "<text x=\"{:.1}\" y=\"{y:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"15\">{}</text>", cx(i), esc(l)); y += 19.0; }
            bottom = bottom.max(y);
        }
        h = (bottom - 6.0).ceil();
    } else {
        // 세로: 왼쪽에 점과 아래로 가는 화살표, 오른쪽에 글자, 단계 사이 빈칸에 메모
        let (xd, xt) = (14.0, 36.0);
        let mut y0 = 14.0;
        let mut dots: Vec<f64> = Vec::new();
        for i in 0..n {
            let dy = y0 + 11.0;
            dots.push(dy);
            let mut y = y0 + 16.0;
            let fill = if hl(i) { BLUE } else { "#0f172a" };
            for l in wrap(&nodes[i].0, ((W - xt - 8.0) / 9.5) as usize) { let _ = write!(body, "<text x=\"{xt}\" y=\"{y:.1}\" fill=\"{fill}\" font-weight=\"600\">{}</text>", esc(&l)); y += 20.0; }
            for l in wrap(&nodes[i].1, ((W - xt - 8.0) / 8.0) as usize) { let _ = write!(body, "<text x=\"{xt}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"15\">{}</text>", y - 1.0, esc(&l)); y += 19.0; }
            let last = y - 20.0;
            if i + 1 < n {
                let ls = wrap(note(i), ((W - xt - 8.0) / 7.5) as usize);
                let mut ny = last + 24.0;
                for l in &ls { let _ = write!(body, "<text x=\"{xt}\" y=\"{ny:.1}\" fill=\"{INK}\" font-size=\"14\" font-style=\"italic\">{}</text>", esc(l)); ny += 17.0; }
                y0 = if ls.is_empty() { last + 22.0 } else { ny - 4.0 };
            } else {
                y0 = last;
            }
        }
        for i in 0..n - 1 { arrow(&mut body, xd, dots[i] + 11.0, xd, dots[i + 1] - 13.0); }
        for (i, &dy) in dots.iter().enumerate() { dot(&mut body, i, xd, dy); }
        h = (y0 + 14.0).ceil();
    }
    let mut s = head(title).replacen(&format!("0 0 {W} {H}\" width=\"{W}\" height=\"{H}\""), &format!("0 0 {W} {h}\" width=\"{W}\" height=\"{h}\""), 1);
    s.push_str(&body);
    s.push_str("</svg>");
    s
}

#[cfg(test)]
mod flow_tests {
    fn nodes(k: usize) -> Vec<(String, String)> { (0..k).map(|i| (format!("Step {i}"), format!("note {i}"))).collect() }
    #[test]
    fn arrows_between_steps_and_one_highlight() {
        let s = super::flow(&nodes(3), &["days".into(), "months".into()], "Step 2", false, "t");
        assert_eq!(s.matches("marker-end").count(), 2);
        assert_eq!(s.matches("fill=\"#2563eb\"").count(), 2); // 강조 단계의 점과 이름만
        assert!(s.contains(">days<") && s.contains(">months<") && !s.contains("<rect"));
        let v = super::flow(&nodes(5), &[], "", false, "t");
        assert_eq!(v.matches("marker-end").count(), 4);
        assert!(!v.contains("r=\"7\"")); // 강조 없으면 큰 점도 없다
    }
}

/// 돈의 출처와 쓰임(sources and uses): 기간마다 막대 두 개, 높이가 같다(들어온 돈 = 나간 돈).
/// 왼쪽 '들어온 돈' = 영업현금(파랑) + 순차입(옅은 파랑, 양수일 때) [+ 모아 둔 현금에서 꺼낸 몫(옅은 회색), 모자랄 때],
/// 오른쪽 '나간 돈' = 설비투자(주황) + 자사주(회색) + 배당(옅은 회색) + 채무 상환(짙은 회색, 순차입이 음수일 때) + 그 밖의 쓰임·남긴 현금(아주 옅게).
/// 영업현금 높이에 두 막대를 가로지르는 점선: 오른쪽 쌓임이 이 선을 넘으면 번 현금보다 많이 쓴 해.
/// cols: (이름, 영업현금, 순차입, 설비투자, 자사주, 배당), 십억 달러. 2026-11-29 AI 지출 페이지(설계 검토: 들어온 돈이 더 커 보여 '부족'이 아니라 '남음'으로 읽혔다 → 높이를 맞추고 점선).
pub fn uses(cols: &[(String, f64, f64, f64, f64, f64)], title: &str) -> String {
    const ORANGE: &str = "#eb6834";
    const LIGHT: &str = "#93b4f5";
    const DARK: &str = "#334155";
    const PALE: &str = "#cbd5e1";
    const REST: &str = "#eef2f7";
    let total = |c: &(String, f64, f64, f64, f64, f64)| (c.1 + c.2.max(0.0)).max(c.3 + c.4 + c.5 + (-c.2).max(0.0));
    let top = cols.iter().map(total).fold(0.0_f64, f64::max);
    let step = [50.0, 100.0, 200.0, 250.0, 500.0].iter().cloned().find(|st| top / st <= 5.0).unwrap_or(500.0);
    let hi = (top / step).ceil() * step;
    let (l, r, t, b) = (56.0, 12.0, T + 8.0, 84.0);
    let y = |v: f64| t + (hi - v) / hi * (H - t - b);
    let mut s = head(title);
    let mut v = 0.0;
    while v <= hi + 1e-9 {
        let _ = write!(s, "<line x1=\"{l}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\">${v:.0}B</text>",
            W - r, y(v), y(v), if v == 0.0 { INK } else { "#f1f5f9" }, l - 4.0, y(v) + 4.0);
        v += step;
    }
    let slot = (W - l - r) / cols.len().max(1) as f64;
    let bw = (slot * 0.34).min(22.0);
    let stack = |s: &mut String, x0: f64, parts: &[(f64, &str)]| {
        let mut base = 0.0;
        for (val, col) in parts {
            if *val <= 0.0 { continue; }
            let (y1, y0) = (y(base + val), y(base));
            let h = (y0 - y1 - if base > 0.0 { 2.0 } else { 0.0 }).max(1.0);
            let _ = write!(s, "<rect x=\"{x0:.1}\" y=\"{y1:.1}\" width=\"{bw:.1}\" height=\"{h:.1}\" fill=\"{col}\"/>");
            base += val;
        }
    };
    for (i, c) in cols.iter().enumerate() {
        let (name, ocf, borrow, capex, bb, dv) = c;
        let cx = l + slot * (i as f64 + 0.5);
        let inn = ocf + borrow.max(0.0);
        let out = capex + bb + dv + (-borrow).max(0.0);
        // 높이 맞추기: 들어온 돈이 크면 오른쪽에 '그 밖의 쓰임·남긴 현금', 나간 돈이 크면 왼쪽에 '모아 둔 현금에서'
        stack(&mut s, cx - bw - 1.5, &[(*ocf, BLUE), (borrow.max(0.0), LIGHT), ((out - inn).max(0.0), PALE)]);
        stack(&mut s, cx + 1.5, &[(*capex, ORANGE), (*bb, GRAY), (*dv, PALE), ((-borrow).max(0.0), DARK), ((inn - out).max(0.0), REST)]);
        let yo = y(*ocf);
        let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{yo:.1}\" y2=\"{yo:.1}\" stroke=\"#0f172a\" stroke-width=\"1.5\" stroke-dasharray=\"3 2\"/>", cx - bw - 4.0, cx + bw + 4.0);
        let _ = write!(s, "<text x=\"{cx:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\">{}</text>", H - b + 16.0, name.replace('&', "&amp;"));
        if i + 1 == cols.len() {
            let _ = write!(s, "<text x=\"{cx:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"12\">${:.0}B</text>", y(total(c)) - 5.0, total(c));
        }
    }
    // 범례 세 줄: 들어온 돈 / 나간 돈 / 나머지
    let rows: [&[(&str, &str)]; 3] = [
        &[("Cash from operations", BLUE), ("Net borrowing", LIGHT)],
        &[("Capital spending", ORANGE), ("Buybacks", GRAY), ("Dividends", PALE)],
        &[("Debt repaid", DARK), ("Everything else, cash kept", REST)],
    ];
    for (k, row) in rows.iter().enumerate() {
        let yy = H - b + 36.0 + 17.0 * k as f64;
        let mut lx = l;
        for (lab, col) in row.iter() {
            let _ = write!(s, "<rect x=\"{lx:.1}\" y=\"{:.1}\" width=\"10\" height=\"10\" fill=\"{col}\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"12\">{lab}</text>", yy - 9.0, lx + 14.0, yy);
            lx += 24.0 + 6.2 * lab.len() as f64;
        }
    }
    let lx = W - r - 150.0;
    let yy = H - b + 36.0;
    let _ = write!(s, "<line x1=\"{lx:.1}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"#0f172a\" stroke-width=\"1.5\" stroke-dasharray=\"3 2\"/><text x=\"{:.1}\" y=\"{yy:.1}\" fill=\"{INK}\" font-size=\"12\">Line = operating cash</text>", lx + 14.0, yy - 4.0, yy - 4.0, lx + 18.0);
    s.push_str("</svg>");
    s
}

#[cfg(test)]
mod uses_tests {
    #[test]
    fn borrowing_sits_on_money_in_and_repayment_on_money_out() {
        let cols = vec![("2024".to_string(), 458.0, -17.0, 228.0, 110.0, 35.0), ("Latest".to_string(), 677.0, 245.0, 615.0, 27.0, 38.0)];
        let svg = super::uses(&cols, "t");
        assert!(svg.contains(">$922B<")); // 두 막대 높이가 같고, 그 높이를 위에 적는다
        assert_eq!(svg.matches("fill=\"#334155\"").count(), 2); // 2024 상환 조각 + 범례
        assert_eq!(svg.matches("fill=\"#93b4f5\"").count(), 2); // 최근 차입 조각 + 범례
        assert_eq!(svg.matches("stroke-dasharray=\"3 2\"").count(), 3); // 칸마다 영업현금 점선 + 범례
    }
}

/// 두 시대 겹쳐 보기(eras): 시작일마다 그 뒤 years년의 수준값을 '시작 뒤 몇 년' 한 시계에 겹친다(변화율이 아니라 수준: 비중·금리처럼 높이 자체가 뜻을 갖는 값).
/// 앞 시대의 최고점에 점과 값, 지금(마지막 선의 끝)에 점과 값. 2026-11-29 AI 지출 페이지: 1990년대 IT 투자 붐과 지금을 같은 시계로.
pub fn eras(lines: &[(String, Vec<(f64, f64)>)], years: f64, suffix: &str, decimals: usize, title: &str) -> String {
    eras_from(lines, &[], years, suffix, decimals, title)
}

/// start_years: 시대마다 시작 해(소수). 앞 시대 정점 이름표의 해를 이름이 아니라 시작일 + 경과로 계산한다('9 peak'로 나왔다)
pub fn eras_from(lines: &[(String, Vec<(f64, f64)>)], start_years: &[f64], years: f64, suffix: &str, decimals: usize, title: &str) -> String {
    let all: Vec<f64> = lines.iter().flat_map(|l| l.1.iter().map(|p| p.1)).collect();
    let (mut lo, mut hi) = (all.iter().cloned().fold(f64::MAX, f64::min), all.iter().cloned().fold(f64::MIN, f64::max));
    let pad = (hi - lo).max(1e-9) * 0.1;
    lo = (lo - pad).max(0.0);
    hi += pad;
    let (l, r, t, b) = (48.0, 118.0, T + 10.0, 30.0);
    let x = |yr: f64| l + yr / years * (W - l - r);
    let y = |v: f64| t + (hi - v) / (hi - lo) * (H - t - b);
    let mut s = head(title);
    let step = [0.1, 0.2, 0.25, 0.5, 1.0, 2.0, 5.0, 10.0, 20.0, 50.0].iter().cloned().find(|st| (hi - lo) / st <= 5.0).unwrap_or(100.0);
    let td = if step < 1.0 { 1 } else { 0 };
    let mut v = (lo / step).ceil() * step;
    while v <= hi + 1e-9 {
        let _ = write!(s, "<line x1=\"{l}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"#eef2f7\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\">{:.*}{suffix}</text>", W - r, y(v), y(v), l - 4.0, y(v) + 4.0, td, v);
        v += step;
    }
    let mut k = 0.0;
    while k <= years + 1e-9 {
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\">{}</text>", x(k), H - 10.0, if k == 0.0 { "Start".to_string() } else { format!("{k:.0} yr") });
        k += if years > 8.0 { 2.0 } else { 1.0 };
    }
    let colors = [GRAY, "#eb6834", BLUE, "#0f172a"];
    let n = lines.len();
    let mut ends: Vec<(usize, f64)> = Vec::new();
    for (i, (name, pts)) in lines.iter().enumerate() {
        // 마지막 선(지금)은 주황으로 두드러지게, 앞 시대는 회색·파랑
        let c = if i + 1 == n { "#eb6834" } else { colors[if i == 0 { 0 } else { 2 + (i - 1) % 2 }] };
        let d: Vec<String> = pts.iter().map(|p| format!("{:.1},{:.1}", x(p.0), y(p.1))).collect();
        let _ = write!(s, "<polyline points=\"{}\" fill=\"none\" stroke=\"{c}\" stroke-width=\"{}\"/>", d.join(" "), if i + 1 == n { 3.0 } else { 2.5 });
        if let Some(pk) = pts.iter().cloned().fold(None, |m: Option<(f64, f64)>, p| if m.map_or(true, |m| p.1 > m.1) { Some(p) } else { m }) {
            // 정점이 곧 끝점이면 정점 이름표는 끝 이름표와 겹친다(Netscape 이후 선은 2000년 정점에서 끝난다)
            if i + 1 < n && pts.last().map_or(true, |l| (l.0 - pk.0).abs() > 1e-9) {
                let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"4\" fill=\"{c}\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"12\">{} peak {:.*}{suffix}</text>", x(pk.0), y(pk.1), x(pk.0), y(pk.1) - 9.0, start_years.get(i).map(|y0| (y0 + pk.0).floor().to_string()).or_else(|| name.split('-').next().and_then(|a| a.trim().parse::<f64>().ok()).map(|a| (a + pk.0).floor().to_string())).unwrap_or_default(), decimals, pk.1);
            }
        }
        if let Some(last) = pts.last() {
            if i + 1 == n { let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"5\" fill=\"{c}\"/>", x(last.0), y(last.1)); }
            ends.push((i, y(last.1)));
        }
    }
    // 끝 이름표: 겹치면 30px 이상 벌린다(이름 + 값 두 줄)
    let mut order: Vec<(usize, f64)> = ends.clone();
    order.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
    for j in 1..order.len() { if order[j].1 - order[j - 1].1 < 30.0 { order[j].1 = order[j - 1].1 + 30.0; } }
    for (i, ly) in order {
        let (name, pts) = &lines[i];
        let c = if i + 1 == n { "#eb6834" } else { colors[if i == 0 { 0 } else { 2 + (i - 1) % 2 }] };
        let lastv = pts.last().map(|p| p.1).unwrap_or(0.0);
        let mut lx = pts.last().map(|p| x(p.0)).unwrap_or(W - r) + 8.0;
        let mut ly = ly;
        let mut anchor = "start";
        // 지금 선이 앞 시대보다 일찍 끝나면 오른쪽 이름표가 앞 시대 선 위에 겹친다: 점의 왼쪽 위에 둔다(2026-11-29 독자 지적)
        if i + 1 == n && lx < W - r - 40.0 {
            lx -= 16.0; ly = y(lastv) - 22.0; anchor = "end";
        }
        let _ = write!(s, "<text x=\"{lx:.1}\" y=\"{:.1}\" text-anchor=\"{anchor}\" fill=\"{c}\" font-size=\"13\" font-weight=\"600\" stroke=\"#fff\" stroke-width=\"4\" paint-order=\"stroke\">{}</text><text x=\"{lx:.1}\" y=\"{:.1}\" text-anchor=\"{anchor}\" fill=\"{INK}\" font-size=\"12\" stroke=\"#fff\" stroke-width=\"4\" paint-order=\"stroke\">{}</text>",
            ly, name.replace('&', "&amp;"), ly + 14.0, if i + 1 == n { format!("Now {:.*}{suffix}", decimals, lastv) } else if pts.iter().all(|p| p.1 <= lastv + 1e-12) { format!("Peak {:.*}{suffix}", decimals, lastv) } else { format!("{:.*}{suffix} at end", decimals, lastv) });
    }
    s.push_str("</svg>");
    s
}

#[cfg(test)]
mod eras_tests {
    #[test]
    fn marks_past_peak_and_now() {
        let lines = vec![("1995-2005".to_string(), vec![(0.0, 2.4), (5.8, 2.91), (10.0, 2.0)]), ("2023-".to_string(), vec![(0.0, 1.8), (3.5, 2.84)])];
        let svg = super::eras(&lines, 10.0, "%", 2, "t");
        assert!(svg.contains("2000 peak 2.91%") && svg.contains("Now 2.84%") && svg.contains("2.00% at end"));
    }
}

/// 현금 1달러의 쓰임(dollar): 기간마다 막대 하나 = 영업현금 1달러 중 설비투자(주황) + 자사주·배당(회색) 몇 센트, 1달러 선(점선),
/// 옆의 가는 막대 = 같은 기간 순차입이 영업현금의 몇 센트였나(옅은 파랑, 음수면 빈칸). 마지막 막대에 센트 이름표.
/// 2026-11-29 AI 지출 페이지 콜드 리드: 들어온 돈·나간 돈 막대 쌍(색 7개)이 복잡했다 → 제목의 '1달러 중 91센트'를 그대로.
pub fn dollar(cols: &[(String, f64, f64, f64, f64)], title: &str) -> String {
    dollar_with(cols, title, true)
}

/// show_borrow=false: 차입 막대를 빼고 쓰임만(콜드 리드 2회차: 옆의 차입 막대가 쌓임에 더해지는지 헷갈렸다), 해마다 설비 센트 이름표
pub fn dollar_with(cols: &[(String, f64, f64, f64, f64)], title: &str, show_borrow: bool) -> String {
    const ORANGE: &str = "#eb6834";
    const LIGHT: &str = "#93b4f5";
    // cols: (이름, 영업현금, 순차입, 설비투자, 자사주+배당)
    let rows: Vec<(String, f64, f64, f64)> = cols.iter().map(|c| (c.0.clone(), c.3 / c.1, c.4 / c.1, if show_borrow { c.2.max(0.0) / c.1 } else { 0.0 })).collect();
    let top = rows.iter().map(|r| (r.1 + r.2).max(r.3)).fold(1.0_f64, f64::max);
    let hi = ((top * 4.0).ceil() / 4.0).max(1.25);
    let (l, r, t, b) = (44.0, 96.0, T + 10.0, 52.0);
    let y = |v: f64| t + (hi - v) / hi * (H - t - b);
    let mut s = head(title);
    let mut v = 0.0;
    while v <= hi + 1e-9 {
        let _ = write!(s, "<line x1=\"{l}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\">{:.0}¢</text>",
            W - r, y(v), y(v), if v == 0.0 { INK } else { "#f1f5f9" }, l - 4.0, y(v) + 4.0, v * 100.0);
        v += 0.25;
    }
    let y1 = y(1.0);
    let _ = write!(s, "<line x1=\"{l}\" x2=\"{:.1}\" y1=\"{y1:.1}\" y2=\"{y1:.1}\" stroke=\"#0f172a\" stroke-width=\"1.5\" stroke-dasharray=\"4 3\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"#0f172a\" font-size=\"12\" font-weight=\"600\">$1 of cash</text><text x=\"{:.1}\" y=\"{:.1}\" fill=\"#0f172a\" font-size=\"12\">earned</text>",
        W - r, W - r + 6.0, y1 - 2.0, W - r + 6.0, y1 + 12.0);
    let slot = (W - l - r) / rows.len().max(1) as f64;
    let bw = (slot * 0.5).min(26.0);
    for (i, (name, cap, pay, bor)) in rows.iter().enumerate() {
        let cx = l + slot * (i as f64 + 0.5);
        let x0 = cx - bw / 2.0 - 4.0;
        let _ = write!(s, "<rect x=\"{x0:.1}\" y=\"{:.1}\" width=\"{bw:.1}\" height=\"{:.1}\" fill=\"{ORANGE}\"/>", y(*cap), y(0.0) - y(*cap));
        if *pay > 0.0 {
            let _ = write!(s, "<rect x=\"{x0:.1}\" y=\"{:.1}\" width=\"{bw:.1}\" height=\"{:.1}\" fill=\"{GRAY}\"/>", y(cap + pay), (y(*cap) - y(cap + pay) - 2.0).max(1.0));
        }
        if *bor > 0.0 {
            let _ = write!(s, "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"7\" height=\"{:.1}\" fill=\"{LIGHT}\"/>", x0 + bw + 2.0, y(*bor), y(0.0) - y(*bor));
        }
        let _ = write!(s, "<text x=\"{cx:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\">{}</text>", H - b + 16.0, name.replace('&', "&amp;"));
        if !show_borrow {
            let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"#ffffff\" font-size=\"12\" font-weight=\"600\">{:.0}¢</text>", x0 + bw / 2.0, y(*cap) + 16.0, cap * 100.0);
        } else if i + 1 == rows.len() {
            // 설비 센트는 주황 막대 안쪽 위(흰 글자), 차입 센트는 가는 막대 위: 둘이 같은 높이에 겹쳤다
            let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"#ffffff\" font-size=\"12\" font-weight=\"600\">{:.0}¢</text>", x0 + bw / 2.0, y(*cap) + 16.0, cap * 100.0);
            if *bor > 0.0 { let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"#2563eb\" font-size=\"12\" font-weight=\"600\">{:.0}¢</text>", x0 + bw + 5.5, y(*bor) - 5.0, bor * 100.0); }
        }
    }
    let ly = H - 12.0;
    let items: Vec<(&str, &str)> = if show_borrow { vec![("Building (capital spending)", ORANGE), ("Buybacks and dividends", GRAY), ("Borrowed", LIGHT)] } else { vec![("Building (capital spending)", ORANGE), ("Buybacks and dividends", GRAY)] };
    let mut lx = l;
    for (lab, col) in items.iter() {
        let _ = write!(s, "<rect x=\"{lx:.1}\" y=\"{:.1}\" width=\"10\" height=\"10\" fill=\"{col}\"/><text x=\"{:.1}\" y=\"{ly:.1}\" fill=\"{INK}\" font-size=\"12\">{lab}</text>", ly - 9.0, lx + 14.0);
        lx += 26.0 + 6.0 * lab.len() as f64;
    }
    s.push_str("</svg>");
    s
}

#[cfg(test)]
mod dollar_tests {
    #[test]
    fn cents_of_each_dollar() {
        let cols = vec![("2019".to_string(), 183.5, -4.1, 69.1, 56.5), ("Sep '26".to_string(), 676.8, 269.5, 615.4, 70.0)];
        let svg = super::dollar(&cols, "t");
        assert!(svg.contains(">91¢<") && svg.contains(">40¢<") && svg.contains("$1 of cash"));
        assert_eq!(svg.matches("fill=\"#93b4f5\"").count(), 2); // 2026 차입 막대 + 범례(2019 순상환은 그리지 않는다)
        let plain = super::dollar_with(&cols, "t", false);
        assert!(!plain.contains("#93b4f5") && plain.contains(">38¢<") && plain.contains(">91¢<"));
    }
}

/// 닷컴 정점 = 100(versus): 잣대마다 지금 값을 비교 시대의 정점 대비 몇 %로 가로 막대, 100% 점선('Dot-com peak' 같은 이름).
/// rows: (잣대 이름, 지금 값, 비교 정점 값, 값 글자). 2026-11-29 AI 버블 글: 주가·투자 비중·오른 폭이 닷컴 대비 어디인지 한 장에.
pub fn versus(rows: &[(String, f64, f64, String)], ref_name: &str, title: &str) -> String {
    const ORANGE: &str = "#eb6834";
    let ratios: Vec<f64> = rows.iter().map(|r| r.1 / r.2).collect();
    let hi = (ratios.iter().cloned().fold(1.0_f64, f64::max) * 1.15).max(1.25);
    let (l, r, t, b) = (16.0, 16.0, T + 22.0, 34.0);
    let x = |v: f64| l + v / hi * (W - l - r);
    let rh = (H - t - b) / rows.len().max(1) as f64;
    let mut s = head(title);
    let mut v = 0.0;
    while v <= hi + 1e-9 {
        let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{t:.1}\" y2=\"{:.1}\" stroke=\"#f1f5f9\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"12\">{:.0}%</text>", x(v), x(v), H - b, x(v), H - b + 16.0, v * 100.0);
        v += if hi > 2.0 { 0.5 } else { 0.25 };
    }
    let x1 = x(1.0);
    let _ = write!(s, "<line x1=\"{x1:.1}\" x2=\"{x1:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"#0f172a\" stroke-width=\"1.5\" stroke-dasharray=\"4 3\"/><text x=\"{x1:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"#0f172a\" font-size=\"12\" font-weight=\"600\">{}</text>",
        t - 6.0, H - b, t - 10.0, ref_name.replace('&', "&amp;"));
    for (i, ((name, _, _, lab), q)) in rows.iter().zip(ratios.iter()).enumerate() {
        let y0 = t + rh * i as f64;
        let bh = (rh * 0.34).min(18.0);
        let yb = y0 + rh * 0.42;
        let _ = write!(s, "<text x=\"{l:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\" font-weight=\"600\">{}</text>", yb - 6.0, name.replace('&', "&amp;"));
        let _ = write!(s, "<rect x=\"{l:.1}\" y=\"{yb:.1}\" width=\"{:.1}\" height=\"{bh:.1}\" fill=\"{ORANGE}\"/>", (x(*q) - l).max(1.0));
        // 값 글자: 막대가 짧으면 막대 오른쪽, 길면 막대 안쪽 끝(흰 글자)
        let txt = format!("{:.0}% · {}", q * 100.0, lab.replace('&', "&amp;"));
        let inside = x(*q) - l > 7.0 * txt.len() as f64 + 12.0;
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"{}\" fill=\"{}\" font-size=\"12\" font-weight=\"600\">{txt}</text>",
            if inside { x(*q) - 6.0 } else { x(*q) + 6.0 }, yb + bh - 4.0, if inside { "end" } else { "start" }, if inside { "#ffffff" } else { INK });
    }
    s.push_str("</svg>");
    s
}

#[cfg(test)]
mod versus_tests {
    #[test]
    fn ratio_to_reference_peak() {
        let rows = vec![("Stock run".to_string(), 1.222, 7.175, "+122% vs +718%".to_string()), ("Spending share".to_string(), 2.84, 2.91, "2.84% vs 2.91%".to_string())];
        let svg = super::versus(&rows, "Dot-com peak", "t");
        assert!(svg.contains(">17% · +122% vs +718%<") && svg.contains(">98% · 2.84% vs 2.91%<") && svg.contains("Dot-com peak"));
    }
}

/// 붐 뒤 하락(boomfalls, 2026-11-29 AI 버블 글): 줄마다 투자 분야 하나, 점마다 끝난 붐 하나를 그 꼭대기에서의 최대 하락폭 자리에 찍는다.
/// 문턱(예: -20%)을 넘어 꺾인 붐은 주황, 버틴 붐은 파랑, 아직 안 끝난 붐이 있는 줄은 0 자리에 회색 고리. 오른쪽에 '꺾인 수 / 붐 수'.
/// 묻는 것은 하나: 이런 붐이 얼마나 자주, 어느 분야에서 꺾였나.
/// 바닥만 비교(2026-11-30 마이크론 글 R2: 꼭대기·바닥 네 표시를 독자가 해독하지 못했다): 줄마다 주가 바닥(파랑)과 매출 바닥(검정)을
/// 매출 꼭대기에서 몇 달로 찍고, 둘 사이에 '주가 바닥이 N달 먼저'를 쓴다. 열린 줄은 지금 주가 하락과 '매출은 아직 기록'.
pub fn leadlag_lows(rows: &[(String, f64, f64, Option<(f64, f64)>, Option<(f64, f64)>, Option<(f64, f64)>)], title: &str) -> String {
    const DARK: &str = "#0f172a";
    let mx = rows.iter().flat_map(|r| [r.3.map(|x| x.0), r.4.map(|x| x.0)]).flatten().fold(12.0, f64::max);
    let (x0, x1) = (0.0, (mx / 6.0).ceil() * 6.0);
    let (l, r, t, b) = (64.0, 16.0, T + 30.0, 46.0);
    let x = |v: f64| l + (v - x0) / (x1 - x0) * (W - l - r);
    let rh = (H - t - b) / rows.len().max(1) as f64;
    let mut s = head(title);
    let mut k = 0i64;
    while (k * 12) as f64 <= x1 {
        let v = (k * 12) as f64;
        let lab = if k == 0 { "Sales top".to_string() } else { format!("+{k} yr") };
        let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{t:.1}\" y2=\"{:.1}\" stroke=\"{}\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"12\">{lab}</text>", x(v), x(v), H - b, if k == 0 { GRAY } else { "#eef2f7" }, x(v), H - b + 14.0);
        k += 1;
    }
    for (i, row) in rows.iter().enumerate() {
        let yc = t + rh * (i as f64 + 0.5);
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\"{}>{}</text>", l - 10.0, yc + 4.0, if row.5.is_some() { " font-weight=\"600\"" } else { "" }, row.0);
        match (row.3, row.4, row.5) {
            (Some(a), Some(c), _) => {
                let (xa, xc) = (x(a.0.max(0.0)), x(c.0));
                let m = (c.0 - a.0).round();
                let _ = write!(s, "<line x1=\"{xa:.1}\" x2=\"{xc:.1}\" y1=\"{yc:.1}\" y2=\"{yc:.1}\" stroke=\"{GRAY}\" stroke-width=\"2\"/><circle cx=\"{xa:.1}\" cy=\"{yc:.1}\" r=\"6\" fill=\"{BLUE}\"/><rect x=\"{:.1}\" y=\"{:.1}\" width=\"11\" height=\"11\" fill=\"{DARK}\"/>", xc - 5.5, yc - 5.5);
                let txt = if m >= 1.0 { format!("stock {m:.0} mo earlier") } else { "stock weeks earlier".to_string() };
                let tx = if xc - xa > 120.0 { (xa + xc) / 2.0 } else { xc + 60.0 };
                let _ = write!(s, "<text x=\"{tx:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"12\">{txt}</text>", yc - 10.0);
            }
            (_, _, Some(n)) => {
                let xn = x(n.0.max(0.0));
                let _ = write!(s, "<circle cx=\"{xn:.1}\" cy=\"{yc:.1}\" r=\"6\" fill=\"#fff\" stroke=\"{BLUE}\" stroke-width=\"2\" stroke-dasharray=\"3 2\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{DARK}\" font-size=\"12\" font-weight=\"600\">stock {} so far, sales at a record</text>", xn + 12.0, yc + 4.0, pct(n.1));
            }
            _ => {}
        }
    }
    let ly = H - 10.0;
    let _ = write!(s, "<circle cx=\"24\" cy=\"{:.1}\" r=\"6\" fill=\"{BLUE}\"/><text x=\"34\" y=\"{ly:.1}\" fill=\"{INK}\" font-size=\"12\">Stock's low</text><rect x=\"128\" y=\"{:.1}\" width=\"11\" height=\"11\" fill=\"{DARK}\"/><text x=\"145\" y=\"{ly:.1}\" fill=\"{INK}\" font-size=\"12\">Sales' low</text>", ly - 4.0, ly - 9.5);
    s.push_str("</svg>");
    s
}

/// 주가·매출 시차(2026-11-30 마이크론 글): 줄마다 한 사이클, 가로 = 매출 꼭대기(0)에서 몇 달.
/// rows: (이름, 주가 꼭대기 달, 매출 꼭대기 때 주가(꼭대기 대비), 주가 바닥(달, 하락), 매출 바닥(달, 하락), 지금(달, 하락) — 열린 줄)
pub fn leadlag(rows: &[(String, f64, f64, Option<(f64, f64)>, Option<(f64, f64)>, Option<(f64, f64)>)], stock: &str, other: &str, title: &str) -> String {
    const DARK: &str = "#0f172a";
    let mx = rows.iter().flat_map(|r| [Some(r.1), r.3.map(|x| x.0), r.4.map(|x| x.0), r.5.map(|x| x.0)]).flatten().fold(12.0, f64::max);
    let mn = rows.iter().map(|r| r.1).fold(-6.0, f64::min);
    let (x0, x1) = ((mn / 6.0).floor() * 6.0, (mx / 6.0).ceil() * 6.0);
    let (l, r, t, b) = (64.0, 104.0, T + 30.0, 46.0);
    let x = |v: f64| l + (v - x0) / (x1 - x0) * (W - l - r);
    let rh = (H - t - b) / rows.len().max(1) as f64;
    let mut s = head(title);
    // 오른쪽 두 칸: 꼭대기에서 바닥까지 하락(주가, 매출). 한 줄 문장은 휴대폰 폭에서 잘렸다
    let (c1, c2) = (W - r + 42.0, W - 6.0);
    let _ = write!(s, "<text x=\"{c1:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{BLUE}\" font-size=\"12\" font-weight=\"600\">{}</text><text x=\"{c2:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{DARK}\" font-size=\"12\" font-weight=\"600\">{}</text>", t - 10.0, stock.replace('&', "&amp;"), t - 10.0, other.replace('&', "&amp;"));
    let mut k = (x0 / 12.0).ceil() as i64;
    while (k * 12) as f64 <= x1 {
        let v = (k * 12) as f64;
        let lab = if k == 0 { format!("{other} top") } else { format!("{}{} yr", if k > 0 { "+" } else { "" }, k) };
        let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{t:.1}\" y2=\"{:.1}\" stroke=\"{}\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"12\">{}</text>",
            x(v), x(v), H - b, if k == 0 { GRAY } else { "#eef2f7" }, x(v), H - b + 14.0, lab.replace('&', "&amp;"));
        k += 1;
    }
    for (i, row) in rows.iter().enumerate() {
        let yc = t + rh * (i as f64 + 0.5);
        let (ys, yo) = (yc - 5.0, yc + 5.0);
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\"{}>{}</text>", l - 10.0, yc + 4.0, if row.5.is_some() { " font-weight=\"600\"" } else { "" }, row.0);
        // 매출: 꼭대기(0) 네모 → 바닥 빈 네모
        if let Some((m, _)) = row.4 { let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{yo:.1}\" y2=\"{yo:.1}\" stroke=\"{DARK}\" stroke-width=\"2\"/><rect x=\"{:.1}\" y=\"{:.1}\" width=\"8\" height=\"8\" fill=\"#fff\" stroke=\"{DARK}\" stroke-width=\"2\"/>", x(0.0), x(m), x(m) - 4.0, yo - 4.0); }
        let _ = write!(s, "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"8\" height=\"8\" fill=\"{DARK}\"/>", x(0.0) - 4.0, yo - 4.0);
        // 주가: 꼭대기 점 → 바닥 빈 점(열린 줄은 지금 점선 고리)
        let end = row.3.or(row.5);
        if let Some((m, _)) = end {
            let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{ys:.1}\" y2=\"{ys:.1}\" stroke=\"{BLUE}\" stroke-width=\"2\"{}/>", x(row.1), x(m), if row.5.is_some() { " stroke-dasharray=\"4 3\"" } else { "" });
            let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{ys:.1}\" r=\"4.5\" fill=\"#fff\" stroke=\"{BLUE}\" stroke-width=\"2\"{}/>", x(m), if row.5.is_some() { " stroke-dasharray=\"3 2\"" } else { "" });
        }
        let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{ys:.1}\" r=\"4.5\" fill=\"{BLUE}\"/>", x(row.1));
        // 바닥 시차를 줄에 바로 적는다(그림만 보고 '주가 바닥이 먼저'가 보이게, 콜드 리드 R1 두 독자)
        if let (Some(a), Some(c)) = (row.3, row.4) {
            let m = (c.0 - a.0).round();
            if m >= 1.0 { let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"{BLUE}\" font-size=\"11\">low {m:.0} mo sooner</text>", x(a.0) + 8.0, ys - 7.0); }
            else { let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"{BLUE}\" font-size=\"11\">low weeks sooner</text>", x(a.0) + 8.0, ys - 7.0); }
        }
        let (a, c) = match (row.3, row.4, row.5) {
            (Some(a), Some(c), _) => (pct(a.1), pct(c.1)),
            (_, _, Some(n)) => (format!("{} so far", pct(n.1)), "record".to_string()),
            _ => (String::new(), String::new()),
        };
        let _ = write!(s, "<text x=\"{c1:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"12\">{a}</text><text x=\"{c2:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"12\">{c}</text>", yc + 4.0, yc + 4.0);
    }
    let ly = H - 10.0;
    // 범례: 채운 표시 = 꼭대기, 빈 표시 = 바닥
    let _ = write!(s, "<circle cx=\"24\" cy=\"{:.1}\" r=\"4.5\" fill=\"{BLUE}\"/><circle cx=\"38\" cy=\"{:.1}\" r=\"4.5\" fill=\"#fff\" stroke=\"{BLUE}\" stroke-width=\"2\"/><text x=\"48\" y=\"{ly:.1}\" fill=\"{INK}\" font-size=\"12\">{stock} top, low</text>", ly - 4.0, ly - 4.0);
    let lx = 70.0 + (stock.len() as f64 + 9.0) * 6.4;
    let _ = write!(s, "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"8\" height=\"8\" fill=\"{DARK}\"/><rect x=\"{:.1}\" y=\"{:.1}\" width=\"8\" height=\"8\" fill=\"#fff\" stroke=\"{DARK}\" stroke-width=\"2\"/><text x=\"{:.1}\" y=\"{ly:.1}\" fill=\"{INK}\" font-size=\"12\">{other} top, low</text>", lx - 4.0, ly - 8.0, lx + 10.0, ly - 8.0, lx + 24.0);
    s.push_str("</svg>");
    s
}

#[cfg(test)]
mod leadlag_tests {
    #[test]
    fn draws_closed_and_open_rows() {
        let rows = vec![("2018-19".to_string(), -3.1, -0.16, Some((4.0, -0.54)), Some((9.0, -0.43)), None), ("Now".to_string(), -2.3, -0.05, None, None, Some((2.8, -0.46)))];
        let svg = super::leadlag(&rows, "Stock", "Sales", "t");
        assert!(svg.contains(">-54%<") && svg.contains(">-43%<") && svg.contains(">-46% so far<") && svg.contains(">record<") && svg.contains(">Sales top<") && svg.contains("stroke-dasharray=\"4 3\"") && svg.ends_with("</svg>"));
    }
}

/// 해마다 점 하나(2026-11-30 대출 금리 글 R4: 가시 그림은 그림만으로 결론이 안 보였다): 맞힘 파랑, 틀림 주황, 제자리 빈 고리, 아직 모름 검은 점선 고리.
/// years: (연도, 상태 0 맞힘/1 틀림/2 아직/3 제자리). per_row 개씩 줄을 바꾼다.
pub fn hits(years: &[(i64, u8)], per_row: usize, band: Option<(i64, i64, &str)>, title: &str) -> String {
    const ORANGE: &str = "#eb6834";
    const DARK: &str = "#0f172a";
    let rows = (years.len() + per_row - 1) / per_row.max(1);
    let (l, r, t, b) = (52.0, 52.0, T + 56.0, 44.0);
    let cw = (W - l - r) / per_row as f64;
    let rh = ((H - t - b) / rows.max(1) as f64).min(64.0);
    let mut s = head(title);
    let right = years.iter().filter(|y| y.1 == 0).count();
    let called = years.iter().filter(|y| y.1 <= 1).count();
    let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{DARK}\" font-size=\"18\" font-weight=\"700\">Right {right} of {called} years</text>", W / 2.0, t - 22.0);
    for (i, (yr, st)) in years.iter().enumerate() {
        let (row, col) = (i / per_row, i % per_row);
        let (cx, cy) = (l + cw * (col as f64 + 0.5), t + rh * (row as f64 + 0.5));
        if let Some((a, z, _)) = band { if *yr >= a && *yr <= z { let _ = write!(s, "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"{SHADE}\"/>", cx - cw / 2.0, cy - rh / 2.0 + 4.0, cw, rh - 8.0); } }
        let (fill, stroke, dash) = match st { 0 => (BLUE, "#fff", ""), 1 => (ORANGE, "#fff", ""), 2 => ("#fff", DARK, " stroke-dasharray=\"3 2\""), _ => ("#fff", GRAY, "") };
        let _ = write!(s, "<circle cx=\"{cx:.1}\" cy=\"{cy:.1}\" r=\"{:.1}\" fill=\"{fill}\" stroke=\"{}\" stroke-width=\"2\"{dash}/>", (cw / 2.0 - 2.0).min(9.0), if stroke == "#fff" { "none" } else { stroke });
        if col == 0 { let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"12\">{yr}</text>", l - 6.0, cy + 4.0); }
        if col == per_row - 1 || i == years.len() - 1 { let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"12\">{yr}</text>", cx + cw / 2.0 + 2.0, cy + 4.0); }
    }
    let ly = H - 10.0;
    let mut lx = 24.0;
    for (fill, stroke, lab) in [(BLUE, "#fff", "Right"), (ORANGE, "#fff", "Wrong"), ("#fff", GRAY, "No call"), ("#fff", DARK, "Not yet")] {
        let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"6\" fill=\"{fill}\" stroke=\"{stroke}\" stroke-width=\"2\"{}/><text x=\"{:.1}\" y=\"{ly:.1}\" fill=\"{INK}\" font-size=\"12\">{lab}</text>", lx + 6.0, ly - 4.0, if stroke == DARK { " stroke-dasharray=\"3 2\"" } else { "" }, lx + 16.0);
        lx += 30.0 + lab.len() as f64 * 6.4;
    }
    // 음영 구간 이름이 두 줄에 걸치면 그림 안에 못 쓰니 범례에(2026-11-30)
    if let Some((_, _, lab)) = band {
        let _ = write!(s, "<rect x=\"{lx:.1}\" y=\"{:.1}\" width=\"14\" height=\"12\" fill=\"{SHADE}\"/><text x=\"{:.1}\" y=\"{ly:.1}\" fill=\"{INK}\" font-size=\"12\">{}</text>", ly - 10.0, lx + 18.0, lab.replace('&', "&amp;"));
    }
    s.push_str("</svg>");
    s
}

#[cfg(test)]
mod hits_tests {
    #[test]
    fn counts_and_marks() {
        let ys = vec![(2000, 0u8), (2001, 1), (2002, 1), (2003, 3), (2004, 2)];
        let svg = super::hits(&ys, 3, Some((2001, 2002, "Missed")), "t");
        assert!(svg.contains(">Right 1 of 3 years<") && svg.contains("#eb6834") && svg.contains(">Missed<") && svg.contains("stroke-dasharray=\"3 2\"") && svg.ends_with("</svg>"));
    }
}

/// 예측 고슴도치(2026-11-30 대출 금리 글): 실제 분기 평균 선, 조사마다 '그때 → n분기 뒤 예상' 짧은 선.
/// spines: (시작 x, 시작 값, 끝 x, 끝 값, 상태 0 맞힘/1 틀림/2 아직). x는 소수 연도.
pub fn hedgehog(actual: &[(f64, f64)], spines: &[(f64, f64, f64, f64, u8)], latest_label: &str, title: &str) -> String {
    hedgehog_band(actual, spines, latest_label, None, title)
}

/// band: (시작 연, 끝 연, 이름) — 글이 짚는 구간을 옅게 칠하고 이름을 단다(그림만 보고 결론이 보이게, 콜드 리드 R3)
pub fn hedgehog_band(actual: &[(f64, f64)], spines: &[(f64, f64, f64, f64, u8)], latest_label: &str, band: Option<(f64, f64, &str)>, title: &str) -> String {
    const ORANGE: &str = "#eb6834";
    const DARK: &str = "#0f172a";
    let x0 = actual.iter().map(|p| p.0).chain(spines.iter().map(|s| s.0)).fold(f64::MAX, f64::min).floor();
    let x1 = actual.iter().map(|p| p.0).chain(spines.iter().map(|s| s.2)).fold(f64::MIN, f64::max).ceil();
    let vals = actual.iter().map(|p| p.1).chain(spines.iter().flat_map(|s| [s.1, s.3]));
    let (lo, hi) = vals.fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(v), b.max(v)));
    let (lo, hi) = (lo.floor().max(0.0), hi.ceil());
    let (l, r, t, b) = (34.0, 14.0, T + 26.0, 46.0);
    let x = |v: f64| l + (v - x0) / (x1 - x0).max(1.0) * (W - l - r);
    let y = |v: f64| t + (hi - v) / (hi - lo).max(0.1) * (H - t - b);
    let mut s = head(title);
    let step = if hi - lo > 6.0 { 2.0 } else { 1.0 };
    let mut v = lo;
    while v <= hi + 1e-9 {
        let _ = write!(s, "<line x1=\"{l}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"#eef2f7\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"12\">{}%</text>", W - r, y(v), y(v), l - 6.0, y(v) + 4.0, v);
        v += step;
    }
    if let Some((a, b2, lab)) = band {
        let _ = write!(s, "<rect x=\"{:.1}\" y=\"{t:.1}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"{SHADE}\" opacity=\"0.6\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"12\">{}</text>", x(a), x(b2) - x(a), H - b - t, (x(a) + x(b2)) / 2.0, t + 14.0, lab.replace('&', "&amp;"));
    }
    let span = x1 - x0;
    let every = if span > 24.0 { 10 } else if span > 10.0 { 5 } else { 1 };
    let mut yr = x0 as i64;
    while yr as f64 <= x1 {
        if yr % every == 0 { let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"12\">{yr}</text>", x(yr as f64), H - b + 16.0); }
        yr += 1;
    }
    // 틀린 예측을 먼저, 맞힌 예측을 위에, 실제 선을 그 위에, 마지막 예측을 맨 위에
    for want in [1u8, 0u8] {
        for sp in spines.iter().filter(|sp| sp.4 == want) {
            let _ = write!(s, "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\" stroke-width=\"2.2\" stroke-linecap=\"round\" opacity=\"0.9\"/>", x(sp.0), y(sp.1), x(sp.2), y(sp.3), match want { 0 => BLUE, 1 => ORANGE, _ => GRAY });
        }
    }
    let path: Vec<String> = actual.iter().map(|p| format!("{:.1},{:.1}", x(p.0), y(p.1))).collect();
    let _ = write!(s, "<polyline points=\"{}\" fill=\"none\" stroke=\"{DARK}\" stroke-width=\"2\" stroke-linejoin=\"round\"/>", path.join(" "));
    // 그림만 봐도 결론이 보이게: 맞힌 수를 그림 안에(콜드 리드 R1 두 독자, 2026-11-30)
    let (right, wrong) = (spines.iter().filter(|sp| sp.4 == 0).count(), spines.iter().filter(|sp| sp.4 == 1).count());
    let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{DARK}\" font-size=\"14\" font-weight=\"600\">Direction right {right} of {}</text>", W - r, t - 4.0, right + wrong);
    if let Some(sp) = spines.iter().rev().find(|sp| sp.4 == 2) {
        let _ = write!(s, "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{DARK}\" stroke-width=\"2\" stroke-dasharray=\"4 3\"/><circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"5\" fill=\"{DARK}\" stroke=\"#fff\" stroke-width=\"1.5\"/>", x(sp.0), y(sp.1), x(sp.2), y(sp.3), x(sp.2), y(sp.3));
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{DARK}\" font-size=\"12\" font-weight=\"600\">{}</text>", x(sp.2), y(sp.1.max(sp.3)) - 14.0, latest_label.replace('&', "&amp;").replace("{v}", &format!("{:.2}%", sp.3)));
    }
    let ly = H - 10.0;
    let mut lx = 24.0;
    for (c, lab, dash) in [(BLUE, "Called it", false), (ORANGE, "Wrong way", false), (DARK, "Actual yield", false)] {
        let _ = write!(s, "<line x1=\"{lx:.1}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{c}\" stroke-width=\"2\"{}/><text x=\"{:.1}\" y=\"{ly:.1}\" fill=\"{INK}\" font-size=\"12\">{lab}</text>", lx + 16.0, ly - 4.0, ly - 4.0, if dash { " stroke-dasharray=\"4 3\"" } else { "" }, lx + 22.0);
        lx += 36.0 + lab.len() as f64 * 6.4;
    }
    s.push_str("</svg>");
    s
}

#[cfg(test)]
mod hedgehog_tests {
    #[test]
    fn colors_spines_by_outcome_and_marks_latest() {
        let actual = vec![(2000.125, 6.0), (2001.125, 5.0), (2002.125, 4.5)];
        let spines = vec![(2000.125, 6.0, 2001.125, 6.5, 1u8), (2001.125, 5.0, 2002.125, 4.8, 0u8), (2002.125, 4.5, 2003.125, 4.2, 2u8)];
        let svg = super::hedgehog(&actual, &spines, "Forecast now", "t");
        assert!(svg.contains("#eb6834") && svg.contains("#2563eb") && svg.contains("stroke-dasharray=\"4 3\""));
        assert!(svg.contains(">Forecast now<") && svg.contains(">Direction right 1 of 2<") && svg.contains(">Called it<") && svg.contains("<polyline") && svg.ends_with("</svg>"));
    }
}

pub fn boomfalls(rows: &[(String, Vec<(f64, String)>, bool)], line: f64, line_label: &str, title: &str) -> String {
    const ORANGE: &str = "#eb6834";
    let lo = rows.iter().flat_map(|r| r.1.iter().map(|v| v.0)).fold(line, f64::min);
    let lo = ((lo * 5.0).floor() / 5.0).min(-0.4); // 눈금이 0부터 20%씩 떨어지게
    let (l, r, t, b) = (172.0, 64.0, T + 30.0, 46.0);
    let x = |v: f64| l + (v - lo) / (0.0 - lo) * (W - l - r);
    let rh = (H - t - b) / rows.len().max(1) as f64;
    let mut s = head(title);
    let mut k = 0;
    while -0.2 * k as f64 >= lo - 1e-9 {
        let v = -0.2 * k as f64;
        let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{t:.1}\" y2=\"{:.1}\" stroke=\"{}\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"12\">{}</text>",
            x(v), x(v), H - b, if k == 0 { INK } else { "#eef2f7" }, x(v), H - b + 14.0, pct(v));
        k += 1;
    }
    let xl = x(line);
    let _ = write!(s, "<line x1=\"{xl:.1}\" x2=\"{xl:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"#0f172a\" stroke-width=\"1.5\" stroke-dasharray=\"4 3\"/><text x=\"{xl:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"#0f172a\" font-size=\"12\" font-weight=\"600\">{}</text>",
        t - 6.0, H - b, t - 12.0, line_label.replace('&', "&amp;"));
    let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"12\">fell that far</text>", W - 4.0, t - 12.0);
    for (i, (name, falls, open)) in rows.iter().enumerate() {
        let y = t + rh * (i as f64 + 0.5);
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\">{}</text>", l - 14.0, y + 4.0, name.replace('&', "&amp;"));
        if *open {
            let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{y:.1}\" r=\"6\" fill=\"none\" stroke=\"{GRAY}\" stroke-width=\"2\" stroke-dasharray=\"3 2\"/>", x(0.0));
        }
        for (f, lab) in falls {
            let big = *f <= line + 1e-9;
            let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{y:.1}\" r=\"5\" fill=\"{}\" stroke=\"#fff\" stroke-width=\"1.5\"/>", x(*f), if big { ORANGE } else { BLUE });
            // 글이 짚는 붐 하나(예: 닷컴)만 점 왼쪽 같은 줄에 이름(위에 두면 두 줄 사이에 떠 보였다, 콜드 리드 R7)
            if !lab.is_empty() {
                let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"#0f172a\" font-size=\"12\" font-weight=\"600\">{}</text>", x(*f) - 9.0, y + 4.0, lab.replace('&', "&amp;"));
            }
        }
        let kk = falls.iter().filter(|f| f.0 <= line + 1e-9).count();
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"12\">{kk} of {}</text>", W - 4.0, y + 4.0, falls.len());
    }
    let ly = H - 10.0;
    let items: [(&str, &str, &str); 3] = [(ORANGE, "none", "Fell a fifth or more"), (BLUE, "none", "Fell less"), ("none", GRAY, "Boom not over yet")];
    let mut lx = 24.0;
    for (fill, stroke, lab) in items {
        let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"5\" fill=\"{fill}\" stroke=\"{stroke}\" stroke-width=\"2\"{}/><text x=\"{:.1}\" y=\"{ly:.1}\" fill=\"{INK}\" font-size=\"12\">{lab}</text>",
            lx + 5.0, ly - 4.0, if stroke == "none" { "" } else { " stroke-dasharray=\"3 2\"" }, lx + 14.0);
        lx += 34.0 + lab.len() as f64 * 6.4;
    }
    s.push_str("</svg>");
    s
}

#[cfg(test)]
mod boomfalls_tests {
    #[test]
    fn colors_by_threshold_and_counts() {
        let rows = vec![("Homes".to_string(), vec![(-0.36, String::new()), (-0.05, String::new())], false), ("Computers".to_string(), vec![(-0.31, "Dot-com".to_string()), (-0.15, String::new())], true)];
        let svg = super::boomfalls(&rows, -0.2, "A fifth below the top", "t");
        assert!(svg.contains(">1 of 2<") && svg.contains("#eb6834") && svg.contains("stroke-dasharray=\"3 2\""));
        assert!(svg.contains(">-20%<") && svg.contains(">0%<") && svg.contains(">Dot-com<") && svg.contains(">A fifth below the top<") && svg.ends_with("</svg>"));
    }
}

#[cfg(test)]
mod hbars_share_test {
    #[test]
    fn share_unit_prints_whole_percent_without_sign() {
        let s = super::hbars(&[("a".to_string(), 0.43), ("b".to_string(), 0.0)], None, "a", "share", "t");
        assert!(s.contains(">43%<") && s.contains(">0%<") && !s.contains("+0.43"), "{s}");
    }
}

/// 주 타일 지도의 칸(행, 열): 지도에서의 대략 위치를 12열 8행 격자에 둔다(NPR식 타일 지도).
pub fn tile_pos(st: &str) -> Option<(usize, usize)> {
    const P: [(&str, usize, usize); 51] = [
        ("AK", 0, 0), ("ME", 0, 11), ("VT", 1, 10), ("NH", 1, 11),
        ("WA", 2, 1), ("ID", 2, 2), ("MT", 2, 3), ("ND", 2, 4), ("MN", 2, 5), ("IL", 2, 6), ("WI", 2, 7), ("MI", 2, 8), ("NY", 2, 9), ("RI", 2, 10), ("MA", 2, 11),
        ("OR", 3, 1), ("NV", 3, 2), ("WY", 3, 3), ("SD", 3, 4), ("IA", 3, 5), ("IN", 3, 6), ("OH", 3, 7), ("PA", 3, 8), ("NJ", 3, 9), ("CT", 3, 10),
        ("CA", 4, 1), ("UT", 4, 2), ("CO", 4, 3), ("NE", 4, 4), ("MO", 4, 5), ("KY", 4, 6), ("WV", 4, 7), ("VA", 4, 8), ("MD", 4, 9), ("DE", 4, 10),
        ("AZ", 5, 2), ("NM", 5, 3), ("KS", 5, 4), ("AR", 5, 5), ("TN", 5, 6), ("NC", 5, 7), ("SC", 5, 8), ("DC", 5, 9),
        ("OK", 6, 4), ("LA", 6, 5), ("MS", 6, 6), ("AL", 6, 7), ("GA", 6, 8),
        ("HI", 7, 0), ("TX", 7, 4), ("FL", 7, 9),
    ];
    P.iter().find(|p| p.0 == st).map(|p| (p.1, p.2))
}

/// 주 타일 지도: 주마다 같은 크기 네모 하나(면적이 큰 주가 눈을 끌지 않게), 값 구간마다 한 색상의 밝기(연한→진한),
/// 네모 안에 주 약자와 값. 맨 위 범례 한 줄. "주별로 어디가 가장 부담이 큰가"를 한눈에(2026-12-03 구매 부담 지수).
pub fn tiles(rows: &[(String, f64)], breaks: &[f64], unit: &str, title: &str) -> String {
    const RAMP: [&str; 6] = ["#dbeafe", "#bfdbfe", "#93c5fd", "#60a5fa", "#2563eb", "#1e3a8a"];
    let n = (breaks.len() + 1).min(RAMP.len());
    let ramp = &RAMP[RAMP.len() - n..];
    let band = |v: f64| breaks.iter().take(n - 1).filter(|b| v >= **b).count();
    let fmt = |v: f64| if unit == "share" { format!("{:.0}%", v * 100.0) } else if unit == "usd" { format!("${v:.2}") } else { format!("{v:.1}{unit}") };
    let (gap, size) = (3.0, (W - 8.0 - 11.0 * 3.0) / 12.0);
    let top = T + 40.0;
    let h = top + 8.0 * (size + gap) + 8.0;
    let mut s = head(title).replacen(&format!("0 0 {W} {H}\" width=\"{W}\" height=\"{H}\""), &format!("0 0 {W} {h}\" width=\"{W}\" height=\"{h}\""), 1);
    // 범례: 구간마다 작은 네모와 범위
    let mut lx = 4.0;
    for k in 0..n {
        let money = |v: f64| if v.fract() == 0.0 { format!("{v:.0}") } else { format!("{v:.2}") };
        // 달러 구간은 짧게("$12-15"): 센트까지 쓰면 다섯 구간 범례가 휴대폰 폭을 넘었다(2026-12-22)
        let lab = if unit == "usd" { match k { 0 => format!("under ${}", money(breaks[0])), k if k == n - 1 => format!("${}+", money(breaks[k - 1])), k => format!("${}-{}", money(breaks[k - 1]), money(breaks[k])) } } else { match k { 0 => format!("under {}", fmt(breaks[0])), k if k == n - 1 => format!("{}+", fmt(breaks[k - 1])), k => format!("{}-{}", fmt(breaks[k - 1]), fmt(breaks[k])) } };
        let _ = write!(s, "<rect x=\"{lx:.1}\" y=\"{:.1}\" width=\"12\" height=\"12\" rx=\"2\" fill=\"{}\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"12\">{lab}</text>", T + 4.0, ramp[k], lx + 16.0, T + 14.0);
        lx += 26.0 + lab.chars().count() as f64 * 7.0;
    }
    // 달러 값은 다섯 글자('15.71')라 휴대폰에서 작다: $는 범례에만 두고 칸 글자를 키운다
    let fs = if unit == "usd" { 13 } else { 11 };
    let cell = |v: f64| if unit == "usd" { format!("{v:.2}") } else { fmt(v) };
    for (st, v) in rows {
        let Some((r, c)) = tile_pos(st) else { continue };
        let (x, y) = (4.0 + c as f64 * (size + gap), top + r as f64 * (size + gap));
        let b = band(*v);
        let ink = if b * 2 >= n { "#ffffff" } else { "#1e293b" };
        let _ = write!(s, "<rect x=\"{x:.1}\" y=\"{y:.1}\" width=\"{size:.1}\" height=\"{size:.1}\" rx=\"3\" fill=\"{}\"><title>{st} {}</title></rect><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{ink}\" font-size=\"{fs}\" font-weight=\"600\">{st}</text><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{ink}\" font-size=\"{fs}\">{}</text>",
                       ramp[b], cell(*v), x + size / 2.0, y + size / 2.0 - 2.0, x + size / 2.0, y + size / 2.0 + 11.0, cell(*v));
    }
    s.push_str("</svg>");
    s
}

#[cfg(test)]
mod tiles_test {
    #[test]
    fn tiles_bands_and_positions() {
        let rows = vec![("TX".to_string(), 0.28), ("CA".to_string(), 0.62), ("OH".to_string(), 0.19)];
        let svg = super::tiles(&rows, &[0.25, 0.3, 0.4, 0.5], "share", "t");
        assert!(svg.contains(">TX<") && svg.contains(">62%<") && svg.contains("under 25%") && svg.contains("50%+"));
        assert!(svg.contains("fill=\"#1e3a8a\"") && svg.contains("fill=\"#bfdbfe\"")); // CA 가장 진함, TX 둘째 구간
        assert!(super::tile_pos("ZZ").is_none() && super::tile_pos("DC").is_some());
    }
}

/// 달별 흔들림(swing): 품목마다 한 줄, 12달의 추세 대비 몫을 같은 가로축 위 작은 점으로, 가장 싼 달(파랑)과 가장 비싼 달(진회색)에 달 이름과 값.
/// "몇 월이 가장 싼가"와 "그 달이 얼마나 중요한가(폭)"를 한 번에(Cleveland & McGill: 같은 축 위치 비교). rows는 % 단위, 폭이 큰 순서로 온다.
pub fn swing(rows: &[(String, Vec<f64>)], note: &str, title: &str) -> String {
    const MON: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let name_w = rows.iter().map(|r| r.0.chars().count()).max().unwrap_or(6) as f64 * 7.4 + 12.0;
    let (l, r, top, row) = (name_w + 66.0, 86.0, if note.is_empty() { 40.0 } else { 62.0 }, 30.0);
    let h = top + row * rows.len() as f64 + 24.0;
    let lo = rows.iter().flat_map(|r| r.1.iter().copied()).fold(0.0, f64::min);
    let hi = rows.iter().flat_map(|r| r.1.iter().copied()).fold(0.0, f64::max);
    let x = |v: f64| l + (v - lo) / (hi - lo).max(1e-9) * (W - l - r);
    let mut s = head(title).replacen(&format!("0 0 {W} {H}\" width=\"{W}\" height=\"{H}\""), &format!("0 0 {W} {h}\" width=\"{W}\" height=\"{h}\""), 1);
    if !note.is_empty() {
        let _ = write!(s, "<text x=\"8\" y=\"20\" fill=\"{INK}\" font-size=\"14\">{}</text>", note.replace('&', "&amp;"));
    }
    // 0선: 그 품목의 평소 값(추세)
    let _ = write!(s, "<line x1=\"{0:.1}\" x2=\"{0:.1}\" y1=\"{1:.1}\" y2=\"{2:.1}\" stroke=\"{GRAY}\" stroke-dasharray=\"3 3\"/><text x=\"{0:.1}\" y=\"{3:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\">usual price</text>",
                   x(0.0), top - 6.0, h - 22.0, top - 12.0);
    for (i, (name, v)) in rows.iter().enumerate() {
        let y = top + row * i as f64 + row / 2.0;
        let (mi, ma) = ((0..12).min_by(|a, b| v[*a].partial_cmp(&v[*b]).unwrap()).unwrap(), (0..12).max_by(|a, b| v[*a].partial_cmp(&v[*b]).unwrap()).unwrap());
        let _ = write!(s, "<text x=\"8\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"14\">{}</text><line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{y:.1}\" y2=\"{y:.1}\" stroke=\"{SHADE}\" stroke-width=\"6\" stroke-linecap=\"round\"/>",
                       y + 5.0, name.replace('&', "&amp;"), x(v[mi]), x(v[ma]));
        for (k, val) in v.iter().enumerate() {
            if k == mi || k == ma { continue; }
            let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{y:.1}\" r=\"2.5\" fill=\"{GRAY}\"><title>{name} {}: {:+.1}%</title></circle>", x(*val), MON[k], val);
        }
        let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{y:.1}\" r=\"5\" fill=\"{BLUE}\" stroke=\"#fff\" stroke-width=\"2\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{BLUE}\" font-size=\"13\" font-weight=\"600\">{} {:.1}%</text>",
                       x(v[mi]), x(v[mi]) - 8.0, y + 4.5, MON[mi], v[mi]);
        let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{y:.1}\" r=\"5\" fill=\"#334155\" stroke=\"#fff\" stroke-width=\"2\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"#334155\" font-size=\"13\">{} +{:.1}%</text>",
                       x(v[ma]), x(v[ma]) + 8.0, y + 4.5, MON[ma], v[ma].max(0.0));
    }
    s.push_str("</svg>");
    s
}

#[cfg(test)]
mod swing_test {
    #[test]
    fn swing_labels_cheapest_and_dearest() {
        let mut v = vec![0.0; 12];
        v[11] = -8.7; v[6] = 5.3;
        let svg = super::swing(&[("Hotels".to_string(), v)], "n", "t");
        assert!(svg.contains(">Dec -8.7%<") && svg.contains(">Jul +5.3%<") && svg.contains("usual price"));
    }
}

#[cfg(test)]
mod layers_test {
    #[test]
    fn layers_draws_each_part_and_total() {
        let rows = vec![("2006".to_string(), vec![8.25, 3.69, 3.15]), ("2026".to_string(), vec![6.75, 3.64, 11.97])];
        let names = vec!["Prime".to_string(), "Losses".to_string(), "The rest".to_string()];
        let svg = super::layers(&rows, &names, "t");
        assert!(svg.contains(">15.09%<") && svg.contains(">22.36%<") && svg.contains(">11.97<") && svg.contains(">The rest<"));
    }

    #[test]
    fn holds_draws_rows() {
        let s = super::holds(&[("1 year".into(), -37.0, 52.4, 15.8, 17.9, 16, 75), ("10 years".into(), -1.4, 19.2, 11.5, 14.8, 2, 66)], "Run ending 2025", "t");
        assert!(s.contains("lost money in 16 of 75 runs") && s.contains("-37.0%") && s.contains("+0%") == false);
    }
}


/// 일한 분 선(장바구니 값 ÷ 시급 × 60): 0에서 재는 축(분), 선 끝에 '이름 n min', steps(첫 선의 시급이 오른 달)마다 첫 선 위에 작은 점과 '$7.25' 같은 새 시급.
/// 최저임금 선은 오를 때 꺾여 내려갔다가 묶인 동안 올라가는 톱니가 된다(2026-12-17)
pub fn worklines(series: &[(String, Vec<(i64, f64)>)], steps: &[(i64, f64)], ticks: &[(i64, String)], band: Option<(i64, &str)>, title: &str) -> String {
    let colors = ["#eb6834", "#0f172a", "#2563eb", "#64748b"];
    let hi = series.iter().flat_map(|s| s.1.iter().map(|p| p.1)).fold(0.0_f64, f64::max) * 1.12;
    let d0 = series.iter().flat_map(|s| s.1.first().map(|p| p.0)).min().unwrap_or(0);
    let d1 = series.iter().flat_map(|s| s.1.last().map(|p| p.0)).max().unwrap_or(1);
    let longest = series.iter().map(|s| s.0.chars().count() + 8).max().unwrap_or(10) as f64;
    let (l, r, t, b) = (46.0, (16.0 + longest * 8.2).max(120.0), T + 22.0, 30.0);
    let x = |d: i64| l + (d - d0) as f64 / (d1 - d0).max(1) as f64 * (W - l - r);
    let y = |v: f64| t + (hi - v) / hi * (H - t - b);
    let mut s = head(title);
    let step = [10.0, 20.0, 25.0, 50.0, 100.0].iter().cloned().find(|st| hi / st <= 6.0).unwrap_or(100.0);
    let mut v = 0.0;
    while v <= hi + 1e-9 {
        let _ = write!(s, "<line x1=\"{l}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\">{v:.0}</text>",
                       W - r, y(v), y(v), if v == 0.0 { INK } else { "#eef2f7" }, l - 4.0, y(v) + 4.0);
        v += step;
    }
    let _ = write!(s, "<text x=\"{l}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">minutes of work</text>", t - 8.0);
    // 묶인 구간(최저임금이 그대로인 2009년 7월~): 옅게 칠하고 그 안 위쪽에 이름
    if let Some((bd, name)) = band {
        let (bx, ex) = (x(bd.max(d0)), x(d1));
        let _ = write!(s, "<rect x=\"{bx:.1}\" y=\"{t:.1}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"{SHADE}\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"12\">{}</text>",
                       (ex - bx).max(2.0), H - t - b, (bx + ex) / 2.0, t + 14.0, name.replace('&', "&amp;"));
    }
    let mut ends: Vec<(usize, f64)> = series.iter().enumerate().filter_map(|(k, s)| s.1.last().map(|p| (k, y(p.1)))).collect();
    ends.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
    for k in 1..ends.len() { if ends[k].1 - ends[k - 1].1 < 18.0 { ends[k].1 = ends[k - 1].1 + 18.0; } }
    for (k, (name, pts)) in series.iter().enumerate() {
        let c = colors[k % colors.len()];
        // 자료가 빈 달(커피 2008~09)은 선을 끊는다: 이어 그리면 없는 값을 지어낸 것처럼 보인다
        let mut runs: Vec<Vec<String>> = vec![Vec::new()];
        for (i, p) in pts.iter().enumerate() {
            if i > 0 && p.0 - pts[i - 1].0 > 40 { runs.push(Vec::new()); }
            runs.last_mut().unwrap().push(format!("{:.1},{:.1}", x(p.0), y(p.1)));
        }
        for run in runs.iter().filter(|r| r.len() > 1) {
            let _ = write!(s, "<polyline points=\"{}\" fill=\"none\" stroke=\"{c}\" stroke-width=\"2\" stroke-linejoin=\"round\"/>", run.join(" "));
        }
        let ly = ends.iter().find(|e| e.0 == k).map(|e| e.1).unwrap_or(0.0);
        let lastv = pts.last().map(|p| p.1).unwrap_or(0.0);
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"{c}\" font-size=\"13\" font-weight=\"600\">{} {lastv:.0} min</text>", W - r + 6.0, ly + 4.0, name.replace('&', "&amp;"));
    }
    if let Some((_, first)) = series.first() {
        let at = |d: i64| first.iter().min_by_key(|p| (p.0 - d).abs()).map(|p| p.1).unwrap_or(0.0);
        // 점마다 값을 달면 선과 겹쳤다: 점만 찍고, 마지막 인상만 이름표(그 뒤로 묶인 시급), 범례 한 줄
        for (d, _) in steps {
            let (px, py) = (x(*d), y(at(*d)));
            let _ = write!(s, "<circle cx=\"{px:.1}\" cy=\"{py:.1}\" r=\"4\" fill=\"#fff\" stroke=\"{}\" stroke-width=\"2\"/>", colors[0]);
        }
        if band.is_none() { if let Some((d, w)) = steps.last() {
            let (px, py) = (x(*d), y(at(*d)));
            let _ = write!(s, "<text x=\"{px:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\" font-weight=\"600\">${w:.2}</text>", py + 22.0);
        } }
        if !steps.is_empty() {
            let lx = l + 170.0;
            let _ = write!(s, "<circle cx=\"{lx:.1}\" cy=\"{:.1}\" r=\"4\" fill=\"#fff\" stroke=\"{}\" stroke-width=\"2\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">minimum wage raised</text>", t - 12.0, colors[0], lx + 9.0, t - 8.0);
        }
    }
    for (d, lab) in ticks {
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\">{lab}</text>", x(*d), H - 8.0);
    }
    s.push_str("</svg>");
    s
}

/// 첫 인상 뒤 달마다 따라온 폭(%p): 사이클마다 선 하나, 마지막(지금)은 주황 점. 가로축은 달(0·3·6…), 끝에 이름과 폭(2026-12-22 CD 글)
pub fn since_first(lines: &[(String, Vec<(f64, f64)>)], years: f64, title: &str) -> String {
    let hi = lines.iter().flat_map(|l| l.1.iter().map(|p| p.1)).fold(0.1_f64, f64::max) * 1.12;
    let (l, r, t, b) = (44.0, 112.0, T + 22.0, 44.0);
    let x = |v: f64| l + v / years * (W - l - r);
    let y = |v: f64| t + (hi - v) / hi * (H - t - b);
    let step = [0.05, 0.1, 0.25, 0.5, 1.0].iter().cloned().find(|s| hi / s <= 5.0).unwrap_or(2.0);
    let mut s = head(title);
    let _ = write!(s, "<text x=\"4\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">percentage points</text>", t - 10.0);
    let mut v = 0.0;
    while v <= hi {
        let _ = write!(s, "<line x1=\"{l}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\">{v}</text>", W - r, y(v), y(v), if v == 0.0 { INK } else { "#eef2f7" }, l - 5.0, y(v) + 4.0);
        v = ((v + step) * 100.0).round() / 100.0;
    }
    let months = (years * 12.0).round() as i32;
    let mut m = 0;
    while m <= months { let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\">{m}</text>", x(m as f64 / 12.0), H - b + 18.0); m += (months / 4).max(1); }
    let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\">months since the first hike</text>", (l + W - r) / 2.0, H - 6.0);
    let last = lines.len().saturating_sub(1);
    for (k, (name, pts)) in lines.iter().enumerate() {
        let Some(e) = pts.last() else { continue };
        let c = if k == last { "#eb6834" } else if k + 1 == last { BLUE } else { GRAY };
        let p: Vec<String> = pts.iter().map(|p| format!("{:.1},{:.1}", x(p.0), y(p.1))).collect();
        let _ = write!(s, "<polyline points=\"{}\" fill=\"none\" stroke=\"{c}\" stroke-width=\"2.5\" stroke-linejoin=\"round\"/>", p.join(" "));
        // 지금 선은 짧게 끝난다: 이름을 점 위 왼쪽에, 나머지는 오른쪽 여백에
        let ink = if c == GRAY { INK } else { c };
        if k == last {
            let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"4.5\" fill=\"{c}\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{c}\" font-size=\"14\" font-weight=\"700\">{name} +{:.2}</text>", x(e.0), y(e.1), x(e.0), y(e.1) - 14.0, e.1);
        } else {
            let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"{ink}\" font-size=\"14\" font-weight=\"700\">{name} +{:.2}</text>", W - r + 6.0, y(e.1) + 4.0, e.1);
        }
    }
    s.push_str("</svg>");
    s
}

/// 두 바닥: 연방 최저임금(오늘 달러, 달마다, 주황 톱니)과 일자리로 가중한 실제 바닥(해마다, 파랑). 둘 사이를 옅은 파랑으로 채워
/// '주가 더한 몫'이 벌어지는 때를 보인다. 연방의 가장 높았던 달에서 가로 점선(지금이 그 아래인지). 끝에 이름과 값(2026-12-22)
pub fn floors(fed: &[(i64, f64)], avg: &[(i64, f64)], ticks: &[(i64, String)], names: (&str, &str), title: &str) -> String {
    let orange = "#eb6834";
    if fed.len() < 2 || avg.len() < 2 { return format!("{}</svg>", head(title)); }
    let d0 = fed[0].0.min(avg[0].0);
    let d1 = fed.last().unwrap().0.max(avg.last().unwrap().0);
    let pk = fed.iter().fold(fed[0], |a, p| if p.1 > a.1 { *p } else { a });
    let hi = pk.1.max(avg.iter().map(|p| p.1).fold(0.0, f64::max)) * 1.12;
    let longest = names.0.chars().count().max(names.1.chars().count()) as f64;
    let (l, r, t, b) = (40.0, (14.0 + longest * 7.6).max(84.0), T + 8.0, 30.0);
    let x = |d: i64| l + (d - d0) as f64 / (d1 - d0).max(1) as f64 * (W - l - r);
    let y = |v: f64| t + (hi - v) / hi * (H - t - b);
    let mut s = head(title);
    let mut v = 0.0;
    while v <= hi {
        let _ = write!(s, "<line x1=\"{l}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\">${v:.0}</text>", W - r, y(v), y(v), if v == 0.0 { INK } else { "#eef2f7" }, l - 4.0, y(v) + 4.0);
        v += 5.0;
    }
    // 두 선 사이: 연방을 따라갔다가 평균을 거꾸로 돌아온다
    let area: Vec<String> = fed.iter().filter(|p| p.0 >= avg[0].0).chain(avg.iter().rev()).map(|p| format!("{:.1},{:.1}", x(p.0), y(p.1))).collect();
    let _ = write!(s, "<polygon points=\"{}\" fill=\"#dbeafe\" opacity=\"0.7\"/>", area.join(" "));
    let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{INK}\" stroke-dasharray=\"4 4\"/>", x(pk.0), W - r, y(pk.1), y(pk.1));
    let yr = |d: i64| (1970.0 + d as f64 / 365.2425).floor();
    let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\">{:.0} federal peak: ${:.2}</text>", W - r, y(pk.1) - 6.0, yr(pk.0), pk.1);
    for (pts, c) in [(fed, orange), (avg, BLUE)] {
        let p: Vec<String> = pts.iter().map(|p| format!("{:.1},{:.1}", x(p.0), y(p.1))).collect();
        let _ = write!(s, "<polyline points=\"{}\" fill=\"none\" stroke=\"{c}\" stroke-width=\"2.5\" stroke-linejoin=\"round\"/>", p.join(" "));
    }
    for (pts, c, n) in [(avg, BLUE, names.0), (fed, orange, names.1)] {
        let e = pts.last().unwrap();
        let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"4\" fill=\"{c}\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{c}\" font-size=\"13\" font-weight=\"600\">{}</text><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{c}\" font-size=\"15\" font-weight=\"700\">${:.2}</text>", x(e.0), y(e.1), W - r + 8.0, y(e.1) - 2.0, n.replace('&', "&amp;"), W - r + 8.0, y(e.1) + 15.0, e.1);
    }
    for (d, lab) in ticks { let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\">{lab}</text>", x(*d), H - 8.0); }
    s.push_str("</svg>");
    s
}

#[cfg(test)]
mod floors_test {
    #[test]
    fn labels_both_ends_and_the_peak() {
        let s = super::floors(&[(-700, 15.72), (0, 14.2), (20000, 7.25)], &[(-700, 15.8), (20100, 12.29)], &[(0, "1970".into())], ("Average floor", "Federal"), "t");
        assert!(s.contains("1968 federal peak: $15.72") && s.contains("$12.29") && s.contains("$7.25") && s.contains("<polygon"));
    }
}

/// 같은 셈의 한도 몇 개를 나란히(같은 축): 연 해마다 한 칸, 그 뒤 금리 계단(파랑), 그날의 고정금리(회색 가로선), 고정보다 비싼 동안은 주황·싼 동안은 파랑으로 칠한다.
/// panels: (연 해, 계단[(몇 년째, 금리)], 끝, 고정, 평균). 평균 하나로는 중간의 비싼 해가 안 보인다(2026-12-23 HELOC)
pub fn linepaths(panels: &[(String, Vec<(f64, f64)>, f64, f64, f64)], years: f64, noun: &str, title: &str) -> String {
    let n = panels.len().max(1) as f64;
    let hi = panels.iter().flat_map(|p| p.1.iter().map(|q| q.1).chain([p.3])).fold(0.0, f64::max).ceil() + 0.4;
    let lo = panels.iter().flat_map(|p| p.1.iter().map(|q| q.1).chain([p.3])).fold(f64::MAX, f64::min).floor() - 0.4;
    let (l, gap, t, b) = (34.0, 18.0, T + 44.0, 46.0);
    let pw = (W - l - 8.0 - gap * (n - 1.0)) / n;
    let y = |v: f64| t + (hi - v) / (hi - lo) * (H - t - b);
    let mut s = head(title);
    let mut v = lo.ceil();
    while v <= hi {
        if (v as i64) % 2 == 0 {
            let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\">{v:.0}%</text>", l - 4.0, y(v) + 4.0);
            for i in 0..panels.len() { let x0 = l + i as f64 * (pw + gap); let _ = write!(s, "<line x1=\"{x0:.1}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"#e2e8f0\"/>", x0 + pw, y(v), y(v)); }
        }
        v += 1.0;
    }
    for (i, (yr, steps, stop, fixed, paid)) in panels.iter().enumerate() {
        let x0 = l + i as f64 * (pw + gap);
        let x = |a: f64| x0 + a / years * pw;
        let mut path = String::new();
        for (k, st) in steps.iter().enumerate() {
            let e = steps.get(k + 1).map_or(*stop, |q| q.0);
            let (top, bot) = (y(st.1.max(*fixed)), y(st.1.min(*fixed)));
            let _ = write!(s, "<rect x=\"{:.1}\" y=\"{top:.1}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"{}\"/>", x(st.0), x(e) - x(st.0) + 0.3, bot - top, if st.1 > *fixed { "#fbd5c2" } else { "#bfdbfe" });
            path += &format!("{:.1},{:.1} {:.1},{:.1} ", x(st.0), y(st.1), x(e), y(st.1));
        }
        let _ = write!(s, "<line x1=\"{x0:.1}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{INK}\" stroke-width=\"2\"/><polyline points=\"{}\" fill=\"none\" stroke=\"{BLUE}\" stroke-width=\"2.5\"/>", x(*stop), y(*fixed), y(*fixed), path.trim());
        let _ = write!(s, "<text x=\"{x0:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"14\" font-weight=\"700\">Opened in {yr}</text>", T + 8.0);
        let _ = write!(s, "<text x=\"{x0:.1}\" y=\"{:.1}\" fill=\"{BLUE}\" font-size=\"13\">{noun} average {paid:.2}%</text><text x=\"{x0:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">Fixed then {fixed:.2}%</text>", T + 24.0, T + 39.0);
        for a in [0.0, years / 2.0, years] {
            let anchor = if a == 0.0 { "start" } else if a == years { "end" } else { "middle" };
            let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"{anchor}\" fill=\"{INK}\" font-size=\"13\">{a:.0}</text>", x(a), H - b + 18.0);
        }
    }
    let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\">Years after opening</text>", (l + W) / 2.0, H - 8.0);
    s.push_str("</svg>");
    s
}

#[cfg(test)]
mod linepaths_test {
    #[test]
    fn one_panel_per_line_shaded_against_its_fixed_rate() {
        let p = [("2004".to_string(), vec![(0.0, 4.5), (2.0, 8.8), (4.0, 3.8)], 10.0, 6.0, 5.2), ("2010".to_string(), vec![(0.0, 5.6)], 10.0, 4.7, 5.6)];
        let s = super::linepaths(&p, 10.0, "HELOC", "t");
        assert!(s.contains("Opened in 2004") && s.contains("HELOC average 5.60%") && s.contains("Fixed then 4.70%"));
        assert_eq!((s.matches("#fbd5c2").count(), s.matches("#bfdbfe").count()), (2, 2));
    }
}

/// 연 달마다 변동 한도가 그 뒤 n년 동안 낸 평균(파랑)과 그달의 고정금리(회색). 한도가 싸면 사이를 파랑, 비싸면 주황으로 칠한다.
/// pts: (연 달, 낸 평균, 고정, n년이 다 지났나). 아직 안 지난 한도는 점선과 회색 띠(지금까지 평균). (2026-12-23 HELOC 금리 역사)
pub fn vintages(pts: &[(i64, f64, f64, bool)], ticks: &[(i64, String)], names: (&str, &str), _years: i32, title: &str) -> String {
    if pts.len() < 2 { return format!("{}</svg>", head(title)); }
    let (d0, d1) = (pts[0].0, pts[pts.len() - 1].0);
    let lo = pts.iter().map(|p| p.1.min(p.2)).fold(f64::MAX, f64::min).floor();
    let hi = (pts.iter().map(|p| p.1.max(p.2)).fold(f64::MIN, f64::max) + 0.6).ceil();
    let (l, r, t, b) = (36.0, 12.0, T + 42.0, 46.0);
    let short = names.0.split(' ').next().unwrap_or("Line");
    let x = |d: i64| l + (d - d0) as f64 / (d1 - d0).max(1) as f64 * (W - l - r);
    let y = |v: f64| t + (hi - v) / (hi - lo) * (H - t - b);
    let mut s = head(title);
    if let Some(p) = pts.iter().find(|p| !p.3) {
        let _ = write!(s, "<rect x=\"{:.1}\" y=\"{t:.1}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"#f1f5f9\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\">Still in progress</text>", x(p.0), W - r - x(p.0), H - b - t, W - r - 4.0, t + 16.0);
    }
    let mut v = lo;
    while v <= hi + 1e-9 {
        let _ = write!(s, "<line x1=\"{l}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"#e2e8f0\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\">{v:.0}%</text>", W - r, y(v), y(v), l - 4.0, y(v) + 4.0);
        v += if hi - lo > 6.0 { 2.0 } else { 1.0 };
    }
    // 사이 칠: 달마다 한 칸, 두 선이 엇갈리는 칸은 엇갈린 점에서 나눈다
    for w in pts.windows(2) {
        let (a, c) = (&w[0], &w[1]);
        let (ga, gc) = (a.1 - a.2, c.1 - c.2);
        let col = |g: f64| if g < 0.0 { "#bfdbfe" } else { "#fbd5c2" };
        let (xa, xc) = (x(a.0), x(c.0));
        if ga * gc < 0.0 {
            let k = ga / (ga - gc);
            let (xm, ym) = (xa + (xc - xa) * k, y(a.2 + (c.2 - a.2) * k));
            let _ = write!(s, "<polygon points=\"{xa:.1},{:.1} {xa:.1},{:.1} {xm:.1},{ym:.1}\" fill=\"{}\"/><polygon points=\"{xc:.1},{:.1} {xc:.1},{:.1} {xm:.1},{ym:.1}\" fill=\"{}\"/>", y(a.1), y(a.2), col(ga), y(c.1), y(c.2), col(gc));
        } else {
            let g = if ga.abs() > gc.abs() { ga } else { gc };
            let _ = write!(s, "<polygon points=\"{xa:.1},{:.1} {xc:.1},{:.1} {xc:.1},{:.1} {xa:.1},{:.1}\" fill=\"{}\"/>", y(a.1), y(c.1), y(c.2), y(a.2), col(g));
        }
    }
    let path = |v: &[(i64, f64)]| v.iter().map(|p| format!("{:.1},{:.1}", x(p.0), y(p.1))).collect::<Vec<_>>().join(" ");
    let _ = write!(s, "<polyline points=\"{}\" fill=\"none\" stroke=\"{INK}\" stroke-width=\"2\"/>", path(&pts.iter().map(|p| (p.0, p.2)).collect::<Vec<_>>()));
    let cut = pts.iter().position(|p| !p.3).unwrap_or(pts.len());
    let _ = write!(s, "<polyline points=\"{}\" fill=\"none\" stroke=\"{BLUE}\" stroke-width=\"2.5\"/>", path(&pts[..cut].iter().map(|p| (p.0, p.1)).collect::<Vec<_>>()));
    if cut < pts.len() { let _ = write!(s, "<polyline points=\"{}\" fill=\"none\" stroke=\"{BLUE}\" stroke-width=\"2.5\" stroke-dasharray=\"4 4\"/>", path(&pts[cut.saturating_sub(1)..].iter().map(|p| (p.0, p.1)).collect::<Vec<_>>())); }
    // 위쪽 범례: 두 선과 두 칠
    let mut lx = l;
    for (n, c) in [(names.0, BLUE), (names.1, INK)] {
        let _ = write!(s, "<line x1=\"{lx:.1}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{c}\" stroke-width=\"3\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{c}\" font-size=\"13\" font-weight=\"600\">{}</text>", lx + 18.0, T + 8.0, T + 8.0, lx + 23.0, T + 12.0, n.replace('&', "&amp;"));
        lx += 23.0 + n.chars().count() as f64 * 7.3 + 16.0;
    }
    // 둘째 줄: 칠의 뜻. 그림 안에 두면 좁은 파랑 칸에서 선이 글자를 지나갔다
    for (lx, c, ink, word) in [(l, "#bfdbfe", BLUE, "HELOC cheaper"), (l + 140.0, "#fbd5c2", "#c2410c", "HELOC cost more")] {
        let _ = write!(s, "<rect x=\"{lx:.1}\" y=\"{:.1}\" width=\"18\" height=\"11\" fill=\"{c}\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{ink}\" font-size=\"13\" font-weight=\"600\">{}</text>", T + 21.0, lx + 23.0, T + 31.0, word.replace("HELOC", short));
    }
    for (d, lab) in ticks { let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\">{lab}</text>", x(*d), H - b + 18.0); }
    let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\">Year the line was opened</text>", (l + W - r) / 2.0, H - 8.0);
    s.push_str("</svg>");
    s
}

#[cfg(test)]
mod vintages_test {
    #[test]
    fn shades_by_who_was_cheaper_and_dashes_the_unfinished() {
        let p: Vec<(i64, f64, f64, bool)> = (0..40).map(|i| (i * 100, if i < 18 { 4.0 } else { 8.0 }, 6.0, i < 36)).collect();
        let s = super::vintages(&p, &[(0, "2000".into())], ("HELOC", "Fixed"), 10, "t");
        assert!(s.contains("#bfdbfe") && s.contains("#fbd5c2") && s.contains("Still in progress") && s.contains("stroke-dasharray"));
        assert!(s.contains("HELOC cheaper") && s.contains("HELOC cost more"));
    }
}

/// 계단과 선: 해마다 한 번 오르는 돈(계단, 파랑)과 달마다 오르는 물가(선, 주황)를 시작 달 = 100으로 같이 그린다.
/// 물가가 계단보다 위인 달은 옅은 주황으로 칠한다(그동안 같은 돈으로 덜 산다). 끝에 두 값 이름표, 아래 해 눈금.
pub fn lagsteps(prices: &[(i64, f64)], steps: &[(i64, f64)], ticks: &[(i64, String)], names: (&str, &str), title: &str) -> String {
    let (orange, gap) = ("#eb6834", "#fde4d6");
    if prices.len() < 2 || steps.is_empty() { return format!("{}</svg>", head(title)); }
    let d0 = prices[0].0; let d1 = prices.last().unwrap().0;
    let lvl = |d: i64| steps.iter().filter(|s| s.0 <= d).last().map(|s| s.1).unwrap_or(steps[0].1);
    let all: Vec<f64> = prices.iter().map(|p| p.1).chain(steps.iter().filter(|s| s.0 <= d1).map(|s| s.1)).collect();
    let lo0 = all.iter().cloned().fold(f64::MAX, f64::min); let hi0 = all.iter().cloned().fold(f64::MIN, f64::max);
    let st = [2.0, 5.0, 10.0, 20.0, 25.0, 50.0].iter().cloned().find(|s| (hi0 - lo0) / s <= 5.0).unwrap_or(50.0);
    let (lo, hi) = ((lo0 / st).floor() * st, (hi0 / st).ceil() * st);
    let (l, r, t, b) = (40.0, 112.0, T + 30.0, 30.0);
    let x = |d: i64| l + (d - d0) as f64 / (d1 - d0).max(1) as f64 * (W - l - r);
    let y = |v: f64| t + (hi - v) / (hi - lo).max(1e-9) * (H - t - b);
    let mut s = head(title);
    let mut v = lo;
    while v <= hi + 1e-9 {
        let _ = write!(s, "<line x1=\"{l}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"#eef2f7\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\">{v:.0}</text>", W - r, y(v), y(v), l - 4.0, y(v) + 4.0);
        v += st;
    }
    for w in prices.windows(2) {
        let (a, c) = (w[0], w[1]); let sl = lvl(a.0);
        if a.1 > sl + 1e-9 {
            let _ = write!(s, "<polygon points=\"{:.1},{:.1} {:.1},{:.1} {:.1},{:.1} {:.1},{:.1}\" fill=\"{gap}\"/>", x(a.0), y(sl), x(a.0), y(a.1), x(c.0), y(c.1.max(sl)), x(c.0), y(sl));
        }
    }
    let mut pts = String::new();
    let mut cur = lvl(d0); let _ = write!(pts, "{:.1},{:.1}", x(d0), y(cur));
    for (d, v) in steps.iter().filter(|s| s.0 > d0 && s.0 <= d1) { let _ = write!(pts, " {:.1},{:.1} {:.1},{:.1}", x(*d), y(cur), x(*d), y(*v)); cur = *v; }
    let _ = write!(pts, " {:.1},{:.1}", x(d1), y(cur));
    let _ = write!(s, "<polyline points=\"{pts}\" fill=\"none\" stroke=\"{BLUE}\" stroke-width=\"2.5\" stroke-linejoin=\"round\"/>");
    let line: Vec<String> = prices.iter().map(|p| format!("{:.1},{:.1}", x(p.0), y(p.1))).collect();
    let _ = write!(s, "<polyline points=\"{}\" fill=\"none\" stroke=\"{orange}\" stroke-width=\"2\" stroke-linejoin=\"round\"/>", line.join(" "));
    let (pe, se) = (prices.last().unwrap().1, cur);
    let (mut yp, mut ys) = (y(pe), y(se));
    if (yp - ys).abs() < 18.0 { if yp < ys { ys = yp + 18.0 } else { yp = ys + 18.0 } }
    let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"{orange}\" font-size=\"13\" font-weight=\"600\">{} {pe:.0}</text>", W - r + 6.0, yp + 4.0, names.0.replace('&', "&amp;"));
    let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"{BLUE}\" font-size=\"13\" font-weight=\"600\">{} {se:.0}</text>", W - r + 6.0, ys + 4.0, names.1.replace('&', "&amp;"));
    let _ = write!(s, "<rect x=\"{l}\" y=\"{:.1}\" width=\"14\" height=\"10\" fill=\"{gap}\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">prices ahead of the check</text>", t - 22.0, l + 20.0, t - 13.0);
    for (d, lab) in ticks { let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"13\">{lab}</text>", x(*d), H - 8.0); }
    s.push_str("</svg>");
    s
}

#[cfg(test)]
mod lagsteps_test {
    #[test]
    fn steps_line_and_gap() {
        let p: Vec<(i64, f64)> = (0..24).map(|m| (m * 30, 100.0 + m as f64 * 0.6)).collect();
        let st = vec![(0, 100.0), (360, 105.0)];
        let svg = super::lagsteps(&p, &st, &[(0, "2021".into())], ("Prices", "Check"), "t");
        assert!(svg.contains("Prices 114") && svg.contains("Check 105") && svg.contains("prices ahead of the check") && svg.contains("#fde4d6"));
    }
}

/// 인상기 뒤 물가: 줄마다 한 인상기. 0달 = 첫 인상 달, 파란 막대 = 연준이 올린 기간(진행 중이면 점선과 지금 값),
/// 주황 점 = 첫 인상 때보다 min_rise 넘게 오른 근원물가 정점('시작 → 정점'), 빈 원 = 정점 뒤 시작 수준으로 돌아온 달(없으면 화살표),
/// 정점이 없으면(1포인트 안에서 움직임) 회색 글자로 '시작, within a point'. 묶음 머리줄(이름)로 줄을 가른다.
pub struct HikeRow { pub name: String, pub end: f64, pub ongoing: bool, pub start: Option<f64>, pub now: Option<f64>, pub peak: Option<(f64, f64)>, pub back: Option<f64> }
pub fn afterhike(groups: &[(String, Vec<HikeRow>)], span: f64, names: (&str, &str, &str), title: &str) -> String {
    const ORANGE: &str = "#eb6834";
    let n: usize = groups.iter().map(|g| g.1.len() + usize::from(!g.0.is_empty())).sum();
    let (l, r, t, b) = (48.0, 64.0, T + 8.0, 62.0);
    let hh = H.max(t + b + n as f64 * 27.0);
    let rh = (hh - t - b) / n.max(1) as f64;
    let x = |m: f64| l + m.min(span) / span * (W - l - r);
    let mut s = head(title).replacen(&format!("viewBox=\"0 0 {W} {H}\" width=\"{W}\" height=\"{H}\""), &format!("viewBox=\"0 0 {W} {hh}\" width=\"{W}\" height=\"{hh}\""), 1);
    let mut m = 0.0;
    while m <= span + 1e-9 {
        let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{t}\" y2=\"{:.1}\" stroke=\"{}\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"{}\" fill=\"{INK}\" font-size=\"12\">{}</text>",
            x(m), x(m), hh - b, if m == 0.0 { INK } else { "#eef2f7" }, x(m), hh - b + 14.0, if m == 0.0 { "start" } else { "middle" },
            if m == 0.0 { "First hike".to_string() } else { format!("{} yr", m / 12.0) });
        m += 12.0;
    }
    let mut i = 0usize;
    for (gname, rows) in groups {
        if !gname.is_empty() {
            let y = t + rh * (i as f64 + 0.5);
            let _ = write!(s, "<text x=\"8\" y=\"{:.1}\" fill=\"#0f172a\" font-size=\"12\" font-weight=\"600\" stroke=\"#fff\" stroke-width=\"4\" paint-order=\"stroke\">{}</text>", y + 4.0, gname.replace('&', "&amp;"));
            i += 1;
        }
        for row in rows {
            let y = t + rh * (i as f64 + 0.5);
            i += 1;
            let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"13\">{}</text>", l - 8.0, y + 4.0, row.name.replace('&', "&amp;"));
            let w = (x(row.end) - x(0.0)).max(3.0);
            let fill = if row.ongoing { "fill=\"none\" stroke-dasharray=\"3 2\"".to_string() } else { format!("fill=\"{BLUE}\" opacity=\"0.75\"") };
            let _ = write!(s, "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{w:.1}\" height=\"8\" rx=\"2\" {fill} stroke=\"{BLUE}\" stroke-width=\"{}\"/>", x(0.0), y - 4.0, if row.ongoing { 1.5 } else { 0.0 });
            if row.ongoing {
                let txt = match (row.start, row.now) { (Some(a), Some(z)) => format!("now {z:.1}% (started {a:.1}%)"), _ => "so far".into() };
                let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"#0f172a\" font-size=\"12\">{}</text>", x(0.0) + w + 6.0, y + 4.0, txt);
                continue;
            }
            match row.peak {
                Some((pm, pv)) => {
                    match row.back {
                        Some(bm) => { let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{y:.1}\" y2=\"{y:.1}\" stroke=\"#fbd5c5\" stroke-width=\"2\"/><circle cx=\"{:.1}\" cy=\"{y:.1}\" r=\"4.5\" fill=\"#fff\" stroke=\"{ORANGE}\" stroke-width=\"1.5\"/>", x(pm), x(bm), x(bm)); }
                        None => { let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{y:.1}\" y2=\"{y:.1}\" stroke=\"#fbd5c5\" stroke-width=\"2\"/><path d=\"M{:.1},{:.1} l6,4 l-6,4 z\" fill=\"#fbd5c5\"/>", x(pm), x(span), x(span), y - 4.0); }
                    }
                    let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{y:.1}\" r=\"5.5\" fill=\"{ORANGE}\" stroke=\"#fff\" stroke-width=\"1.5\"/>", x(pm));
                    let lab = match row.start { Some(a) => format!("{a:.1} → {pv:.1}%"), None => format!("{pv:.1}%") };
                    // 값은 점 바로 위(왼쪽은 막대, 오른쪽은 돌아온 원·화살표와 겹친다). 줄 간격 27px
                    let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"#0f172a\" font-size=\"12\" font-weight=\"600\" stroke=\"#fff\" stroke-width=\"3\" paint-order=\"stroke\">{lab}</text>", x(pm), y - 8.0);
                }
                None => {
                    let lab = match row.start { Some(a) => format!("never rose a point above {a:.1}%"), None => String::new() };
                    let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"#64748b\" font-size=\"12\">{lab}</text>", x(0.0) + w + 6.0, y + 4.0);
                }
            }
        }
    }
    let ly = hh - 30.0;
    let _ = write!(s, "<rect x=\"{l:.1}\" y=\"{:.1}\" width=\"14\" height=\"8\" rx=\"2\" fill=\"{BLUE}\" opacity=\"0.75\"/><text x=\"{:.1}\" y=\"{ly:.1}\" fill=\"{INK}\" font-size=\"13\">{}</text>", ly - 8.0, l + 20.0, names.0.replace('&', "&amp;"));
    let lx2 = l + 34.0 + names.0.len() as f64 * 7.0;
    let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"5\" fill=\"{ORANGE}\"/><text x=\"{:.1}\" y=\"{ly:.1}\" fill=\"{INK}\" font-size=\"13\">{}</text>", lx2 + 5.0, ly - 4.0, lx2 + 14.0, names.1.replace('&', "&amp;"));
    let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"4.5\" fill=\"#fff\" stroke=\"{ORANGE}\" stroke-width=\"1.5\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">{}</text><path d=\"M{:.1},{:.1} l6,4 l-6,4 z\" fill=\"#fbd5c5\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"{INK}\" font-size=\"13\">not back within 5 years</text>",
        l + 5.0, ly + 14.0, l + 14.0, ly + 18.0, names.2.replace('&', "&amp;"), l + 30.0 + names.2.len() as f64 * 7.0, ly + 10.0, l + 42.0 + names.2.len() as f64 * 7.0, ly + 18.0);
    s.push_str("</svg>");
    s
}

#[cfg(test)]
mod afterhike_test {
    use super::HikeRow;
    #[test]
    fn draws_groups_peaks_flat_and_ongoing() {
        let g = vec![("Above 3%".to_string(), vec![HikeRow { name: "1972".into(), end: 28.0, ongoing: false, start: Some(3.3), now: None, peak: Some((35.0, 11.9)), back: None }]),
                     ("Near 2%".to_string(), vec![HikeRow { name: "1994".into(), end: 14.0, ongoing: false, start: Some(2.8), now: None, peak: None, back: None },
                                                  HikeRow { name: "2026".into(), end: 3.0, ongoing: true, start: Some(2.6), now: Some(2.9), peak: None, back: None }])];
        let svg = super::afterhike(&g, 60.0, ("Fed raising", "Peak", "Back"), "t");
        assert!(svg.contains(">3.3 → 11.9%<") && svg.contains("never rose a point above 2.8%") && svg.contains("now 2.9% (started 2.6%)") && svg.contains(">Above 3%<"));
    }
}

/// 여러 해 앞 전망의 길(2026-12-22 대출 금리 전망 글 갱신): 실제 선 위에 발표마다 꺾은선 하나.
/// paths: (점들(소수 연도, 값), 상태 0 1년 뒤 실제가 전망 이하 / 1 전망보다 높음 / 2 아직). names: "파랑,주황,실제"
pub fn projected(actual: &[(f64, f64)], paths: &[(Vec<(f64, f64)>, u8)], latest_label: &str, names: &str, headline: &str, title: &str) -> String {
    projected_unit(actual, paths, latest_label, names, headline, false, true, title)
}

/// usd: 축과 마지막 값을 달러로(2026-12-22 Part B 보험료: Trustees 보고서 전망 채점), 눈금은 값 폭에 맞춰 50·100달러
/// point_years: 마지막 발표의 점마다 해 표시(끄면 점만, 2026-12-22 Part B: 지난 경로와 겹쳐 읽혔다)
pub fn projected_unit(actual: &[(f64, f64)], paths: &[(Vec<(f64, f64)>, u8)], latest_label: &str, names: &str, headline: &str, usd: bool, point_years: bool, title: &str) -> String {
    const DARK: &str = "#0f172a";
    let allx = actual.iter().map(|p| p.0).chain(paths.iter().flat_map(|p| p.0.iter().map(|q| q.0)));
    let (x0, x1) = allx.fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(v), b.max(v)));
    let (x0, x1) = (x0.floor(), x1.ceil());
    let ally = actual.iter().map(|p| p.1).chain(paths.iter().flat_map(|p| p.0.iter().map(|q| q.1)));
    let (lo, hi) = ally.fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(v), b.max(v)));
    let step = if usd { if hi - lo > 300.0 { 100.0 } else { 50.0 } } else if hi.ceil() - lo.floor().max(0.0) > 6.0 { 2.0 } else { 1.0 };
    let (lo, hi) = if usd { ((lo / step).floor() * step, (hi / step).ceil() * step) } else { (lo.floor().max(0.0), hi.ceil()) };
    let (l, r, t, b) = (if usd { 42.0 } else { 34.0 }, 14.0, T + 26.0, 46.0);
    let x = |v: f64| l + (v - x0) / (x1 - x0).max(1.0) * (W - l - r);
    let y = |v: f64| t + (hi - v) / (hi - lo).max(0.1) * (H - t - b);
    let mut s = head(title);
    let fmt = |v: f64| if usd { format!("${v}") } else { format!("{v}%") };
    let mut v = lo;
    while v <= hi + 1e-9 {
        let _ = write!(s, "<line x1=\"{l}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"#eef2f7\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{INK}\" font-size=\"12\">{}</text>", W - r, y(v), y(v), l - 6.0, y(v) + 4.0, fmt(v));
        v += step;
    }
    let span = x1 - x0;
    let every = if span > 24.0 { 10 } else if span > 10.0 { 4 } else { 2 };
    let mut yr = x0 as i64;
    while yr as f64 <= x1 {
        if yr % every == 0 { let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\" font-size=\"12\">{yr}</text>", x(yr as f64), H - b + 16.0); }
        yr += 1;
    }
    let poly = |pts: &[(f64, f64)]| pts.iter().map(|p| format!("{:.1},{:.1}", x(p.0), y(p.1))).collect::<Vec<_>>().join(" ");
    // 지난 발표는 한 색(파랑): 결론은 '실제 선에서 멀어지는 길'이지 길마다의 판정이 아니다(색 하나 더하면 읽을 것만 는다)
    for (pts, _) in paths.iter().filter(|p| p.1 < 2) {
        let _ = write!(s, "<polyline points=\"{}\" fill=\"none\" stroke=\"{BLUE}\" stroke-width=\"1.8\" stroke-linejoin=\"round\" opacity=\"0.75\"/>", poly(pts));
        for p in pts.iter().skip(1) { let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"2.4\" fill=\"{BLUE}\" opacity=\"0.85\"/>", x(p.0), y(p.1)); }
    }
    let _ = write!(s, "<polyline points=\"{}\" fill=\"none\" stroke=\"{DARK}\" stroke-width=\"2.4\" stroke-linejoin=\"round\"/>", poly(actual));
    if !headline.is_empty() {
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{DARK}\" font-size=\"14\" font-weight=\"600\">{}</text>", W - r, t - 4.0, headline.replace('&', "&amp;"));
    }
    if let Some((pts, _)) = paths.iter().rev().find(|p| p.1 == 2) {
        let _ = write!(s, "<polyline points=\"{}\" fill=\"none\" stroke=\"{DARK}\" stroke-width=\"2\" stroke-dasharray=\"4 3\"/>", poly(pts));
        // 연말 점은 다음 해 눈금 바로 앞에 놓여 '그다음 해'로 읽혔다(콜드 리드 2026-12-22): 점마다 해를 적는다
        for p in pts.iter().skip(1) { let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"3.5\" fill=\"{DARK}\" stroke=\"#fff\" stroke-width=\"1.2\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{DARK}\" font-size=\"12\">{}</text>", x(p.0), y(p.1), x(p.0), y(p.1) + 17.0, if point_years { (p.0.floor() as i64).to_string() } else { String::new() }); }
        if let Some(e) = pts.last() {
            let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{DARK}\" font-size=\"12\" font-weight=\"600\">{}</text>", x(e.0), y(pts.iter().map(|p| p.1).fold(f64::MIN, f64::max)) - 12.0, latest_label.replace('&', "&amp;").replace("{v}", &if usd { format!("${:.2}", e.1) } else { format!("{:.1}%", e.1) }));
        }
    }
    let nm: Vec<&str> = names.split(',').collect();
    let ly = H - 10.0;
    let mut lx = 12.0;
    for (c, lab, dash) in [(BLUE, nm.first().copied().unwrap_or(""), false), (DARK, nm.get(1).copied().unwrap_or(""), false), (DARK, nm.get(2).copied().unwrap_or(""), true)] {
        if lab.is_empty() { continue; }
        let _ = write!(s, "<line x1=\"{lx:.1}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{c}\" stroke-width=\"2\"{}/><text x=\"{:.1}\" y=\"{ly:.1}\" fill=\"{INK}\" font-size=\"12\">{}</text>", lx + 14.0, ly - 4.0, ly - 4.0, if dash { " stroke-dasharray=\"4 3\"" } else { "" }, lx + 18.0, lab.replace('&', "&amp;"));
        lx += 34.0 + lab.len() as f64 * 6.4;
    }
    s.push_str("</svg>");
    s
}

#[cfg(test)]
mod projected_tests {
    #[test]
    fn noted_years_label_causes_not_extremes() {
        let rows = vec![(2020, 5.0, false), (2021, 15.0, false), (2022, -3.0, false), (2023, 4.0, false)];
        let svg = super::years_noted(&rows, "%", 3, 0, 0, "t", "", "", "", &[(2021, "2021: drug cushion".into()), (2022, "2022: unused".into())]);
        assert!(svg.contains(">2021: drug cushion<") && svg.contains(">2022: unused<") && !svg.contains(">2021 +15%<"), "{svg}");
    }

    #[test]
    fn draws_past_paths_actual_and_latest() {
        let actual = vec![(2015.9, 0.4), (2016.9, 0.6), (2017.9, 1.4)];
        let paths = vec![(vec![(2015.96, 0.4), (2016.999, 1.4), (2017.999, 2.4)], 0u8), (vec![(2016.96, 0.6), (2017.999, 1.4)], 1u8), (vec![(2017.96, 1.4), (2018.999, 2.1)], 2u8)];
        let svg = super::projected(&actual, &paths, "Latest: {v}", "Past,Actual,Newest", "Off by 1 point", "t");
        assert!(svg.contains("#2563eb") && svg.contains("stroke-dasharray=\"4 3\""));
        assert!(svg.contains(">Latest: 2.1%<") && svg.contains(">2018<") && svg.contains(">Off by 1 point<") && svg.contains(">Newest<") && svg.ends_with("</svg>"));
        let usd = super::projected_unit(&[(2012.9, 99.9), (2013.9, 104.9)], &[(vec![(2012.5, 99.9), (2013.999, 109.1), (2014.999, 112.1)], 2u8)], "2014: {v}", "Past,Actual,Newest", "", true, true, "t");
        assert!(usd.contains(">$100<") && usd.contains(">2014: $112.10<"), "{usd}");
    }
}
