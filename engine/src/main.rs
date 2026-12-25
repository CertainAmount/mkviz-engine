//! mkviz-engine: 공식 장기 시계열로 "과거에는 어떻게 됐나"를 계산하는 분석 엔진. 결과는 JSON(표준 출력).
//! 글마다 즉석 계산하지 않고 여기 기능을 늘려 간다(남이 바로 줄 수 없는 분석이 E-E-A-T가 되게, Rust로 빠르고 가볍게).
//!
//! 명령:
//!   together <usrec.csv> --signals "a.csv threshold=0.2 avg=4 from-low=52;b.csv threshold=0 below" [--k 2 --settle 12 --window 12]   경보가 함께 켜진 구간·뒤따른 침체
//!   figure lights <usrec.csv> --signals "…" [--labels a,b,c --from YYYY-MM]   경보마다 켜진 달 줄, 침체 음영
//!   figure rounds <spread.csv> --event <usrec.csv> --starts d1,d2 [--labels … --months 60 --threshold 0]   첫 역전 뒤 달마다 뒤집혔나, 침체 시작 달(재역전 그림)
//!   figure falls <mortgage.csv> --minus <dgs10.csv> [--years 5 --near 0.25 --lines 3,5]   지금 금리와 비슷했던 주마다 N년 안 최저 금리 점(시작 해 묶음 줄), 기준선·지금 금리
//!   figure strips <csv> --sets "이름=d1,d2;이름=d3" [--days 365 --diff --unit " pt" --ref "0.105|typical year"]   묶음마다 사건 뒤 변화 점 띠, 위로 간 수·중앙값
//!   figure around <csv> --dates d1,d2 [--before 182 --after 365 --event-label "First cut" --unit " pt"]   사건일에 맞춘 전후 변화(사례 선 + 중앙값 + 0일 선)
//!   need <mortgage.csv> --minus <dgs10.csv> --minus-window 7 [--targets 3,4,5,6 --years 5 --near 0.25]   목표 금리에 필요한 10년 국채, 그런 주의 몫, 지금 금리에서 years년 안에 목표까지 간 적. figure need
//!   cond <y.csv> --x <x.csv> [--months 12 --at 1.0]   n개월 x 변화(차이)가 ±at 넘은 달들의 y 변화율(오른 수·중앙값)과 상관. figure quad는 사분면 점 그림
//!   rebounds <csv> --peak 5 [--rise 1 --cool 3 --forward 12,24 --also <csv>]   정점 뒤 바닥에서 rise 이상 다시 오른 첫 점(두 번째 물결), 그 뒤 n개 점과 최고, also 계열의 바닥→반등 변화
//!   figure rebounds <csv> --peak 5 --cool 3 --also <csv> [--months 24 --names "Headline,Core" --also-short core --only-also --labels "1973:kept climbing;…"]   반등 사례마다 작은 그림(주 계열·also 계열), 칸 제목에 also의 반등 뒤 6달 변화
//!   figure arrows --rows "이름:시작,끝;…" [--open 이름 --names "Lower,Higher" --unit usd-b]   줄마다 시작→끝 화살표(내려가면 파랑, 오르면 주황, 열린 줄 회색 점선)
//!   figure boomfalls - --rows "분야:하락,…[|open];…" [--line -0.2 --line-label …]   투자 붐마다 꼭대기에서의 최대 하락 점(문턱 넘으면 주황), 안 끝난 붐 회색 고리, 꺾인 수/붐 수
//!   figure versus - --rows "잣대:지금,정점,값 글자;…" --ref "Dot-com peak"   잣대마다 지금 값이 비교 시대 정점의 몇 %인지 가로 막대, 100% 점선
//!   figure spread <upper.csv> --lower <lower.csv> [--name a --lower-name b --from YYYY-MM-DD --at "d|글자;d" --every 8]   두 금리 사이 간격을 칠하고 날짜마다 간격 괄호
//!   figure eras <csv> --starts d1,d2 [--labels a,b --years 10 --suffix % --decimals 2]   두 시대를 '시작 뒤 몇 년' 한 시계에 수준값으로 겹친다(앞 시대 최고점, 지금 점)
//!   figure uses <ocf.csv> --borrow <csv> --capex <csv> --buybacks <csv> --dividends <csv> --dates d1,d2,… [--labels … --per-dollar --no-borrow]   돈의 출처(영업현금+순차입)와 쓰임(설비투자+자사주+상환) 막대 쌍, 기간마다
//!   figure flow [-] --rows "단계:짧은 설명;…" [--notes "화살표 메모;…" --highlight 단계 --vertical --title …] --out <svg>   흐름 도식(2~6단계, 상자 없이 글자·화살표, 3단계 이하 가로·4단계 이상 세로, 강조 단계 파랑). 자료 csv 없음
//!   yearly <csv> [--minus <csv> --minus-window 7]   해마다 평균·최저·최고, --minus면 그 해 평균 차이와 바탕 평균(연도별 표)
//!   ladder <csv> [--depths 0.05,0.10,0.15,0.20,0.30,0.40,0.50]   지난 하락 중 깊이마다 간 수, 그 깊이에서 멈춘 하락의 회복 일수 중앙값. figure ladder [--labels …]
//!   drawdowns <csv> [--threshold 0.10] [--deep 0.20] [--flag <csv>] [--forward 91,182,365]
//!       최고점 대비 threshold 이상 하락한 사례 전부, 바닥·회복·기간, deep 이상(하락장) 갈래 요약,
//!       flag(예: 경기침체) 겹침, 하락선을 넘은 날 이후 N일 변화율.
//!   holdgap <csv> --hold YYYY-MM --catch YYYY-MM [--window 6 --weights "all=0.356,core=0.445"]   앞달 값을 둔 달이 지수를 낮춘 크기(부족분·따라잡은 초과분), 상위 지수 1년 변화율에 미친 몫
//!   position <csv> [--change 12] [--from YYYY-MM-DD] [--to YYYY-MM-DD]
//!       지금 값이 역사 속 어디쯤인지(순위 비율, 최저·최고와 날짜, 중앙값). --change N: N행 전 대비 변화율로 본다(월간 12 = 1년).
//!   turning <csv> [--window 8 --censor 6 --min-phase 4 --min-cycle 16 --big 0.20]
//!       강세·약세장 판정(Pagan & Sossounov 2003). 월말 값으로 고점·저점을 찾고 국면별 변화·기간.
//!   fit <y.csv> --x <a.csv>,<b.csv> [--change 12,12 --ahead 12 --train-from … --train-to …]  (--ahead: n달 뒤 y를 설명)
//!   closer <target.csv> --a <csv> --b <csv> [--ahead 12 --change 12 --from … --to …]
//!       두 예측값 중 n달 뒤 목표에 더 가까웠던 쪽: 평균 오차와 a가 더 가까웠던 달의 비율.
//!   revisions <first.csv> --final <later.csv> [--flag <usrec.csv> --now 165 --from YYYY-MM-DD]
//!       첫 발표 대비 나중 추정의 수정치 분포, 해마다 평균, 새 첫 발표의 10~90% 범위. figure years는 해마다 막대.
//!   sahm <unrate.csv>     Sahm 규칙(실업률 3개월 평균 - 직전 12개월 최저, 0.50%p 신호)과 지난 신호 날짜.
//!   events <csv> --dates d1,d2,... [--forward 91,182,365] [--since YYYY-MM-DD --step 1]
//!       사건 뒤 N일 변화와 같은 길이 아무 구간(기저율) 비교.
//!   figure underwater|paths <csv> --out <svg> [--title …] [--lines 0.1,0.2 --flag <csv> --real <cpi.csv>] [--dates d1,… --days 365 --diff --labels a,b,…]
//!       비주얼 엔진 프레임(viz.rs)을 SVG 파일로.
//!   booms "이름=경로[@시작일];…" [--window 16 --rise 0.4 --horizon 24 --fall 0.2]   투자 붐 기준율: 붐이 눈에 띈 점부터 horizon 안 최고·그 뒤 하락·오른 몫 절반 되돌림, 끝나지 않은 붐은 open
//!   spikes <csv> [--window 63 --threshold 0.30 --forward 91,182,365 --drops]
//!       급등 사례: 직전 window개 점의 최저 대비 threshold 이상 오른 첫날, 그 뒤 최고와 N일 뒤 변화.
//!   recession-prob <spread.csv> --flag <usrec.csv> [--ahead 12]
//!       수익률 곡선(10년-3개월) 월평균으로 ahead개월 뒤 침체 확률 프로빗을 우리 자료로 추정(Estrella & Mishkin 꼴).
//!   analogs <a.csv,b.csv,...> [--mode yoy|level --k 5 --exclude 24 --target <csv> --ahead 12]
//!       과거 비슷한 달 k개(여러 지표의 표준화 값)와 target의 ahead개월 뒤 변화.
//!   figure band|dots <csv> --out <svg> [--pct --suffix % --from YYYY-MM-DD] | [--threshold 0.10 --deep 0.20]
//!   figure recent <csv> --out <svg> [--weeks 53 --suffix %]
//!   figure starts <monthly.csv> --cpi <cpi.csv> --hold 10 --out <svg> [--since 1971 --top 0.9 --min-years 5 --shade "…" --neg "…" --marks 3]   산 해마다 n년 뒤 연 복리 막대, 그때까지 기록 근처에서 산 해 음영
//!       최근 그림(데이터 페이지 맨 위): 최근 N개 관측의 선, 그 기간 최저·최고·지금에 점과 값.
//!   figure tracker <csv> --out <svg> [--suffix " pt" --peaks 3 | --years 1980,2008 --note "…" --mid 0.5 --from YYYY-MM-DD]
//!       추적기(데이터 페이지): 긴 역사 선, 모든 관측의 가운데 80% 띠·중앙값, 이름 붙은 고점, 지금 점과 값, 10년 눈금.
//!   figure fan <csv> --dates d1,d2,… --out <svg> [--weeks 26 --label … --base --base-label …]
//!       사건 날짜들 뒤 경로의 중앙값 선 + 사분위 띠(강조할 지금 사례가 없을 때).
//!   figure response <leader.csv> --follower <csv> --out <svg> [--threshold 0.20 --window 63 --weeks 20]
//!       반응 경로: 선행 지표가 크게 내린 때·오른 때를 0일로 맞춘 후행 지표 경로(중앙값 + 사분위 띠), 두 그룹을 한 축에.
//!   passthrough <leader.csv> --follower <csv> [--threshold 0.20 --window 63 --forward 14,28,56,91]
//!       선행 지표(유가)가 window개 점 안에서 threshold 이상 오른 날·내린 날마다, 후행 지표(휘발유)가 N일 뒤 얼마나 따라왔나.
//!       오를 때와 내릴 때를 나눠 중앙값을 낸다(반영의 비대칭, '로켓과 깃털' 시험).
//!   follow <target.csv>[,<newer.csv>] --follower <csv> [--window 30 --early 1 --split YYYY-MM-DD]   기준(목표금리)이 바뀔 때마다 따라가는 계열(prime)이 같은 방향으로 바뀐 날까지 며칠·같은 폭이었나, 혼자 움직인 변화
//!   beta <rate.csv>[,<newer.csv>] --follower <csv>[,<newer.csv>] [--after 0,182,365]   사이클마다 따라가는 금리(은행 CD·저축)가 움직인 폭 ÷ 정책 금리 변화(예금 베타), 방향별 중앙값
//!   cycles <rate.csv>[,<newer.csv>] [--flag <usrec.csv> --within 730]
//!       정책 금리 사이클(같은 방향 변화 묶음): 방향, 첫·마지막 변화일, 횟수, 몇 %p, 앞 사이클 끝에서 며칠 뒤(gap_days), 첫 변화에서 두 번째까지 며칠(second_days). --flag: 첫 변화 뒤 within일 안에 침체가 있었나.
//!       여러 파일은 이어 붙인다(DFEDTAR 1982-2008 + DFEDTARU 2008-).
//!   events … --diff     비율 대신 수준 차이(금리: %p)로.
//!   payment --loan 300000 --rates 6.66,7.18 [--years 30]
//!       고정금리 대출의 월 상환액(원리금 균등: P = L·r / (1 - (1+r)^-n), r = 연이율/12).
//!   recessions <usrec.csv> [--with <unrate.csv> --after 24 --from YYYY-MM-DD --recover <payems.csv>]   침체마다 길이(개월), --with 계열의 시작 직전 값 → 최고값(끝 뒤 after개월까지) 상승폭, --recover 계열이 시작 전 12개월 고점을 되찾은 달(끝 뒤 몇 달).
//!   phases <rate.csv> --flag <usrec.csv> [--before 24 --after 60 --cpi <csv> --official d1,d2 --since YYYY-MM --loan 400000 --now 7.21 --drop 0.5 --within 12 --price new.csv,old.csv]   침체마다 금리를 앞(2년 고점→시작)·중(시작→끝)·뒤(끝→저점)로 나눈 하락과 몫, 침체 중 최고, 공식 발표일의 금리와 그 뒤 남은 하락, 지금 금리를 같은 폭으로 옮긴 월 상환액. figure phases
//!   dca <csv> --dates d1,d2 [--splice --deflate]   그달부터 매달 같은 돈을 넣은 계좌가 넣은 돈 아래로 내려갔다가 다시 넘은 달(몇 달), 가장 깊은 손실.
//!   regain <csv> --dates d1,d2 [--lows l1,l2 --splice <old.csv> --deflate <cpi.csv>]   날짜마다 그날 값에서 내려간 뒤 다시 그 값 이상이 된 첫날(같은 출발일로 주가·배당 포함·실질 회복을 견준다).
//!   fit <y.csv> --x <a.csv>,<b.csv> [--change ,12 --train-from YYYY-MM --train-to YYYY-MM --from YYYY-MM]
//!       최소제곱 회귀: 학습 기간 달들로 계수를 정하고, 달마다 예상값과 실제와의 차이(잔차). --change: x마다 n달 전 대비 변화율(빈칸은 수준).
//!   spells <csv> --threshold x [--below]   값이 기준 이상(이하)으로 이어진 구간(시작·끝·길이·극값·진행 중).
//!   (공통) --per <csv>: 다른 계열로 나눈 비율. --times k: 값에 k를 곱한다(비율을 %로). --minus <csv>: 다른 계열을 뺀 차이(모기지 금리 - 10년 국채). --minus-scale k: 빼는 계열에 k를 곱한다(휘발유 - 원유/42). --minus-pct-change n: 빼는 계열을 n달 변화율(%)로(기준금리 - 물가 = 실질 금리).
//!   figure stack <total.csv> --base <csv> --dates d1,d2,… --out <svg> [--labels … --typical 1.7 --names "10-year Treasury,Gap"]
//!       쌓은 막대: 시점마다 전체(모기지 금리) = 바탕(국채 금리, 파랑) + 나머지(금리 차, 주황). --typical: 바탕 + 보통 차이 자리에 점선 눈금.
//!   figure savings <rate.csv> --loan L --marks "이름:하락폭,..." --out <svg> [--drop 1.5 --years 30]
//!       절약 곡선: 금리가 내릴수록 같은 대출의 월 상환액이 얼마나 주나, 이름 붙은 하락폭에 점.
//!   figure grid <price.csv> --rate-income <income.csv> --rates 5,6,7 --changes -0.2,0,0.1 --out <svg> [--line 0.3 --now-rate 7.18 --down 0.2]
//!       격자: 금리(줄) × 집값 변화(칸)마다 마지막 집값의 월 상환액이 월 소득에서 차지하는 몫. line 넘으면 주황, 아래면 파랑, 지금 칸 테두리.
//!   (공통) --afford <rate.csv>,<income.csv> [--down 0.2 --years 30 --on-rate]: 집값 계열을 월 상환액 / 월 소득으로 바꾼다(--on-rate: 금리 조사 주마다). --scale k: 값에 k를 곱한다.
//!   figure tiles - --rows "TX:0.27;…" --breaks 0.25,0.3,0.4 [--unit share]   주 타일 지도(구간 색, 칸에 값)
//!   export <csv> --out <json> [--from YYYY]
//!       독자 도구(계산기)용 월간 데이터: {"start":"YYYY-MM","v":[달마다 마지막 값...]}. 빈 달은 직전 값.
//! 모든 결과 JSON에는 method(방법 한 줄과 출처)와 provenance(엔진 버전, 입력 파일, 행 수, 기간, 옵션)가 붙는다(METHODS.md B1).

mod analogs;
mod annual;
mod seasonal;
mod cycles;
mod episodes;
mod events;
mod fit;
mod floors;
mod ibond;
mod vintage;
mod bond;
mod breadth;
mod together;
mod gapfill;
mod pace;
mod phases;
mod revisions;
mod forward;
mod indicators;
mod lead;
mod need;
mod probit;
mod series;
mod stats;
mod turning;
mod viz;

use std::collections::HashMap;
use std::fmt::Write;

fn args() -> (Vec<String>, HashMap<String, String>) {
    let (mut pos, mut opt) = (Vec::new(), HashMap::new());
    let mut it = std::env::args().skip(1).peekable();
    while let Some(a) = it.next() {
        if let Some(k) = a.strip_prefix("--") {
            // 값이 없는 깃발(--diff, --pct)은 다음 낱말이 --로 시작하거나 없을 때
            let v = if it.peek().map_or(true, |n| n.starts_with("--")) { String::new() } else { it.next().unwrap() };
            opt.insert(k.to_string(), v);
        } else {
            pos.push(a);
        }
    }
    (pos, opt)
}

fn num(v: Option<f64>) -> String {
    match v {
        Some(x) if x.is_finite() => format!("{}", (x * 1e6).round() / 1e6),
        _ => "null".into(),
    }
}

fn s(v: &str) -> String {
    format!("\"{}\"", v.replace('\\', "\\\\").replace('"', "\\\""))
}

fn opt_f(o: &HashMap<String, String>, k: &str, d: f64) -> f64 {
    o.get(k).and_then(|v| v.parse().ok()).unwrap_or(d)
}

fn drawdowns(path: &str, o: &HashMap<String, String>) -> Result<String, String> {
    let pts = load_with(path, o)?;
    let (th, deep) = (opt_f(o, "threshold", 0.10), opt_f(o, "deep", 0.20));
    let mut eps = episodes::drawdowns(&pts, th);
    if let Some(f) = o.get("flag") {
        episodes::mark(&mut eps, &series::load(f)?);
    }
    let fwd: Vec<i64> = o.get("forward").map(|v| v.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_default();
    let mut j = String::from("{\"episodes\":[");
    for (i, e) in eps.iter().enumerate() {
        let cross = series::day_number(&e.cross).unwrap();
        let f: Vec<String> = fwd.iter().map(|d| format!("\"{d}\":{}", num(forward::after(&pts, cross, *d)))).collect();
        let _ = write!(
            j,
            "{}{{\"peak\":{},\"peak_value\":{},\"cross\":{},\"low\":{},\"low_date\":{},\"recovered\":{},\"days_cross_to_low\":{},\"days_peak_to_recover\":{},\"flag\":{},\"back\":{},\"low_at_back\":{},\"forward\":{{{}}}}}",
            if i > 0 { "," } else { "" }, s(&e.peak), num(Some(e.peak_value)), s(&e.cross), num(Some(e.low)), s(&e.low_date),
            e.recovered.as_deref().map(s).unwrap_or("null".into()), e.days_to_cross_low,
            e.days_to_recover.map(|d| d.to_string()).unwrap_or("null".into()),
            e.flagged.map(|b| b.to_string()).unwrap_or("null".into()), e.back.as_deref().map(s).unwrap_or("null".into()), num(e.low_at_back), f.join(",")
        );
    }
    let sm = episodes::summarize(&eps, deep);
    // 깊은 선(deep) 전에 문턱 선 위로 되돌아온 완료 사례와 그 뒤 결국 deep까지 간 수: '선을 되찾으면 끝났나'
    let back: Vec<&episodes::Episode> = eps.iter().filter(|e| e.recovered.is_some() && e.low_at_back.is_some_and(|l| l > -deep)).collect();
    let back_deep = back.iter().filter(|e| e.low <= -deep).count();
    let flagged_deep = eps.iter().filter(|e| e.recovered.is_some() && e.low <= -deep && e.flagged == Some(true)).count();
    let last = pts.last().unwrap();
    let peak = pts.iter().fold(&pts[0], |a, p| if p.value >= a.value { p } else { a });
    let _ = write!(
        j,
        "],\"summary\":{{\"threshold\":{th},\"deep\":{deep},\"n\":{},\"stopped\":{},\"deeper\":{},\"median_low_stopped\":{},\"median_low_deeper\":{},\"median_days_recover_stopped\":{},\"median_days_recover_deeper\":{},\"median_days_cross_to_low_stopped\":{},\"deeper_with_flag\":{},\"back_before_deep\":{},\"back_then_deep\":{},\"ci90_days_recover_stopped\":{}}},\"now\":{{\"date\":{},\"value\":{},\"peak\":{},\"peak_value\":{},\"from_peak\":{}}},\"first\":{}}}",
        sm.n, sm.stopped, sm.deeper, num(sm.median_low_stopped), num(sm.median_low_deeper), num(sm.median_recover_stopped),
        num(sm.median_recover_deeper), num(sm.median_cross_to_low_stopped),
        if o.contains_key("flag") { flagged_deep.to_string() } else { "null".into() }, back.len(), back_deep,
        stats::median_ci(&eps.iter().filter(|e| e.recovered.is_some() && e.low > -deep).map(|e| e.days_to_recover.unwrap() as f64).collect::<Vec<_>>(), 0.9, 4000, 42)
            .map(|(a, b)| format!("[{a},{b}]")).unwrap_or("null".into()),
        s(&last.date), num(Some(last.value)), s(&peak.date), num(Some(peak.value)), num(Some(last.value / peak.value - 1.0)),
        s(&pts[0].date)
    );
    Ok(j)
}

/// floors <연방 최저임금 csv> --states "AL,AK,…" --rates "dir/fred_STTMINWG{}.csv" --jobs "dir/fred_{}NAN.csv" --cpi <csv> --from 1968 --to 2027 [--at "1968=2,1972=2"] [--next "2027:CA=17.40,…"]
/// 주 파일이 없으면 그 주는 자기 법이 없는 것으로 본다(연방 적용).
fn floors_load(path: &str, o: &HashMap<String, String>) -> Result<(Vec<(String, f64)>, Vec<floors::Row>, Vec<(String, f64, f64, f64, i32)>), String> {
    type M = std::collections::BTreeMap<String, f64>;
    let monthly = |f: &str| -> Result<M, String> { Ok(series::load(f)?.into_iter().map(|p| (p.date[..7].to_string(), p.value)).collect()) };
    let need = |k: &str| o.get(k).ok_or(format!("--{k} 가 필요"));
    let (fed, cpi) = (monthly(path)?, monthly(need("cpi")?)?);
    // --next: 자료에 없는 해, 또는 1월 1일 값이 아닌 해를 바로잡는 값. 해마다 ';'로 나눈다("2021:VA=7.25;2027:CA=17.40,FL=15")
    let next: Vec<(i32, std::collections::BTreeMap<String, f64>)> = o.get("next").map(|v| v.split(';').filter_map(|x| x.split_once(':')).filter_map(|(y, r)| Some((y.trim().parse().ok()?, r.split(',').filter_map(|x| x.split_once('=')).filter_map(|(a, b)| Some((a.trim().to_string(), b.trim().parse().ok()?))).collect()))).collect()).unwrap_or_default();
    let (rt, jb) = (need("rates")?, need("jobs")?);
    let mut st = Vec::new();
    for n in need("states")?.split(',').map(str::trim).filter(|n| !n.is_empty()) {
        let f = rt.replace("{}", n);
        let mut rates: std::collections::BTreeMap<i32, f64> = if std::path::Path::new(&f).exists() { series::load(&f)?.into_iter().filter_map(|p| Some((p.date[..4].parse().ok()?, p.value))).collect() } else { Default::default() };
        for (y, m) in &next { if let Some(v) = m.get(n) { rates.insert(*y, *v); } }
        st.push(floors::State { name: n.to_string(), rates, jobs: monthly(&jb.replace("{}", n))? });
    }
    let real = floors::real(&fed, &cpi);
    let peak = real.iter().map(|p| p.1).fold(0.0_f64, f64::max);
    let at = o.get("at").map(|v| v.split(',').filter_map(|x| x.split_once('=')).filter_map(|(a, b)| Some((a.trim().parse().ok()?, b.trim().parse().ok()?))).collect()).unwrap_or_default();
    let yr = |k: &str, d: i32| o.get(k).and_then(|v| v[..4.min(v.len())].parse().ok()).unwrap_or(d);
    let rows = floors::rows(&fed, &cpi, &st, yr("from", 1968)..=yr("to", 2026), &at, peak);
    Ok((real, rows, floors::freezes(&fed, &cpi)))
}

fn floors_cmd(path: &str, o: &HashMap<String, String>) -> Result<String, String> {
    let (real, rows, fr) = floors_load(path, o)?;
    let pk = real.iter().fold(&real[0], |a, p| if p.1 > a.1 { p } else { a });
    let now = real.last().unwrap();
    // 지금보다 실질 값이 낮았던 마지막 달(지금 묶인 구간 앞에서)
    let start = fr.last().map(|f| f.0.clone()).unwrap_or_default();
    let lower = real.iter().filter(|p| p.0 < start && p.1 < now.1).next_back();
    let rs: Vec<String> = rows.iter().map(|r| format!("{{\"year\":{},\"month\":{},\"federal\":{},\"average\":{},\"federal_real\":{},\"average_real\":{},\"above\":{},\"jobs_above\":{},\"average_above\":{},\"at_peak\":[{}]}}", r.year, s(&r.month), num(Some(r.federal)), num(Some(r.average)), num(Some(r.federal_real)), num(Some(r.average_real)), r.above, num(Some(r.jobs_above)), num(Some(r.average_above)), r.at_peak.iter().map(|n| s(n)).collect::<Vec<_>>().join(","))).collect();
    let fs: Vec<String> = fr.iter().map(|f| format!("{{\"raised\":{},\"rate\":{},\"real_at_raise\":{},\"real_at_end\":{},\"lost\":{},\"months\":{}}}", s(&f.0), num(Some(f.1)), num(Some(f.2)), num(Some(f.3)), num(Some(1.0 - f.3 / f.2)), f.4)).collect();
    Ok(format!("{{\"peak\":{{\"month\":{},\"real\":{}}},\"now\":{{\"month\":{},\"real\":{}}},\"last_lower\":{},\"rows\":[{}],\"freezes\":[{}]}}", s(&pk.0), num(Some(pk.1)), s(&now.0), num(Some(now.1)), lower.map_or("null".into(), |p| format!("{{\"month\":{},\"real\":{}}}", s(&p.0), num(Some(p.1)))), rs.join(","), fs.join(",")))
}

/// vintage <견적 금리 csv> --index <지수 csv> --fixed <고정금리 csv> [--years 10] [--split 2009-01-01] [--shift 0] [--from 날짜]
fn vintage_load(path: &str, o: &HashMap<String, String>) -> Result<(Vec<vintage::Row>, i32), String> {
    let need = |k: &str| o.get(k).ok_or(format!("--{k} <csv> 가 필요"));
    let (q, ix, fx) = (series::load(path)?, series::load(need("index")?)?, series::load(need("fixed")?)?);
    let years: i32 = o.get("years").and_then(|v| v.parse().ok()).unwrap_or(10);
    let from = o.get("from").and_then(|d| series::day_number(d)).unwrap_or(i64::MIN);
    let r: Vec<vintage::Row> = vintage::rows(&q, &ix, &fx, years, o.get("shift").and_then(|v| v.parse().ok()).unwrap_or(0.0)).into_iter().filter(|r| r.day >= from).collect();
    if r.is_empty() { return Err("여는 날이 하나도 없음".into()); }
    Ok((r, years))
}

fn vintage_cmd(csv_path: &str, o: &HashMap<String, String>) -> Result<String, String> {
    let (rows, years) = vintage_load(csv_path, o)?;
    let row = |name: &str, v: &[&vintage::Row]| vintage::sum(v).map(|(n, w, a)| format!("{{\"opened\":{},\"weeks\":{n},\"cheaper\":{w},\"share\":{},\"quoted\":{},\"margin\":{},\"paid\":{},\"fixed\":{},\"gap\":{},\"breakeven_margin\":{},\"rate_now\":{},\"peak\":{},\"days_above_fixed\":{},\"complete\":{}}}", s(name), num(Some(w as f64 / n as f64)), num(Some(a[0])), num(Some(a[1])), num(Some(a[2])), num(Some(a[3])), num(Some(a[2] - a[3])), num(Some(a[3] - (a[2] - a[1]))), num(Some(a[4])), num(Some(a[5])), num(Some(a[6])), v.iter().all(|r| r.complete)));
    let done: Vec<&vintage::Row> = rows.iter().filter(|r| r.complete).collect();
    let mut groups = vec![row("all finished", &done)];
    if let Some(sp) = o.get("split") {
        let d = series::day_number(sp).ok_or("--split 은 YYYY-MM-DD")?;
        groups.push(row(&format!("before {sp}"), &done.iter().filter(|r| r.day < d).copied().collect::<Vec<_>>()));
        groups.push(row(&format!("from {sp}"), &done.iter().filter(|r| r.day >= d).copied().collect::<Vec<_>>()));
    }
    // --groups "1994-01-01..2000-12-31|1994-2000;…": 연 시기로 묶는다
    for g in o.get("groups").map(String::as_str).unwrap_or("").split(';').filter(|g| !g.is_empty()) {
        let (span, name) = g.split_once('|').ok_or("--groups 는 시작..끝|이름")?;
        let (a, b) = span.split_once("..").ok_or("--groups 는 시작..끝|이름")?;
        let (a, b) = (series::day_number(a).ok_or("--groups 날짜")?, series::day_number(b).ok_or("--groups 날짜")?);
        groups.push(row(name, &done.iter().filter(|r| r.day >= a && r.day <= b).copied().collect::<Vec<_>>()));
    }
    // --path "2027=4.6,2028=4.1" --plus 3.125: 오늘(견적 마지막 날) 연 한도에 그 경로를 대입한다. 고정금리는 자료의 마지막 값
    let ahead = match o.get("path") {
        None => "null".into(),
        Some(p) => {
            let plus: f64 = o.get("plus").and_then(|v| v.parse().ok()).unwrap_or(0.0);
            let path: Vec<(i32, f64)> = p.split(',').filter_map(|x| x.split_once('=')).filter_map(|(y, v)| Some((y.trim().parse().ok()?, v.trim().parse::<f64>().ok()? + plus))).collect();
            let (q, ix, fx) = (series::load(csv_path)?, series::load(&o["index"])?, series::load(&o["fixed"])?);
            let (q, ix, fx) = (q.last().unwrap(), ix.last().unwrap(), fx.last().unwrap());
            let margin = q.value - ix.value;
            let avg = vintage::ahead(ix, &path, years).ok_or("--path 를 읽지 못함")?;
            format!("{{\"quoted\":{},\"margin\":{},\"index_now\":{},\"fixed\":{},\"index_average\":{},\"paid\":{},\"index_needed\":{},\"index_drop_needed\":{}}}", num(Some(q.value)), num(Some(margin)), num(Some(ix.value)), num(Some(fx.value)), num(Some(avg)), num(Some(avg + margin)), num(Some(fx.value - margin)), num(Some(ix.value - fx.value + margin)))
        }
    };
    let mut ys: Vec<&str> = rows.iter().map(|r| &r.date[..4]).collect();
    ys.dedup();
    let by: Vec<String> = ys.iter().filter_map(|y| row(y, &rows.iter().filter(|r| &&r.date[..4] == y).collect::<Vec<_>>())).collect();
    let last = done.iter().filter(|r| r.paid < r.fixed).next_back().map(|r| s(&r.date)).unwrap_or("null".into());
    Ok(format!("{{\"years\":{years},\"first\":{},\"last_finished\":{},\"last_cheaper\":{last},\"ahead\":{ahead},\"groups\":[{}],\"by_year\":[{}]}}", s(&rows[0].date), done.last().map_or("null".into(), |r| s(&r.date)), groups.into_iter().flatten().collect::<Vec<_>>().join(","), by.join(",")))
}

/// ibonds <고정금리 csv> --semi <반년 물가율 csv> --cpi <CPIAUCNS> --nominal <DGS5> --one <DGS1> [--from 1998-09 --to YYYY-MM --hold 5 --cuts 1.5,3 --since 1950-01,1983-01 --tips <DFII5> --against "이름=a.csv+b.csv@hold;…@roll"]
fn ibond_load(path: &str, o: &HashMap<String, String>) -> Result<(ibond::Model, std::collections::BTreeMap<i32, f64>, std::collections::BTreeMap<i32, f64>, i32, i32), String> {
    let get = |k: &str| -> Result<std::collections::BTreeMap<i32, f64>, String> { Ok(ibond::monthly(&series::load(o.get(k).ok_or(format!("--{k} <csv> 가 필요"))?)?)) };
    let m = ibond::Model { fixed: ibond::monthly(&series::load(path)?), semi: get("semi")?, cpi: get("cpi")? };
    let (nominal, one) = (get("nominal")?, get("one")?);
    let at = |k: &str| o.get(k).and_then(|v| ibond::month(v));
    let to = at("to").or_else(|| one.keys().next_back().copied()).ok_or("--to 는 YYYY-MM")?;
    Ok((m, nominal, one, at("from").unwrap_or(ibond::month("1998-09").unwrap()), to))
}

fn ibond_cmd(path: &str, o: &HashMap<String, String>) -> Result<String, String> {
    let (m, nominal, one, from, to) = ibond_load(path, o)?;
    let hold: i32 = o.get("hold").and_then(|v| v.parse().ok()).unwrap_or(5);
    let all = ibond::holds(&m, &nominal, &one, from, to, hold);
    if all.is_empty() { return Err("끝까지 든 달이 없음".into()); }
    let med = |v: &[&ibond::Hold], f: fn(&ibond::Hold) -> f64| stats::median(&v.iter().map(|h| f(h)).collect::<Vec<_>>());
    let row = |name: &str, v: &[&ibond::Hold]| if v.is_empty() { String::new() } else { format!("{{\"group\":{},\"months\":{},\"ahead_of_nominal\":{},\"ahead_with_market_reinvestment\":{},\"ahead_of_one_year\":{},\"ahead_of_inflation\":{},\"median\":{{\"nominal_market\":{},\"bond\":{},\"nominal\":{},\"one_year\":{},\"inflation\":{},\"gap\":{},\"gap_one_year\":{}}},\"first\":{},\"last\":{}}}",
        s(name), v.len(), v.iter().filter(|h| h.bond > h.nominal).count(), v.iter().filter(|h| h.bond > h.nominal_market).count(), v.iter().filter(|h| h.bond > h.roll).count(), v.iter().filter(|h| h.inflation.is_some_and(|i| h.bond > i)).count(),
        num(med(v, |h| h.nominal_market * 100.0)), num(med(v, |h| h.bond * 100.0)), num(med(v, |h| h.nominal * 100.0)), num(med(v, |h| h.roll * 100.0)), num(stats::median(&v.iter().filter_map(|h| h.inflation.map(|i| i * 100.0)).collect::<Vec<_>>())), num(med(v, |h| (h.bond - h.nominal) * 100.0)), num(med(v, |h| (h.bond - h.roll) * 100.0)), s(&ibond::label(v[0].bought)), s(&ibond::label(v[v.len() - 1].bought))) };
    let refs: Vec<&ibond::Hold> = all.iter().collect();
    let mut groups = vec![row("all", &refs)];
    let mut cuts: Vec<f64> = o.get("cuts").map(String::as_str).unwrap_or("1.5,3").split(',').filter_map(|v| v.trim().parse().ok()).collect();
    cuts.insert(0, f64::MIN);
    cuts.push(f64::MAX);
    for w in cuts.windows(2) {
        let name = if w[0] == f64::MIN { format!("hurdle under {}", w[1]) } else if w[1] == f64::MAX { format!("hurdle {} or more", w[0]) } else { format!("hurdle {} to {}", w[0], w[1]) };
        groups.push(row(&name, &all.iter().filter(|h| h.hurdle >= w[0] && h.hurdle < w[1]).collect::<Vec<_>>()));
    }
    for (name, lo, hi) in [("fixed 0", 0.0, 0.0), ("fixed under 1", 0.01, 0.99), ("fixed 1 to 2", 1.0, 1.99), ("fixed 2 to 3", 2.0, 2.99), ("fixed 3 or more", 3.0, 99.0)] {
        groups.push(row(name, &all.iter().filter(|h| (lo..=hi).contains(&h.fixed)).collect::<Vec<_>>()));
    }
    // 고정금리가 지금과 같거나 높았던 마지막 고시와, 그때 산 달들
    let now_fixed = m.fixed_on(to).ok_or("--to 의 고정금리")?;
    let sets: Vec<i32> = m.fixed.keys().copied().collect();
    let cur = sets.iter().rev().find(|k| **k <= to).copied().unwrap_or(to);
    let same: Vec<i32> = sets.iter().copied().filter(|k| *k < cur && (m.fixed[k] - now_fixed).abs() < 1e-9).collect();
    if let (Some(a), Some(b)) = (same.first(), same.last()) {
        groups.push(row(&format!("fixed rate {now_fixed} last time"), &all.iter().filter(|h| h.bought >= *a && h.bought < b + 6 && (h.fixed - now_fixed).abs() < 1e-9).collect::<Vec<_>>()));
    }
    // 고시 구간마다: 첫 달에 산 1,000달러의 지금 값
    let periods: Vec<String> = sets.iter().filter(|k| **k >= from && **k <= to).filter_map(|k| {
        let (v, n) = (m.grow(*k, to)?, to - k);
        let h = all.iter().find(|h| h.bought == *k);
        Some(format!("{{\"from\":{},\"fixed\":{},\"first_rate\":{},\"rate_now\":{},\"worth_1000\":{},\"yearly\":{},\"bond\":{},\"nominal\":{},\"one_year\":{},\"hurdle\":{}}}", s(&ibond::label(*k)), num(m.fixed_on(*k)), num(m.composite(*k, *k).map(|v| v * 100.0)),
            num(m.composite(*k, k + (to - k) / 6 * 6).map(|v| v * 100.0)), num(Some(v * 1000.0)), num((n >= 12).then(|| (v.powf(12.0 / n as f64) - 1.0) * 100.0)),
            num(h.map(|h| h.bond * 100.0)), num(h.map(|h| h.nominal * 100.0)), num(h.map(|h| h.roll * 100.0)), num(nominal.get(k).map(|y| y - m.fixed[k]))))
    }).collect();
    // 지금 산다면: 문턱, 그만한 물가가 hold년 이어진 적의 몫
    let hurdle = nominal.get(&to).copied().ok_or("--nominal 에 --to 달이 없음")? - now_fixed;
    let last_cpi = *m.cpi.keys().next_back().unwrap();
    let windows: Vec<(&str, Vec<f64>)> = o.get("since").map(String::as_str).unwrap_or("").split(',').filter_map(|d| Some((d, ibond::month(d)?)))
        .map(|(d, a)| (d, (a..=last_cpi - hold * 12).filter_map(|b| m.inflation(b, b + hold * 12)).map(|v| v * 100.0).collect())).collect();
    let infl: Vec<String> = windows.iter().map(|(d, v)| {
        format!("{{\"since\":{},\"windows\":{},\"above_hurdle\":{},\"median\":{},\"highest\":{}}}", s(d), v.len(), v.iter().filter(|x| **x > hurdle).count(), num(stats::median(v)), num(v.iter().copied().reduce(f64::max)))
    }).collect();
    // --if 2,3,4,5: 앞으로 물가가 해마다 그만큼이면 지금 산 채권과 국채가 각각 얼마가 되나, 그보다 물가가 높았던 구간이 얼마나 있었나
    let scen: Vec<String> = o.get("if").map(String::as_str).unwrap_or("").split(',').filter_map(|x| x.trim().parse::<f64>().ok()).filter_map(|i| {
        let hot: Vec<String> = windows.iter().map(|(d, v)| format!("{{\"since\":{},\"windows\":{},\"hotter\":{}}}", s(d), v.len(), v.iter().filter(|x| **x > i).count())).collect();
        Some(format!("{{\"inflation\":{},\"bond\":{},\"nominal\":{},\"windows\":[{}]}}", num(Some(i)), num(Some(m.if_inflation(to, hold, i)?)), num(Some((1.0 + nominal.get(&to)? / 200.0).powi(hold * 2))), hot.join(",")))
    }).collect();
    let below = all.iter().filter(|h| h.hurdle < hurdle).count();
    // --against "이름=a.csv+b.csv@hold;이름=c.csv@roll": 예금(APY)과 견준 달 수. b는 a가 끝난 뒤를 잇는다. hold는 만기까지 한 번, roll은 12달마다 다시
    let mut against = Vec::new();
    for x in o.get("against").map(String::as_str).unwrap_or("").split(';').filter(|x| !x.is_empty()) {
        let (name, rest) = x.split_once('=').ok_or("--against 는 이름=경로@hold|roll")?;
        let (paths, kind) = rest.split_once('@').ok_or("--against 는 이름=경로@hold|roll")?;
        let mut rates: std::collections::BTreeMap<i32, f64> = Default::default();
        for f in paths.split('+') { let last = rates.keys().next_back().copied().unwrap_or(i32::MIN); rates.extend(ibond::monthly(&series::load(f)?).into_iter().filter(|r| r.0 > last)); }
        let v: Vec<(i32, f64)> = all.iter().filter_map(|h| Some((h.bought, h.bond - (ibond::deposit(&rates, h.bought, h.bought + hold * 12, kind == "roll")?.powf(1.0 / hold as f64) - 1.0)))).collect();
        if let (Some(a), Some(b)) = (v.first(), v.last()) {
            against.push(format!("{{\"name\":{},\"months\":{},\"ahead\":{},\"median_gap\":{},\"first\":{},\"last\":{}}}", s(name), v.len(), v.iter().filter(|x| x.1 > 0.0).count(), num(stats::median(&v.iter().map(|x| x.1 * 100.0).collect::<Vec<_>>())), s(&ibond::label(a.0)), s(&ibond::label(b.0))));
        }
    }
    // --tips <같은 만기의 물가연동국채 실질 금리>: 고정금리와의 차이가 지금 얼마나 큰가
    let tips = match o.get("tips") {
        None => "null".into(),
        Some(f) => {
            let g: Vec<(i32, f64)> = ibond::monthly(&series::load(f)?).into_iter().filter(|r| r.0 <= to).filter_map(|(k, v)| Some((k, v - m.fixed_on(k)?))).collect();
            let now = *g.last().ok_or("--tips 자료 없음")?;
            format!("{{\"yield\":{},\"gap\":{},\"months\":{},\"smaller_gap\":{},\"first\":{},\"bond_ahead\":{}}}", num(Some(now.1 + now_fixed)), num(Some(now.1)), g.len(), g.iter().filter(|x| x.1 < now.1).count(), s(&ibond::label(g[0].0)), g.iter().filter(|x| x.1 < 0.0).count())
        }
    };
    // 첫 반년 금리는 이미 정해졌다: 그 뒤 물가가 해마다 얼마여야 만기 국채와 같아지나
    let after_first = m.composite(to, to).zip(nominal.get(&to)).map(|(c, y)| {
        let k = hold as f64 * 2.0;
        let need = 2.0 * (((1.0 + y / 200.0).powf(k) / (1.0 + c / 2.0)).powf(1.0 / (k - 1.0)) - 1.0);
        let f = now_fixed / 100.0;
        ((1.0 + (need - f) / (2.0 + f)).powi(2) - 1.0) * 100.0
    });
    // 아직 hold년이 안 된 채권: 산 달부터 지금까지 1년 국채를 다시 산 것과 견준 값
    let open: Vec<String> = (to - hold * 12 + 1..=to - 12).filter_map(|b| {
        let (v, r, y) = (m.grow(b, to)?, ibond::roll(&one, b, to)?, *nominal.get(&b)?);
        Some(format!("{{\"bought\":{},\"bond\":{},\"one_year\":{},\"hurdle\":{},\"yearly\":{},\"nominal\":{}}}", s(&ibond::label(b)), num(Some((v * 1000.0).round())), num(Some((r * 1000.0).round())),
            num(Some(y - m.fixed_on(b)?)), num(Some((v.powf(12.0 / (to - b) as f64) - 1.0) * 100.0)), num(Some(((1.0 + y / 200.0).powi(2) - 1.0) * 100.0))))
    }).collect();
    Ok(format!("{{\"hold_years\":{hold},\"to\":{},\"now\":{{\"fixed\":{now_fixed},\"composite\":{},\"half_year_inflation\":{},\"nominal\":{},\"one_year\":{},\"hurdle\":{},\"needed_after_first_half_year\":{},\"months_with_lower_hurdle\":{below},\"last_same_or_higher\":{}}},\"tips\":{tips},\"against\":[{}],\"groups\":[{}],\"inflation\":[{}],\"if_inflation\":[{}],\"periods\":[{}],\"open\":[{}]}}",
        s(&ibond::label(to)), num(m.composite(to, to).map(|v| v * 100.0)), num(m.semi.range(..=to).next_back().map(|v| *v.1)), num(nominal.get(&to).copied()), num(one.get(&to).copied()), num(Some(hurdle)), num(after_first),
        sets.iter().rev().find(|k| **k < cur && m.fixed[k] >= now_fixed).map_or("null".into(), |k| s(&ibond::label(*k))), against.join(","), groups.into_iter().filter(|g| !g.is_empty()).collect::<Vec<_>>().join(","), infl.join(","), scen.join(","), periods.join(","), open.join(",")))
}

/// 따라가는 금리가 첫 변화 전날 값에서 움직인 만큼을 첫 변화부터 해 단위로(climbs --follower)
fn since_first(f: &[series::Point], start: i64, years: f64) -> Vec<(f64, f64)> {
    let Some(base) = f.iter().filter(|p| p.day < start).last().map(|p| p.value) else { return Vec::new() };
    let mut out = vec![(0.0, 0.0)];
    out.extend(f.iter().filter(|p| p.day >= start && (p.day - start) as f64 <= years * 365.25).map(|p| ((p.day - start) as f64 / 365.25, p.value - base)));
    out
}

#[cfg(test)]
mod since_first_test {
    #[test]
    fn measures_from_the_day_before_the_first_move() {
        let p = |d: &str, v: f64| super::series::Point { date: d.into(), day: super::series::day_number(d).unwrap(), value: v };
        let f = [p("2022-02-01", 0.15), p("2022-03-01", 0.16), p("2022-04-01", 0.20), p("2024-04-01", 1.0)];
        let r = super::since_first(&f, super::series::day_number("2022-03-17").unwrap(), 1.0);
        assert_eq!(r.len(), 2);
        assert!((r[1].1 - 0.04).abs() < 1e-9 && r[1].0 > 0.0);
    }
}

/// --splice <옛 계열 csv>가 있으면 옛 계열을 앞에 이어 붙인다(series::splice).
fn load_with(path: &str, o: &HashMap<String, String>) -> Result<Vec<series::Point>, String> {
    let pts = series::load(path)?;
    // --fill-gaps: 한 달 빈 곳을 앞뒤 달 기하평균으로(2025년 10월 CPI: 셧다운으로 조사 없음)
    let pts = if o.contains_key("fill-gaps") { series::fill_months(&pts) } else { pts };
    let pts = match o.get("splice") { Some(old) => series::splice(&pts, &series::load(old)?), None => pts };
    // --prepend <csv>: 단위가 같은 옛 계열을 비율 조정 없이 앞에 붙인다(은행 평균 금리 2009~2021 + 2021~)
    let pts = match o.get("prepend") { Some(old) => series::prepend(&pts, &series::load(old)?), None => pts };
    // --deflate <물가지수 csv>: 오늘 달러로 바꾼 실질 값(예: 금의 1980년 고점은 물가를 빼면 언제 넘었나)
    let pts = match o.get("deflate") { Some(c) => series::deflate(&pts, &series::load(c)?), None => pts };
    // --avg n: n개 이동 평균(계절이 큰 월별 계열을 해 단위로 견줄 때)
    // --per <csv>: 다른 계열로 나눈 비율(집값 / 연 소득 = 소득 몇 년 치)
    let pts = match o.get("per") { Some(c) => series::per(&pts, &series::load(c)?), None => pts };
    // --times k: 값에 k를 곱한다(비율을 %로 그릴 때 --per … --times 100)
    let pts = match o.get("times").and_then(|v| v.parse::<f64>().ok()) {
        Some(k) => pts.into_iter().map(|p| series::Point { value: p.value * k, ..p }).collect(),
        None => pts,
    };
    // --minus <csv>: 다른 계열을 뺀 차이(모기지 금리 - 10년 국채 = 금리 차, %p)
    // --minus-window n: 그날 하나 대신 그날 전 n일 평균을 뺀다(주간 조사값용)
    // --minus-scale k: 빼는 계열에 k를 곱한다(휘발유 갤런당 값 - 원유 배럴당 값 / 42 = 원유 밖의 몫)
    // --minus-pct-change n: 빼는 계열을 n달 전 대비 변화율(%)로 바꾼 뒤 뺀다(기준금리 - 1년 물가 상승률 = 실질 기준금리)
    let scaled = |c: &str| -> Result<Vec<series::Point>, String> {
        let k: f64 = o.get("minus-scale").and_then(|v| v.parse().ok()).unwrap_or(1.0);
        let by = join_paths(c)?;
        // --fill-gaps는 빼는 계열에도: 앞 계열만 메우고 물가의 빈 달(2025-10)을 두면 2025·2026년 10월에 9월 물가 상승률이 쓰였다(2026-12-23 주장 검증)
        let by = if o.contains_key("fill-gaps") { series::fill_months(&by) } else { by }; // --minus 옛.csv,새.csv: 단위가 같은 두 파일을 이어 뺀다(T-bill - 은행 CD 2009~2021 + 2021~)
        let by = match o.get("minus-pct-change").and_then(|v| v.parse().ok()) {
            Some(n) => series::change_over(&by, n).into_iter().map(|p| series::Point { value: p.value * 100.0, ..p }).collect(),
            None => by,
        };
        Ok(by.into_iter().map(|p| series::Point { value: p.value * k, ..p }).collect())
    };
    let pts = match (o.get("minus"), o.get("minus-window").and_then(|v| v.parse().ok())) {
        (Some(c), Some(n)) => series::minus_window(&pts, &scaled(c)?, n),
        (Some(c), None) => series::minus(&pts, &scaled(c)?),
        _ => pts,
    };
    // --afford <금리 csv>,<연 소득 csv> [--down 0.2 --years 30]: 집값 -> 월 상환액이 월 소득에서 차지하는 몫(series::afford)
    let pts = match o.get("afford") {
        Some(v) => {
            let (r, i) = v.split_once(',').ok_or("--afford 는 금리csv,소득csv")?;
            let num = |k: &str, d: f64| o.get(k).and_then(|x| x.parse().ok()).unwrap_or(d);
            // --on-rate: 금리 조사 주마다(분기 집값·연 소득은 그때까지 나온 값), 아니면 집값 날짜마다
            let f = if o.contains_key("on-rate") { series::afford_on_rate } else { series::afford };
            f(&pts, &series::load(r)?, &series::load(i)?, num("down", 0.2), num("years", 30.0))
        }
        None => pts,
    };
    // --bond-return m: 금리 계열(%)을 만기 m년 채권 펀드의 총수익 지수로(bond::total_return, 달마다)
    let pts = match o.get("bond-return").and_then(|v| v.parse().ok()) { Some(m) => bond::total_return(&pts, m), None => pts };
    let pts = match o.get("avg").and_then(|v| v.parse().ok()) { Some(n) => series::rolling_mean(&pts, n), None => pts };
    // --from-low n: 직전 n개 중 최저 대비 상승률(평균 뒤에 적용: 청구 4주 평균의 1년 저점 대비)
    let pts = match o.get("from-low").and_then(|v| v.parse().ok()) { Some(n) => series::from_low(&pts, n), None => pts };
    // --pct-change n: 달력상 n달 전 대비 변화율을 % 단위로(물가지수 -> 연간 물가 상승률 3.9, 그림·spells에서. position --change는 비율 그대로)
    let pts: Vec<series::Point> = match o.get("pct-change").and_then(|v| v.parse().ok()) {
        Some(n) => series::change_over(&pts, n).into_iter().map(|p| series::Point { value: p.value * 100.0, ..p }).collect(),
        None => pts,
    };
    // --scale k: 값에 k를 곱한다(그림에서 0.29 몫을 29%로 읽히게, --scale 100 --suffix %; 2026-12-03 구매 부담 지수)
    Ok(match o.get("scale").and_then(|v| v.parse::<f64>().ok()) { Some(k) => pts.into_iter().map(|p| series::Point { value: p.value * k, ..p }).collect(), None => pts })
}

fn position(path: &str, o: &HashMap<String, String>) -> Result<String, String> {
    let mut pts = load_with(path, o)?;
    if let Some(n) = o.get("change").and_then(|v| v.parse().ok()) {
        pts = series::change_over(&pts, n);
    }
    if let Some(from) = o.get("from").and_then(|d| series::day_number(d)) {
        pts.retain(|p| p.day >= from);
    }
    // --to YYYY-MM-DD: 그 날까지만(한 구간의 중앙값·최저를 볼 때, 예: 심리 저점 구간의 실질 소비 증가율)
    if let Some(to) = o.get("to").and_then(|d| series::day_number(d)) {
        pts.retain(|p| p.day <= to);
    }
    if pts.is_empty() {
        return Err("자료 없음".into());
    }
    let vals: Vec<f64> = pts.iter().map(|p| p.value).collect();
    let last = pts.last().unwrap();
    let lo = pts.iter().fold(&pts[0], |a, p| if p.value < a.value { p } else { a });
    let hi = pts.iter().fold(&pts[0], |a, p| if p.value > a.value { p } else { a });
    // 지금 값 이하였던 마지막 때(예: 이보다 낮았던 건 언제가 마지막인가)
    let below = pts[..pts.len() - 1].iter().rev().find(|p| p.value <= last.value).map(|p| s(&p.date)).unwrap_or("null".into());
    let above = pts[..pts.len() - 1].iter().rev().find(|p| p.value >= last.value).map(|p| s(&p.date)).unwrap_or("null".into());
    Ok(format!(
        "{{\"date\":{},\"value\":{},\"rank\":{},\"n\":{},\"first\":{},\"min\":{},\"min_date\":{},\"max\":{},\"max_date\":{},\"median\":{},\"last_at_or_below\":{},\"last_at_or_above\":{}}}",
        s(&last.date), num(Some(last.value)), num(Some(stats::rank(&vals, last.value))), vals.len(), s(&pts[0].date),
        num(Some(lo.value)), s(&lo.date), num(Some(hi.value)), s(&hi.date), num(stats::median(&vals)), below, above
    ))
}

fn turning_cmd(path: &str, o: &HashMap<String, String>) -> Result<String, String> {
    let m = turning::monthly(&load_with(path, o)?);
    let d = turning::Params::default();
    let g = |k: &str, v: usize| o.get(k).and_then(|x| x.parse().ok()).unwrap_or(v);
    let p = turning::Params { window: g("window", d.window), censor: g("censor", d.censor), min_phase: g("min-phase", d.min_phase),
                              min_cycle: g("min-cycle", d.min_cycle), big: opt_f(o, "big", d.big) };
    let t = turning::turns(&m, &p);
    let mut j = String::from("{\"turns\":[");
    for (k, x) in t.iter().enumerate() {
        let _ = write!(j, "{}{{\"date\":{},\"kind\":{},\"value\":{}}}", if k > 0 { "," } else { "" }, s(&m[x.i].date), s(if x.peak { "peak" } else { "trough" }), num(Some(m[x.i].value)));
    }
    j.push_str("],\"phases\":[");
    let mut bears = (Vec::new(), Vec::new());
    for (k, w) in t.windows(2).enumerate() {
        let ch = m[w[1].i].value / m[w[0].i].value - 1.0;
        let months = w[1].i - w[0].i;
        if w[0].peak {
            bears.0.push(ch);
            bears.1.push(months as f64);
        }
        let _ = write!(j, "{}{{\"kind\":{},\"from\":{},\"to\":{},\"change\":{},\"months\":{months}}}", if k > 0 { "," } else { "" },
                       s(if w[0].peak { "bear" } else { "bull" }), s(&m[w[0].i].date), s(&m[w[1].i].date), num(Some(ch)));
    }
    let _ = write!(j, "],\"summary\":{{\"bears\":{},\"median_bear_change\":{},\"median_bear_months\":{}}},\"provisional_after\":{}}}",
                   bears.0.len(), num(stats::median(&bears.0)), num(stats::median(&bears.1)), s(&m[m.len().saturating_sub(p.window + 1)].date));
    Ok(j)
}

fn sahm_cmd(path: &str) -> Result<String, String> {
    let v = indicators::sahm(&series::load(path)?);
    let t = indicators::triggers(&v, 0.5);
    let last = v.last().ok_or("자료 부족")?;
    Ok(format!("{{\"date\":{},\"value\":{},\"signal\":{},\"triggers\":[{}]}}", s(&last.0), num(Some(last.1)), last.1 >= 0.5,
               t.iter().map(|d| s(d)).collect::<Vec<_>>().join(",")))
}

/// around: 처음 열리는 날(보호예수 해제 등) 앞뒤 창. 기준은 첫날 직전 종가(forward::around_first).
fn around_cmd(path: &str, o: &HashMap<String, String>) -> Result<String, String> {
    let pts = load_with(path, o)?;
    let dates: Vec<&str> = o.get("dates").map(|v| v.split(',').collect()).unwrap_or_default();
    if dates.is_empty() { return Err("--dates 가 필요".into()); }
    let before: i64 = o.get("before").and_then(|v| v.parse().ok()).unwrap_or(30);
    let fwd: Vec<i64> = o.get("forward").map(|v| v.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or(vec![30, 90]);
    let mut rows = Vec::new();
    for d in &dates {
        let day = series::day_number(d).ok_or("날짜")?;
        if let Some((f, pre, d1, ahead)) = forward::around_first(&pts, day, before, &fwd) {
            let a: Vec<String> = fwd.iter().zip(&ahead).map(|(n, v)| format!("\"{}\":{}", n, num(*v))).collect();
            rows.push(format!("{{\"date\":{},\"first_day\":{},\"before\":{},\"day1\":{},\"after\":{{{}}}}}", s(d), s(&f), num(Some(pre)), num(Some(d1)), a.join(",")));
        }
    }
    Ok(format!("{{\"rows\":[{}]}}", rows.join(",")))
}

fn events_cmd(path: &str, o: &HashMap<String, String>) -> Result<String, String> {
    let mut pts = load_with(path, o)?;
    // --since YYYY-MM-DD: 그날부터의 값만(기저율을 월 자료 구간으로 좁힌다. 1953년 전 연 자료가 섞이면 5년 창 수가 달라진다, 2026-12-14 집값 글)
    if let Some(s) = o.get("since").and_then(|d| series::day_number(d)) { pts.retain(|p| p.day >= s); }
    let dates: Vec<&str> = o.get("dates").map(|v| v.split(',').collect()).unwrap_or_default();
    let ev: Vec<i64> = dates.iter().filter_map(|d| series::day_number(d)).collect();
    if ev.is_empty() {
        return Err("--dates 가 필요".into());
    }
    let hz: Vec<i64> = o.get("forward").map(|v| v.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or(vec![91, 182, 365]);
    let mut j = String::from("{\"windows\":[");
    let diff = o.contains_key("diff");
    // --step n: 기저율 시작점 간격(기본 21, 일별 약 한 달). 월 자료는 1
    let step = o.get("step").and_then(|v| v.parse().ok()).unwrap_or(21usize);
    for (k, w) in events::study_step(&pts, &ev, &hz, diff, step).iter().enumerate() {
        let per: Vec<String> = dates.iter().zip(&w.per_event).map(|(d, v)| format!("{}:{}", s(d), num(*v))).collect();
        let worst: Vec<f64> = w.worst.iter().flatten().cloned().collect();
        let ws: Vec<String> = dates.iter().zip(&w.worst).map(|(d, v)| format!("{}:{}", s(d), num(*v))).collect();
        let _ = write!(j, "{}{{\"days\":{},\"n\":{},\"up\":{},\"median\":{},\"base_median\":{},\"base_up_share\":{},\"per_event\":{{{}}},\"worst_along_way\":{{{}}},\"median_worst\":{},\"dips_10pct\":{}}}",
                       if k > 0 { "," } else { "" }, w.days, w.n, w.up, num(w.median), num(w.base_median), num(w.base_up_share), per.join(","),
                       ws.join(","), num(stats::median(&worst)), worst.iter().filter(|&&x| x <= -0.10).count());
    }
    j.push_str("]}");
    Ok(j)
}

/// during: 다른 계열(--episodes)이 크게 빠진 구간마다(고점 → 바닥) 이 계열은 얼마나 움직였나.
/// '안전자산'이 실제로 폭락장에서 버텼는지 같은 질문(조건부 비교, 같은 구간을 맞대는 사건 연구의 꼴).
fn during_rows(pts: &[series::Point], o: &HashMap<String, String>) -> Result<Vec<(String, f64, f64)>, String> {
    let other = series::load(o.get("episodes").ok_or("--episodes <csv> 가 필요")?)?;
    let at = |d: i64| pts.iter().filter(|p| p.day <= d).last().map(|p| p.value);
    let oat = |d: i64| other.iter().filter(|p| p.day <= d).last().map(|p| p.value);
    let mut rows: Vec<(String, f64, f64)> = episodes::drawdowns(&other, opt_f(o, "threshold", 0.20)).iter().filter_map(|e| {
        let (a, b) = (series::day_number(&e.peak)?, series::day_number(&e.low_date)?);
        let (va, vb) = (at(a)?, at(b)?);
        Some((e.peak[..4].to_string(), e.low, vb / va - 1.0))
    }).collect();
    // --windows 시작:끝,…: 기록 고점 기준 하락에 안 잡히는 폭락(예: 2000년 고점을 아직 못 넘은 채 온 2008년)을 직접 더한다
    if let Some(w) = o.get("windows") {
        for pair in w.split(',') {
            let (a, b) = pair.split_once(':').ok_or("--windows 는 시작:끝")?;
            let (da, db) = (series::day_number(a).ok_or("날짜")?, series::day_number(b).ok_or("날짜")?);
            if let (Some(va), Some(vb), Some(oa), Some(ob)) = (at(da), at(db), oat(da), oat(db)) {
                rows.push((a[..4].to_string(), ob / oa - 1.0, vb / va - 1.0));
            }
        }
        rows.sort_by(|x, y| x.0.cmp(&y.0));
    }
    Ok(rows)
}

fn during_cmd(path: &str, o: &HashMap<String, String>) -> Result<String, String> {
    let rows = during_rows(&load_with(path, o)?, o)?;
    let ch: Vec<f64> = rows.iter().map(|r| r.2).collect();
    let items: Vec<String> = rows.iter().map(|(y, f, c)| format!("{{\"year\":{},\"other_fall\":{},\"change\":{}}}", s(y), num(Some(*f)), num(Some(*c)))).collect();
    Ok(format!("{{\"episodes\":[{}],\"n\":{},\"rose\":{},\"median_change\":{}}}", items.join(","), rows.len(), ch.iter().filter(|&&x| x > 0.0).count(), num(stats::median(&ch))))
}

/// spells: 값이 threshold 이상(--below면 이하)으로 이어진 구간마다 시작·끝·점 수·극값. 마지막 구간이 진행 중이면 ongoing.
fn spells_cmd(path: &str, o: &HashMap<String, String>) -> Result<String, String> {
    let pts = load_with(path, o)?;
    let th: f64 = o.get("threshold").and_then(|v| v.parse().ok()).ok_or("--threshold 가 필요")?;
    let below = o.contains_key("below");
    let hit = |v: f64| if below { v <= th } else { v >= th };
    let mut items = Vec::new();
    let mut i = 0;
    while i < pts.len() {
        if !hit(pts[i].value) { i += 1; continue; }
        let s = i;
        while i < pts.len() && hit(pts[i].value) { i += 1; }
        let run = &pts[s..i];
        let ext = run.iter().fold(&run[0], |a, p| if (p.value > a.value) != below { p } else { a });
        items.push(format!(
            "{{\"start\":\"{}\",\"end\":\"{}\",\"points\":{},\"days\":{},\"extreme\":{},\"extreme_date\":\"{}\",\"ongoing\":{}}}",
            run[0].date, run[run.len() - 1].date, run.len(), run[run.len() - 1].day - run[0].day, ext.value, ext.date, i == pts.len()
        ));
    }
    Ok(format!("{{\"threshold\":{th},\"below\":{below},\"n\":{},\"spells\":[{}]}}", items.len(), items.join(",")))
}

/// regain: 날짜마다 그날(이전 마지막 관측) 값에서 한 번 내려간 뒤 처음 그 값 이상으로 돌아온 날. 같은 출발일로 여러 계열(주가, 배당 포함, 물가 뺀 실질)을 견준다
/// --lows l1,l2(날짜마다 하나): 출발값을 그날~l 사이 이 계열의 최고값으로, 되찾음은 l 뒤에서만 센다(2000년 배당 포함 지수는 3월 기록 뒤 9월에 잠깐 새 기록을 찍고 2002년까지 빠졌다)
pub fn regain_rows(pts: &[series::Point], dates: &[&str], lows: &[&str]) -> Vec<(String, f64, f64, String, Option<String>, Option<i64>)> {
    dates.iter().enumerate().filter_map(|(k, d)| {
        let day = series::day_number(d)?;
        let i = pts.iter().rposition(|p| p.day <= day)?;
        let lday = lows.get(k).and_then(|l| series::day_number(l));
        let i = match lday { Some(ld) => (i..pts.len()).take_while(|&j| pts[j].day <= ld).fold(i, |a, j| if pts[j].value > pts[a].value { j } else { a }), None => i };
        let start = pts[i].value;
        let (mut low, mut low_date, mut back) = (start, pts[i].date.clone(), None);
        for p in &pts[i + 1..] {
            if p.value < low { low = p.value; low_date = p.date.clone(); }
            if low < start && p.value >= start && lday.map_or(true, |ld| p.day > ld) { back = Some(p); break; }
        }
        Some((d.to_string(), start, low / start - 1.0, low_date, back.map(|p| p.date.clone()), back.map(|p| p.day - day)))
    }).collect()
}

/// dca: 날짜마다 그달부터 매달 같은 돈(1)을 넣은 계좌가 넣은 돈 합계 아래로 내려간 뒤 처음 다시 그 이상이 된 달.
/// 달마다 그달 마지막 관측 값으로 산다(배당 포함 지수를 넣으면 배당 재투자). 반환: (출발일, 되찾은 달, 달 수, 가장 깊은 손실 비율)
pub fn dca_rows(pts: &[series::Point], dates: &[&str], lows: &[&str]) -> Vec<(String, Option<String>, Option<i64>, f64)> {
    let mut months: Vec<&series::Point> = Vec::new();
    for p in pts {
        match months.last_mut() { Some(l) if l.date[..7] == p.date[..7] => *l = p, _ => months.push(p) }
    }
    dates.iter().enumerate().filter_map(|(j, d)| {
        let i = months.iter().position(|p| p.date[..7] >= d[..7])?;
        // --lows: 그 바닥이 든 달 뒤에서만 되찾음을 센다(바닥 전 잠깐 원금을 넘은 달은 회복이 아니다)
        let low = lows.get(j).map(|l| &l[..7]);
        let (mut units, mut paid, mut worst, mut fell) = (0.0, 0.0, 0.0_f64, false);
        for (k, p) in months[i..].iter().enumerate() {
            units += 1.0 / p.value;
            paid += 1.0;
            let gap = units * p.value / paid - 1.0;
            worst = worst.min(gap);
            if gap < 0.0 { fell = true; }
            if fell && gap >= 0.0 && low.map_or(true, |l| &p.date[..7] > l) { return Some((d.to_string(), Some(p.date[..7].to_string()), Some(k as i64), worst)); }
        }
        Some((d.to_string(), None, None, worst))
    }).collect()
}

fn dca_cmd(path: &str, o: &HashMap<String, String>) -> Result<String, String> {
    let pts = load_with(path, o)?;
    let dates: Vec<&str> = o.get("dates").ok_or("--dates d1,d2 가 필요")?.split(',').collect();
    let lows: Vec<&str> = o.get("lows").map(|v| v.split(',').collect()).unwrap_or_default();
    let items: Vec<String> = dca_rows(&pts, &dates, &lows).iter().map(|(d, m, k, w)| format!(
        "{{\"date\":\"{d}\",\"back\":{},\"months\":{},\"worst\":{w}}}",
        m.as_ref().map_or("null".into(), |x| format!("\"{x}\"")), k.map_or("null".into(), |x| x.to_string()))).collect();
    Ok(format!("{{\"n\":{},\"dca\":[{}]}}", items.len(), items.join(",")))
}

fn regain_cmd(path: &str, o: &HashMap<String, String>) -> Result<String, String> {
    let pts = load_with(path, o)?;
    let dates: Vec<&str> = o.get("dates").ok_or("--dates d1,d2 가 필요")?.split(',').collect();
    let lows: Vec<&str> = o.get("lows").map(|v| v.split(',').collect()).unwrap_or_default();
    let rows = regain_rows(&pts, &dates, &lows);
    let items: Vec<String> = rows.iter().map(|(d, st, lo, ld, bd, days)| format!(
        "{{\"date\":\"{d}\",\"start\":{st},\"low\":{lo},\"low_date\":\"{ld}\",\"back\":{},\"days\":{},\"years\":{}}}",
        bd.as_ref().map_or("null".into(), |b| format!("\"{b}\"")), days.map_or("null".into(), |x| x.to_string()),
        days.map_or("null".into(), |x| format!("{:.2}", x as f64 / 365.25)))).collect();
    Ok(format!("{{\"n\":{},\"regains\":[{}]}}", items.len(), items.join(",")))
}

/// lead: 신호 구간(--threshold, --below, --gap 365일 안 재진입은 한 구간) 시작 뒤 --event 계열(0/1) 사건이 시작되기까지(lead.rs)
fn lead_rows(path: &str, o: &HashMap<String, String>) -> Result<Vec<lead::Lead>, String> {
    let th: f64 = o.get("threshold").and_then(|v| v.parse().ok()).ok_or("--threshold 가 필요")?;
    let gap: i64 = o.get("gap").and_then(|v| v.parse().ok()).unwrap_or(365);
    let ev = series::load(o.get("event").ok_or("--event <0/1 계열 csv> 가 필요")?)?;
    Ok(lead::leads(&load_with(path, o)?, th, o.contains_key("below"), gap, &ev))
}

fn lead_cmd(path: &str, o: &HashMap<String, String>) -> Result<String, String> {
    let rows = lead_rows(path, o)?;
    let done: Vec<f64> = rows.iter().filter(|r| r.event.is_some()).map(|r| r.lead_days as f64 / 30.44).collect();
    let items: Vec<String> = rows.iter().map(|r| format!("{{\"start\":{},\"end\":{},\"days\":{},\"event\":{},\"lead_months\":{},\"after_end_months\":{}}}",
        s(&r.start), s(&r.end), r.days, r.event.as_deref().map(s).unwrap_or("null".into()), num(Some(r.lead_days as f64 / 30.44)),
        num(Some((r.lead_days - r.days) as f64 / 30.44)))).collect();
    let within = |m: f64| rows.iter().filter(|r| r.event.is_some() && r.lead_days as f64 <= m * 30.44).count();
    // 침체마다 제때 켜졌나(--before 12 --after 3 개월): 시작 12개월 전~3개월 뒤 사이 첫 신호. 놓친 침체를 세야 헛경보와 함께 성적표가 된다
    let ev = series::load(o.get("event").ok_or("--event 가 필요")?)?;
    let th: f64 = o.get("threshold").and_then(|v| v.parse().ok()).unwrap_or(0.0);
    let mo = |k: &str, d: f64| o.get(k).and_then(|v| v.parse::<f64>().ok()).unwrap_or(d);
    let c = lead::caught(&load_with(path, o)?, th, o.contains_key("below"), &ev, (mo("before", 12.0) * 30.44) as i64, (mo("after", 3.0) * 30.44) as i64);
    let caught: Vec<String> = c.iter().map(|(d, x)| format!("{{\"event\":{},\"first_signal_months\":{}}}", s(d), num(x.map(|v| v as f64 / 30.44)))).collect();
    Ok(format!("{{\"n\":{},\"followed\":{},\"followed_within_12m\":{},\"median_lead_months\":{},\"min_lead_months\":{},\"max_lead_months\":{},\"events_checked\":{},\"events_caught\":{},\"by_event\":[{}],\"episodes\":[{}]}}",
        rows.len(), done.len(), within(12.0), num(stats::median(&done)), num(done.iter().cloned().reduce(f64::min)), num(done.iter().cloned().reduce(f64::max)),
        c.len(), c.iter().filter(|x| x.1.is_some()).count(), caught.join(","), items.join(",")))
}

/// 침체 한 번: 시작·끝 날짜, 달 수, --with 계열(시작 직전 값, 최고값, 최고 달), --recover 계열(되찾은 달, 끝 뒤 몇 달)
struct Recession { start: String, end: String, months: f64, with: Option<(f64, f64, String)>, back: Option<Option<(String, f64)>>, half: Option<(String, String)> }

/// recessions: 사건 계열(USREC 0/1)의 구간마다 시작·끝·개월, --with 계열이 있으면 시작 직전 달 값과
/// 시작부터 끝 뒤 --after개월(기본 24)까지의 최고값, 그 차이(실업률이면 침체가 몇 %p 올렸나)
fn recession_rows(path: &str, o: &HashMap<String, String>) -> Result<Vec<Recession>, String> {
    let mut ev = series::load(path)?;
    if let Some(from) = o.get("from").and_then(|d| series::day_number(d)) { ev.retain(|p| p.day >= from); }
    let with = match o.get("with") { Some(w) => Some(series::load(w)?), None => None };
    let rec = match o.get("recover") { Some(w) => Some(series::load(w)?), None => None };
    // 주간 청구는 4주 평균으로(load_with의 --avg와 같은 뜻)
    let claims = match o.get("claims") {
        Some(w) => { let raw = series::load(w)?; Some(raw.iter().enumerate().skip(3).map(|(k, p)| series::Point { day: p.day, date: p.date.clone(), value: raw[k - 3..=k].iter().map(|q| q.value).sum::<f64>() / 4.0 }).collect::<Vec<_>>()) }
        None => None,
    };
    let after = opt_f(o, "after", 24.0) * 30.44;
    let mut rows = Vec::new();
    let mut i = 0;
    while i < ev.len() {
        if ev[i].value < 0.5 || (i > 0 && ev[i - 1].value >= 0.5) || i == 0 { i += 1; continue; }
        let s0 = i;
        while i < ev.len() && ev[i].value >= 0.5 { i += 1; }
        let (a, b) = (&ev[s0], &ev[i - 1]);
        // 최고값 창은 다음 침체 시작 전까지(1980년 침체 뒤 24개월이 1981년 침체를 덮지 않게)
        let next = ev[i..].iter().find(|p| p.value >= 0.5).map_or(f64::MAX, |p| p.day as f64);
        let with_v = with.as_ref().and_then(|w| {
            let before = w.iter().take_while(|p| p.day < a.day).last()?;
            let peak = w.iter().filter(|p| p.day >= a.day && (p.day as f64) <= (b.day as f64 + after).min(next - 1.0)).max_by(|x, y| x.value.partial_cmp(&y.value).unwrap())?;
            Some((before.value, peak.value, peak.date.clone()))
        });
        // --recover: 시작 전 12개월~시작 달의 최고값(일자리 고점)을 다시 넘은 첫 달, 공식 끝에서 몇 달 뒤인가
        let back = rec.as_ref().and_then(|r| {
            let top = r.iter().filter(|p| p.day as f64 >= a.day as f64 - 366.0 && p.day <= a.day).map(|p| p.value).fold(f64::MIN, f64::max);
            if top == f64::MIN { return None; }
            Some(r.iter().find(|p| p.day > b.day && p.value >= top).map(|h| (h.date.clone(), ((h.day - b.day) as f64 / 30.44).round())))
        });
        // --claims: 주간 청구 4주 평균의 시작 전 1년 최저, 시작~끝 1년 뒤(다음 침체 전) 최고, 그 뒤 처음 오른 폭의 절반 넘게 내려온 날
        let half = claims.as_ref().and_then(|c| {
            let lo = c.iter().filter(|p| p.day >= a.day - 365 && p.day < a.day).map(|p| p.value).fold(f64::MAX, f64::min);
            let pk = c.iter().filter(|p| p.day >= a.day && (p.day as f64) <= (b.day as f64 + 365.0).min(next - 1.0)).max_by(|x, y| x.value.partial_cmp(&y.value).unwrap())?;
            if lo == f64::MAX { return None; }
            let h = c.iter().find(|p| p.day > pk.day && p.value <= lo + (pk.value - lo) / 2.0)?;
            Some((pk.date.clone(), h.date.clone()))
        });
        rows.push(Recession { start: a.date.clone(), end: b.date.clone(), months: (i - s0) as f64, with: with_v, back, half });
    }
    Ok(rows)
}

/// 두 날짜(YYYY-MM…) 사이 달 수(뒤가 앞보다 이르면 음수)
fn months_between(a: &str, b: &str) -> i64 {
    let ym = |d: &str| d[..4].parse::<i64>().unwrap_or(0) * 12 + d[5..7].parse::<i64>().unwrap_or(1);
    ym(b) - ym(a)
}

fn phase_rows(path: &str, o: &HashMap<String, String>) -> Result<Vec<phases::Phase>, String> {
    let rate = ibond::monthly(&load_with(path, o)?);
    let rec = phases::spans(&ibond::monthly(&series::load(o.get("flag").ok_or("--flag <usrec.csv> 가 필요")?)?));
    let from = o.get("from").and_then(|d| ibond::month(d)).unwrap_or(i32::MIN);
    Ok(phases::phases(&rate, &rec, opt_f(o, "before", 24.0) as i32, opt_f(o, "after", 60.0) as i32).into_iter().filter(|p| p.start >= from).collect())
}

/// 침체 이름: 시작 해와 끝 해("2007-09", 같은 해면 "2001")
fn phase_label(p: &phases::Phase) -> String {
    let (a, b) = (p.start / 12, p.end / 12);
    if a == b { format!("{b}") } else { format!("{a}-{:02}", b % 100) }
}

fn phases_cmd(path: &str, o: &HashMap<String, String>) -> Result<String, String> {
    let rows = phase_rows(path, o)?;
    let raw = load_with(path, o)?;
    let cpi = match o.get("cpi") { Some(c) => ibond::monthly(&series::load(c)?), None => Default::default() };
    let official: Vec<&str> = o.get("official").map(|d| d.split(',').collect()).unwrap_or_default();
    let since = o.get("since").and_then(|d| ibond::month(d)).unwrap_or(i32::MIN);
    let rate = ibond::monthly(&raw);
    let flag = ibond::monthly(&series::load(&o["flag"])?);
    let pay = |r: f64| monthly_payment(opt_f(o, "loan", 400000.0), r, 30.0);
    // --price 새.csv[,옛.csv]: 집값(옛 계열은 비율로 잇는다). 같은 집을 시작 달과 끝 달에 샀을 때 월 상환액의 변화
    let price = match o.get("price").map(|p| p.split(',').collect::<Vec<_>>()) {
        Some(p) => { let new = series::load(p[0])?; ibond::monthly(&match p.get(1) { Some(old) => series::splice(&new, &series::load(old)?), None => new }) }
        None => Default::default(),
    };
    let now = o.get("now").and_then(|v| v.parse::<f64>().ok());
    let at = |a: phases::At| format!("[{},{}]", s(&ibond::label(a.0)), num(Some(a.1)));
    let items: Vec<String> = rows.iter().enumerate().map(|(i, p)| {
        let mut x = format!("{{\"start\":{},\"end\":{},\"months\":{},\"high_before\":{},\"at_start\":{},\"high_in\":{},\"low_in\":{},\"at_end\":{},\"low_after\":{},\"before\":{},\"during\":{},\"after\":{},\"total\":{},\"during_pct\":{},\"rise_in\":{},\"months_to_low\":{}",
            s(&ibond::label(p.start)), s(&ibond::label(p.end)), p.end - p.start, at(p.high_before), at(p.at_start), at(p.high_in), at(p.low_in), at(p.at_end), at(p.low_after),
            num(Some(p.before())), num(Some(p.during())), num(Some(p.after())), num(Some(p.total())), num(Some(p.at_end.1 / p.at_start.1 - 1.0)), num(Some(p.high_in.1 - p.at_start.1)), p.low_after.0 - p.end);
        if let (Some(a), Some(b)) = (cpi.get(&p.start), cpi.get(&(p.start - 12))) { x += &format!(",\"inflation\":{}", num(Some((a / b - 1.0) * 100.0))); }
        if let (Some(a), Some(b)) = (price.get(&p.start), price.get(&p.end)) {
            x += &format!(",\"price_pct\":{},\"payment_pct\":{}", num(Some(b / a - 1.0)), num(Some(b * pay(p.at_end.1) / (a * pay(p.at_start.1)) - 1.0)));
        }
        // 침체 없는 같은 길이 구간들과 견주기
        let mut u = phases::usual(&rate, &flag, p.end - p.start);
        u.sort_by(|a, b| a.partial_cmp(b).unwrap());
        if !u.is_empty() {
            let part = |f: &dyn Fn(f64) -> bool| u.iter().filter(|v| f(**v)).count() as f64 / u.len() as f64;
            x += &format!(",\"usual\":{{\"n\":{},\"fell\":{},\"p10\":{},\"median\":{},\"p90\":{},\"fell_more\":{}}}", u.len(), num(Some(part(&|v| v < 0.0))), num(Some(need::quantile(&u, 0.1))), num(stats::median(&u)), num(Some(need::quantile(&u, 0.9))), num(Some(part(&|v| v < p.during()))));
        }
        // 공식 발표: 시작 뒤, 다음 침체 앞에 있는 날짜. 그날까지의 마지막 조사 값, 그 1년 뒤, 그 뒤 저점까지 남은 하락
        let next = rows.get(i + 1).map_or(i32::MAX, |n| n.start);
        if let Some(d) = official.iter().find(|d| ibond::month(d).map_or(false, |m| m > p.start && m <= next)) {
            let day = series::day_number(d).ok_or("--official 은 YYYY-MM-DD").unwrap_or(0);
            let on = |day: i64| raw.iter().take_while(|q| q.day <= day).last().map(|q| q.value);
            if let (Some(v), Some(y)) = (on(day), on(day + 365)) { x += &format!(",\"official\":{},\"at_official\":{},\"year_on\":{},\"left\":{}", s(d), num(Some(v)), num(Some(y - v)), num(Some(p.low_after.1 - v))); }
        }
        if let Some(r) = now {
            let (a, b) = (r + p.during(), r + p.low_after.1 - p.at_start.1);
            x += &format!(",\"now_end\":{},\"pay_end\":{},\"now_low\":{},\"pay_low\":{}", num(Some(a)), num(Some(pay(a))), num(Some(b)), num(Some(pay(b))));
        }
        x + "}"
    }).collect();
    let d: Vec<f64> = rows.iter().map(phases::Phase::during).collect();
    let recent: Vec<phases::Phase> = rows.iter().filter(|p| p.start >= since).cloned().collect();
    let sh = phases::shares(&recent).map_or("null".into(), |(a, b, c)| format!("{{\"n\":{},\"before\":{},\"during\":{},\"after\":{}}}", recent.len(), num(Some(a)), num(Some(b)), num(Some(c))));
    let pn = now.map_or(String::new(), |r| format!(",\"pay_now\":{}", num(Some(pay(r)))));
    // --drop 0.5 --within 12: 침체 없는 달에서 그만큼 낮아진 달이 온 비율과, 침체 시작 달에서는 몇 달 만이었나
    let (points, within) = (opt_f(o, "drop", 0.5), opt_f(o, "within", 12.0) as i32);
    let (dn, dh) = phases::drop_odds(&rate, &flag, points, within, since);
    let starts: Vec<String> = rows.iter().map(|p| phases::first_drop(&rate, p.start, points, within).map_or("null".into(), |k| k.to_string())).collect();
    let (all_n, all_h) = phases::drop_odds(&rate, &flag, points, within, i32::MIN);
    let (lo_m, hi_m) = phases::drop_odds_by_month(&rate, &flag, points, within).map_or((None, None), |(a, b)| (Some(a), Some(b)));
    let ts = phases::time_shares(&recent).map_or("null".into(), |(a, b, c)| format!("[{},{},{}]", num(Some(a)), num(Some(b)), num(Some(c))));
    // 발표일과 견줄 보통 때: 첫 발표일부터 모든 조사 주에서 1년 뒤가 더 낮았던 몫
    let base = official.first().and_then(|d| series::day_number(d)).map_or("null".into(), |d0| {
        let last = raw.last().map_or(0, |q| q.day);
        // 발표일 계산과 같은 정의: 365일 뒤까지의 마지막 조사 값
        let v: Vec<bool> = raw.iter().filter(|q| q.day >= d0 && q.day + 365 <= last).filter_map(|q| raw.iter().take_while(|z| z.day <= q.day + 365).last().map(|z| z.value < q.value)).collect();
        format!("{{\"n\":{},\"lower\":{}}}", v.len(), num(Some(v.iter().filter(|x| **x).count() as f64 / v.len().max(1) as f64)))
    });
    let until = o.get("until").and_then(|d| ibond::month(d)).unwrap_or(i32::MAX); // 가까운 달·나머지 달 셈을 어디까지(YYYY-MM)
    // --near 12: 침체와 앞뒤 n달 안의 달과 나머지 달에서 금리가 합쳐 얼마나 움직였나(since부터)
    let ((nm, nc), (om, oc)) = phases::near(&rate, &phases::spans(&flag), opt_f(o, "near", 12.0) as i32, since.max(*rate.keys().next().unwrap_or(&0)), until);
    // --price가 있으면: --wait 12달을 기다린 경우(--wait-from부터)를 침체가 왔나로 나눠 같은 집 상환액이 낮아진 수
    let wait = if price.is_empty() { "null".into() } else {
        let from = o.get("wait-from").and_then(|d| ibond::month(d)).unwrap_or(i32::MIN);
        let to = o.get("wait-to").and_then(|d| ibond::month(d)).unwrap_or(i32::MAX - 1200);
        let (r, n) = phases::waits(&rate, &price, &flag, opt_f(o, "wait", 12.0) as i32, from, to, &pay);
        let side = |v: &[f64]| format!("[{},{},{}]", v.len(), v.iter().filter(|x| **x < 0.0).count(), num(stats::median(v)));
        format!("{{\"recession\":{},\"none\":{}}}", side(&r), side(&n)) // [경우 수, 상환액이 낮아진 수, 변화 중앙값]
    };
    // 발표 뒤 1년 안에 points 이상 낮은 주가 있었나, 견줄 보통 주: 그 뒤 12달에 침체 달이 없는 주
    let dips = |q: &series::Point| raw.iter().filter(|z| z.day > q.day && z.day <= q.day + 365).any(|z| z.value <= q.value - points + 1e-9);
    let after_word: Vec<bool> = official.iter().filter_map(|d| series::day_number(d)).filter_map(|day| raw.iter().take_while(|q| q.day <= day).last()).map(|q| dips(q)).collect();
    let word_base: Vec<bool> = official.first().and_then(|d| series::day_number(d)).map_or(vec![], |d0| {
        let last = raw.last().map_or(0, |q| q.day);
        raw.iter().filter(|q| q.day >= d0 && q.day + 365 <= last).filter(|q| { let m = ibond::month(&q.date).unwrap_or(0); !flag.range(m..=m + 12).any(|(_, v)| *v >= 0.5) }).map(|q| dips(q)).collect()
    });
    // 창 하나로 결론의 세기가 갈린다(12달 4/7 대 42%, 18달 6/7 대 50%): 늘 네 창과 다섯 폭을 함께 낸다
    let by_window: Vec<String> = [6, 12, 18, 24].iter().map(|h| {
        let (n, k) = phases::drop_odds(&rate, &flag, points, *h, i32::MIN);
        format!("[{h},{},{n},{}]", rows.iter().filter(|p| phases::first_drop(&rate, p.start, points, *h).is_some()).count(), num(Some(k as f64 / n.max(1) as f64)))
    }).collect();
    let spans = phases::spans(&flag);
    let by_width: Vec<String> = [0, 6, 12, 18, 24].iter().map(|w| {
        let ((a, b), (c, d)) = phases::near(&rate, &spans, *w, since.max(*rate.keys().next().unwrap_or(&0)), until);
        format!("[{w},{a},{},{c},{}]", num(Some(b)), num(Some(d)))
    }).collect();
    let hits = |v: &[bool]| format!("[{},{}]", v.len(), v.iter().filter(|x| **x).count());
    let more = format!(",\"near\":{{\"months\":{nm},\"change\":{},\"other_months\":{om},\"other_change\":{}}},\"near_by_width\":[{}],\"drop_by_window\":[{}],\"wait\":{wait},\"word_dips\":{},\"ordinary_week_dips\":{}", num(Some(nc)), num(Some(oc)), by_width.join(","), by_window.join(","), hits(&after_word), hits(&word_base));
    let pace = phases::pace(&rate, &recent, opt_f(o, "pace", 12.0) as i32).map_or("null".into(), |m| format!("[{},{},{}]", num(Some(m[0])), num(Some(m[1])), num(Some(m[2]))));
    let odds = format!(",\"time_shares\":{ts},\"year_on_any_week\":{base},\"pace_per_month\":{pace},\"drop\":{{\"points\":{points},\"within\":{within},\"n\":{all_n},\"hit\":{all_h},\"share\":{},\"by_start_month\":[{},{}],\"n_since\":{dn},\"hit_since\":{dh},\"from_starts\":[{}]}}", num(Some(all_h as f64 / all_n.max(1) as f64)), num(lo_m), num(hi_m), starts.join(","));
    Ok(format!("{{\"n\":{},\"fell\":{},\"median_during\":{},\"shares\":{sh}{pn}{odds}{more},\"recessions\":[{}]}}", rows.len(), d.iter().filter(|v| **v < 0.0).count(), num(stats::median(&d)), items.join(",")))
}

fn recessions_cmd(path: &str, o: &HashMap<String, String>) -> Result<String, String> {
    let rows = recession_rows(path, o)?;
    let months: Vec<f64> = rows.iter().map(|r| r.months).collect();
    let rises: Vec<f64> = rows.iter().filter_map(|r| r.with.as_ref().map(|w| w.1 - w.0)).collect();
    let items: Vec<String> = rows.iter().map(|r| {
        let extra = r.with.as_ref().map(|(b0, pk, pd)| format!(",\"before\":{},\"peak\":{},\"peak_date\":{},\"peak_after_end\":{},\"rise\":{}", num(Some(*b0)), num(Some(*pk)), s(pd), months_between(&r.end, pd), num(Some(pk - b0)))).unwrap_or_default();
        let back = match &r.back {
            Some(Some((d, m))) => format!(",\"back_date\":{},\"back_after_end\":{}", s(d), num(Some(*m))),
            Some(None) => ",\"back_date\":null,\"back_after_end\":null".to_string(),
            None => String::new(),
        };
        let half = match (&r.half, &r.back) {
            (Some((pk, h)), Some(Some((bd, _)))) => format!(",\"claims_peak\":{},\"claims_half\":{},\"half_to_jobs_back\":{}", s(pk), s(h), months_between(h, bd)),
            (Some((pk, h)), _) => format!(",\"claims_peak\":{},\"claims_half\":{}", s(pk), s(h)),
            _ => String::new(),
        };
        format!("{{\"start\":{},\"end\":{},\"months\":{}{extra}{back}{half}}}", s(&r.start), s(&r.end), r.months)
    }).collect();
    let peaks_after: Vec<f64> = rows.iter().filter_map(|r| r.with.as_ref().map(|w| months_between(&r.end, &w.2) as f64)).collect();
    let backs: Vec<f64> = rows.iter().filter_map(|r| r.back.as_ref().and_then(|b| b.as_ref().map(|x| x.1))).collect();
    let peak_med = if o.contains_key("with") { format!(",\"median_peak_after_end\":{}", num(stats::median(&peaks_after))) } else { String::new() };
    let halves: Vec<f64> = rows.iter().filter_map(|r| match (&r.half, &r.back) { (Some((_, h)), Some(Some((bd, _)))) => Some(months_between(h, bd) as f64), _ => None }).collect();
    let half_med = if o.contains_key("claims") { format!(",\"median_half_to_jobs_back\":{}", num(stats::median(&halves))) } else { String::new() };
    let back_med = if o.contains_key("recover") { format!(",\"median_back_after_end\":{}", num(stats::median(&backs))) } else { String::new() };
    Ok(format!("{{\"n\":{},\"median_months\":{},\"median_rise\":{}{peak_med}{back_med}{half_med},\"recessions\":[{}]}}", rows.len(), num(stats::median(&months)), num(stats::median(&rises)), items.join(",")))
}

/// fit: 월평균으로 맞춘 y와 x들(달이 모두 있는 달만), 학습 기간 계수, 지금 차이와 학습 기간 안 가장 큰 음·양 차이
fn fit_rows(path: &str, o: &HashMap<String, String>) -> Result<(Vec<(String, f64, Vec<f64>)>, Vec<f64>, f64, usize), String> {
    let y = load_with(path, o)?;
    // --y-change n: y도 n달 전 대비 변화율로(예: 물가 지수 → 1년 물가 상승률)
    let y = monthly_avg(&match o.get("y-change").and_then(|v| v.parse::<usize>().ok()) { Some(n) if n > 0 => series::change_over(&y, n), _ => y });
    // --ahead n: 달 d의 x로 달력상 n달 뒤 y를 설명한다(예측력 시험). 행 수로 밀면 빠진 달(2025년 10월 CPI)에서 어긋난다
    let y: Vec<(String, f64)> = match o.get("ahead").and_then(|v| v.parse::<i32>().ok()) {
        Some(n) if n > 0 => {
            let by: HashMap<String, f64> = y.iter().cloned().collect();
            let later = |d: &str| { let k = d[..4].parse::<i32>().unwrap() * 12 + d[5..7].parse::<i32>().unwrap() - 1 + n; format!("{}-{:02}", k / 12, k % 12 + 1) };
            y.iter().filter_map(|(d, _)| by.get(&later(d)).map(|v| (d.clone(), *v))).collect()
        }
        _ => y,
    };
    let xs = o.get("x").ok_or("--x <a.csv>,<b.csv> 가 필요")?;
    let lags: Vec<usize> = o.get("change").map(|c| c.split(',').map(|v| v.parse().unwrap_or(0)).collect()).unwrap_or_default();
    let mut cols: Vec<HashMap<String, f64>> = Vec::new();
    for (i, f) in xs.split(',').enumerate() {
        let pts = series::load(f)?;
        let pts = match lags.get(i) { Some(&n) if n > 0 => series::change_over(&pts, n), _ => pts };
        cols.push(monthly_avg(&pts).into_iter().collect());
    }
    let from = o.get("from").map(|d| d[..7].to_string()).unwrap_or_default();
    let rows: Vec<(String, f64, Vec<f64>)> = y.into_iter().filter(|(d, _)| *d >= from)
        .filter_map(|(d, v)| { let x: Option<Vec<f64>> = cols.iter().map(|c| c.get(&d).copied()).collect(); Some((d, v, x?)) }).collect();
    let (a, b) = (o.get("train-from").map(|d| d[..7].to_string()).unwrap_or_default(), o.get("train-to").map(|d| d[..7].to_string()).unwrap_or("9999".into()));
    let (tx, ty): (Vec<Vec<f64>>, Vec<f64>) = rows.iter().filter(|r| r.0 >= a && r.0 <= b).map(|r| (r.2.clone(), r.1)).unzip();
    let (coef, r2) = fit::ols(&tx, &ty).ok_or("회귀를 풀 수 없음(자료 부족)")?;
    let n = ty.len();
    Ok((rows, coef, r2, n))
}

fn fit_cmd(path: &str, o: &HashMap<String, String>) -> Result<String, String> {
    let (rows, coef, r2, n) = fit_rows(path, o)?;
    let (a, b) = (o.get("train-from").map(|d| d[..7].to_string()).unwrap_or_default(), o.get("train-to").map(|d| d[..7].to_string()).unwrap_or("9999".into()));
    let gap = |r: &(String, f64, Vec<f64>)| r.1 - fit::predict(&coef, &r.2);
    let train: Vec<&(String, f64, Vec<f64>)> = rows.iter().filter(|r| r.0 >= a && r.0 <= b).collect();
    let lo = train.iter().min_by(|x, y| gap(x).partial_cmp(&gap(y)).unwrap()).unwrap();
    let hi = train.iter().max_by(|x, y| gap(x).partial_cmp(&gap(y)).unwrap()).unwrap();
    let all_lo = rows.iter().min_by(|x, y| gap(x).partial_cmp(&gap(y)).unwrap()).unwrap();
    let l = rows.last().unwrap();
    let below = rows.iter().filter(|r| gap(r) <= gap(l)).count();
    Ok(format!("{{\"coef\":[{}],\"r2\":{},\"n_train\":{n},\"train\":[{},{}],\"now\":{{\"date\":{},\"actual\":{},\"expected\":{},\"gap\":{},\"x\":[{}]}},\"train_min_gap\":{{\"date\":{},\"gap\":{}}},\"train_max_gap\":{{\"date\":{},\"gap\":{}}},\"all_min_gap\":{{\"date\":{},\"gap\":{}}},\"months_at_or_below_now\":{below},\"months\":{}}}",
        coef.iter().map(|c| num(Some(*c))).collect::<Vec<_>>().join(","), num(Some(r2)), s(&train[0].0), s(&train.last().unwrap().0),
        s(&l.0), num(Some(l.1)), num(Some(fit::predict(&coef, &l.2))), num(Some(gap(l))), l.2.iter().map(|v| num(Some(*v))).collect::<Vec<_>>().join(","),
        s(&lo.0), num(Some(gap(lo))), s(&hi.0), num(Some(gap(hi))), s(&all_lo.0), num(Some(gap(all_lo))), rows.len()))
}

/// revisions: 첫 발표(path)와 나중 추정(--final)이 둘 다 있는 달. --from으로 시작 달
fn revision_rows(path: &str, o: &HashMap<String, String>) -> Result<Vec<(String, f64, f64)>, String> {
    let last: HashMap<String, f64> = series::load(o.get("final").ok_or("--final <csv> 가 필요")?)?.into_iter().map(|p| (p.date, p.value)).collect();
    let from = o.get("from").cloned().unwrap_or_default();
    Ok(series::load(path)?.into_iter().filter(|p| p.date >= from).filter_map(|p| last.get(&p.date).map(|l| (p.date.clone(), p.value, *l))).collect())
}

/// 경기침체 달이 하나라도 있는 해(--flag, 0/1 월간 계열)
fn flag_years(o: &HashMap<String, String>) -> Result<std::collections::HashSet<i32>, String> {
    Ok(match o.get("flag") { Some(f) => series::load(f)?.into_iter().filter(|p| p.value > 0.5).filter_map(|p| p.date[..4].parse().ok()).collect(), None => Default::default() })
}

fn revisions_cmd(path: &str, o: &HashMap<String, String>) -> Result<String, String> {
    let rows = revision_rows(path, o)?;
    let sm = revisions::summarize(&rows).ok_or("두 추정이 다 있는 달이 2개 미만")?;
    let rec = flag_years(o)?;
    let years = revisions::by_year(&rows, 10);
    let avg = |f: &dyn Fn(&(i32, f64, usize)) -> bool| { let v: Vec<f64> = years.iter().filter(|y| f(y)).map(|y| y.1).collect(); num((!v.is_empty()).then(|| v.iter().sum::<f64>() / v.len() as f64)) };
    let mut worst = years.clone();
    worst.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
    // 끝에서부터 이어진 '평균이 음수인 해' 수
    let streak = years.iter().rev().take_while(|y| y.1 < 0.0).count();
    let now = o.get("now").and_then(|v| v.parse::<f64>().ok());
    let yj = |y: &(i32, f64, usize)| format!("{{\"year\":{},\"mean\":{},\"months\":{},\"recession\":{}}}", y.0, num(Some(y.1)), y.2, rec.contains(&y.0));
    Ok(format!("{{\"months\":{},\"first\":{},\"last\":{},\"mean\":{},\"mean_abs\":{},\"median_abs\":{},\"p10\":{},\"p90\":{},\"share_down\":{},\"sign_flips\":{},\"recession_year_mean\":{},\"other_year_mean\":{},\"negative_year_streak\":{streak},\"now\":{},\"now_range\":[{},{}],\"worst_years\":[{}],\"years\":[{}]}}",
        sm.n, s(&rows[0].0), s(&rows.last().unwrap().0), num(Some(sm.mean)), num(Some(sm.mean_abs)), num(Some(sm.median_abs)), num(Some(sm.p10)), num(Some(sm.p90)),
        num(Some(sm.share_down)), sm.sign_flips, avg(&|y| rec.contains(&y.0)), avg(&|y| !rec.contains(&y.0)), num(now), num(now.map(|v| v + sm.p10)), num(now.map(|v| v + sm.p90)),
        worst.iter().take(5).map(yj).collect::<Vec<_>>().join(","), years.iter().map(yj).collect::<Vec<_>>().join(",")))
}

/// gapfill: 빠진 달(--missing YYYY-MM)을 앞뒤 달 기하평균으로 메운 n달 변화율(그 달에서 --change달 뒤까지)과,
/// 같은 방법을 과거 모든 달에 해 본 오차(전체·같은 달만). 같은 달 오차의 평균을 빼면 치우침을 걷은 값, 최소·최대로 범위
fn gapfill_cmd(path: &str, o: &HashMap<String, String>) -> Result<String, String> {
    let m: gapfill::Months = series::load(path)?.iter().filter_map(|p| Some((gapfill::key(&p.date)?, p.value))).collect();
    let miss = gapfill::key(o.get("missing").ok_or("--missing YYYY-MM")?).ok_or("--missing YYYY-MM")?;
    let lag: i64 = o.get("change").and_then(|v| v.parse().ok()).unwrap_or(12);
    let from = o.get("from").and_then(|d| gapfill::key(d)).unwrap_or(0);
    let later = *m.get(&(miss + lag)).ok_or("변화율 끝 달 값이 없음")?;
    let prev = m.get(&(miss - 1 + lag)).and_then(|v| Some(v / m.get(&(miss - 1))? - 1.0));
    let q = |v: &[f64], p: f64| v[((v.len() - 1) as f64 * p).round() as usize];
    let mut parts = vec![];
    // geomean: 앞뒤 달 기하평균(BLS), trend: 직전 12달 상승률의 한 달 몫(재무부 TIPS 규칙)
    for (name, f) in [("geomean", gapfill::fill as fn(&gapfill::Months, i64) -> Option<f64>), ("trend", gapfill::trend)] {
        let Some(filled) = f(&m, miss) else { continue };
        let est = later / filled - 1.0;
        let all = gapfill::backtest(&m, lag, from, miss - 1, f);
        let same: Vec<(i64, f64)> = all.iter().copied().filter(|(k, _)| k.rem_euclid(12) == miss.rem_euclid(12)).collect();
        if same.is_empty() { continue; }
        let mut abs: Vec<f64> = same.iter().map(|r| r.1.abs()).collect();
        abs.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let mean = same.iter().map(|r| r.1).sum::<f64>() / same.len() as f64;
        let lo = same.iter().map(|r| r.1).fold(f64::MAX, f64::min);
        let hi = same.iter().map(|r| r.1).fold(f64::MIN, f64::max);
        let above = same.iter().filter(|r| r.1 > 0.0).count() as f64 / same.len() as f64;
        let rows = same.iter().map(|(k, e)| format!("{{\"month\":{},\"error\":{}}}", s(&gapfill::label(*k)), num(Some(*e)))).collect::<Vec<_>>().join(",");
        parts.push(format!("{}:{{\"filled\":{},\"estimate\":{},\"n\":{},\"mean_error\":{},\"median_abs_error\":{},\"min_error\":{},\"max_error\":{},\"share_above\":{},\"adjusted\":{},\"range\":[{},{}],\"rows\":[{rows}]}}",
            s(name), num(Some(filled)), num(Some(est)), same.len(), num(Some(mean)), num(Some(q(&abs, 0.5))), num(Some(lo)), num(Some(hi)), num(Some(above)),
            num(Some(est - mean)), num(Some(est - hi)), num(Some(est - lo))));
    }
    if parts.is_empty() { return Err("메울 값이나 시험할 달이 없음".into()); }
    Ok(format!("{{\"missing\":{},\"end\":{},\"prev_change\":{},{}}}", s(&gapfill::label(miss)), s(&gapfill::label(miss + lag)), num(prev), parts.join(",")))
}

/// holdgap: 조사를 못 해 앞달 값을 둔 달이 지수를 얼마나 낮췄나(빈 달 건너뛴 변화의 부족분, 따라잡은 달의 초과분), --weights로 상위 지수의 1년 변화율에 미친 크기
fn holdgap_cmd(path: &str, o: &HashMap<String, String>) -> Result<String, String> {
    let m: gapfill::Months = series::load(path)?.iter().filter_map(|p| Some((gapfill::key(&p.date)?, p.value))).collect();
    let k = |n: &str| o.get(n).and_then(|d| gapfill::key(d)).ok_or(format!("--{n} YYYY-MM"));
    let (hold, catch) = (k("hold")?, k("catch")?);
    let window: i64 = o.get("window").and_then(|v| v.parse().ok()).unwrap_or(6);
    let (b, gap, short, a, c, ex) = gapfill::hold_gap(&m, hold, catch, window).ok_or("앞뒤 달 값이 모자람")?;
    let mid = (short + ex) / 2.0;
    let w = o.get("weights").map(|v| v.split(',').filter_map(|x| x.split_once('=')).filter_map(|(n, w)| Some((n.trim().to_string(), w.trim().parse::<f64>().ok()?))).collect::<Vec<_>>()).unwrap_or_default();
    let effects = w.iter().map(|(n, x)| format!("{}:{{\"weight\":{},\"low\":{},\"mid\":{},\"high\":{}}}", s(n), num(Some(*x)), num(Some(short.min(ex) * x)), num(Some(mid * x)), num(Some(short.max(ex) * x)))).collect::<Vec<_>>().join(",");
    Ok(format!("{{\"hold\":{},\"catch\":{},\"typical_before\":{},\"two_month_change\":{},\"shortfall\":{},\"typical_after\":{},\"catch_change\":{},\"catch_excess\":{},\"mid\":{},\"lean_from\":{},\"lean_to\":{},\"effects\":{{{effects}}}}}",
        s(&gapfill::label(hold)), s(&gapfill::label(catch)), num(Some(b)), num(Some(gap)), num(Some(short)), num(Some(a)), num(Some(c)), num(Some(ex)), num(Some(mid)),
        s(&gapfill::label(hold + 13)), s(&gapfill::label(catch + 11))))
}

/// accel: 최근 --short달 속도(연율)가 1년 변화율보다 --gap 이상 빠른 달마다 --ahead달 뒤 1년 변화율이 더 높았나. 마지막 달의 두 값도
fn accel_cmd(path: &str, o: &HashMap<String, String>) -> Result<String, String> {
    let m: gapfill::Months = load_with(path, o)?.iter().filter_map(|p| Some((gapfill::key(&p.date)?, p.value))).collect();
    let short: i64 = o.get("short").and_then(|v| v.parse().ok()).unwrap_or(3);
    let ahead: i64 = o.get("ahead").and_then(|v| v.parse().ok()).unwrap_or(12);
    let gap = opt_f(o, "gap", 0.01);
    let rows = pace::after_accel(&m, short, gap, ahead, o.get("from").map(String::as_str).unwrap_or("0000-01"));
    if rows.is_empty() { return Err("가속한 달이 없음".into()); }
    let mut ch: Vec<f64> = rows.iter().map(|r| r.2 - r.1).collect();
    ch.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let higher = rows.iter().filter(|r| r.2 > r.1).count();
    let now = pace::rates(&m, short).into_iter().last().ok_or("자료 없음")?;
    let list = rows.iter().map(|r| format!("{{\"month\":{},\"yoy\":{},\"yoy_later\":{}}}", s(&gapfill::label(r.0)), num(Some(r.1)), num(Some(r.2)))).collect::<Vec<_>>().join(",");
    Ok(format!("{{\"months\":{},\"higher_later\":{higher},\"share_higher\":{},\"median_change\":{},\"now\":{{\"month\":{},\"pace\":{},\"yoy\":{}}},\"rows\":[{list}]}}",
        rows.len(), num(Some(higher as f64 / rows.len() as f64)), num(Some(ch[ch.len() / 2])), s(&gapfill::label(now.0)), num(Some(now.1)), num(Some(now.2))))
}

/// catchup: --bond-return 지수의 하락마다(--threshold) 고점 달 금리(--rates)로 그대로 불어났을 경로를 실제 지수가 다시 넘는 데
/// 걸린 달 수와 그 금리의 액면 채권 듀레이션(년). 손익분기 ≈ 듀레이션 규칙의 실제 시험. 진행 중이면 지금 경로와의 차이
fn catchup_cmd(path: &str, o: &HashMap<String, String>) -> Result<String, String> {
    let m: f64 = o.get("bond-return").and_then(|v| v.parse().ok()).ok_or("--bond-return <만기 년> 이 필요")?;
    let pts = load_with(path, o)?;
    let rates = series::load(o.get("rates").ok_or("--rates <금리 csv> 가 필요")?)?;
    let idx: Vec<f64> = pts.iter().map(|p| p.value).collect();
    let mut rows = Vec::new();
    let (mut done, mut faster) = (Vec::new(), 0);
    for e in episodes::drawdowns(&pts, opt_f(o, "threshold", 0.05)) {
        let Some(i) = pts.iter().position(|p| p.date == e.peak) else { continue };
        let Some(r) = rates.iter().filter(|p| p.day <= pts[i].day).last().map(|p| p.value / 100.0) else { continue };
        let dur = bond::par_duration(r, m);
        let new_high = e.days_to_recover.map(|d| (d as f64 / 30.44).round());
        let (cu, gap) = match bond::catchup(&idx, i, r) {
            Some(k) => (Some(k as f64), None),
            None => (None, Some(idx[idx.len() - 1] / (idx[i] * (1.0 + r / 2.0).powf((idx.len() - 1 - i) as f64 / 6.0)) - 1.0)),
        };
        if let Some(k) = cu { done.push(k / 12.0); if k / 12.0 < dur { faster += 1; } }
        rows.push(format!("{{\"peak\":{},\"rate\":{},\"duration_years\":{},\"months_to_new_high\":{},\"months_to_catch_up\":{},\"years_to_catch_up\":{},\"gap_now\":{}}}",
            s(&e.peak[..7]), num(Some(r)), num(Some(dur)), num(new_high), num(cu), num(cu.map(|k| k / 12.0)), num(gap)));
    }
    if rows.is_empty() { return Err("하락 없음".into()); }
    Ok(format!("{{\"caught_up\":{},\"faster_than_duration\":{faster},\"median_years_to_catch_up\":{},\"rows\":[{}]}}", done.len(), num(stats::median(&done)), rows.join(",")))
}

/// cushion: 해마다 채권 펀드의 이자 쿠션(시작 금리 ÷ 듀레이션)과 실제 금리 변화·총수익. --maturity 7 (금리 csv, %)
fn cushion_cmd(path: &str, o: &HashMap<String, String>) -> Result<String, String> {
    let m = opt_f(o, "maturity", 7.0);
    let ys = bond::cushion(&series::load(path)?, m);
    if ys.is_empty() { return Err("해 없음".into()); }
    let full: Vec<&bond::CushionYear> = ys.iter().filter(|y| y.full).collect();
    let losses: Vec<&&bond::CushionYear> = full.iter().filter(|y| y.ret < 0.0).collect();
    let right = full.iter().filter(|y| (y.change > y.cushion) == (y.ret < 0.0)).count();
    let worst = full.iter().min_by(|a, b| a.ret.partial_cmp(&b.ret).unwrap()).unwrap();
    let rows: Vec<String> = ys.iter().map(|y| format!("{{\"year\":{},\"start_yield\":{},\"duration\":{},\"cushion_pt\":{},\"yield_change_pt\":{},\"total_return\":{},\"full_year\":{}}}",
        y.year, num(Some(y.start)), num(Some(y.duration)), num(Some(y.cushion)), num(Some(y.change)), num(Some(y.ret)), y.full)).collect();
    Ok(format!("{{\"maturity\":{m},\"full_years\":{},\"losing_years\":{},\"losing\":[{}],\"rule_right\":{right},\"worst_year\":{},\"worst_return\":{},\"rows\":[{}]}}",
        full.len(), losses.len(), losses.iter().map(|y| y.year.to_string()).collect::<Vec<_>>().join(","), worst.year, num(Some(worst.ret)), rows.join(",")))
}

/// bond: 채권 펀드 손익분기. --duration 6 --yield 4.86 --jump 0.24 [--convexity 0 --years 10] (금리 단위 %)
fn bond_cmd(o: &HashMap<String, String>) -> Result<String, String> {
    let d = opt_f(o, "duration", 0.0);
    if d <= 0.0 { return Err("--duration 이 필요".into()); }
    let (c, y0, dy, years) = (opt_f(o, "convexity", 0.0), opt_f(o, "yield", 0.0) / 100.0, opt_f(o, "jump", 0.0) / 100.0, opt_f(o, "years", 10.0));
    let be = bond::breakeven(d, c, y0, dy);
    let at: Vec<String> = [1.0, 2.0, 3.0, 5.0, years].iter().map(|t| { let (a, j) = bond::values(d, c, y0, dy, *t); format!("{{\"years\":{t},\"unchanged\":{},\"jumped\":{}}}", num(Some(a)), num(Some(j))) }).collect();
    Ok(format!("{{\"duration\":{d},\"yield\":{},\"jump\":{},\"loss\":{},\"breakeven_years\":{},\"at\":[{}]}}", num(Some(y0)), num(Some(dy)), num(Some(bond::jump_loss(d, c, dy))), num(be), at.join(",")))
}

/// closer: 두 예측값(--a, --b) 중 어느 쪽이 n달 뒤 목표(path)에 더 가까웠나. 셋 다 --change n이면 n달 변화율(물가 상승률)
/// closer 명령과 그림이 함께 쓰는 달: (달, a의 오차, b의 오차)
/// breadth: 여러 월간 지표(--series a.csv,b.csv, --names) 중 직전 --window개월 고점보다 --drop 이상 내려온 지표 수.
/// 지금 달, 사건(경로의 0/1 계열, NBER 침체 월) 시작 달과 3달 뒤의 수, 사건 밖 달에서 k개 이상이었던 비율
fn breadth_rows(o: &HashMap<String, String>) -> Result<(Vec<String>, Vec<(String, usize, Vec<f64>)>), String> {
    let files: Vec<&str> = o.get("series").ok_or("--series a.csv,b.csv 가 필요")?.split(',').collect();
    let names: Vec<String> = o.get("names").map(|v| v.split(',').map(String::from).collect()).unwrap_or_else(|| files.iter().map(|f| f.to_string()).collect());
    let ser = files.iter().map(|f| series::load(f)).collect::<Result<Vec<_>, _>>()?;
    let window: usize = o.get("window").and_then(|v| v.parse().ok()).unwrap_or(6);
    let mut rows = breadth::counts(&ser, window, opt_f(o, "drop", 0.005));
    if let Some(from) = o.get("from") { rows.retain(|r| r.0.as_str() >= &from[..7]); }
    if rows.is_empty() { return Err("모든 지표가 있는 달이 없음".into()); }
    Ok((names, rows))
}

fn ladder_rows(pts: &[series::Point], o: &HashMap<String, String>) -> (Vec<f64>, Vec<episodes::Rung>, usize, Option<episodes::Episode>) {
    let depths: Vec<f64> = o.get("depths").map(|v| v.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or(vec![0.05, 0.10, 0.15, 0.20, 0.30, 0.40, 0.50]);
    let eps = episodes::drawdowns(pts, depths[0]);
    let (rungs, n) = episodes::ladder(&eps, &depths);
    let open = eps.into_iter().last().filter(|e| e.recovered.is_none());
    (depths, rungs, n, open)
}

/// need: 대출 금리(path)와 국채(--minus, 조사 기간 평균 --minus-window)로 주마다 (금리, 국채)를 짝짓는다(need.rs)
fn need_weeks(path: &str, o: &HashMap<String, String>) -> Result<Vec<need::Week>, String> {
    let rate = series::load(path)?;
    let base = series::load(o.get("minus").ok_or("--minus <국채 csv> 가 필요")?)?;
    let n: i64 = o.get("minus-window").and_then(|v| v.parse().ok()).unwrap_or(7);
    let gap = series::minus_window(&rate, &base, n);
    let by: HashMap<&str, f64> = gap.iter().map(|p| (p.date.as_str(), p.value)).collect();
    Ok(rate.iter().filter_map(|p| by.get(p.date.as_str()).map(|g| need::Week { date: p.date.clone(), day: p.day, rate: p.value, base: p.value - g })).collect())
}

fn need_run(path: &str, o: &HashMap<String, String>) -> Result<need::Need, String> {
    let w = need_weeks(path, o)?;
    if w.is_empty() { return Err("자료 없음".into()); }
    let targets: Vec<f64> = o.get("targets").map(|v| v.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or(vec![3.0, 4.0, 5.0, 6.0]);
    Ok(need::need(&w, &targets, opt_f(o, "years", 5.0), opt_f(o, "near", 0.25)))
}

fn need_cmd(path: &str, o: &HashMap<String, String>) -> Result<String, String> {
    let w = need_weeks(path, o)?;
    let n = need_run(path, o)?;
    let last = w.last().unwrap();
    let opt_s = |v: &Option<String>| v.as_deref().map(s).unwrap_or("null".into());
    let rows: Vec<String> = n.targets.iter().map(|t| format!(
        "{{\"target\":{},\"base_needed\":{},\"base_needed_tight_gap\":{},\"base_needed_wide_gap\":{},\"base_share_at_or_below\":{},\"base_last_at_or_below\":{},\"rate_share_at_or_below\":{},\"rate_weeks\":{},\"rate_first\":{},\"rate_last\":{},\"starts_reached\":{}}}",
        t.target, num(Some(t.base_needed)), num(Some(t.base_needed_tight)), num(Some(t.base_needed_wide)), num(Some(t.base_share)), opt_s(&t.base_last),
        num(Some(t.rate_share)), t.rate_weeks, opt_s(&t.rate_first), opt_s(&t.rate_last), t.starts_reached)).collect();
    Ok(format!(
        "{{\"date\":{},\"rate\":{},\"base\":{},\"weeks\":{},\"first\":{},\"gap_now\":{},\"gap_median\":{},\"gap_q10\":{},\"gap_q90\":{},\"targets\":[{}],\"similar_starts\":{{\"near\":{},\"years\":{},\"weeks\":{},\"years_list\":[{}],\"lowest_after\":{},\"lowest_after_from\":{},\"median_low\":{}}}}}",
        s(&last.date), num(Some(last.rate)), num(Some(last.base)), w.len(), s(&w[0].date), num(Some(n.gap_now)), num(Some(n.gap_med)), num(Some(n.gap_q10)), num(Some(n.gap_q90)),
        rows.join(","), opt_f(o, "near", 0.25), opt_f(o, "years", 5.0), n.starts, n.start_years.iter().map(|y| y.to_string()).collect::<Vec<_>>().join(","),
        num(n.lowest_after), opt_s(&n.lowest_after_from), num(n.median_low)))
}

fn ladder_cmd(path: &str, o: &HashMap<String, String>) -> Result<String, String> {
    let pts = load_with(path, o)?;
    let (_, rungs, n, open) = ladder_rows(&pts, o);
    let med = |v: &[i64]| -> Option<f64> { if v.is_empty() { return None; } let mut x = v.to_vec(); x.sort(); let m = x.len() / 2; Some(if x.len() % 2 == 1 { x[m] as f64 } else { (x[m - 1] + x[m]) as f64 / 2.0 }) };
    let rows: Vec<String> = rungs.iter().map(|r| format!("{{\"depth\":{},\"reached\":{},\"share\":{},\"stopped_here\":{},\"median_days_recover_stopped_here\":{},\"median_days_to_bottom_stopped_here\":{}}}",
        r.depth, r.reached, num(Some(r.reached as f64 / n.max(1) as f64)), r.stopped_days.len(), num(med(&r.stopped_days)), num(med(&r.fall_days)))).collect();
    let last = pts.last().ok_or("자료 없음")?;
    let hi = pts.iter().map(|p| p.value).fold(f64::MIN, f64::max);
    let now = format!("{{\"date\":{},\"from_peak\":{},\"open_dip\":{}}}", s(&last.date), num(Some(last.value / hi - 1.0)),
        open.map_or("null".into(), |e| format!("{{\"peak\":{},\"worst\":{},\"worst_date\":{}}}", s(&e.peak), num(Some(e.low)), s(&e.low_date))));
    Ok(format!("{{\"completed\":{n},\"rows\":[{}],\"now\":{now}}}", rows.join(",")))
}

/// together: 여러 경보가 함께 켜졌나. --signals "경로 key=val …;경로 …"(신호마다 load_with 옵션과 threshold, below)
fn parse_signals(o: &HashMap<String, String>) -> Result<(Vec<together::Signal>, Vec<String>), String> {
    let mut sigs = Vec::new();
    let mut names = Vec::new();
    for spec in o.get("signals").ok_or("--signals \"경로 threshold=… [below] [avg=4 from-low=52];…\" 가 필요")?.split(';') {
        let mut it = spec.split_whitespace();
        let p = it.next().ok_or("빈 신호")?;
        let so: HashMap<String, String> = it.map(|kv| { let (k, v) = kv.split_once('=').unwrap_or((kv, "")); (k.to_string(), v.to_string()) }).collect();
        let th: f64 = so.get("threshold").and_then(|v| v.parse().ok()).ok_or("신호마다 threshold= 가 필요")?;
        sigs.push(together::Signal { pts: load_with(p, &so)?, th, below: so.contains_key("below") });
        names.push(p.to_string());
    }
    Ok((sigs, names))
}

fn together_cmd(path: &str, o: &HashMap<String, String>) -> Result<String, String> {
    let ev = series::load(path)?;
    let (sigs, names) = parse_signals(o)?;
    let k = o.get("k").and_then(|v| v.parse().ok()).unwrap_or(2usize);
    let c = together::counts(&sigs);
    let (eps, by) = together::episodes(&c, &ev, k, o.get("settle").and_then(|v| v.parse().ok()).unwrap_or(12), o.get("window").and_then(|v| v.parse().ok()).unwrap_or(12));
    let within = eps.iter().filter(|e| e.lead_months.is_some_and(|m| m <= 12)).count();
    let last = c.iter().last().map(|(m, n)| format!("{{\"month\":{},\"on\":{n}}}", s(m))).unwrap_or("null".into());
    Ok(format!("{{\"signals\":[{}],\"k\":{k},\"first\":{},\"episodes_n\":{},\"followed_within_12m\":{within},\"episodes\":[{}],\"events\":[{}],\"now\":{last}}}",
        names.iter().map(|x| s(x)).collect::<Vec<_>>().join(","), s(c.keys().next().map(String::as_str).unwrap_or("")), eps.len(),
        eps.iter().map(|e| format!("{{\"start\":{},\"next_event\":{},\"lead_months\":{}}}", s(&e.start), e.next_event.as_deref().map(s).unwrap_or("null".into()), e.lead_months.map_or("null".into(), |m| m.to_string()))).collect::<Vec<_>>().join(","),
        by.iter().map(|(d, b)| format!("{{\"event\":{},\"k_on_before\":{b}}}", s(d))).collect::<Vec<_>>().join(",")))
}

fn breadth_cmd(path: &str, o: &HashMap<String, String>) -> Result<String, String> {
    let (names, rows) = breadth_rows(o)?;
    let ev = series::load(path)?;
    let flag: HashMap<String, f64> = ev.iter().map(|p| (p.date[..7].to_string(), p.value)).collect();
    let idx: HashMap<&str, usize> = rows.iter().enumerate().map(|(k, r)| (r.0.as_str(), k)).collect();
    let at = |m: &str, plus: usize| idx.get(m).and_then(|k| rows.get(k + plus)).map(|r| r.1);
    let st: Vec<String> = breadth::starts(&ev).into_iter().filter(|m| idx.contains_key(m.as_str())).collect();
    let at0: Vec<f64> = st.iter().filter_map(|m| at(m, 0)).map(|n| n as f64).collect();
    // 지표마다 시작 달 기준 처음 꺾인 달(--lead 달 전부터 그만큼 뒤까지, 음수 = 시작 전): 어느 수가 먼저 꺾였나
    let lead: i64 = o.get("lead").and_then(|v| v.parse().ok()).unwrap_or(12);
    let drop = opt_f(o, "drop", 0.005);
    let first_turn = |m: &str| -> Vec<String> {
        let k0 = idx[m] as i64;
        let down = |k: i64, j: usize| k >= 0 && (k as usize) < rows.len() && rows[k as usize].2.get(j).map_or(false, |g| *g <= -drop + 1e-12);
        // 시작 달에 꺾여 있으면 그 이어진 구간의 첫 달(최대 lead 달 전까지), 아니면 시작 뒤 처음 꺾인 달
        (0..names.len()).map(|j| num(if down(k0, j) {
            let mut d = 0; while d > -lead && down(k0 + d - 1, j) { d -= 1; } Some(d as f64)
        } else { (1..=lead).find(|d| down(k0 + d, j)).map(|d| d as f64) })).collect()
    };
    // 지표마다 첫 꺾임의 중앙값(달)과 시작 달이나 그 전에 꺾인 침체 수
    let ft: Vec<Vec<String>> = st.iter().map(|m| first_turn(m)).collect();
    let summary: Vec<String> = (0..names.len()).map(|j| {
        let v: Vec<f64> = ft.iter().filter_map(|r| r[j].parse::<f64>().ok()).collect();
        format!("{{\"name\":{},\"median\":{},\"at_or_before\":{},\"n\":{}}}", s(&names[j]), num(stats::median(&v)), v.iter().filter(|x| **x <= 0.0).count(), v.len())
    }).collect();
    let items: Vec<String> = st.iter().map(|m| format!("{{\"start\":{},\"count\":{},\"count_3m_later\":{},\"first_turn\":[{}]}}", s(m), num(at(m, 0).map(|n| n as f64)), num(at(m, 3).map(|n| n as f64)), first_turn(m).join(","))).collect();
    let calm: Vec<usize> = rows.iter().filter(|r| flag.get(&r.0).copied().unwrap_or(0.0) < 0.5).map(|r| r.1).collect();
    let share: Vec<String> = (1..=names.len()).map(|k| num(Some(calm.iter().filter(|n| **n >= k).count() as f64 / calm.len().max(1) as f64))).collect();
    let last = rows.last().unwrap();
    let now: Vec<String> = names.iter().zip(&last.2).map(|(n, g)| format!("{{\"name\":{},\"below_high\":{}}}", s(n), num(Some(*g)))).collect();
    Ok(format!("{{\"months\":{},\"first\":{},\"last\":{},\"now\":{},\"now_series\":[{}],\"median_at_start\":{},\"starts\":[{}],\"share_calm_months_at_least\":[{}],\"first_turn_summary\":[{}]}}",
        rows.len(), s(&rows[0].0), s(&last.0), last.1, now.join(","), num(stats::median(&at0)), items.join(","), share.join(","), summary.join(",")))
}

fn closer_rows(path: &str, o: &HashMap<String, String>) -> Result<Vec<(String, f64, f64, Vec<f64>)>, String> {
    let lag: usize = o.get("change").and_then(|v| v.parse().ok()).unwrap_or(0);
    let prep = |f: &str| -> Result<HashMap<String, f64>, String> { let p = series::load(f)?; Ok(monthly_avg(&if lag > 0 { series::change_over(&p, lag) } else { p }).into_iter().collect()) };
    let (t, a, b) = (prep(path)?, prep(o.get("a").ok_or("--a <csv>")?)?, prep(o.get("b").ok_or("--b <csv>")?)?);
    let ahead: i32 = o.get("ahead").and_then(|v| v.parse().ok()).unwrap_or(12);
    let (from, to) = (o.get("from").map(|d| d[..7].to_string()).unwrap_or_default(), o.get("to").map(|d| d[..7].to_string()).unwrap_or("9999".into()));
    let later = |d: &str| { let (y, m): (i32, i32) = (d[..4].parse().unwrap(), d[5..7].parse().unwrap()); let k = y * 12 + m - 1 + ahead; format!("{}-{:02}", k / 12, k % 12 + 1) };
    // --min-gap x: b가 a보다 x 이상 높은 달만(예: 헤드라인 물가가 근원보다 1%p 이상 높을 때)
    let gap: f64 = o.get("min-gap").and_then(|v| v.parse().ok()).unwrap_or(f64::MIN);
    // --also c.csv,d.csv: 같은 달(모든 예측이 있는 달)에서 함께 겨룰 예측들(예: 중앙값·절사평균 물가)
    let also = o.get("also").map(|v| v.split(',').map(prep).collect::<Result<Vec<_>, _>>()).transpose()?.unwrap_or_default();
    let mut keys: Vec<&String> = a.keys().filter(|d| **d >= from && **d <= to && b.contains_key(*d) && t.contains_key(&later(d)) && b[*d] - a[*d] >= gap
        && also.iter().all(|c| c.contains_key(*d))).collect();
    keys.sort();
    if keys.is_empty() { return Err("겹치는 달이 없음".into()); }
    Ok(keys.into_iter().map(|d| { let y = t[&later(d)]; (d.clone(), (a[d] - y).abs(), (b[d] - y).abs(), also.iter().map(|c| (c[d] - y).abs()).collect()) }).collect())
}

fn closer_cmd(path: &str, o: &HashMap<String, String>) -> Result<String, String> {
    let rows = closer_rows(path, o)?;
    let ahead: i32 = o.get("ahead").and_then(|v| v.parse().ok()).unwrap_or(12);
    let n = rows.len() as f64;
    let (ea, eb) = (rows.iter().map(|r| r.1).sum::<f64>(), rows.iter().map(|r| r.2).sum::<f64>());
    let wins = rows.iter().filter(|r| r.1 < r.2).count();
    let keys: Vec<&String> = rows.iter().map(|r| &r.0).collect();
    // --also 예측마다: 평균 오차, a보다·b보다 가까웠던 달의 비율, 모든 예측 중 가장 가까웠던 달의 비율
    let also: Vec<String> = o.get("also").map(|v| v.split(',').enumerate().map(|(k, f)| {
        let e: Vec<f64> = rows.iter().map(|r| r.3[k]).collect();
        let share = |w: usize| num(Some(w as f64 / n));
        let best = rows.iter().filter(|r| r.3[k] <= r.1 && r.3[k] <= r.2 && r.3.iter().all(|x| r.3[k] <= *x)).count();
        format!("{{\"input\":{},\"mae\":{},\"share_closer_than_a\":{},\"share_closer_than_b\":{},\"share_best\":{}}}", s(f), num(Some(e.iter().sum::<f64>() / n)),
            share(rows.iter().filter(|r| r.3[k] < r.1).count()), share(rows.iter().filter(|r| r.3[k] < r.2).count()), share(best))
    }).collect()).unwrap_or_default();
    Ok(format!("{{\"months\":{},\"first\":{},\"last\":{},\"ahead\":{ahead},\"mae_a\":{},\"mae_b\":{},\"share_a_closer\":{},\"also\":[{}]}}",
        keys.len(), s(keys[0]), s(keys.last().unwrap()), num(Some(ea / n)), num(Some(eb / n)), num(Some(wins as f64 / n)), also.join(",")))
}

/// seasonal: 해마다 달별 월평균이 그해 평균보다 몇 % 높았나, 달별 중앙값과 높았던 해의 비율
fn seasonal_cmd(path: &str, o: &HashMap<String, String>) -> Result<String, String> {
    // --detrend --base 10 --ahead 3: 추세(2×12 이동평균)를 걷고 기준 달에서 뒤 달들로 가는 계절 변화(해마다 중앙값·내려간 비율)
    // --detrend --profile: 추세를 걷은 몫의 달별 중앙값, 그 달이 그해 가장 낮았던 해의 비율(가장 싼 달), 추세 아래였던 해의 비율(share_below)
    if o.contains_key("detrend") && o.contains_key("profile") {
        let mut ps = load_with(path, o)?;
        if let Some(from) = o.get("from").and_then(|d| series::day_number(d)) { ps.retain(|p| p.day >= from); } // 품목마다 시작이 달라 같은 기간으로
        let (p, n) = seasonal::profile(&seasonal::detrended(&monthly_avg(&ps)));
        let lo = (0..12).min_by(|a, b| p[*a].0.partial_cmp(&p[*b].0).unwrap()).unwrap_or(0);
        let hi = (0..12).max_by(|a, b| p[*a].0.partial_cmp(&p[*b].0).unwrap()).unwrap_or(0);
        let below = seasonal::share_below(&seasonal::detrended(&monthly_avg(&ps)));
        let months: Vec<String> = p.iter().enumerate().map(|(k, (m, s))| format!("{{\"month\":{},\"median_vs_trend\":{},\"share_lowest\":{},\"share_below\":{}}}", k + 1, num(Some(*m)), num(Some(*s)), num(Some(below[k])))).collect();
        return Ok(format!("{{\"years\":{n},\"cheapest_month\":{},\"dearest_month\":{},\"swing\":{},\"months\":[{}]}}", lo + 1, hi + 1, num(Some(p[hi].0 - p[lo].0)), months.join(",")));
    }
    if o.contains_key("detrend") {
        let d = seasonal::detrended(&monthly_avg(&load_with(path, o)?));
        let base: i64 = o.get("base").and_then(|v| v.parse().ok()).unwrap_or(10);
        let ahead: i64 = o.get("ahead").and_then(|v| v.parse().ok()).unwrap_or(3);
        let rows: Vec<String> = seasonal::from_base(&d, base, ahead).iter().map(|(h, med, down, n)| format!("{{\"months_after\":{h},\"median_change\":{},\"share_down\":{},\"years\":{n}}}", num(Some(*med)), num(Some(*down)))).collect();
        let raw: Vec<f64> = { let p = monthly_avg(&load_with(path, o)?); p.windows(2).map(|w| w[1].1 / w[0].1 - 1.0).collect() };
        let trend = raw.iter().sum::<f64>() / raw.len().max(1) as f64;
        return Ok(format!("{{\"base_month\":{base},\"avg_monthly_change\":{},\"from_base\":[{}]}}", num(Some(trend)), rows.join(",")));
    }
    let t = seasonal::table(&monthly_avg(&load_with(path, o)?));
    let b = seasonal::by_month(&t);
    let months: Vec<String> = b.iter().enumerate().map(|(k, (m, up))| format!("{{\"month\":{},\"median_dev\":{},\"share_above\":{}}}", k + 1, num(Some(*m)), num(Some(*up)))).collect();
    let (lo, hi) = (b.iter().enumerate().min_by(|a, c| a.1 .0.partial_cmp(&c.1 .0).unwrap()).unwrap().0 + 1, b.iter().enumerate().max_by(|a, c| a.1 .0.partial_cmp(&c.1 .0).unwrap()).unwrap().0 + 1);
    Ok(format!("{{\"years\":{},\"first_year\":{},\"last_year\":{},\"cheapest_month\":{lo},\"dearest_month\":{hi},\"months\":[{}]}}",
               t.len(), t.first().map_or(0, |y| y.year), t.last().map_or(0, |y| y.year), months.join(",")))
}

fn figure_cmd(frame: &str, path: &str, o: &HashMap<String, String>) -> Result<String, String> {
    // 도식(flow)처럼 자료를 쓰지 않는 프레임은 입력을 - 로(또는 생략)
    let mut pts = if path == "-" { Vec::new() } else { load_with(path, o)? };
    if let Some(from) = o.get("from").and_then(|d| series::day_number(d)) {
        pts.retain(|p| p.day >= from); // 그림 기간(예: 2000년 이후)
    }
    let title = o.get("title").cloned().unwrap_or_default();
    // 그림 옆에 둘 자료(CSV): 기본은 그림에 쓴 계열 그대로, 사례 그림은 사례 표. 독자·다른 사이트가 숫자를 검증·인용하게(Dataset)
    let mut csv = format!("date,value\n{}", pts.iter().map(|p| format!("{},{}\n", p.date, p.value)).collect::<String>());
    let svg = match frame {
        "underwater" => {
            let lines: Vec<f64> = o.get("lines").map(|v| v.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_default();
            let flag = match o.get("flag") { Some(f) => series::load(f)?, None => vec![] };
            let cut = lines.iter().cloned().fold(f64::MAX, f64::min);
            let marks: Vec<(i64, f64)> = if cut < f64::MAX {
                episodes::drawdowns(&pts, cut).iter().filter(|e| e.recovered.is_some() || e.low_date != pts.last().map(|p| p.date.clone()).unwrap_or_default()).map(|e| (series::day_number(&e.low_date).unwrap_or(0), e.low)).collect()
            } else { vec![] };
            // --real <cpi.csv>: 같은 계열을 물가로 나눈 하락선을 겹친다(명목은 그대로인데 실질로 잠기는 구간)
            let real = match o.get("real") { Some(c) => series::monthly_drawdown(&series::deflate(&pts, &series::load(c)?)), None => vec![] };
            viz::underwater_real(&series::monthly_drawdown(&pts), &real, &lines, &flag, &marks, &title)
        }
        "paths" => {
            let d: Vec<String> = o.get("dates").map(|v| v.split(',').map(String::from).collect()).unwrap_or_default();
            let labels: Vec<String> = o.get("labels").map(|v| v.split(',').map(String::from).collect()).unwrap_or_default();
            viz::paths_with(&pts, &d, o.get("days").and_then(|v| v.parse().ok()).unwrap_or(365), &title, o.contains_key("diff"), &labels)
        }
        "recent" => { let n = o.get("weeks").and_then(|v| v.parse().ok()).unwrap_or(53usize);
            // CSV도 그림에 보이는 기간만(전체 역사를 주면 내려받은 표와 그림이 달랐다, 2026-11-18)
            let w = &pts[pts.len().saturating_sub(n)..];
            csv = format!("date,value\n{}", w.iter().map(|p| format!("{},{}\n", p.date, p.value)).collect::<String>());
            viz::recent(w, &title, o.get("suffix").map(String::as_str).unwrap_or(""), o.get("decimals").and_then(|v| v.parse().ok()).unwrap_or(2), o.get("now").map(String::as_str).unwrap_or("Now"), o.get("line").and_then(|v| v.split_once('|')).and_then(|(a, b)| Some((a.parse().ok()?, b)))) }
        "tracker" => viz::tracker_since(&pts, &turning::monthly(&pts), &title, o.get("suffix").map(String::as_str).unwrap_or(""), o.get("peaks").and_then(|v| v.parse().ok()).unwrap_or(3), &o.get("years").map(|v| v.split(',').map(String::from).collect::<Vec<_>>()).unwrap_or_default(), o.get("note").map(String::as_str).unwrap_or(""), opt_f(o, "mid", 0.8), o.get("now").map(String::as_str).unwrap_or("Now"), o.get("decimals").and_then(|v| v.parse().ok()).unwrap_or(1), o.get("since").map(String::as_str)),
        "band" => viz::band(&turning::monthly(&pts), &title, o.contains_key("pct"), o.get("suffix").map(String::as_str).unwrap_or("")),
        "comeback" => {
            // 하락마다 한 줄: 고점 해, 고점에서 다시 그 고점까지 걸린 해(진행 중이면 지금까지, 열린 줄). 'recover'와 달리 금리 없이(2026-11-28 달러 글: 긴 추락은 깊이가 아니라 기간)
            let last = pts.last().ok_or("자료 없음")?.day;
            let rows: Vec<(String, f64, bool)> = episodes::drawdowns(&pts, opt_f(o, "threshold", 0.09)).iter().filter_map(|e| {
                let pk = series::day_number(&e.peak)?;
                let days = e.days_to_recover.map(|d| d as f64).unwrap_or((last - pk) as f64);
                Some((format!("{}", &e.peak[..4]), days / 30.4375, e.recovered.is_some()))
            }).collect();
            csv = format!("peak_year,years_to_regain_peak,recovered\n{}", rows.iter().map(|r| format!("{},{:.2},{}\n", r.0, r.1 / 12.0, r.2 as u8)).collect::<String>());
            viz::lead(&rows, "", -1.0, o.get("axis").map(String::as_str).unwrap_or("Years from peak back to peak"), &title)
        }
        "recover" => {
            // 하락마다 한 줄: 고점 해와 그때 금리(--rates 금리 csv), 고점에서 새 고점까지 개월(진행 중이면 지금까지, 파랑). 시작 금리 높은 순.
            // "시작 금리가 낮을수록 회복이 길었나"를 한 그림으로(채권 펀드: 이자가 낙폭을 메우는 속도)
            let rates = series::load(o.get("rates").ok_or("--rates <금리 csv> 가 필요")?)?;
            let at = |d: i64| rates.iter().filter(|p| p.day <= d).last().map(|p| p.value);
            let last = pts.last().ok_or("자료 없음")?.day;
            let mut rows: Vec<(f64, String, f64, bool)> = episodes::drawdowns(&pts, opt_f(o, "threshold", 0.05)).iter().filter_map(|e| {
                let pk = series::day_number(&e.peak)?;
                let r = at(pk)?;
                let days = e.days_to_recover.map(|d| d as f64).unwrap_or((last - pk) as f64);
                Some((r, format!("{} · {:.1}%", &e.peak[..4], r), days / 30.44, e.recovered.is_some()))
            }).collect();
            rows.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
            let rows: Vec<(String, f64, bool)> = rows.into_iter().map(|r| (r.1, r.2, r.3)).collect();
            viz::lead(&rows, "", -1.0, o.get("axis").map(String::as_str).unwrap_or("Months from high to new high"), &title)
        }
        "need" => {
            // 필요 국채 그림: 목표 금리마다 한 줄, 보통 금리 차일 때 필요한 10년 국채(점)와 금리 차 가운데 80%의 범위(띠), 지금 국채 세로선
            let n = need_run(path, o)?;
            let w = need_weeks(path, o)?;
            let now = w.last().unwrap().base;
            let rows: Vec<(String, f64, f64, f64, f64)> = n.targets.iter().map(|t| (format!("{}% mortgage", t.target), t.base_needed_wide, t.base_needed, t.base_needed_tight, t.base_share)).collect();
            csv = format!("target,base_needed_wide_gap,base_needed,base_needed_tight_gap,share_of_weeks_10y_at_or_below\n{}", n.targets.iter().map(|t| format!("{},{:.3},{:.3},{:.3},{:.4}\n", t.target, t.base_needed_wide, t.base_needed, t.base_needed_tight, t.base_share)).collect::<String>());
            viz::need(&rows, now, &title)
        }
        "rounds" => {
            // 재역전 그림: --starts d1,d2 (첫 역전일), --labels, --months 60, --event <usrec.csv>, 한 달에 하루라도 threshold 이하면 뒤집힌 달
            let th = opt_f(o, "threshold", 0.0);
            let months = opt_f(o, "months", 60.0) as usize;
            let ev = series::load(o.get("event").ok_or("--event <usrec.csv> 가 필요")?)?;
            let starts: Vec<String> = o.get("starts").ok_or("--starts 가 필요")?.split(',').map(String::from).collect();
            let labels: Vec<String> = o.get("labels").map(|v| v.split(',').map(String::from).collect()).unwrap_or_default();
            let ym = |d: &str| -> i64 { d[..4].parse::<i64>().unwrap_or(0) * 12 + d[5..7].parse::<i64>().unwrap_or(1) - 1 };
            let mut inv: std::collections::BTreeMap<i64, bool> = std::collections::BTreeMap::new();
            for p in &pts { let e = inv.entry(ym(&p.date)).or_insert(false); *e = *e || p.value <= th; }
            let last = pts.last().map(|p| ym(&p.date)).unwrap_or(0);
            let mut rows = Vec::new();
            csv = String::from("case,month_after_first_inversion,inverted,recession_start\n");
            for (k, st) in starts.iter().enumerate() {
                let m0 = ym(st);
                let on: Vec<bool> = (0..months as i64).take_while(|m| m0 + m <= last).map(|m| inv.get(&(m0 + m)).copied().unwrap_or(false)).collect();
                // 첫 역전 뒤 처음 0→1이 되는 침체 달
                let rec = ev.windows(2).find(|w| w[0].value < 0.5 && w[1].value >= 0.5 && ym(&w[1].date) > m0).map(|w| (ym(&w[1].date) - m0) as usize).filter(|&r| r < months);
                let name = labels.get(k).cloned().unwrap_or_else(|| st[..4].to_string());
                for (m, v) in on.iter().enumerate() { csv.push_str(&format!("{name},{m},{},{}\n", *v as u8, (Some(m) == rec) as u8)); }
                rows.push((name, on, rec));
            }
            viz::rounds(&rows, months, &title)
        }
        "falls" => {
            // 하락 기록 그림(need와 같은 정의): 지금 금리 ± near에서 시작한 주마다 years년 안 최저 금리, 해가 이어지는 시작 주끼리 한 줄(1년 넘게 끊기면 새 줄)
            let w = need_weeks(path, o)?;
            let lows = need::similar_lows(&w, opt_f(o, "years", 5.0), opt_f(o, "near", 0.25));
            // 시작 해마다 한 줄(묶으면 1993~2002가 한 줄로 뭉쳐 1998~2002의 5.21% 몰림이 안 보였다)
            let mut rows: Vec<(String, Vec<f64>)> = Vec::new();
            for (d, v) in &lows {
                let y = &d[..4];
                if rows.last().map_or(true, |r| r.0 != y) { rows.push((y.to_string(), vec![])); }
                rows.last_mut().unwrap().1.push(*v);
            }
            let lines: Vec<(f64, String)> = o.get("lines").map(|v| v.split(',').filter_map(|x| x.parse::<f64>().ok().map(|f| (f, format!("{f}%")))).collect()).unwrap_or(vec![(3.0, "3%".into()), (5.0, "5%".into())]);
            csv = format!("start_week,lowest_rate_within_years\n{}", lows.iter().map(|(d, v)| format!("{d},{v}\n")).collect::<String>());
            viz::falls(&rows, &lines, w.last().unwrap().rate, &title)
        }
        "moves" => {
            // 정책 금리 사이클마다 첫 변화부터 각 변화의 날 수(--splice로 옛 목표 금리를 잇는다). --from 해 이후, --direction up|down(기본 up),
            // --next "날짜|이름표": 아직 두 번째 변화가 없는 마지막 사이클의 다음 회의, --max-days 가로축 끝(기본 1100)
            let from = o.get("from").map(String::as_str).unwrap_or("1994");
            let up = o.get("direction").map(String::as_str) != Some("down");
            let max_days = opt_f(o, "max-days", 1100.0);
            let next = o.get("next").and_then(|v| v.split_once('|')).and_then(|(d, lb)| Some((series::day_number(d)?, lb.to_string())));
            let mut rows = Vec::new();
            csv = String::from("cycle,move,days\n");
            let all = cycles::cycles(&pts);
            let last_start = all.last().map(|c| c.start.clone()).unwrap_or_default();
            for c in all.iter().filter(|c| c.up == up && c.start.as_str() >= from) {
                let (a, e) = (series::day_number(&c.start).unwrap(), series::day_number(&c.end).unwrap());
                let mut days = Vec::new();
                for w in pts.windows(2) {
                    let moved = if up { w[1].value > w[0].value } else { w[1].value < w[0].value };
                    if moved && w[1].day >= a && w[1].day <= e { days.push((w[1].day - a) as f64); }
                }
                for (k, d) in days.iter().enumerate() { csv.push_str(&format!("{},{},{d}\n", &c.start[..4], k + 1)); }
                let open = if days.len() == 1 && c.start == last_start { next.as_ref().map(|(nd, lb)| ((nd - a) as f64, lb.clone())) } else { None };
                let name = format!("{} · {}", &c.start[..4], if c.moves == 1 { "1 hike".to_string() } else { format!("{} hikes", c.moves) });
                rows.push((if up { name } else { name.replace("hike", "cut") }, days, open));
            }
            viz::moves(&rows, max_days, &title)
        }
        "strips" => {
            // 점 띠 그림: --sets "이름=d1,d2,…;이름=…" 묶음마다 날짜 뒤 --days 일 변화(--diff면 수준 차이, 아니면 비율), --ref "값|이름" 기준선
            let days: i64 = o.get("days").and_then(|v| v.parse().ok()).unwrap_or(365);
            let diff = o.contains_key("diff");
            let mut rows: Vec<(String, Vec<(String, f64)>)> = Vec::new();
            for set in o.get("sets").ok_or("--sets 가 필요")?.split(';') {
                let (name, ds) = set.split_once('=').ok_or("--sets 는 이름=날짜,날짜")?;
                // 이름@일수: 묶음마다 기간(예: "2 years after@730")
                let (name, days) = match name.rsplit_once('@') { Some((n, d)) => (n, d.parse().unwrap_or(days)), None => (name, days) };
                let pts_: Vec<(String, f64)> = ds.split(',').filter_map(|d| {
                    let e = series::day_number(d)?;
                    let v = if diff && o.contains_key("base-prior") { forward::after_diff_prior(&pts, e, days)? } else if diff { forward::after_diff(&pts, e, days)? } else { forward::after(&pts, e, days)? };
                    Some((d.to_string(), v))
                }).collect();
                rows.push((name.to_string(), pts_));
            }
            csv = format!("set,date,change\n{}", rows.iter().flat_map(|(n, ps)| ps.iter().map(move |(d, v)| format!("{n},{d},{v:.4}\n"))).collect::<String>());
            let refl = o.get("ref").and_then(|v| v.split_once('|')).and_then(|(a, b)| Some((a.parse::<f64>().ok()?, b)));
            viz::strips(&rows, if diff { o.get("unit").map(String::as_str).unwrap_or(" pt") } else { "%" }, refl, &title)
        }
        "rebounds" => {
            // rebounds 명령과 같은 정의(--peak --rise --cool --also)로 사례마다 한 칸: 반등 달 앞뒤 --months 달, 주 계열과 also 계열, 칸 제목에 also의 반등 뒤 6달 변화
            let peak = opt_f(o, "peak", 5.0);
            let months = opt_f(o, "months", 24.0);
            let also = match o.get("also") { Some(c) => load_with(c, o)?, None => Vec::new() };
            let near = |s: &[series::Point], d: i64| s.iter().filter(|p| p.day <= d).last().filter(|p| d - p.day < 40).map(|p| p.value);
            csv = String::from("case,month,value,also\n");
            let mut cases = Vec::new();
            for (_, _, hit) in episodes::rebounds(&pts, peak, opt_f(o, "rise", 1.0), opt_f(o, "cool", f64::INFINITY)) {
                let Some(h) = hit else { continue };
                let e = pts[h].day;
                let mo = |d: i64| ((d - e) as f64 / 30.44).round();
                let a: Vec<(f64, f64)> = pts.iter().filter(|p| mo(p.day).abs() <= months).map(|p| (mo(p.day), p.value)).collect();
                let b: Vec<(f64, f64)> = also.iter().filter(|p| mo(p.day).abs() <= months).map(|p| (mo(p.day), p.value)).collect();
                for (m, v) in &a { csv.push_str(&format!("{},{m},{v:.3},{}\n", &pts[h].date[..7], num(b.iter().find(|q| q.0 == *m).map(|q| q.1)))); }
                let six = pts.get(h + 6).map(|p| p.day);
                let tail = match (near(&also, e), six.and_then(|d| near(&also, d))) {
                    (Some(x0), Some(x6)) => format!("{} {}{:.1} pt in 6 mo", o.get("also-short").map(String::as_str).unwrap_or("core"), if x6 - x0 >= 0.0 { "+" } else { "" }, x6 - x0),
                    (Some(_), None) => "so far".to_string(),
                    _ => format!("no {} data", o.get("also-short").map(String::as_str).unwrap_or("core")),
                };
                // --only-also: also 계열이 없는 사례는 칸에서 뺀다(표에는 남는다)
                if o.contains_key("only-also") && b.is_empty() { continue; }
                cases.push((pts[h].date[..4].to_string(), a, b, tail));
            }
            // --labels "1973:kept climbing;2026:so far": 칸 제목 꼬리를 쉬운 말로 바꾼다
            if let Some(l) = o.get("labels") {
                let m: HashMap<&str, &str> = l.split(';').filter_map(|x| x.split_once(':')).collect();
                for c in cases.iter_mut() { if let Some(t) = m.get(c.0.as_str()) { c.3 = t.to_string(); } }
            }
            let nm = o.get("names").map(String::as_str).unwrap_or("Headline,Core");
            let (n1, n2) = nm.split_once(',').unwrap_or((nm, ""));
            viz::rebound_grid(&cases, months, (n1, n2), o.get("suffix").map(String::as_str).unwrap_or("%"), &title)
        }
        "around" => {
            // 사건 전후: --dates 사건일들, --before 182 --after 365, 사건일 값 대비 수준 차이(금리 %p). 사례 선 + 중앙값 + 0일 세로선(--event-label)
            let before = opt_f(o, "before", 182.0);
            let after = opt_f(o, "after", 365.0);
            let dates: Vec<&str> = o.get("dates").ok_or("--dates 가 필요")?.split(',').collect();
            let mut paths = Vec::new();
            csv = String::from("event,day_offset,change\n");
            for d in &dates {
                let e = series::day_number(d).ok_or("날짜 형식")?;
                let base = pts.iter().filter(|p| p.day <= e).last().map(|p| p.value).ok_or("사건일 이전 자료 없음")?;
                let p: Vec<(f64, f64)> = pts.iter().filter(|p| p.day as f64 >= e as f64 - before && p.day as f64 <= e as f64 + after).map(|p| ((p.day - e) as f64, p.value - base)).collect();
                for (od, v) in &p { csv.push_str(&format!("{d},{od},{v:.3}\n")); }
                paths.push((d.to_string(), p));
            }
            {
                // --highlight "날짜|이름;날짜|이름"
                let hl: Vec<(String, String)> = o.get("highlight").map(String::as_str).unwrap_or("").split(';').filter_map(|h| h.split_once('|')).map(|(d, n)| (d.to_string(), n.to_string())).collect();
                viz::around(&paths, before, after, o.get("unit").map(String::as_str).unwrap_or(" pt"), o.get("event-label").map(String::as_str).unwrap_or("Event"), &title, &hl)
            }
        }
        "lagsteps" => {
            // 계단과 선: path = 달 물가 지수, --from YYYY-MM(= 100), --steps "YYYY-MM=3.6;…"(그 달부터 그만큼 % 인상), --names "Prices|Check"
            let from = o.get("from").ok_or("--from 이 필요")?.clone();
            let to = o.get("to").cloned().unwrap_or_else(|| "9999-12".into());
            let m: Vec<(String, f64)> = pts.iter().map(|p| (p.date[..7].to_string(), p.value)).filter(|(k, _)| k.as_str() >= from.as_str() && k.as_str() <= to.as_str()).collect();
            let base = m.first().ok_or("--from 뒤 값이 없다")?.1;
            let day = |k: &str| series::day_number(&format!("{k}-01")).unwrap_or(0);
            let prices: Vec<(i64, f64)> = m.iter().map(|(k, v)| (day(k), v / base * 100.0)).collect();
            let mut lvl = 100.0; let mut steps = vec![(day(&from), 100.0)];
            let mut sv: Vec<(String, f64)> = o.get("steps").map(String::as_str).unwrap_or("").split(';').filter_map(|x| x.split_once('=')).filter_map(|(k, v)| Some((k.trim().to_string(), v.trim().parse::<f64>().ok()?))).collect();
            sv.sort_by(|a, b| a.0.cmp(&b.0));
            for (k, pct) in sv.iter().filter(|(k, _)| k.as_str() > from.as_str()) { lvl *= 1.0 + pct / 100.0; steps.push((day(k), lvl)); }
            let lv = |d: i64| steps.iter().filter(|s| s.0 <= d).last().map(|s| s.1).unwrap_or(100.0);
            csv = format!("month,prices,check\n{}", m.iter().map(|(k, v)| format!("{k},{:.2},{:.2}\n", v / base * 100.0, lv(day(k)))).collect::<String>());
            let y0: i32 = from[..4].parse().unwrap_or(2000); let y1: i32 = m.last().map(|x| x.0[..4].parse().unwrap_or(y0)).unwrap_or(y0);
            let every = if y1 - y0 > 12 { 5 } else { 1 };
            let ticks: Vec<(i64, String)> = (y0..=y1).filter(|y| (y - y0) % every == 0 && format!("{y}-01").as_str() >= from.as_str()).map(|y| (day(&format!("{y}-01")), y.to_string())).collect();
            let names = o.get("names").cloned().unwrap_or("Prices|Check".into());
            let (a, b) = names.split_once('|').unwrap_or(("Prices", "Check"));
            viz::lagsteps(&prices, &steps, &ticks, (a, b), &title)
        }
        "afterhike" => {
            // 인상기 뒤 근원물가: 이 명령의 csv가 물가 지수(월), --cycles "YYYY-MM|YYYY-MM;…"(첫 인상 달|마지막 인상 달, 끝이 비면 진행 중),
            // --groups "이름|1967,1972;이름|1994"(줄 순서와 묶음 머리), --window 정점 찾는 달 수 최대(기본 48, 다음 인상기 첫 달 전까지로 줄인다),
            // --min-rise 정점으로 칠 최소 상승(포인트, 기본 1), --span 가로축 달 수(기본 60), --names "올린 기간,정점,돌아옴"
            let window = opt_f(o, "window", 48.0) as i64;
            let span = opt_f(o, "span", 60.0);
            let min_rise = opt_f(o, "min-rise", 1.0);
            let idx: std::collections::HashMap<String, f64> = pts.iter().map(|p| (p.date[..7].to_string(), p.value)).collect();
            let shift = |ym: &str, k: i64| -> String { let y: i64 = ym[..4].parse().unwrap_or(0); let m: i64 = ym[5..7].parse().unwrap_or(1); let n = y * 12 + (m - 1) + k; format!("{:04}-{:02}", n.div_euclid(12), n.rem_euclid(12) + 1) };
            let yoy = |ym: &str| -> Option<f64> { Some((idx.get(ym)? / idx.get(&shift(ym, -12))? - 1.0) * 100.0) };
            let last = pts.last().map(|p| p.date[..7].to_string()).unwrap_or_default();
            let months = |a: &str, z: &str| -> i64 { let f = |s: &str| s[..4].parse::<i64>().unwrap_or(0) * 12 + s[5..7].parse::<i64>().unwrap_or(1); f(z) - f(a) };
            let cycles: Vec<(String, String)> = o.get("cycles").ok_or("--cycles 가 필요")?.split(';').filter(|c| !c.is_empty()).map(|c| { let (a, z) = c.split_once('|').unwrap_or((c, "")); (a.to_string(), z.to_string()) }).collect();
            let mut byname: std::collections::HashMap<String, viz::HikeRow> = std::collections::HashMap::new();
            let mut out = String::from("cycle,first_hike,last_hike,core_at_first,highest,highest_month,rose,peak,back_month,now\n");
            for (k, (a, z)) in cycles.iter().enumerate() {
                let ongoing = z.is_empty();
                let end = if ongoing { months(a, &last) } else { months(a, z) };
                let w = cycles.get(k + 1).map_or(window, |(na, _)| window.min(months(a, na) - 1));
                let c0 = yoy(a);
                let hi = (0..=w).filter_map(|j| yoy(&shift(a, j)).map(|v| (j as f64, v))).fold(None, |acc: Option<(f64, f64)>, p| match acc { Some(q) if q.1 >= p.1 => Some(q), _ => Some(p) });
                let peak = match (hi, c0) { (Some(h), Some(c)) if !ongoing && h.1 - c >= min_rise => Some(h), _ => None };
                let back = match (peak, c0) { (Some((pm, _)), Some(c0)) => ((pm as i64 + 1)..=span as i64).find(|j| yoy(&shift(a, *j)).map_or(false, |v| v <= c0)).map(|j| j as f64), _ => None };
                let now = if ongoing { yoy(&last) } else { None };
                let f2 = |v: Option<f64>| v.map_or(String::new(), |v| format!("{v:.2}"));
                let _ = writeln!(out, "{},{a},{z},{},{},{},{},{},{},{}", &a[..4], f2(c0), f2(hi.map(|h| h.1)), hi.map_or(String::new(), |h| format!("{}", h.0)), f2(match (hi, c0) { (Some(h), Some(c)) => Some(h.1 - c), _ => None }), peak.is_some(), back.map_or(String::new(), |b| format!("{b}")), f2(now));
                byname.insert(a[..4].to_string(), viz::HikeRow { name: a[..4].to_string(), end: end as f64, ongoing, start: c0, now, peak, back });
            }
            let mut groups: Vec<(String, Vec<viz::HikeRow>)> = Vec::new();
            match o.get("groups") {
                Some(gs) => for g in gs.split(';').filter(|g| !g.is_empty()) {
                    let (gn, list) = g.split_once('|').unwrap_or(("", g));
                    groups.push((gn.to_string(), list.split(',').filter_map(|y| byname.remove(y.trim())).collect()));
                },
                None => {}
            }
            let mut rest: Vec<viz::HikeRow> = byname.into_values().collect();
            rest.sort_by(|p, q| p.name.cmp(&q.name));
            if !rest.is_empty() { groups.push((String::new(), rest)); }
            csv = out;
            let nm: Vec<&str> = o.get("names").map(String::as_str).unwrap_or("Fed raising rates,Core inflation peak,Back to where it started").split(',').collect();
            viz::afterhike(&groups, span, (nm[0], nm.get(1).copied().unwrap_or(""), nm.get(2).copied().unwrap_or("")), &title)
        }
        "signbars" => {
            // 달마다 평균 간격 막대: 이 명령의 csv가 위 금리, --lower <csv> 아래 금리, --from, --at "YYYY-MM-DD|글자;…", --up-name/--down-name(범례)
            let from = o.get("from").and_then(|d| series::day_number(d)).unwrap_or(i64::MIN);
            let low = load_with(o.get("lower").ok_or("--lower <csv> 가 필요")?, o)?;
            let lmap: std::collections::HashMap<i64, f64> = low.iter().map(|p| (p.day, p.value)).collect();
            let mut months: Vec<(i64, String, f64)> = Vec::new();
            let mut acc: (String, i64, f64, usize) = (String::new(), 0, 0.0, 0);
            for p in pts.iter().filter(|p| p.day >= from) {
                let Some(l) = lmap.get(&p.day) else { continue };
                let ym = p.date[..7].to_string();
                if ym != acc.0 && acc.3 > 0 { months.push((acc.1, acc.0.clone(), acc.2 / acc.3 as f64)); acc = (String::new(), 0, 0.0, 0); }
                if acc.3 == 0 { acc.0 = ym; acc.1 = p.day; }
                acc.2 += p.value - l; acc.3 += 1;
            }
            if acc.3 > 0 { months.push((acc.1, acc.0.clone(), acc.2 / acc.3 as f64)); }
            let at: Vec<(i64, String)> = o.get("at").map(String::as_str).unwrap_or("").split(';').filter(|x| !x.is_empty()).filter_map(|a| {
                let (d, lab) = a.split_once('|').unwrap_or((a, ""));
                series::day_number(d).map(|n| (n, lab.to_string()))
            }).collect();
            csv = format!("month,gap\n{}", months.iter().map(|m| format!("{},{:.3}\n", m.1, m.2)).collect::<String>());
            viz::signbars(&months, &at, (o.get("up-name").map(String::as_str).unwrap_or("Above"), o.get("down-name").map(String::as_str).unwrap_or("Below")), &title)
        }
        "levelgap" => {
            // 수준과 간격 점: 이 명령의 csv가 위 금리, --lower <csv> 아래 금리, --from, --groups "YYYY-MM-DD..YYYY-MM-DD|이름;…"(끝 비우면 끝까지), --now 이름표
            let from = o.get("from").and_then(|d| series::day_number(d)).unwrap_or(i64::MIN);
            let low = load_with(o.get("lower").ok_or("--lower <csv> 가 필요")?, o)?;
            let lmap: std::collections::HashMap<i64, f64> = low.iter().map(|p| (p.day, p.value)).collect();
            let rows: Vec<(i64, f64, f64)> = pts.iter().filter(|p| p.day >= from).filter_map(|p| lmap.get(&p.day).map(|l| (p.day, p.value, p.value - l))).collect();
            let groups: Vec<(i64, i64, String)> = o.get("groups").map(String::as_str).unwrap_or("").split(';').filter(|x| !x.is_empty()).filter_map(|g| {
                let (range, name) = g.split_once('|')?;
                let (a, z) = range.split_once("..")?;
                Some((series::day_number(a).unwrap_or(i64::MIN), if z.is_empty() { i64::MAX } else { series::day_number(z)? }, name.to_string()))
            }).collect();
            csv = format!("date,upper,gap\n{}", pts.iter().filter(|p| p.day >= from).filter_map(|p| lmap.get(&p.day).map(|l| format!("{},{},{:.2}\n", p.date, p.value, p.value - l))).collect::<String>());
            viz::levelgap(&rows, &groups, o.get("now").map(String::as_str).unwrap_or("Now"), &title)
        }
        "spread" => {
            // 두 금리 사이 간격: 이 명령의 csv가 위 선, --lower <csv> 아래 선, --name/--lower-name, --from, --at "YYYY-MM-DD[|글자];…"(간격 괄호), 눈금은 연도(--every 해 간격, 기본 8)
            let from = o.get("from").and_then(|d| series::day_number(d)).unwrap_or(i64::MIN);
            let low = load_with(o.get("lower").ok_or("--lower <csv> 가 필요")?, o)?;
            let up: Vec<(i64, f64)> = pts.iter().filter(|p| p.day >= from).map(|p| (p.day, p.value)).collect();
            // --carry: 두 계열의 요일이 다르거나 아래 계열이 며칠 늦게 올라오면 위 선의 날마다 아래 계열의 마지막 값을 쓴다(HELOC 수요일 조사와 프라임)
            let low = if o.contains_key("carry") { pts.iter().filter_map(|p| { let i = low.partition_point(|q| q.day <= p.day); (i > 0).then(|| series::Point { value: low[i - 1].value, ..p.clone() }) }).collect() } else { low };
            let lw: Vec<(i64, f64)> = low.iter().filter(|p| p.day >= from).map(|p| (p.day, p.value)).collect();
            let at: Vec<(i64, String)> = o.get("at").map(String::as_str).unwrap_or("").split(';').filter(|x| !x.is_empty()).filter_map(|a| {
                let (d, lab) = a.split_once('|').unwrap_or((a, ""));
                series::day_number(d).map(|n| (n, lab.to_string()))
            }).collect();
            let every: i32 = o.get("every").and_then(|x| x.parse().ok()).unwrap_or(8);
            let mut ticks = Vec::new();
            let mut seen = std::collections::HashSet::new();
            for p in pts.iter().filter(|p| p.day >= from) {
                let yr: i32 = p.date[..4].parse().unwrap_or(0);
                if yr % every == 0 && seen.insert(yr) { ticks.push((p.day, yr.to_string())); }
            }
            let names = (o.get("name").cloned().unwrap_or("Upper".into()), o.get("lower-name").cloned().unwrap_or("Lower".into()));
            let lmap: std::collections::HashMap<i64, f64> = lw.iter().cloned().collect();
            csv = format!("date,{},{},gap\n{}", names.0, names.1, pts.iter().filter(|p| p.day >= from).filter_map(|p| lmap.get(&p.day).map(|l| format!("{},{},{l},{:.2}\n", p.date, p.value, p.value - l))).collect::<String>());
            // --csv-yearly: 저작권이 있는 주별 자료는 다시 나눠 주지 않고 우리가 낸 해 평균만 싣는다
            if o.contains_key("csv-yearly") {
                let mut by: std::collections::BTreeMap<String, (f64, f64, f64)> = Default::default();
                for p in pts.iter().filter(|p| p.day >= from) { if let Some(l) = lmap.get(&p.day) { let e = by.entry(p.date[..4].to_string()).or_default(); e.0 += p.value; e.1 += l; e.2 += 1.0; } }
                csv = format!("year,{}_average,{}_average,gap\n{}", names.0, names.1, by.iter().map(|(y, (a, b, n))| format!("{y},{:.2},{:.2},{:.2}\n", a / n, b / n, (a - b) / n)).collect::<String>());
            }
            viz::spread(&(names.0, up), &(names.1, lw), &at, &ticks, &title)
        }
        "lines" => {
            // 여러 계열 선(수준): --series "경로|이름;경로|이름" (이 명령의 csv가 첫 계열), --from --to, --mark "YYYY-MM-DD|이름", --unit usd-b(값이 십억 달러)
            let from = o.get("from").and_then(|d| series::day_number(d)).unwrap_or(i64::MIN);
            let to = o.get("to").and_then(|d| series::day_number(d)).unwrap_or(i64::MAX);
            let mut sers: Vec<(String, Vec<(i64, f64)>)> = Vec::new();
            let first_name = o.get("name").cloned().unwrap_or("Series".into());
            sers.push((first_name, pts.iter().filter(|p| p.day >= from && p.day <= to).map(|p| (p.day, p.value)).collect()));
            for spec in o.get("series").map(String::as_str).unwrap_or("").split(';').filter(|x| !x.is_empty()) {
                // 경로|이름[|bond=7|pct=12|real=cpi.csv]: 금리 계열을 만기 m년 채권 펀드 지수로(날마다 다시 값을 매김) 바꿔 그린다
                let mut parts = spec.splitn(3, '|');
                let path = parts.next().unwrap_or(spec);
                let name = parts.next().unwrap_or(path);
                let mut sp = join_paths(path)?; // 옛.csv,새.csv: 단위가 같은 계열을 그대로 잇는다(FDIC 은행 평균 2009~2021 + 2021~)
                // 경로|이름|pct=12: 지수를 n달 변화율(%)로(물가지수 → 1년 물가 상승률을 금리와 한 축에, 2026-12-07 CD 금리 역사)
                match parts.next() {
                    Some(x) if x.starts_with("bond=") => { if let Ok(m) = x[5..].parse::<f64>() { sp = bond::daily_index(&sp, m); } }
                    Some(x) if x.starts_with("pct=") => { if let Ok(n) = x[4..].parse::<usize>() { sp = series::change_over(&sp, n).into_iter().map(|p| series::Point { value: p.value * 100.0, ..p }).collect(); } }
                    // 경로|이름|real=<물가지수.csv>: 금리에서 그달 1년 물가 상승률(%)을 뺀 실질 금리(2026-12-07 CD 금리 역사 리드 그림)
                    // 경로|이름|over=<금리.csv>[,avg=13]: 다른 금리 위로 얹힌 폭(가산폭), 주별 조사의 한 주 튐은 앞 n개 평균으로(2026-12-23 카드와 HELOC의 가산폭)
                    Some(x) if x.starts_with("over=") => {
                        let (base, avg) = x[5..].split_once(",avg=").map_or((&x[5..], 1), |(b, a)| (b, a.parse().unwrap_or(1)));
                        sp = series::rolling_mean(&series::minus(&sp, &series::load(base)?), avg);
                    }
                    Some(x) if x.starts_with("real=") => { let cpi = series::change_over(&series::load(&x[5..])?, 12).into_iter().map(|p| series::Point { value: p.value * 100.0, ..p }).collect::<Vec<_>>(); sp = series::minus(&sp, &cpi); }
                    _ => {}
                }
                sers.push((name.to_string(), sp.iter().filter(|p| p.day >= from && p.day <= to).map(|p| (p.day, p.value)).collect()));
            }
            // --rebase: 계열마다 첫 값 대비 변화(%)로, 같은 날에서 출발한 주식과 채권을 한 축에 놓는다
            if o.contains_key("rebase") {
                for (_, ps) in sers.iter_mut() {
                    if let Some(&(_, v0)) = ps.first() { for p in ps.iter_mut() { p.1 = (p.1 / v0 - 1.0) * 100.0; } }
                }
            }
            csv = format!("series,date_day,value\n{}", sers.iter().flat_map(|(n, ps)| ps.iter().map(move |(d, v)| format!("{n},{d},{v}\n"))).collect::<String>());
            let mark = o.get("mark").and_then(|m| m.split_once('|')).and_then(|(d, n)| Some((series::day_number(d)?, n)));
            // 눈금: 3달마다 '월 해'
            const MON: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
            let firsts: Vec<&series::Point> = pts.iter().filter(|p| p.day >= from && p.day <= to).collect();
            let mut ticks = Vec::new();
            let mut last_m = String::new();
            for p in &firsts {
                let m = &p.date[..7];
                // 반년이 안 되는 구간은 달마다 눈금(3달마다면 눈금이 하나뿐이었다)
                let span = firsts.last().map_or(0, |l| l.day - firsts[0].day);
                // 1년 반이 넘으면 반년마다, 4년이 넘으면 해마다(3달마다면 글자가 겹쳤다, 2026-11-26 전기요금)
                let every = if to != i64::MAX && from != i64::MIN && to - from < 183 { 1 } else if span < 183 { 1 } else if span > 1460 { 12 } else if span > 548 { 6 } else { 3 };
                if m != last_m && (m[5..7].parse::<usize>().unwrap_or(1) - 1) % every == 0 { ticks.push((p.day, format!("{} {}", MON[m[5..7].parse::<usize>().unwrap_or(1) - 1], &m[2..4]))); }
                last_m = m.to_string();
            }
            let mut ticks: Vec<(i64, String)> = ticks.into_iter().map(|(d, l)| (d, l.replacen(' ', " '", 1))).collect();
            // 4년이 넘는 분기·연 자료: 달 이름 대신 해 눈금(분기 말 날짜엔 1월이 없어 눈금이 비었고, 30년이면 해마다 글자가 겹쳤다, 2026-11-29)
            let span = firsts.last().map_or(0, |p| p.day - firsts.first().map_or(0, |f| f.day));
            // 분기 말 날짜(3·6·9·12월)만 있는 자료는 반년 눈금(1·7월)이 비었다: 2년이 넘으면 해 눈금(2026-11-29 클라우드 이익 그림)
            let quarterly = firsts.iter().all(|p| matches!(&p.date[5..7], "03" | "06" | "09" | "12"));
            if span > 1460 || (quarterly && span > 730) {
                // 40년이 넘으면 10년마다(60년에 5년 눈금이면 글자가 붙었다, 2026-12-07 CD 금리 역사)
                let every = if span > 365 * 40 { 10 } else if span > 365 * 20 { 5 } else if span > 365 * 10 { 2 } else { 1 };
                let mut last_y = String::new();
                ticks = firsts.iter().filter_map(|p| {
                    let yv = &p.date[..4];
                    if yv == last_y { return None; }
                    let first = last_y.is_empty();
                    last_y = yv.to_string();
                    // 해 중간에 시작하면 첫 해 눈금은 다음 해와 겹친다(2018 중반 시작 → '2018' '2019' 붙음)
                    if first && &p.date[5..7] > "03" { return None; }
                    (yv.parse::<i64>().ok()? % every == 0).then(|| (p.day, yv.to_string()))
                }).collect();
                // 다른 계열이 첫 계열보다 뒤까지 가면(시장 CD 2013년까지 + 은행 CD 2026년까지) 그 해들의 눈금도 잇는다(2026-12-07: 눈금이 2010에서 멈췄다)
                let last_day = sers.iter().filter_map(|s| s.1.last().map(|p| p.0)).max().unwrap_or(0);
                if let Some(&(ld, ref ly)) = ticks.last() {
                    let mut y: i64 = ly.parse().unwrap_or(0) + every;
                    while let Some(d) = series::day_number(&format!("{y}-01-01")) {
                        if d > last_day || d <= ld { break; }
                        ticks.push((d, y.to_string()));
                        y += every;
                    }
                }
            }
            let colors: Vec<&str> = o.get("colors").map(|c| c.split(',').collect()).unwrap_or_default();
            // --band "YYYY-MM-DD,YYYY-MM-DD|이름": 글이 짚는 구간을 옅게 칠한다
            let band = o.get("band").and_then(|b| b.split_once('|')).and_then(|(ds, n)| { let (a, b) = ds.split_once(',')?; Some((series::day_number(a)?, series::day_number(b)?, n)) });
            if o.get("unit").map(String::as_str) == Some("pt") { viz::lines_unit(&sers, mark, &ticks, &colors, band, &title, false).replace("%</text>", "</text>") } // 금리 차(포인트): % 기호를 뺀다
            else if o.get("unit").map(String::as_str) == Some("usd-b") { viz::lines_unit(&sers, mark, &ticks, &colors, band, &title, true) }
            else if colors.is_empty() && band.is_none() { viz::lines(&sers, mark, &ticks, &title) } else { viz::lines_band(&sers, mark, &ticks, &colors, band, &title) }
        }
        "versus" => {
            // 비교 시대 정점 = 100: --rows "잣대:지금,정점,값 글자;…" --ref "Dot-com peak" (입력 csv는 쓰지 않는다)
            let rows: Vec<(String, f64, f64, String)> = o.get("rows").ok_or("--rows 가 필요")?.split(';').filter_map(|r| {
                let (n, v) = r.split_once(':')?; let mut it = v.splitn(3, ',');
                Some((n.to_string(), it.next()?.trim().parse().ok()?, it.next()?.trim().parse().ok()?, it.next().unwrap_or("").trim().to_string()))
            }).collect();
            csv = format!("measure,now,reference_peak,ratio\n{}", rows.iter().map(|r| format!("{},{},{},{}\n", r.0, r.1, r.2, r.1 / r.2)).collect::<String>());
            viz::versus(&rows, o.get("ref").map(String::as_str).unwrap_or("Peak"), &title)
        }
        "eras" => {
            // 두 시대 겹쳐 보기: --starts d1,d2 --labels a,b --years 10 --suffix % --decimals 2 (수준값, --per·--times 뒤의 값)
            let starts: Vec<String> = o.get("starts").ok_or("--starts 가 필요")?.split(',').map(String::from).collect();
            let labels: Vec<String> = o.get("labels").map(|v| v.split(',').map(String::from).collect()).unwrap_or_else(|| starts.clone());
            let years: f64 = opt_f(o, "years", 10.0);
            let lines: Vec<(String, Vec<(f64, f64)>)> = starts.iter().zip(labels.iter()).filter_map(|(d, n)| {
                let s0 = series::day_number(d)?;
                Some((n.clone(), pts.iter().filter(|p| p.day >= s0 && ((p.day - s0) as f64) / 365.25 <= years + 1e-9).map(|p| (((p.day - s0) as f64) / 365.25, p.value)).collect()))
            }).collect();
            csv = format!("era,years_from_start,value\n{}", lines.iter().flat_map(|(n, ps)| ps.iter().map(move |(a, v)| format!("{n},{a:.3},{v}\n"))).collect::<String>());
            let y0s: Vec<f64> = starts.iter().filter_map(|d| { let y: f64 = d.get(..4)?.parse().ok()?; let m: f64 = d.get(5..7)?.parse().ok()?; Some(y + (m - 1.0) / 12.0) }).collect();
            viz::eras_from(&lines, &y0s, years, o.get("suffix").map(String::as_str).unwrap_or(""), o.get("decimals").and_then(|v| v.parse().ok()).unwrap_or(1), &title)
        }
        "uses" => {
            // 돈의 출처와 쓰임: 이 명령의 csv = 영업현금, --borrow 순차입, --capex 설비투자, --buybacks 자사주, --dividends 배당(모두 같은 날짜의 4분기 합, 십억 달러), --dates 칸 날짜, --labels 칸 이름
            let at = |ps: &[series::Point], d: &str| -> Option<f64> { let n = series::day_number(d)?; ps.iter().filter(|p| p.day <= n).last().map(|p| p.value) };
            let load = |k: &str| -> Result<Vec<series::Point>, String> { series::load(o.get(k).ok_or(format!("--{k} 가 필요"))?) };
            let (bo, ca, bb, dv) = (load("borrow")?, load("capex")?, load("buybacks")?, load("dividends")?);
            let dates: Vec<String> = o.get("dates").ok_or("--dates 가 필요")?.split(',').map(String::from).collect();
            let labels: Vec<String> = o.get("labels").map(|v| v.split(',').map(String::from).collect()).unwrap_or_else(|| dates.iter().map(|d| d[..4].to_string()).collect());
            let cols: Vec<(String, f64, f64, f64, f64, f64)> = dates.iter().zip(labels.iter()).filter_map(|(d, n)| Some((n.clone(), at(&pts, d)?, at(&bo, d)?, at(&ca, d)?, at(&bb, d)?, at(&dv, d)?))).collect();
            csv = format!("period,cash_from_operations,net_borrowing,capital_spending,buybacks,dividends\n{}", cols.iter().map(|c| format!("{},{},{},{},{},{}\n", c.0, c.1, c.2, c.3, c.4, c.5)).collect::<String>());
            // --per-dollar: 영업현금 1달러 중 몇 센트(설비투자, 자사주+배당, 옆에 차입) — 독자에게 막대 쌍보다 읽기 쉽다(콜드 리드 1회차)
            if o.contains_key("per-dollar") {
                let c2: Vec<(String, f64, f64, f64, f64)> = cols.iter().map(|c| (c.0.clone(), c.1, c.2, c.3, c.4 + c.5)).collect();
                viz::dollar_with(&c2, &title, !o.contains_key("no-borrow"))
            } else { viz::uses(&cols, &title) }
        }
        "climbs" => {
            // 같은 방향 사이클마다 계단(첫 변화 전 수준에서 %p, 첫 변화부터 해): --dir up|down --since 1989 --years 3 --labels "1994,…"(없으면 시작 해)
            // 정책 금리 DFEDTARU에 --prepend DFEDTAR. 마지막 줄(지금 사이클)은 주황 'Now'. 2026-12-12 연준 금리 역사: 두 번째 인상까지 간 사이클은 모두 더 올렸다
            let up = o.get("dir").map(String::as_str) != Some("down");
            let since = o.get("since").cloned().unwrap_or_default();
            let cs: Vec<cycles::Cycle> = cycles::cycles(&pts).into_iter().filter(|c| c.up == up && c.start >= since && c.moves >= o.get("min-moves").and_then(|v| v.parse().ok()).unwrap_or(1)).collect();
            let labels: Vec<String> = o.get("labels").map(|v| v.split(',').map(String::from).collect()).unwrap_or_else(|| cs.iter().map(|c| c.start[..4].to_string()).collect());
            // --follower 옛.csv,새.csv: 정책 금리 대신 따라가는 금리(은행 평균 CD)가 첫 변화 전날에서 얼마나 움직였나를 같은 축에(2026-12-22 CD 글: 첫 석 달은 늘 조금)
            let lines: Vec<(String, Vec<(f64, f64)>)> = match o.get("follower") {
                Some(f) => {
                    let mut fl = Vec::new();
                    for x in f.split(',') { let y = series::load(x.trim())?; fl = if fl.is_empty() { y } else { series::prepend(&y, &fl) }; }
                    cs.iter().zip(labels.iter()).map(|(c, n)| (n.clone(), since_first(&fl, series::day_number(&c.start).unwrap_or(0), opt_f(o, "years", 3.0)))).collect()
                }
                None => cs.iter().zip(labels.iter()).map(|(c, n)| (n.clone(), cycles::steps(c, &pts).into_iter().map(|(t, v)| (t, if up { v } else { -v })).collect())).collect(),
            };
            csv = format!("cycle,years_from_first_move,change_points\n{}", lines.iter().flat_map(|(n, ps)| ps.iter().map(move |(t, v)| format!("{n},{t:.3},{v}\n"))).collect::<String>());
            let y0s: Vec<f64> = cs.iter().filter_map(|c| c.start[..4].parse().ok()).collect();
            if o.contains_key("follower") { viz::since_first(&lines, opt_f(o, "years", 3.0), &title) } else { viz::eras_from(&lines, &y0s, opt_f(o, "years", 3.0), o.get("suffix").map(String::as_str).unwrap_or(""), o.get("decimals").and_then(|v| v.parse().ok()).unwrap_or(2), &title) }
        }
        "arrows" => {
            // 줄마다 시작 → 끝 화살표: --rows "1952:0.0297,0.0026;…" (수준값 비율), --open "2026, so far" 아직 안 끝난 줄(회색 점선), --names "Lower,Higher", --decimals 2(정책 금리 0.25%p 단위), --unit usd-b(값이 십억 달러)
            let rows: Vec<(String, f64, f64)> = o.get("rows").ok_or("--rows 가 필요")?.split(';').filter_map(|r| { let (n, v) = r.split_once(':')?; let (a, b) = v.split_once(',')?; Some((n.to_string(), a.trim().parse().ok()?, b.trim().parse().ok()?)) }).collect();
            let open: Vec<String> = o.get("open").map(|v| v.split(';').map(String::from).collect()).unwrap_or_default();
            csv = format!("row,from,to\n{}", rows.iter().map(|r| format!("{},{},{}\n", r.0, r.1, r.2)).collect::<String>());
            let nm = o.get("names").map(String::as_str).unwrap_or("Lower,Higher");
            let (n1, n2) = nm.split_once(',').unwrap_or((nm, ""));
            viz::arrows_unit(&rows, &open, (n1, n2), &title, o.get("decimals").and_then(|v| v.parse().ok()).unwrap_or(1), o.get("unit").map(String::as_str) == Some("usd-b"))
        }
        "leadlag" => {
            // 주가·매출 꼭대기와 바닥의 시차: 줄마다 한 사이클, 가로는 매출 꼭대기에서 몇 달. --other 매출 csv [--threshold 0.2 --lookback 730 --stock-name "Stock" --other-name "Sales"]
            let rows = leadlag_rows(path, o)?;
            let mo = |d: i64| d as f64 / 30.44;
            let yr = |d: &str| d[..4].to_string();
            let vr: Vec<(String, f64, f64, Option<(f64, f64)>, Option<(f64, f64)>, Option<(f64, f64)>)> = rows.iter().map(|r| {
                let name = match &r.rev_low { Some(rl) => format!("{}-{}", yr(&r.rev_peak_date), &yr(&rl.1)[2..]), None => "Now".to_string() };
                (name, mo(r.stock_top.0 - r.rev_peak), r.stock_at_rev_peak,
                 r.stock_low.as_ref().map(|x| (mo(x.0 - r.rev_peak), x.2)), r.rev_low.as_ref().map(|x| (mo(x.0 - r.rev_peak), x.2)), r.open_now.map(|(d, f)| (mo(d - r.rev_peak), f)))
            }).collect();
            csv = String::from("cycle,stock_top_month,stock_low_month,stock_fall,revenue_low_month,revenue_fall,now_month,stock_fall_now\n");
            for v in &vr { let f = |x: Option<(f64, f64)>, i: usize| x.map(|t| format!("{:.1}", if i == 0 { t.0 } else { t.1 })).unwrap_or_default(); csv.push_str(&format!("{},{:.1},{},{},{},{},{},{}\n", v.0, v.1, f(v.3, 0), f(v.3, 1), f(v.4, 0), f(v.4, 1), f(v.5, 0), f(v.5, 1))); }
            if o.contains_key("lows") { viz::leadlag_lows(&vr, &title) } else { viz::leadlag(&vr, o.get("stock-name").map(String::as_str).unwrap_or("Stock"), o.get("other-name").map(String::as_str).unwrap_or("Sales"), &title) }
        }
        "hits" => {
            // 해마다 점 하나: 예측 방향 맞힘/틀림. hedgehog와 같은 --file --now --ahead-col --ahead --quarter, [--per-row 17 --band "2009,2019|이름"]
            let (rows, _) = forecast_rows(path, o)?;
            let ys: Vec<(i64, u8)> = rows.iter().map(|r| (r.y, match (r.base, r.then) { (Some(_), Some(_)) if r.ahead == r.now => 3, (Some(b), Some(t)) => if (r.ahead > r.now && t > b) || (r.ahead < r.now && t < b) { 0 } else { 1 }, _ => 2 })).collect();
            csv = format!("year,state\n{}", ys.iter().map(|(y, st)| format!("{y},{}\n", ["right", "wrong", "open", "no change"][*st as usize])).collect::<String>());
            let band = o.get("band").and_then(|b| b.split_once('|')).and_then(|(r, l)| { let (a, z) = r.split_once(',')?; Some((a.parse().ok()?, z.parse().ok()?, l)) });
            viz::hits(&ys, o.get("per-row").and_then(|v| v.parse().ok()).unwrap_or(12), band, &title)
        }
        "projected" => {
            // 여러 해 앞 전망의 길: 실제(월말 값) 선 위에 전망마다 '낸 날 → 해마다 전망' 꺾은선. projections와 같은 --file --actual --lower.
            // 지난 발표는 파랑, 아직 결과가 없는 마지막 발표는 검은 점선. [--latest-label "…{v}" --headline "…" --names "길,실제,마지막"]
            let mut rows = projection_rows(path, o)?;
            // --horizon n: 발표마다 n해 앞까지만 그린다(보고서마다 9해씩이면 길이 겹쳐 읽히지 않는다)
            if let Some(h) = o.get("horizon").and_then(|v| v.parse::<i64>().ok()) { rows.retain(|r| r.year - r.my <= h); }
            let from_day = rows.iter().filter_map(|r| series::day_number(&r.made)).min().unwrap_or(0);
            let mut monthly: Vec<(f64, f64)> = Vec::new();
            let mut src = pts.clone();
            if let Some(lo) = o.get("lower") {
                let low: HashMap<String, f64> = series::load(lo)?.into_iter().map(|p| (p.date, p.value)).collect();
                src.retain(|p| low.contains_key(&p.date));
                for p in src.iter_mut() { p.value = (p.value + low[&p.date]) / 2.0; }
            }
            let xd = |d: &str| -> f64 { let y: f64 = d[..4].parse().unwrap_or(0.0); let m: f64 = d[5..7].parse().unwrap_or(1.0); let dd: f64 = d[8..10].parse().unwrap_or(1.0); y + (m - 1.0) / 12.0 + (dd - 1.0) / 365.0 };
            for p in src.iter().filter(|p| p.day >= from_day) {
                match monthly.last_mut() { Some(l) if (l.0 * 12.0).floor() == (xd(&p.date) * 12.0).floor() => { l.1 = p.value; } _ => monthly.push((xd(&p.date), p.value)) }
            }
            if let Some(lp) = src.last() { monthly.push((xd(&lp.date), lp.value)); }
            let avg = o.get("actual").map(String::as_str) == Some("avg");
            let ty = |y: i64| if avg || o.contains_key("annual") { y as f64 + 0.5 } else { y as f64 + 1.0 - 1e-3 };
            let mut made: Vec<String> = rows.iter().map(|r| r.made.clone()).collect(); made.dedup();
            let mut paths: Vec<(Vec<(f64, f64)>, u8)> = Vec::new();
            csv = String::from("made,year,projected,actual,state\n");
            for m in &made {
                let rs: Vec<&PRow> = rows.iter().filter(|r| &r.made == m).collect();
                let mut line = vec![(xd(m), rs[0].now)];
                line.extend(rs.iter().map(|r| (ty(r.year), r.proj)));
                let first = rs.iter().min_by_key(|r| r.year).unwrap();
                // 마지막 발표는 아직 결과가 안 난 해가 하나라도 있으면 점선(첫 해가 이미 정해져도, 2026-12-22 보험료)
                let newest = Some(m) == made.last();
                let st = if newest && rs.iter().any(|r| r.then.is_none()) { 2u8 } else { match first.then { Some(t) => if t > first.proj + 1e-9 { 1u8 } else { 0u8 }, None => 2u8 } };
                for r in &rs { csv.push_str(&format!("{m},{},{},{},{}\n", r.year, r.proj, r.then.map(|v| v.to_string()).unwrap_or_default(), ["lower_or_equal", "higher", "open"][st as usize])); }
                paths.push((line, st));
            }
            viz::projected_unit(&monthly, &paths, o.get("latest-label").map(String::as_str).unwrap_or("Latest projection"), o.get("names").map(String::as_str).unwrap_or("Projected path,Actual,Newest projection"), o.get("headline").map(String::as_str).unwrap_or(""), o.get("unit").map(String::as_str) == Some("usd"), !o.contains_key("no-point-years"), &title)
        }
        "hedgehog" => {
            // 예측 고슴도치: 실제 분기 평균 선 위에 조사마다 '그때 값 → n분기 뒤 예상' 짧은 선. --file 예측 csv --now TBOND2 --ahead-col TBOND6 --ahead 4 [--from 1992 --latest-label "…"]
            // 방향을 맞힌 예측은 파랑, 틀린 예측은 주황, 결과가 아직 없는 마지막 예측은 검은 점선
            let (rows, ahead) = forecast_rows(path, o)?;
            let from = rows.first().map(|r| r.y).unwrap_or(0);
            let mut q: Vec<(f64, f64)> = Vec::new();
            {
                let mut acc: std::collections::BTreeMap<i64, (f64, usize)> = std::collections::BTreeMap::new();
                for p in &pts { if let (Ok(y), Ok(m)) = (p.date[..4].parse::<i64>(), p.date[5..7].parse::<i64>()) { if y >= from { let e = acc.entry(y * 4 + (m - 1) / 3).or_insert((0.0, 0)); e.0 += p.value; e.1 += 1; } } }
                for (k, (a, n)) in acc { q.push(((k / 4) as f64 + (k % 4) as f64 / 4.0 + 0.125, a / n as f64)); }
            }
            let xq = |y: i64, qq: i64| y as f64 + (qq - 1) as f64 / 4.0 + 0.125;
            let spines: Vec<(f64, f64, f64, f64, u8)> = rows.iter().map(|r| {
                // 예측이 제자리(ahead == now)면 방향 집계에서 빼고 회색(3)으로(그림 안 집계가 본문 33과 어긋났다, 2026-11-30)
                let st = match (r.base, r.then) { (Some(_), Some(_)) if r.ahead == r.now => 3, (Some(b), Some(t)) => if (r.ahead > r.now && t > b) || (r.ahead < r.now && t < b) { 0 } else { 1 }, _ => 2 };
                (xq(r.y, r.q), r.now, xq(r.y, r.q) + ahead as f64 / 4.0, r.ahead, st)
            }).collect();
            csv = format!("survey_x,now,ahead_x,ahead,state\n{}", spines.iter().map(|(a, b, c, d, e)| format!("{a},{b},{c},{d},{}\n", ["right", "wrong", "open", "no change"][*e as usize])).collect::<String>());
            {
                // --band "2009,2020|이름"
                let band = o.get("band").and_then(|b| b.split_once('|')).and_then(|(ys, l)| { let (a, b) = ys.split_once(',')?; Some((a.parse::<f64>().ok()?, b.parse::<f64>().ok()? + 1.0, l)) });
                viz::hedgehog_band(&q, &spines, o.get("latest-label").map(String::as_str).unwrap_or("Latest forecast"), band, &title)
            }
        }
        "boomfalls" => {
            // 붐 뒤 하락: --rows "Homes:-0.36,-0.2;Computers:-0.31@Dot-com,-0.15|open;…" (값 = 끝난 붐마다 꼭대기에서의 최대 하락, |open = 아직 안 끝난 붐이 있는 줄) --line -0.2 --line-label "…" (입력 csv는 쓰지 않는다)
            // 값 뒤 @이름: 글이 짚는 붐 하나에 이름(예: -0.389@Dot-com)
            let rows: Vec<(String, Vec<(f64, String)>, bool)> = o.get("rows").ok_or("--rows 가 필요")?.split(';').filter_map(|r| {
                let (n, v) = r.split_once(':')?; let (v, open) = match v.split_once('|') { Some((a, f)) => (a, f.trim() == "open"), None => (v, false) };
                Some((n.to_string(), v.split(',').filter_map(|x| { let (a, lab) = x.split_once('@').unwrap_or((x, "")); Some((a.trim().parse().ok()?, lab.trim().to_string())) }).collect(), open))
            }).collect();
            let line = opt_f(o, "line", -0.2);
            csv = format!("row,fall_from_top,label,open\n{}", rows.iter().flat_map(|(n, fs, op)| fs.iter().map(move |(f, l)| format!("{n},{f},{l},{op}\n"))).collect::<String>());
            viz::boomfalls(&rows, line, o.get("line-label").map(String::as_str).unwrap_or("A fifth below the top"), &title)
        }
        "worktime" => {
            // 품목 값을 시급으로 나눈 일한 분(path = 시급 csv): --items "Eggs (dozen)=fred_APU0000708111.csv;…" --at "1980,2019-12,2026-11"
            // YYYY = 그해 달마다 (값÷시급×60)의 평균(한 달 값보다 덜 튄다), YYYY-MM = 그 달. 그해 자료가 없으면 자료가 처음 꽉 찬 해(소고기 1984). 2026-12-16 장바구니: 물가를 빼는 대신 일한 시간으로
            let wage: std::collections::BTreeMap<String, f64> = pts.iter().map(|p| (p.date[..7].to_string(), p.value)).collect();
            let at: Vec<String> = o.get("at").ok_or("--at 가 필요")?.split(',').map(|x| x.trim().to_string()).collect();
            let mut rows: Vec<(String, Vec<f64>)> = Vec::new();
            csv = format!("item,{},first_year_used\n", at.join(","));
            for it in o.get("items").ok_or("--items 가 필요")?.split(';').filter(|x| !x.is_empty()) {
                let (name, f) = it.split_once('=').ok_or("--items 는 이름=파일")?;
                let m: Vec<(String, f64)> = series::load(f.trim())?.into_iter().filter_map(|p| { let k = p.date[..7].to_string(); wage.get(&k).map(|w| (k, p.value / w * 60.0)) }).collect();
                let year_avg = |y: i32| { let v: Vec<f64> = m.iter().filter(|x| x.0.starts_with(&format!("{y}-"))).map(|x| x.1).collect(); if v.len() == 12 { Some(v.iter().sum::<f64>() / 12.0) } else { None } };
                let mut vals = Vec::new();
                let mut used = String::new();
                for a in &at {
                    let v = if a.len() == 4 {
                        let y0: i32 = a.parse().map_err(|_| "--at 연도")?;
                        let y = (y0..=y0 + 60).find(|&y| year_avg(y).is_some()).ok_or("그해 뒤 꽉 찬 해가 없음")?;
                        if y != y0 { used = y.to_string(); }
                        year_avg(y).unwrap()
                    } else { m.iter().find(|x| &x.0 == a).map(|x| x.1).ok_or(format!("{name}: {a} 값 없음"))? };
                    vals.push(v);
                }
                csv.push_str(&format!("{name},{},{used}\n", vals.iter().map(|v| format!("{v:.2}")).collect::<Vec<_>>().join(",")));
                rows.push((if used.is_empty() { name.to_string() } else { format!("{name} ({used})") }, vals));
            }
            let marks: Vec<String> = o.get("marks").map(|m| m.split(',').map(String::from).collect()).unwrap_or(at.clone());
            viz::rowdots(&rows, &marks, "min", None, &title)
        }
        "linepaths" => {
            // 고른 날에 연 한도 몇 개를 나란히: 그 뒤 n년 금리(계단)와 그날의 고정금리(가로선), 평균. --dates "2004-06-30,2010-06-30"
            let (rows, years) = vintage_load(path, o)?;
            let ix = series::load(&o["index"])?;
            let mut panels = Vec::new();
            csv = "opened,date,rate,fixed_rate_then,average_paid\n".into();
            for d in o.get("dates").ok_or("--dates 가 필요")?.split(',') {
                let day = series::day_number(d).ok_or("--dates 는 YYYY-MM-DD")?;
                let r = rows.iter().filter(|r| r.day <= day).next_back().ok_or("그날 연 한도가 없음")?;
                let end = r.day + (years as f64 * 365.25) as i64;
                let mut steps: Vec<(f64, f64)> = Vec::new();
                for p in ix.iter().filter(|p| p.day <= end) {
                    let v = p.value + r.margin;
                    let t = ((p.day - r.day).max(0)) as f64 / 365.25;
                    if p.day <= r.day { steps = vec![(0.0, v)]; } else if (steps.last().unwrap().1 - v).abs() > 1e-9 { steps.push((t, v)); csv += &format!("{},{},{v:.2},{:.2},{:.2}\n", r.date, p.date, r.fixed, r.paid); }
                }
                let stop = (ix.last().unwrap().day.min(end) - r.day) as f64 / 365.25;
                panels.push((r.date[..4].to_string(), steps, stop, r.fixed, r.paid));
            }
            viz::linepaths(&panels, years as f64, o.get("noun").map_or("Line", |v| v), &title)
        }
        "ibond-rates" => {
            // 고시마다 새 I 본드의 첫 금리를 고정(평생)과 물가 몫(6개월마다)으로 나눈 막대
            let (m, _, _, from, to) = ibond_load(path, o)?;
            let rows: Vec<(i32, f64, f64)> = std::iter::once(from).chain(m.fixed.keys().copied().filter(|k| *k > from && *k <= to)).filter_map(|k| Some((k, m.fixed_on(k)?, m.composite(k, k)? * 100.0))).collect();
            csv = format!("set,fixed,composite\n{}", rows.iter().map(|r| format!("{},{:.2},{:.2}\n", ibond::label(r.0), r.1, r.2)).collect::<String>());
            viz::ibond_rates(&rows, &title)
        }
        "hurdle" => {
            // 산 달마다 한 점: 가로 = 산 날 아는 값(만기 국채 금리 - 고정금리), 세로 = 끝까지 든 뒤 I 본드가 국채보다 해마다 앞선 몫. --cuts 문턱 둘, --labels "글자:x,y;…"
            let (m, nominal, one, from, to) = ibond_load(path, o)?;
            let hold: i32 = o.get("hold").and_then(|v| v.parse().ok()).unwrap_or(5);
            let rows: Vec<(String, f64, f64)> = ibond::holds(&m, &nominal, &one, from, to, hold).into_iter().map(|h| (ibond::label(h.bought), h.hurdle, (h.bond - h.nominal) * 100.0)).collect();
            let cuts: Vec<f64> = o.get("cuts").map(String::as_str).unwrap_or("1.5,3").split(',').filter_map(|v| v.trim().parse().ok()).collect();
            let now = nominal.get(&to).zip(m.fixed_on(to)).map(|(y, f)| y - f);
            let labels: Vec<(String, f64, f64)> = o.get("labels").map(|v| v.split(';').filter_map(|x| x.rsplit_once(':')).filter_map(|(n, xy)| { let (a, b) = xy.split_once(',')?; Some((n.to_string(), a.trim().parse().ok()?, b.trim().parse().ok()?)) }).collect()).unwrap_or_default();
            csv = format!("bought,hurdle,bond_minus_nominal\n{}", rows.iter().map(|r| format!("{},{:.2},{:.2}\n", r.0, r.1, r.2)).collect::<String>());
            viz::hurdle(&rows, &cuts, now, &labels, &title)
        }
        "vintages" => {
            // 연 달마다: 그 뒤 n년 낸 평균 금리와 그때의 고정금리(vintage와 같은 자료·옵션), 아직 n년이 안 된 한도는 점선
            let (rows, years) = vintage_load(path, o)?;
            let mut ms: Vec<(i64, f64, f64, bool)> = Vec::new();
            let mut csv_rows = String::new();
            let mut i = 0;
            while i < rows.len() {
                let k = &rows[i].date[..7];
                let v: Vec<&vintage::Row> = rows[i..].iter().take_while(|r| &r.date[..7] == k).collect();
                let (_, _, a) = vintage::sum(&v).unwrap();
                let done = v.iter().all(|r| r.complete);
                ms.push((series::day_number(&format!("{k}-01")).unwrap_or(0), a[2], a[3], done));
                csv_rows += &format!("{k},{:.2},{:.2},{:.2},{}\n", a[1], a[2], a[3], done);
                i += v.len();
            }
            csv = format!("opened,margin_over_index,average_paid,fixed_rate_then,{years}_years_over\n{csv_rows}");
            let names: Vec<&str> = o.get("names").map_or(vec!["Line", "Fixed"], |v| v.split(',').collect());
            let every: i32 = o.get("every").and_then(|x| x.parse().ok()).unwrap_or(5);
            let (y0, y1): (i32, i32) = (rows[0].date[..4].parse().unwrap_or(1990), rows.last().unwrap().date[..4].parse().unwrap_or(2026));
            let ticks: Vec<(i64, String)> = (y0 + 1..=y1).filter(|y| y % every == 0).filter_map(|y| series::day_number(&format!("{y}-01-01")).map(|d| (d, y.to_string()))).collect();
            viz::vintages(&ms, &ticks, (names[0], names.get(1).unwrap_or(&"Fixed")), years, &title)
        }
        "floors" => {
            // 연방 최저임금(달마다, 오늘 달러: 톱니)과 일자리로 가중한 실제 바닥(해마다). 계산은 floors 명령과 같은 자료·옵션
            let (real, rows, _) = floors_load(path, o)?;
            let day = |k: &str| series::day_number(&format!("{k}-01")).unwrap_or(0);
            let from = o.get("from").map_or("1968", |v| &v[..4]);
            let fed: Vec<(i64, f64)> = real.iter().filter(|p| &p.0[..4] >= from).map(|p| (day(&p.0), p.1)).collect();
            let af: i32 = o.get("avg-from").and_then(|v| v.parse().ok()).unwrap_or(0); // 주 자료를 믿을 수 있는 해부터만 평균 선을 그린다
            let rows: Vec<floors::Row> = rows.into_iter().filter(|r| r.year >= af).collect();
            let avg: Vec<(i64, f64)> = rows.iter().map(|r| (day(&r.month), r.average_real)).collect();
            csv = format!("month,federal_real,average_real\n{}{}", real.iter().filter(|p| &p.0[..4] >= from).map(|p| format!("{},{:.2},\n", p.0, p.1)).collect::<String>(), rows.iter().map(|r| format!("{},,{:.2}\n", r.month, r.average_real)).collect::<String>());
            let names: Vec<&str> = o.get("names").map_or(vec!["Average floor", "Federal"], |v| v.split(',').collect());
            let y1 = rows.last().map_or(2026, |r| r.year);
            let ticks: Vec<(i64, String)> = (from.parse::<i32>().unwrap_or(1968)..=y1).filter(|y| y % 10 == 0).map(|y| (day(&format!("{y}-01")), y.to_string())).collect();
            viz::floors(&fed, &avg, &ticks, (names[0], names.get(1).unwrap_or(&"Federal")), &title)
        }
        "worklines" => {
            // 장바구니 값을 시급 둘 이상으로 나눈 일한 분, 달마다 선(path = 첫 시급 csv, --name 그 이름): --wages "Average wage=fred_AHETPI.csv" --items "Eggs=…;Coffee=…" --from 1980-01
            // 품목 값이 모두 있는 달만 더한다. 첫 시급이 오른 달에 눈금(--steps): 최저임금은 오를 때 뚝 떨어졌다가 묶인 동안 다시 오르는 톱니(2026-12-17 음식이 싸졌나)
            let from = o.get("from").cloned().unwrap_or_default();
            let items: Vec<(String, std::collections::BTreeMap<String, f64>)> = o.get("items").ok_or("--items 가 필요")?.split(';').filter(|x| !x.is_empty())
                .map(|it| -> Result<(String, std::collections::BTreeMap<String, f64>), String> { let (n, f) = it.split_once('=').ok_or("--items 는 이름=파일")?; Ok((n.to_string(), series::load(f.trim())?.into_iter().map(|p| (p.date[..7].to_string(), p.value)).collect())) })
                .collect::<Result<_, String>>()?;
            let basket: std::collections::BTreeMap<String, f64> = items[0].1.keys().filter(|k| k.as_str() >= from.as_str())
                .filter_map(|k| { let v: Option<f64> = items.iter().map(|(_, m)| m.get(k)).sum(); v.map(|v| (k.clone(), v)) }).collect();
            let mut wages: Vec<(String, std::collections::BTreeMap<String, f64>)> = vec![(o.get("name").cloned().unwrap_or("Wage".into()), pts.iter().map(|p| (p.date[..7].to_string(), p.value)).collect())];
            // 이름=파일[|weekly]: weekly면 주급 ÷ 40시간. 분기 자료(CPS 주급 분위)는 다음 두 달을 같은 값으로 채운다(달마다 끊기지 않게)
            for spec in o.get("wages").map(String::as_str).unwrap_or("").split(';').filter(|x| !x.is_empty()) {
                let (n, rest) = spec.split_once('=').ok_or("--wages 는 이름=파일")?;
                let (f, weekly) = match rest.split_once('|') { Some((f, w)) => (f, w.trim() == "weekly"), None => (rest, false) };
                let mut m: std::collections::BTreeMap<String, f64> = series::load(f.trim())?.into_iter().map(|p| (p.date[..7].to_string(), if weekly { p.value / 40.0 } else { p.value })).collect();
                let fill: Vec<(String, f64)> = m.iter().flat_map(|(k, v)| { let (y, mo): (i32, i32) = (k[..4].parse().unwrap_or(0), k[5..7].parse().unwrap_or(1)); (1..=2).map(move |a| { let t = y * 12 + mo - 1 + a; (format!("{}-{:02}", t / 12, t % 12 + 1), *v) }) }).collect();
                for (k, v) in fill { m.entry(k).or_insert(v); }
                wages.push((n.to_string(), m));
            }
            let day = |k: &str| series::day_number(&format!("{k}-01")).unwrap_or(0);
            let sers: Vec<(String, Vec<(i64, f64)>)> = wages.iter().map(|(n, w)| (n.clone(), basket.iter().filter_map(|(k, b)| w.get(k).map(|wv| (day(k), b / wv * 60.0))).collect())).collect();
            let steps: Vec<(i64, f64)> = if o.contains_key("steps") {
                let w0 = &wages[0].1; let mut prev: Option<f64> = None; let mut out = Vec::new();
                for (k, v) in w0.iter().filter(|(k, _)| k.as_str() >= from.as_str()) { if let Some(pv) = prev { if *v > pv + 1e-9 { out.push((day(k), *v)); } } prev = Some(*v); }
                out
            } else { Vec::new() };
            csv = format!("series,month,minutes\n{}", wages.iter().map(|(n, w)| basket.iter().filter_map(|(k, b)| w.get(k).map(|wv| format!("{n},{k},{:.2}\n", b / wv * 60.0))).collect::<String>()).collect::<String>());
            let y0: i32 = basket.keys().next().map(|k| k[..4].parse().unwrap_or(1980)).unwrap_or(1980);
            let y1: i32 = basket.keys().last().map(|k| k[..4].parse().unwrap_or(2026)).unwrap_or(2026);
            let ticks: Vec<(i64, String)> = (y0..=y1).filter(|y| y % 10 == 0).map(|y| (day(&format!("{y}-01")), y.to_string())).collect();
            let band = o.get("band").and_then(|b| b.split_once('|')).map(|(d, n)| (day(d), n.to_string()));
            viz::worklines(&sers, &steps, &ticks, band.as_ref().map(|(d, n)| (*d, n.as_str())), &title)
        }
        "rowdots" => {
            // 줄마다 이름과 값들: --rows "Computers:-0.093,0.097,-0.007;Toys:…" --marks "Usual year,This year,Holiday dip" [--unit pt: 값이 %p, --unit yr: 값이 년, --unit level: 수준값(물가 상승률처럼 + 부호 없이), --line "2|Median": 기준 점선] (입력 csv는 쓰지 않는다)
            let rows: Vec<(String, Vec<f64>)> = o.get("rows").ok_or("--rows 가 필요")?.split(';').filter_map(|r| r.split_once(':')).map(|(n, v)| (n.to_string(), v.split(',').filter_map(|x| x.trim().parse().ok()).collect())).collect();
            let marks: Vec<String> = o.get("marks").map(|m| m.split(',').map(String::from).collect()).unwrap_or_default();
            csv = format!("row,{}\n{}", marks.join(","), rows.iter().map(|(n, v)| format!("{n},{}\n", v.iter().map(|x| format!("{x}")).collect::<Vec<_>>().join(","))).collect::<String>());
            {
                let line = o.get("line").and_then(|v| v.split_once('|')).and_then(|(a, b)| Some((a.parse::<f64>().ok()?, b)));
                viz::rowdots(&rows, &marks, o.get("unit").map_or("", |u| u.trim()), line, &title)
            }
        }
        "intrayear" => {
            // 해마다: 그해 최고 종가에서 그 뒤 최저 종가까지(그해 안), 전해 마지막 종가 대비 그해 등락(첫해는 첫 종가 대비). --line 0.10
            let line = opt_f(o, "line", 0.10);
            let mut rows: Vec<(i32, f64, f64)> = Vec::new();
            let mut prev_close: Option<f64> = None;
            let mut i = 0;
            while i < pts.len() {
                let yr: i32 = pts[i].date[..4].parse().unwrap_or(0);
                let mut j = i;
                while j < pts.len() && pts[j].date[..4].parse::<i32>().unwrap_or(0) == yr { j += 1; }
                let (mut hi, mut dd) = (f64::MIN, 0.0_f64);
                for p in &pts[i..j] { hi = hi.max(p.value); dd = dd.min(p.value / hi - 1.0); }
                let base = prev_close.unwrap_or(pts[i].value);
                rows.push((yr, dd, pts[j - 1].value / base - 1.0));
                prev_close = Some(pts[j - 1].value);
                i = j;
            }
            csv = format!("year,intra_year_drop,year_change\n{}", rows.iter().map(|r| format!("{},{:.4},{:.4}\n", r.0, r.1, r.2)).collect::<String>());
            viz::intrayear(&rows, line, &title)
        }
        "ladder" => {
            // ladder 명령과 같은 셈: 깊이마다 지난 하락 중 그만큼 간 수, 지금 하락이 이미 지난 깊이는 파랑(--labels "Fell 5% or more,10%,…")
            let (depths, rungs, n, open) = ladder_rows(&pts, o);
            let worst = open.as_ref().map_or(0.0, |e| -e.low);
            let labels: Vec<String> = o.get("labels").map(|v| v.split(',').map(String::from).collect()).unwrap_or_default();
            let rows: Vec<(String, usize, bool)> = rungs.iter().enumerate().map(|(k, r)| (labels.get(k).cloned().unwrap_or_else(|| format!("{:.0}% or more", depths[k] * 100.0)), r.reached, worst >= r.depth - 1e-12)).collect();
            csv = format!("depth,reached,completed\n{}", rungs.iter().map(|r| format!("{},{},{n}\n", r.depth, r.reached)).collect::<String>());
            viz::ladder(&rows, n, &title)
        }
        "lights" => {
            // 경보 기간 그림: 신호마다 한 줄, 켜진 달을 칠하고 침체 달은 음영(--signals는 together와 같다, --labels "a,b,c", --from YYYY-MM)
            // "곡선은 한번 켜지면 몇 년 켜져 있어 다른 하나만 켜져도 짝이 된다"를 줄로 보이게(B5)
            let (sigs, _) = parse_signals(o)?;
            let labels: Vec<String> = o.get("labels").map(|v| v.split(',').map(String::from).collect()).unwrap_or_default();
            let maps: Vec<std::collections::BTreeMap<String, bool>> = sigs.iter().map(together::on_months).collect();
            let from = o.get("from").cloned().unwrap_or_else(|| maps.iter().filter_map(|m| m.keys().next().cloned()).max().unwrap_or_default());
            let to = maps.iter().filter_map(|m| m.keys().last().cloned()).max().unwrap_or_default();
            let rec: Vec<String> = pts.iter().filter(|p| p.value >= 0.5).map(|p| p.date[..7].to_string()).filter(|m| *m >= from && *m <= to).collect();
            let rows: Vec<(String, Vec<String>)> = maps.iter().enumerate().map(|(k, m)| (labels.get(k).cloned().unwrap_or(format!("Signal {}", k + 1)),
                m.iter().filter(|(mo, on)| **on && **mo >= from).map(|(mo, _)| mo.clone()).collect())).collect();
            csv = format!("signal,month_on\n{}", rows.iter().flat_map(|(n, ms)| ms.iter().map(move |m| format!("{n},{m}\n"))).collect::<String>());
            viz::lights(&rows, &rec, &from, &to, &title)
        }
        "breadth" => {
            // breadth 명령과 같은 셈: 맨 위 '지금' 줄, 그 아래 침체마다 시작 달과 3달 뒤에 꺾인 지표 수(--names-legend "a,b")
            let (names, rows) = breadth_rows(o)?;
            let idx: std::collections::HashMap<&str, usize> = rows.iter().enumerate().map(|(k, r)| (r.0.as_str(), k)).collect();
            let mut r: Vec<(String, usize, Option<usize>, bool)> = vec![(o.get("now").cloned().unwrap_or_else(|| "Now".into()), rows.last().unwrap().1, None, true)];
            for m in breadth::starts(&pts).iter().rev() {
                if let Some(&k) = idx.get(m.as_str()) { r.push((m[..4].to_string(), rows[k].1, rows.get(k + 3).map(|x| x.1), false)); }
            }
            csv = format!("row,count_at_start,count_3m_later\n{}", r.iter().map(|x| format!("{},{},{}\n", x.0, x.1, x.2.map_or(String::new(), |v| v.to_string()))).collect::<String>());
            let lg: Vec<String> = o.get("legend").map(|v| v.split(',').map(String::from).collect()).unwrap_or(vec!["At the start".into(), "Three months in".into()]);
            viz::breadth(&r, names.len(), [&lg[0], lg.get(1).map(String::as_str).unwrap_or("")], &title)
        }
        "catchup" => {
            // 하락마다: 시작 해·금리, '금리 그대로' 경로를 다시 넘기까지 해(진행 중이면 지금까지), 그 금리 액면 채권 듀레이션
            let m: f64 = o.get("bond-return").and_then(|v| v.parse().ok()).ok_or("--bond-return <만기 년> 이 필요")?;
            let rates = series::load(o.get("rates").ok_or("--rates <금리 csv> 가 필요")?)?;
            let idx: Vec<f64> = pts.iter().map(|p| p.value).collect();
            let rows: Vec<(String, f64, f64, bool)> = episodes::drawdowns(&pts, opt_f(o, "threshold", 0.05)).iter().filter_map(|e| {
                let i = pts.iter().position(|p| p.date == e.peak)?;
                let r = rates.iter().filter(|p| p.day <= pts[i].day).last()?.value / 100.0;
                let (yrs, done) = match bond::catchup(&idx, i, r) { Some(k) => (k as f64 / 12.0, true), None => ((idx.len() - 1 - i) as f64 / 12.0, false) };
                Some((format!("{} · {:.1}%", &e.peak[..4], r * 100.0), yrs, bond::par_duration(r, m), done))
            }).collect();
            viz::catchup(&rows, &title)
        }
        "dots" => {
            let eps = episodes::drawdowns(&pts, opt_f(o, "threshold", 0.10));
            let items: Vec<(i64, f64, bool)> = eps.iter().map(|e| (series::day_number(&e.peak).unwrap(), e.low, e.recovered.is_none())).collect();
            // 가장 깊었던 둘에 해와 깊이(--marks n, 기본 2)
            let mut deep: Vec<&episodes::Episode> = eps.iter().filter(|e| e.recovered.is_some()).collect();
            deep.sort_by(|a, b| a.low.partial_cmp(&b.low).unwrap());
            let n: usize = o.get("marks").and_then(|v| v.parse().ok()).unwrap_or(2);
            let marks: Vec<(i64, f64, String)> = deep.iter().take(n).map(|e| (series::day_number(&e.peak).unwrap(), e.low, e.peak[..4].to_string())).collect();
            viz::dots(&items, opt_f(o, "deep", 0.20), &pts[0].date[..4], &pts.last().unwrap().date[..4], &title, &marks)
        }
        "response" => {
            let fol = series::load(o.get("follower").ok_or("--follower <csv> 가 필요")?)?;
            let (w, th) = (o.get("window").and_then(|v| v.parse().ok()).unwrap_or(63), opt_f(o, "threshold", 0.20));
            let weeks: i64 = o.get("weeks").and_then(|v| v.parse().ok()).unwrap_or(20);
            let offsets: Vec<i64> = (0..=weeks).map(|k| k * 7).collect();
            let start = fol[0].day;
            let path = |evs: Vec<(usize, usize, f64)>| -> Vec<Vec<f64>> {
                evs.into_iter().filter(|e| pts[e.1].day >= start).map(|(_, ext, _)| {
                    offsets.iter().map(|d| if *d == 0 { 0.0 } else { forward::after(&fol, pts[ext].day, *d).unwrap_or(f64::NAN) }).collect()
                }).collect()
            };
            let groups = vec![
                (o.get("up-label").cloned().unwrap_or("After big jumps".into()), "#eb6834", path(episodes::spikes(&pts, w, th))),
                (o.get("down-label").cloned().unwrap_or("After big drops".into()), "#2563eb", path(episodes::drops(&pts, w, th))),
            ];
            viz::response(&groups, &offsets, &title, !o.contains_key("no-end-values"))
        }
        "fan" => {
            // 사건 날짜들 뒤의 경로를 중앙값 선 + 사분위 띠로(강조할 '지금'이 없는 참조군 그림, 예: 중간선거 13번)
            let weeks: i64 = o.get("weeks").and_then(|v| v.parse().ok()).unwrap_or(26);
            let offsets: Vec<i64> = (0..=weeks).map(|k| k * 7).collect();
            let starts: Vec<i64> = o.get("dates").ok_or("--dates 가 필요")?.split(',').filter_map(series::day_number).collect();
            let paths: Vec<Vec<f64>> = starts.iter().map(|&d0| offsets.iter().map(|d| if *d == 0 { 0.0 } else { forward::after(&pts, d0, *d).unwrap_or(f64::NAN) }).collect()).collect();
            let mut groups = vec![(o.get("label").cloned().unwrap_or("Events".into()), "#2563eb", paths)];
            if o.contains_key("base") {
                // 기저율: 21번째 점마다 시작한 아무 구간(같은 길이)의 경로(A5: 평소와 견준다)
                let any: Vec<Vec<f64>> = pts.iter().step_by(21).filter(|p| p.day + offsets[offsets.len() - 1] <= pts[pts.len() - 1].day)
                    .map(|p| offsets.iter().map(|d| if *d == 0 { 0.0 } else { forward::after(&pts, p.day, *d).unwrap_or(f64::NAN) }).collect()).collect();
                groups.insert(0, (o.get("base-label").cloned().unwrap_or("Any time".into()), "#94a3b8", any));
            }
            viz::response(&groups, &offsets, &title, !o.contains_key("no-end-values"))
        }
        "cases" => {
            // 사건마다 한 줄: 도중 최저점(첫 시점까지)·첫 시점·둘째 시점, 세로선은 첫 시점의 기저율 중앙값
            // --rows "이름:도중최저:첫값:둘째값;…" 여러 계열의 사례(예: 대형 상장 9곳)를 엔진 events 결과로 받아 한 그림에
            if let Some(r) = o.get("rows") {
                let rows: Vec<(String, f64, f64, Option<f64>)> = r.split(';').filter_map(|x| {
                    let p: Vec<&str> = x.split(':').collect();
                    Some((p.first()?.to_string(), p.get(1)?.parse().ok()?, p.get(2)?.parse().ok()?, p.get(3).and_then(|v| v.parse().ok())))
                }).collect();
                let names: Vec<&str> = o.get("names").map(|v| v.split(',').collect()).unwrap_or(vec!["Worst dip", "6 months", "1 year"]);
                csv = format!("case,worst,first,second\n{}", rows.iter().map(|r| format!("{},{},{},{}\n", r.0, r.1, r.2, r.3.map(|v| v.to_string()).unwrap_or_default())).collect::<String>());
                let svg = viz::cases(&rows, o.get("base").and_then(|v| v.parse().ok()).unwrap_or(f64::NAN), [names[0], names[1], names.get(2).copied().unwrap_or("")], &title);
                let out = o.get("out").ok_or("--out <svg 파일> 이 필요")?;
                std::fs::write(out, &svg).map_err(|e| format!("{out}: {e}"))?;
                if let Some(stem) = out.strip_suffix(".svg") { std::fs::write(format!("{stem}.csv"), &csv).map_err(|e| e.to_string())?; }
                return Ok(format!("{{\"frame\":\"cases\",\"out\":{},\"bytes\":{}}}", s(out), svg.len()));
            }
            let dates: Vec<&str> = o.get("dates").ok_or("--dates 가 필요")?.split(',').collect();
            let hz = list(o, "forward", vec![182, 365]);
            let (h1, h2) = (hz[0], *hz.get(1).unwrap_or(&hz[0]));
            let rows: Vec<(String, f64, f64, Option<f64>)> = dates.iter().filter_map(|d| {
                let e = series::day_number(d)?;
                Some((d[..4].to_string(), forward::worst(&pts, e, h1)?, forward::after(&pts, e, h1)?, forward::after(&pts, e, h2)))
            }).collect();
            let base = events::study(&pts, &[pts[0].day], &[h1], false)[0].base_median.unwrap_or(0.0);
            let names: Vec<&str> = o.get("names").map(|v| v.split(',').collect()).unwrap_or(vec!["Worst dip", "6 months", "1 year"]);
            csv = format!("case,worst_along_way,change_{h1}d,change_{h2}d\n{}", rows.iter().map(|r| format!("{},{:.4},{:.4},{}\n", r.0, r.1, r.2, r.3.map(|v| format!("{v:.4}")).unwrap_or_default())).collect::<String>());
            viz::cases(&rows, base, [names[0], names[1], names[2]], &title)
        }
        "during" => {
            // 다른 계열이 빠진 구간마다 한 줄: 그 계열의 하락(주황)과 이 계열의 변화(파랑), 세로 점선은 이 계열 변화의 중앙값
            let rows = during_rows(&pts, o)?;
            let ch: Vec<f64> = rows.iter().map(|r| r.2).collect();
            let names: Vec<&str> = o.get("names").map(|v| v.split(',').collect()).unwrap_or(vec!["Stocks", "Gold", ""]);
            csv = format!("start_year,other_series_fall,this_series_change\n{}", rows.iter().map(|r| format!("{},{:.4},{:.4}\n", r.0, r.1, r.2)).collect::<String>());
            let r: Vec<(String, f64, f64, Option<f64>)> = rows.into_iter().map(|(y, f, c)| (y, f, c, None)).collect();
            viz::cases(&r, stats::median(&ch).unwrap_or(0.0), [names[0], names[1], names.get(2).copied().unwrap_or("")], &title)
        }
        "pictogram" => {
            // --groups "이름:칠할 수:전체 수:큰 글씨,…" (값은 엔진·패키지 계산에서 온 것을 넣는다. 계열은 쓰지 않는다)
            let g: Vec<(String, usize, usize, String)> = o.get("groups").ok_or("--groups 가 필요")?.split(',').filter_map(|x| {
                let p: Vec<&str> = x.split(':').collect();
                Some((p.first()?.to_string(), p.get(1)?.parse().ok()?, p.get(2)?.parse().ok()?, p.get(3).unwrap_or(&"").to_string()))
            }).collect();
            csv = format!("group,filled,total\n{}", g.iter().map(|x| format!("{},{},{}\n", x.0, x.1, x.2)).collect::<String>());
            viz::pictogram(&g, &title)
        }
        "spells" => {
            // --threshold x [--min-days 180]: 기준 이상 구간을 띠로, 길이 글자(spells 명령과 같은 구간)
            let th: f64 = o.get("threshold").and_then(|v| v.parse().ok()).ok_or("--threshold 가 필요")?;
            let md: i64 = o.get("min-days").and_then(|v| v.parse().ok()).unwrap_or(180);
            // --now 0.29 --now-label "At this week's rate": 마지막 자료 뒤 오늘 추정 점
            let now = o.get("now").and_then(|v| v.parse().ok()).map(|v: f64| (v, o.get("now-label").map(String::as_str).unwrap_or("Now")));
            if let Some((v, _)) = now { csv.push_str(&format!("now,{v}\n")); }
            viz::spells(&pts, th, md, now, &title)
        }
        "layers" => {
            // 시점마다 전체(이 계열) = --parts 계열들(쉼표, 그날 이전 가장 가까운 값) + 나머지. --dates, --labels, --names(몫 이름들, 끝은 나머지 이름)
            let parts: Vec<Vec<series::Point>> = o.get("parts").ok_or("--parts a.csv,b.csv 가 필요")?.split(',').map(series::load).collect::<Result<_, _>>()?;
            let at = |s: &[series::Point], d: i64| s.iter().filter(|p| p.day <= d).last().map(|p| p.value);
            let dates: Vec<&str> = o.get("dates").ok_or("--dates 가 필요")?.split(',').collect();
            let labels: Vec<String> = o.get("labels").map(|v| v.split(',').map(String::from).collect()).unwrap_or_default();
            let rows: Vec<(String, Vec<f64>)> = dates.iter().enumerate().filter_map(|(k, d)| {
                let day = series::day_number(d)?;
                let total = at(&pts, day)?;
                let mut v: Vec<f64> = parts.iter().map(|s| at(s, day)).collect::<Option<_>>()?;
                let rest = total - v.iter().sum::<f64>();
                v.push(rest);
                Some((labels.get(k).cloned().unwrap_or(d[..4].to_string()), v))
            }).collect();
            let names: Vec<String> = o.get("names").map(|v| v.split(',').map(String::from).collect()).unwrap_or_default();
            csv = format!("row,{},total\n{}", (0..=parts.len()).map(|k| names.get(k).cloned().unwrap_or(format!("part{k}"))).collect::<Vec<_>>().join(","),
                rows.iter().map(|r| format!("{},{},{:.3}\n", r.0, r.1.iter().map(|x| format!("{x:.3}")).collect::<Vec<_>>().join(","), r.1.iter().sum::<f64>())).collect::<String>());
            viz::layers(&rows, &names, &title)
        }
        "stack" => {
            // 시점마다 전체(이 계열) = 바탕(--base 계열, 그날 이전 가장 가까운 값) + 나머지. --dates 시점들, --labels 줄 이름
            let base = series::load(o.get("base").ok_or("--base <csv> 가 필요")?)?;
            let at = |s: &[series::Point], d: i64| s.iter().filter(|p| p.day <= d).last().map(|p| p.value);
            let dates: Vec<&str> = o.get("dates").ok_or("--dates 가 필요")?.split(',').collect();
            let labels: Vec<String> = o.get("labels").map(|v| v.split(',').map(String::from).collect()).unwrap_or_default();
            let rows: Vec<(String, f64, f64)> = dates.iter().enumerate().filter_map(|(k, d)| {
                let day = series::day_number(d)?;
                // --window n: 바탕을 그날 전 n일 평균으로(--minus-window와 같은 뜻, 주간 조사값)
                let b = match o.get("window").and_then(|v| v.parse::<i64>().ok()) {
                    Some(n) => series::minus_window(&[series::Point { date: d.to_string(), day, value: 0.0 }], &base, n).first().map(|p| -p.value)?,
                    None => at(&base, day)?,
                };
                let t = at(&pts, day)?;
                Some((labels.get(k).cloned().unwrap_or(d[..7].to_string()), b, t - b))
            }).collect();
            let names: Vec<&str> = o.get("names").map(|v| v.split(',').collect()).unwrap_or(vec!["Base", "Gap"]);
            csv = format!("row,base,gap,total\n{}", rows.iter().map(|r| format!("{},{:.3},{:.3},{:.3}\n", r.0, r.1, r.2, r.1 + r.2)).collect::<String>());
            viz::stack(&rows, o.get("typical").and_then(|v| v.parse().ok()), [names[0], names.get(1).copied().unwrap_or("Gap")], &title)
        }
        "grid" => {
            // 마지막 집값(이 계열)에 집값 변화를 곱하고 금리마다 월 상환액 / 마지막 연 소득의 1/12. --now-rate: 지금 금리 줄의 0% 칸에 테두리
            let inc = series::load(o.get("rate-income").ok_or("--rate-income <소득 csv> 가 필요")?)?.last().ok_or("소득 자료 없음")?.value;
            let price = pts.last().ok_or("자료 없음")?.value;
            let fl = |k: &str| -> Result<Vec<f64>, String> { o.get(k).ok_or(format!("--{k} 가 필요"))?.split(',').map(|v| v.parse::<f64>().map_err(|e| e.to_string())).collect() };
            let (rates, changes) = (fl("rates")?, fl("changes")?);
            let down = opt_f(o, "down", 0.2);
            let cells: Vec<Vec<f64>> = rates.iter().map(|r| changes.iter().map(|c| {
                let loan = price * (1.0 + c) * (1.0 - down);
                let m = r / 1200.0;
                loan * m / (1.0 - (1.0 + m).powf(-360.0)) / (inc / 12.0)
            }).collect()).collect();
            let now = o.get("now-rate").and_then(|v| v.parse::<f64>().ok()).and_then(|nr| Some((rates.iter().position(|r| (r - nr).abs() < 1e-9)?, changes.iter().position(|c| c.abs() < 1e-9)?)));
            csv = format!("rate,{}\n{}", changes.iter().map(|c| format!("{c}")).collect::<Vec<_>>().join(","),
                          rates.iter().zip(&cells).map(|(r, row)| format!("{r},{}\n", row.iter().map(|v| format!("{v:.4}")).collect::<Vec<_>>().join(","))).collect::<String>());
            viz::grid(&rates, &changes, &cells, opt_f(o, "line", 0.30), now, &title)
        }
        "breakeven" => {
            // 채권 펀드 손익분기(bond 명령과 같은 계산): --funds "이름:듀레이션,…" --yield 4.86 --jump 0.24 [--start 10000 --years 20]
            let (y0, dy, years, start) = (opt_f(o, "yield", 0.0) / 100.0, opt_f(o, "jump", 0.0) / 100.0, opt_f(o, "years", 10.0), opt_f(o, "start", 10000.0));
            let mut rows = vec![];
            for spec in o.get("funds").ok_or("--funds \"이름:듀레이션,…\"")?.split(',') {
                let (name, d) = spec.rsplit_once(':').ok_or("--funds 항목은 이름:듀레이션")?;
                let d: f64 = d.parse().map_err(|_| "듀레이션은 숫자")?;
                let pts: Vec<(f64, f64)> = (0..=(years * 12.0) as usize).map(|k| { let t = k as f64 / 12.0; let (a, j) = bond::values(d, 0.0, y0, dy, t); (t, (j - a) * start) }).collect();
                rows.push((name.to_string(), bond::breakeven(d, 0.0, y0, dy), pts));
            }
            csv = format!("fund,years,ahead_of_unchanged\n{}", rows.iter().flat_map(|(n, _, p)| p.iter().filter(|q| (q.0 * 12.0).round() as usize % 12 == 0).map(move |q| format!("{n},{:.0},{:.2}\n", q.0, q.1))).collect::<String>());
            viz::breakeven(&rows, o.get("note").map(String::as_str).unwrap_or(""), &title)
        }
        "season" => {
            // 품목별 기준 달 대비 계절 변화(추세 제거, seasonal --detrend와 같은 계산): --rows "이름:csv,이름:csv" --base 10 --ahead 4 --cols "Nov.,Dec.,Jan.,Feb."
            let base: i64 = o.get("base").and_then(|v| v.parse().ok()).unwrap_or(10);
            let ahead: i64 = o.get("ahead").and_then(|v| v.parse().ok()).unwrap_or(4);
            let cols: Vec<&str> = o.get("cols").map(|v| v.split(',').collect()).unwrap_or_default();
            let mut rows = vec![];
            for spec in o.get("rows").ok_or("--rows \"이름:csv,…\"")?.split(',') {
                let (name, file) = spec.rsplit_once(':').ok_or("--rows 항목은 이름:csv")?;
                let d = seasonal::detrended(&monthly_avg(&series::load(file)?));
                rows.push((name.to_string(), seasonal::from_base(&d, base, ahead).iter().map(|r| 100.0 * r.1).collect::<Vec<f64>>()));
            }
            csv = format!("item,{}\n{}", cols.join(","), rows.iter().map(|(n, v)| format!("{n},{}\n", v.iter().map(|x| format!("{x:.2}")).collect::<Vec<_>>().join(","))).collect::<String>());
            viz::season(&rows, &cols, o.get("note").map(String::as_str).unwrap_or(""), &title)
        }
        "swing" => {
            // 품목마다 12달의 추세 대비 몫(seasonal --detrend --profile)을 한 줄에: 가장 싼 달과 가장 비싼 달, 폭이 큰 품목부터
            // --rows "이름:csv,이름:csv" --note "…"
            let mut rows = vec![];
            for spec in o.get("rows").ok_or("--rows \"이름:csv,…\"")?.split(',') {
                let (name, file) = spec.rsplit_once(':').ok_or("--rows 항목은 이름:csv")?;
                // --from: 품목마다 시작이 달라(1935, 1947, 1995) 같은 기간으로 맞춘다
                let mut ps = series::load(file)?;
                if let Some(from) = o.get("from").and_then(|d| series::day_number(d)) { ps.retain(|p| p.day >= from); }
                let (p, _) = seasonal::profile(&seasonal::detrended(&monthly_avg(&ps)));
                rows.push((name.to_string(), p.iter().map(|r| 100.0 * r.0).collect::<Vec<f64>>()));
            }
            let span = |v: &Vec<f64>| v.iter().copied().fold(f64::MIN, f64::max) - v.iter().copied().fold(f64::MAX, f64::min);
            rows.sort_by(|a, b| span(&b.1).partial_cmp(&span(&a.1)).unwrap());
            csv = format!("item,{}\n{}", (1..=12).map(|m| format!("m{m}")).collect::<Vec<_>>().join(","), rows.iter().map(|(n, v)| format!("{n},{}\n", v.iter().map(|x| format!("{x:.2}")).collect::<Vec<_>>().join(","))).collect::<String>());
            viz::swing(&rows, o.get("note").map(String::as_str).unwrap_or(""), &title)
        }
        "shift" => {
            // 빠진 달 메우기 두 방법(gapfill)의 처음 값 → 같은 달 과거 오차의 평균을 걷은 값, 범위, 기준선은 직전 달 변화율: --missing YYYY-MM [--change 12 --from ... --names "이름,이름" --ref-label "Sept."]
            let m: gapfill::Months = pts.iter().filter_map(|p| Some((gapfill::key(&p.date)?, p.value))).collect();
            let miss = gapfill::key(o.get("missing").ok_or("--missing YYYY-MM")?).ok_or("--missing YYYY-MM")?;
            let lag: i64 = o.get("change").and_then(|v| v.parse().ok()).unwrap_or(12);
            let from = o.get("from").and_then(|d| gapfill::key(d)).unwrap_or(0);
            let later = *m.get(&(miss + lag)).ok_or("변화율 끝 달 값이 없음")?;
            let refv = 100.0 * (m.get(&(miss - 1 + lag)).ok_or("직전 달 값이 없음")? / m.get(&(miss - 1)).ok_or("직전 달 값이 없음")? - 1.0);
            let names: Vec<String> = o.get("names").map(|n| n.split(',').map(str::to_string).collect()).unwrap_or_else(|| vec!["Average of the months around it".into(), "Prior 12-month trend".into()]);
            let mut rows = vec![];
            for (i, f) in [gapfill::fill as fn(&gapfill::Months, i64) -> Option<f64>, gapfill::trend].into_iter().enumerate() {
                let filled = f(&m, miss).ok_or("메울 값이 없음")?;
                let est = 100.0 * (later / filled - 1.0);
                let errs: Vec<f64> = gapfill::backtest(&m, lag, from, miss - 1, f).into_iter().filter(|(k, _)| k.rem_euclid(12) == miss.rem_euclid(12)).map(|r| 100.0 * r.1).collect();
                if errs.is_empty() { return Err("시험할 달이 없음".into()); }
                let mean = errs.iter().sum::<f64>() / errs.len() as f64;
                let (elo, ehi) = (errs.iter().copied().fold(f64::MAX, f64::min), errs.iter().copied().fold(f64::MIN, f64::max));
                rows.push((names.get(i).cloned().unwrap_or_default(), est, est - mean, est - ehi, est - elo));
            }
            csv = format!("method,as_filled,corrected,range_low,range_high\n{}", rows.iter().map(|r| format!("{},{:.4},{:.4},{:.4},{:.4}\n", r.0, r.1, r.2, r.3, r.4)).collect::<String>());
            viz::shift(&rows, refv, o.get("ref-label").map(String::as_str).unwrap_or("Month before"), o.contains_key("range"), &title)
        }
        "misses" => {
            // 빠진 달 메우기 두 방법의 과거 오차 띠: 같은 달(예: 10월)을 해마다 빠졌다고 치고 메운 n달 변화 - 실제(%p), 방법마다 한 줄.
            // --missing YYYY-MM [--change 12 --since 1985-01-01 (--from는 그림 전체 자료를 자르니 쓰지 않는다) --names "이름,이름"] "방법마다 버릇이 있나"(한쪽으로 쏠림, 폭)
            let m: gapfill::Months = pts.iter().filter_map(|p| Some((gapfill::key(&p.date)?, p.value))).collect();
            let miss = gapfill::key(o.get("missing").ok_or("--missing YYYY-MM")?).ok_or("--missing YYYY-MM")?;
            let lag: i64 = o.get("change").and_then(|v| v.parse().ok()).unwrap_or(12);
            let from = o.get("since").and_then(|d| gapfill::key(d)).unwrap_or(0);
            let names: Vec<String> = o.get("names").map(|n| n.split(',').map(str::to_string).collect()).unwrap_or_else(|| vec!["Average of the months around it".into(), "Prior 12-month trend".into()]);
            let mut rows: Vec<(String, Vec<(String, f64)>)> = vec![];
            csv = String::from("method,month,error_pt\n");
            for (i, f) in [gapfill::fill as fn(&gapfill::Months, i64) -> Option<f64>, gapfill::trend].into_iter().enumerate() {
                let errs: Vec<(String, f64)> = gapfill::backtest(&m, lag, from, miss - 1, f).into_iter().filter(|(k, _)| k.rem_euclid(12) == miss.rem_euclid(12)).map(|(k, e)| (gapfill::label(k), 100.0 * e)).collect();
                if errs.is_empty() { return Err("시험할 달이 없음".into()); }
                let name = names.get(i).cloned().unwrap_or_default();
                for (k, e) in &errs { csv.push_str(&format!("{name},{k},{e:.4}\n")); }
                rows.push((name, errs));
            }
            viz::strips_with(&rows, " pt", None, o.get("up-word").map_or("too high in", String::as_str), o.get("zero-word").map_or("exact", String::as_str), &title)
        }
        "savings" => {
            // 같은 대출에서 금리가 내릴 때 월 절약액: --loan 314640 [--years 30 --drop 1.5] --marks "이름:하락폭,..." 지금 금리는 이 계열의 마지막 값
            let now = pts.last().ok_or("자료 없음")?.value;
            let loan = opt_f(o, "loan", 0.0);
            if loan <= 0.0 { return Err("--loan 이 필요".into()); }
            let years = opt_f(o, "years", 30.0);
            let base = monthly_payment(loan, now, years);
            let drop = opt_f(o, "drop", 1.5);
            let curve: Vec<(f64, f64)> = (0..=60).map(|k| { let d = drop * k as f64 / 60.0; (d, base - monthly_payment(loan, now - d, years)) }).collect();
            let marks: Vec<(String, f64, f64)> = o.get("marks").map(|m| m.split(',').filter_map(|x| {
                let (n, d) = x.rsplit_once(':')?; let d: f64 = d.parse().ok()?; Some((n.to_string(), d, base - monthly_payment(loan, now - d, years)))
            }).collect()).unwrap_or_default();
            csv = format!("label,drop_points,new_rate,monthly_saving\n{}", marks.iter().map(|(n, d, sv)| format!("{n},{d},{:.2},{sv:.2}\n", now - d)).collect::<String>());
            viz::savings(&curve, &marks, now, &title)
        }
        "strip" => {
            // --rows "이름:값:1(강조)|0;…" --names "강조 묶음,나머지" (값은 엔진 position 결과)
            let rows: Vec<(String, f64, bool)> = o.get("rows").ok_or("--rows 가 필요")?.split(';').filter_map(|x| {
                let p: Vec<&str> = x.split(':').collect();
                Some((p.first()?.to_string(), p.get(1)?.parse().ok()?, p.get(2) == Some(&"1")))
            }).collect();
            let names: Vec<&str> = o.get("names").map(|v| v.split(',').collect()).unwrap_or(vec!["Group", "Others"]);
            csv = format!("name,value,highlight\n{}", rows.iter().map(|r| format!("{},{},{}\n", r.0, r.1, r.2 as u8)).collect::<String>());
            viz::strip(&rows, [names[0], names.get(1).copied().unwrap_or("Others")], o.get("axis").map(String::as_str), &title)
        }
        "multiples" => {
            // --dates 고점 날짜들(또는 --threshold로 하락 사례 자동), --days 고점 뒤 기간. 마지막(진행 중) 사례가 '지금'
            let days: i64 = o.get("days").and_then(|v| v.parse().ok()).unwrap_or(730);
            let starts: Vec<(String, i64)> = match o.get("dates") {
                Some(d) => d.split(',').filter_map(|x| Some((x[..4].to_string(), series::day_number(x)?))).collect(),
                None => episodes::drawdowns(&pts, opt_f(o, "threshold", 0.4)).iter().filter_map(|e| Some((e.peak[..4].to_string(), series::day_number(&e.peak)?))).collect(),
            };
            let cases: Vec<(String, Vec<(f64, f64)>)> = starts.iter().filter_map(|(name, d0)| {
                let i = pts.iter().position(|p| p.day >= *d0)?;
                let w: Vec<&series::Point> = pts[i..].iter().take_while(|p| p.day - pts[i].day <= days).collect();
                let step = (w.len() / 50).max(1);
                Some((name.clone(), w.iter().enumerate().filter(|(k, _)| k % step == 0 || *k + 1 == w.len()).map(|(_, p)| ((p.day - pts[i].day) as f64, p.value / pts[i].value - 1.0)).collect()))
            }).collect();
            csv = format!("case,day,change\n{}", cases.iter().flat_map(|(n, v)| v.iter().map(move |(d, c)| format!("{n},{d},{c:.4}\n"))).collect::<String>());
            viz::multiples(&cases, days as f64, &title)
        }
        "gauge" => {
            // 지금 값이 이 계열 전체 범위의 어디(백분위). --label-now/--label-lo/--label-hi로 글자를 바꿀 수 있다
            let last = pts.last().ok_or("자료 없음")?;
            let rank = pts.iter().filter(|p| p.value <= last.value).count() as f64 / pts.len() as f64;
            let lo = pts.iter().min_by(|a, b| a.value.partial_cmp(&b.value).unwrap()).unwrap();
            let hi = pts.iter().max_by(|a, b| a.value.partial_cmp(&b.value).unwrap()).unwrap();
            csv = format!("point,date,value\nlow,{},{}\nhigh,{},{}\nnow,{},{}\nrank,,{rank:.4}\n", lo.date, lo.value, hi.date, hi.value, last.date, last.value);
            let d = |k: &str, v: String| o.get(k).cloned().unwrap_or(v);
            viz::gauge(rank, &d("label-now", format!("Higher than {}% of months", (rank * 100.0).round())), &d("label-lo", format!("Low ({})", &lo.date[..4])), &d("label-hi", format!("High ({})", &hi.date[..4])), &title)
        }
        "calendar" => {
            // 해 × 달 계절 지수(seasonal), 맨 아래 달별 중앙값. --scale 색이 끝까지 진해지는 크기(기본 0.1)
            let t = seasonal::table(&monthly_avg(&pts));
            let b = seasonal::by_month(&t);
            let rows: Vec<(i32, [f64; 12])> = t.iter().map(|y| (y.year, y.dev)).collect();
            csv = format!("year,{}\n{}", (1..=12).map(|m| format!("m{m}")).collect::<Vec<_>>().join(","),
                          rows.iter().map(|(y, d)| format!("{y},{}\n", d.iter().map(|v| format!("{v:.4}")).collect::<Vec<_>>().join(","))).collect::<String>());
            viz::calendar(&rows, &b.iter().map(|x| x.0).collect::<Vec<_>>(), opt_f(o, "scale", 0.10), &title)
        }
        "board" => {
            // 신호판: --rows "이름:지금:경고선:축 끝:지금 글자;…" 줄마다 0~축 끝 트랙, 경고선 눈금, 지금 점(경고선 넘으면 주황). 값은 엔진 결과에서
            let rows: Vec<(String, f64, f64, f64, String)> = o.get("rows").ok_or("--rows 가 필요")?.split(';').filter_map(|x| {
                let p: Vec<&str> = x.split(':').collect();
                Some((p.first()?.to_string(), p.get(1)?.parse().ok()?, p.get(2)?.parse().ok()?, p.get(3)?.parse().ok()?, p.get(4).unwrap_or(&"").to_string()))
            }).collect();
            csv = format!("signal,now,trigger,axis_max\n{}", rows.iter().map(|r| format!("{},{},{},{}\n", r.0, r.1, r.2, r.3)).collect::<String>());
            viz::board(&rows, &title)
        }
        "fit" => {
            // fit 명령과 같은 회귀: 달마다 실제와 예상, --labels "Actual,Expected"
            let (rows, coef, _, _) = fit_rows(path, o)?;
            let r: Vec<(String, f64, f64)> = rows.iter().map(|(d, v, x)| (d.clone(), *v, fit::predict(&coef, x))).collect();
            csv = format!("month,actual,expected\n{}", r.iter().map(|(d, a, e)| format!("{d},{a},{e:.2}\n")).collect::<String>());
            let lab = o.get("labels").cloned().unwrap_or("Actual,Expected".into());
            let (a, e) = lab.split_once(',').unwrap_or(("Actual", "Expected"));
            viz::fit(&r, o.get("train-to").map(String::as_str).unwrap_or("9999"), (a, e), &title)
        }
        "closer" => {
            // closer 명령과 같은 달: 줄마다 한 예측의 n달 뒤 오차(절댓값) 점, 위 줄 a(파랑), 아래 줄 b(회색), 중앙값 선. --names "a 이름,b 이름"
            let rows = closer_rows(path, o)?;
            csv = format!("month,miss_a,miss_b\n{}", rows.iter().map(|r| format!("{},{:.4},{:.4}\n", r.0, r.1, r.2)).collect::<String>());
            let names: Vec<&str> = o.get("names").map(|v| v.split(',').collect()).unwrap_or(vec!["Forecast A", "Forecast B"]);
            let pts: Vec<(String, f64, bool)> = rows.iter().flat_map(|r| [(r.0.clone(), r.1, true), (r.0.clone(), r.2, false)]).collect();
            if o.contains_key("also") {
                // --also가 있으면 경주 그림: 예측마다 평균 오차(점, 100배) 막대 하나. --names는 a,b,also 순서
                let n = rows.len() as f64;
                let mut r: Vec<(String, f64)> = vec![(names[0].to_string(), rows.iter().map(|x| x.1).sum::<f64>() / n * 100.0), (names.get(1).copied().unwrap_or("Forecast B").to_string(), rows.iter().map(|x| x.2).sum::<f64>() / n * 100.0)];
                for k in 0..rows[0].3.len() { r.push((names.get(2 + k).copied().unwrap_or("Other").to_string(), rows.iter().map(|x| x.3[k]).sum::<f64>() / n * 100.0)); }
                csv = format!("forecast,mean_miss_points\n{}", r.iter().map(|(a, v)| format!("{a},{v:.3}\n")).collect::<String>());
                viz::race(&r, o.get("suffix").map(String::as_str).unwrap_or(""), &title)
            } else {
            viz::strip(&pts, [names[0], names.get(1).copied().unwrap_or("Forecast B")], o.get("axis").map(String::as_str), &title)
            }
        }
        "quad" => {
            // cond와 같은 짝: 달마다 한 점, 지금은 파란 점
            let rows = cond_rows(path, o)?;
            csv = format!("month,x_change,y_change\n{}", rows.iter().map(|r| format!("{},{:.3},{:.4}\n", r.0, r.1, r.2)).collect::<String>());
            viz::quad(&rows, opt_f(o, "at", 1.0), o.get("xlabel").map(String::as_str).unwrap_or("x"), o.get("ylabel").map(String::as_str).unwrap_or(""), o.get("xunit").map(String::as_str).unwrap_or(""), &title)
        }
        "fates" => {
            // 깊이(--depths 0.05,0.1,…)마다 그해 작년 말 종가 아래로 그만큼 간 해(진행 중인 해 빼고, --since 첫 해), 손실(배당 포함, --tr·--div)로 끝났는지. --highlight 짚을 해
            let price = annual::month_ends(&pts);
            let tr = match o.get("tr") { Some(f) => annual::month_ends(&series::load(f)?), None => Default::default() };
            let div: std::collections::BTreeMap<String, f64> = match o.get("div") { Some(f) => series::load(f)?.into_iter().map(|p| (p.date[..7].to_string(), p.value)).collect(), None => Default::default() };
            let ys = annual::years(&price, &annual::total_index(&price, &tr, &div), &Default::default());
            let from: i32 = o.get("since").and_then(|v| v.parse().ok()).unwrap_or(0);
            let done: std::collections::HashMap<i32, f64> = ys.iter().filter(|y| !y.partial && y.year >= from).map(|y| (y.year, y.total)).collect();
            let lo: Vec<(i32, f64, String, f64)> = annual::ytd_lows(&pts).into_iter().filter(|l| done.contains_key(&l.0)).collect();
            let hl: Vec<i32> = o.get("highlight").map(|v| v.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_default();
            let rows: Vec<(String, Vec<(i32, bool)>)> = o.get("depths").map(String::as_str).unwrap_or("0.05,0.1,0.15,0.2").split(',').filter_map(|x| x.parse::<f64>().ok()).map(|d| {
                let v: Vec<(i32, bool)> = lo.iter().filter(|l| l.1 <= -d).map(|l| (l.0, done[&l.0] < 0.0)).collect();
                (format!("{:.0}% or more below last year's close: {} years, {} ended down", d * 100.0, v.len(), v.iter().filter(|x| x.1).count()), v)
            }).collect();
            csv = format!("year,low_vs_last_close,low_date,price_change,total_return\n{}", lo.iter().map(|l| format!("{},{:.4},{},{:.4},{:.4}\n", l.0, l.1, l.2, l.3, done[&l.0])).collect::<String>());
            viz::fates(&rows, &hl, ["Ended the year down", "Ended the year up"], &title)
        }
        "yearbins" => {
            // annual 명령과 같은 해마다 수익률(--field total|real|price, --from 첫 해, 진행 중인 해 빼고)을 --bin 칸에 쌓는다. --near 평균에서 이만큼 안이면 파랑
            let price = annual::month_ends(&pts);
            let tr = match o.get("tr") { Some(f) => annual::month_ends(&series::load(f)?), None => Default::default() };
            let ld = |k: &str| -> Result<std::collections::BTreeMap<String, f64>, String> { Ok(match o.get(k) { Some(f) => series::load(f)?.into_iter().map(|p| (p.date[..7].to_string(), p.value)).collect(), None => Default::default() }) };
            let (div, cpi) = (ld("div")?, ld("cpi")?);
            let ys = annual::years(&price, &annual::total_index(&price, &tr, &div), &cpi);
            let from: i32 = o.get("since").and_then(|v| v.parse().ok()).unwrap_or(0);
            let field = o.get("field").map(String::as_str).unwrap_or("total");
            let v: Vec<(i32, f64)> = ys.iter().filter(|y| !y.partial && y.year >= from).filter_map(|y| match field { "price" => Some(y.price), "real" => y.real, _ => Some(y.total) }.map(|r| (y.year, r))).collect();
            let (w, near) = (opt_f(o, "bin", 0.10), opt_f(o, "near", 0.02));
            let mean = v.iter().map(|x| x.1).sum::<f64>() / v.len().max(1) as f64;
            let b = annual::bins(&v, w);
            let (k0, k1) = (*b.keys().next().unwrap_or(&0), *b.keys().last().unwrap_or(&0));
            let cols: Vec<(f64, Vec<(i32, f64)>)> = (k0..=k1).map(|k| (k as f64 * w, b.get(&k).map(|ys| ys.iter().map(|y| (*y, v.iter().find(|x| x.0 == *y).unwrap().1)).collect()).unwrap_or_default())).collect();
            let hits = v.iter().filter(|x| (x.1 - mean).abs() <= near).count();
            csv = format!("year,return\n{}", v.iter().map(|(y, r)| format!("{y},{r:.4}\n")).collect::<String>());
            let note = o.get("note").cloned().unwrap_or_else(|| format!("{hits} of {} years within {:.0} points of the average", v.len(), near * 100.0));
            viz::yearbins(&cols, w, mean, near, &title, &note)
        }
        "holds" => {
            // 보유 기간별 연 복리 범위: 이어진 n년 구간마다(시작 해를 옮기며) 최악~최선, 중앙값, 2025처럼 마지막 해에 끝난 구간(2026-12-09 S&P 연도별, 콜드 리드 R1-R3)
            let price = annual::month_ends(&pts);
            let tr = match o.get("tr") { Some(f) => annual::month_ends(&series::load(f)?), None => Default::default() };
            let ld = |k: &str| -> Result<std::collections::BTreeMap<String, f64>, String> { Ok(match o.get(k) { Some(f) => series::load(f)?.into_iter().map(|p| (p.date[..7].to_string(), p.value)).collect(), None => Default::default() }) };
            let (div, cpi) = (ld("div")?, ld("cpi")?);
            let ys = annual::years(&price, &annual::total_index(&price, &tr, &div), &cpi);
            let from: i32 = o.get("since").and_then(|v| v.parse().ok()).unwrap_or(0);
            let field = o.get("field").map(String::as_str).unwrap_or("total");
            let v: Vec<(i32, f64)> = ys.iter().filter(|y| !y.partial && y.year >= from).filter_map(|y| match field { "price" => Some(y.price), "real" => y.real, _ => Some(y.total) }.map(|r| (y.year, r))).collect();
            let last_y = v.last().map_or(0, |x| x.0);
            let mut rows = Vec::new();
            for n in o.get("years").map(String::as_str).unwrap_or("1,5,10,20,30").split(',').filter_map(|x| x.trim().parse::<usize>().ok()) {
                let Some((m, w, med, b, neg)) = annual::rolling(&v, n) else { continue };
                let now = annual::cagr(&v[v.len() - n..].iter().map(|x| x.1).collect::<Vec<_>>()).unwrap_or(med);
                rows.push((if n == 1 { "1 year".to_string() } else { format!("{n} years") }, w.1 * 100.0, b.1 * 100.0, med * 100.0, now * 100.0, neg, m));
            }
            csv = format!("held,worst,best,median,latest,lost_runs,runs\n{}", rows.iter().map(|r| format!("{},{:.2},{:.2},{:.2},{:.2},{},{}\n", r.0, r.1, r.2, r.3, r.4, r.5, r.6)).collect::<String>());
            let label = o.get("now-label").cloned().unwrap_or_else(|| format!("Run ending {last_y}"));
            viz::holds(&rows, &label, &title)
        }
        "decades" => {
            // annual과 같은 10년대 연 복리(진행 중인 해 빼고): 가격, 배당 포함, 물가 뒤(2026-12-09 S&P 연도별)
            let price = annual::month_ends(&pts);
            let tr = match o.get("tr") { Some(f) => annual::month_ends(&series::load(f)?), None => Default::default() };
            let ld = |k: &str| -> Result<std::collections::BTreeMap<String, f64>, String> { Ok(match o.get(k) { Some(f) => series::load(f)?.into_iter().map(|p| (p.date[..7].to_string(), p.value)).collect(), None => Default::default() }) };
            let (div, cpi) = (ld("div")?, ld("cpi")?);
            let ys = annual::years(&price, &annual::total_index(&price, &tr, &div), &cpi);
            let from: i32 = o.get("since").and_then(|v| v.parse().ok()).unwrap_or(0);
            let mut dec: std::collections::BTreeMap<i32, Vec<&annual::Year>> = Default::default();
            for y in ys.iter().filter(|y| !y.partial && y.year >= from) { dec.entry(y.year / 10 * 10).or_default().push(y); }
            let rows: Vec<(String, f64, f64, Option<f64>)> = dec.values().filter_map(|v| {
                let (f, l) = (v[0].year, v[v.len() - 1].year);
                let name = if f % 10 == 0 && l % 10 == 9 { format!("{}s", f) } else { format!("{f}-{}", l % 100) };
                let c = |g: &dyn Fn(&annual::Year) -> Option<f64>| annual::cagr(&v.iter().filter_map(|y| g(y)).collect::<Vec<_>>());
                Some((name, c(&|y| Some(y.price))?, c(&|y| Some(y.total))?, c(&|y| y.real)))
            }).collect();
            csv = format!("decade,price,total,real\n{}", rows.iter().map(|(n, p, t, r)| format!("{n},{p:.4},{t:.4},{}\n", r.map_or(String::new(), |r| format!("{r:.4}")))).collect::<String>());
            viz::decades(&rows, &title)
        }
        "yearchange" => {
            // 해마다 연말 대비 변화율 x --scale(예: 해외 40% 펀드에 달러가 더하고 뺀 몫 = -0.4), 마지막 해는 지금까지(2026-11-28 달러 글)
            let scale = opt_f(o, "scale", 1.0);
            let mut ends: Vec<(i32, f64)> = Vec::new();
            for p in &pts { let y: i32 = p.date[..4].parse().unwrap_or(0); if let Some(l) = ends.last_mut() { if l.0 == y { l.1 = p.value; continue; } } ends.push((y, p.value)); }
            let from: i32 = o.get("from").and_then(|v| v.parse().ok()).unwrap_or(0);
            // --changes: 값이 이미 해마다의 변화(소수, 예: 회사가 공시한 연간 평균 판매가격 변화)면 그대로 그린다(2026-11-30 메모리 가격)
            let ys: Vec<(i32, f64, bool)> = if o.contains_key("changes") {
                // 빠진 해는 NaN으로 자리를 둔다
                let (y0, y1) = (ends.first().map_or(0, |e| e.0).max(from), ends.last().map_or(0, |e| e.0));
                (y0..=y1).map(|y| (y, ends.iter().find(|e| e.0 == y).map_or(f64::NAN, |e| e.1 * scale * 100.0), false)).collect() }
                else { ends.windows(2).filter(|w| w[1].0 >= from).map(|w| (w[1].0, (w[1].1 / w[0].1 - 1.0) * scale * 100.0, false)).collect() };
            // --flag USREC: 침체 해 음영, --neg "Orange: …": 내린 해 범례(2026-12-16 장바구니 '식료품값이 내린 해')
            let rec = flag_years(o)?;
            let ys: Vec<(i32, f64, bool)> = ys.into_iter().map(|(y, v, _)| (y, v, rec.contains(&y))).collect();
            csv = format!("year,value_pct\n{}", ys.iter().map(|(y, v, _)| if v.is_finite() { format!("{y},{v:.2}\n") } else { format!("{y},\n") }).collect::<String>());
            // --notes "2016|2016: hold-harmless;…": 막대마다 까닭 이름표(2026-12-22 Part B 보험료)
            let notes: Vec<(i32, String)> = o.get("notes").map(|n| n.split(';').filter_map(|x| x.split_once('|')).filter_map(|(y, l)| Some((y.trim().parse().ok()?, l.trim().to_string()))).collect()).unwrap_or_default();
            if !notes.is_empty() {
                viz::years_noted(&ys, o.get("suffix").map(String::as_str).unwrap_or("%"), 0, o.get("label-last").and_then(|v| v.parse().ok()).unwrap_or(0), o.get("decimals").and_then(|v| v.parse().ok()).unwrap_or(0), &title, "", "", o.get("neg").map(String::as_str).unwrap_or(""), &notes)
            } else if o.contains_key("flag") || o.contains_key("neg") {
                viz::years_with(&ys, o.get("suffix").map(String::as_str).unwrap_or("%"), o.get("marks").and_then(|v| v.parse().ok()).unwrap_or(3), o.get("label-last").and_then(|v| v.parse().ok()).unwrap_or(0), o.get("decimals").and_then(|v| v.parse().ok()).unwrap_or(0), &title, "recession years", "recession", o.get("neg").map(String::as_str).unwrap_or(""))
            } else {
            viz::years(&ys, o.get("suffix").map(String::as_str).unwrap_or("%"), o.get("marks").and_then(|v| v.parse().ok()).unwrap_or(3), o.get("label-last").and_then(|v| v.parse().ok()).unwrap_or(0), o.get("decimals").and_then(|v| v.parse().ok()).unwrap_or(0), &title)
            }
        }
        "years" => {
            // revisions 명령과 같은 해마다 평균 수정치, 경기침체 해 음영(--flag), 가장 낮은 해 --marks개 이름표
            let rows = revision_rows(path, o)?;
            let rec = flag_years(o)?;
            let ys: Vec<(i32, f64, bool)> = revisions::by_year(&rows, 10).into_iter().map(|(y, m, _)| (y, m, rec.contains(&y))).collect();
            csv = format!("year,mean_revision,recession\n{}", ys.iter().map(|(y, m, r)| format!("{y},{m:.1},{}\n", *r as u8)).collect::<String>());
            viz::years(&ys, o.get("suffix").map(String::as_str).unwrap_or(""), o.get("marks").and_then(|v| v.parse().ok()).unwrap_or(3), o.get("label-last").and_then(|v| v.parse().ok()).unwrap_or(0), o.get("decimals").and_then(|v| v.parse().ok()).unwrap_or(0), &title)
        }
        "starts" => {
            // 산 해마다 n년 뒤 연 복리(물가 뺀 값이 기본): 12월 값에서 n년 뒤 12월 값까지. 음영 = 그 12월 값이 그 전 모든 달의 top 몫보다 높았던 해(뒤 자료를 쓰지 않는다). 2026-12-15 금값: '금은 시간이 지나면 오르나'의 답이 산 때에 달렸다
            let cpi: std::collections::BTreeMap<String, f64> = match o.get("cpi") { Some(f) => series::load(f)?.into_iter().map(|p| (p.date[..7].to_string(), p.value)).collect(), None => Default::default() };
            let m: Vec<(String, f64)> = pts.iter().filter_map(|p| { let k = p.date[..7].to_string(); if cpi.is_empty() { Some((k, p.value)) } else { cpi.get(&k).map(|c| (k, p.value / c)) } }).collect();
            let hold: i32 = o.get("hold").and_then(|v| v.parse().ok()).unwrap_or(10);
            let top: f64 = o.get("top").and_then(|v| v.parse().ok()).unwrap_or(0.9);
            let since: i32 = o.get("since").and_then(|v| v.parse().ok()).unwrap_or(0);
            let at = |k: &str| m.iter().find(|x| x.0 == k).map(|x| x.1);
            let mut rows = Vec::new();
            for y in since.max(m.first().map_or(0, |x| x.0[..4].parse().unwrap_or(0)))..=m.last().map_or(0, |x| x.0[..4].parse().unwrap_or(0)) {
                let (k, e) = (format!("{y}-12"), format!("{}-12", y + hold));
                let (Some(a), Some(b)) = (at(&k), at(&e)) else { continue };
                let prior: Vec<f64> = m.iter().filter(|x| x.0 < k).map(|x| x.1).collect();
                // --min-years: 앞 자료가 이만큼 쌓이기 전에는 기록 근처라 부르지 않는다(1974는 3년치뿐이었다, 설계 검토 2026-12-15)
                let near = prior.len() as f64 >= 12.0 * o.get("min-years").and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0) && !prior.is_empty() && prior.iter().filter(|&&v| v < a).count() as f64 / prior.len() as f64 >= top;
                rows.push((y, ((b / a).powf(1.0 / hold as f64) - 1.0) * 100.0, near));
            }
            csv = format!("start_year,annual_return_pct,near_record\n{}", rows.iter().map(|(y, r, n)| format!("{y},{r:.2},{}\n", *n as u8)).collect::<String>());
            let shade = o.get("shade").cloned().unwrap_or_else(|| format!("bought above {:.0}% of earlier months", top * 100.0));
            viz::years_with(&rows, "%", o.get("marks").and_then(|v| v.parse().ok()).unwrap_or(3), 0, 1, &title, &shade, "near record", o.get("neg").map(String::as_str).unwrap_or("Orange: lost buying power"))
        }
        "lead" => {
            // lead 명령과 같은 구간: 줄마다 신호 시작(0)부터 사건 시작까지 막대, 사건이 아직 없으면 파랑 'so far'
            let rows = lead_rows(path, o)?;
            csv = format!("signal_start,signal_end,event_start,lead_months\n{}", rows.iter().map(|r| format!("{},{},{},{:.1}\n", r.start, r.end, r.event.clone().unwrap_or_default(), r.lead_days as f64 / 30.44)).collect::<String>());
            let min: i64 = o.get("min-days").and_then(|v| v.parse().ok()).unwrap_or(0);
            // --from-end: 신호가 끝난 날(곡선이 다시 플러스로)부터 사건까지
            let fe = o.contains_key("from-end");
            viz::lead(&rows.iter().filter(|r| r.days >= min || r.event.is_none())
                .map(|r| (r.start[..4].to_string(), (r.lead_days - if fe { r.days } else { 0 }) as f64 / 30.44, r.event.is_some())).collect::<Vec<_>>(), o.get("zero-label").map(String::as_str).unwrap_or("0 mo"),
                opt_f(o, "mark", -1.0), o.get("axis").map(String::as_str).unwrap_or(""), &title)
        }
        "aftermath" => {
            // 침체 뒤 그림: path = USREC, --with 실업률, --recover 일자리, --from. 실업률 최고 달은 시작부터 센 달
            let rows = recession_rows(path, o)?;
            let ym = |d: &str| -> f64 { (d[..4].parse::<i64>().unwrap_or(0) * 12 + d[5..7].parse::<i64>().unwrap_or(1)) as f64 };
            csv = String::from("start,end,months,jobs_back,months_after_end_to_jobs_back,unemployment_peak,months_from_start_to_unemployment_peak\n");
            let mut out = Vec::new();
            for r in &rows {
                let back = r.back.as_ref().and_then(|b| b.as_ref().map(|x| x.1));
                // 끝 달까지 포함한 막대: 시작 달 0, 실업률 최고 달은 그 달의 가운데(+0.5)
                let peak = r.with.as_ref().map_or(0.0, |w| ym(&w.2) - ym(&r.start) + 0.5);
                csv.push_str(&format!("{},{},{},{},{},{},{}\n", r.start, r.end, r.months,
                    r.back.as_ref().and_then(|b| b.as_ref().map(|x| x.0.clone())).unwrap_or_default(), back.map_or(String::new(), |b| b.to_string()),
                    r.with.as_ref().map_or(String::new(), |w| w.2.clone()), peak - 0.5));
                out.push((r.start[..4].to_string(), r.months, back, peak));
            }
            viz::aftermath(&out, &title)
        }
        "cushion" => {
            // 해마다 점 하나: 가로 = 이자 쿠션(시작 금리 ÷ 듀레이션, %p), 세로 = 그해 금리 변화(%p). 대각선 위 = 그해 손실. --maturity 7 --marks 1994,2022
            let ys = bond::cushion(&pts, opt_f(o, "maturity", 7.0));
            let marks: Vec<String> = o.get("marks").map(|v| v.split(',').map(String::from).collect()).unwrap_or_default();
            csv = format!("year,cushion_pt,yield_change_pt,total_return,full_year\n{}", ys.iter().map(|y| format!("{},{:.3},{:.3},{:.4},{}\n", y.year, y.cushion, y.change, y.ret, y.full)).collect::<String>());
            let rows: Vec<(i32, f64, f64, bool, bool)> = ys.iter().map(|y| (y.year, y.cushion, y.change, y.ret < 0.0, y.full)).collect();
            viz::cushion(&rows, &marks, &title)
        }
        "split" => {
            // 해마다 막대: 이자 몫(위) 대 가격 몫(아래·위), 눈금 = 총수익. --maturity 7 --from 1970 --marks 1994,2022
            let from: i32 = o.get("from").and_then(|v| v.parse().ok()).unwrap_or(0);
            let ys: Vec<bond::SplitYear> = bond::split(&pts, opt_f(o, "maturity", 7.0)).into_iter().filter(|y| y.year >= from).collect();
            let marks: Vec<String> = o.get("marks").map(|v| v.split(',').map(String::from).collect()).unwrap_or_default();
            csv = format!("year,income,price,total_return,full_year\n{}", ys.iter().map(|y| format!("{},{:.4},{:.4},{:.4},{}\n", y.year, y.income, y.price, y.ret, y.full)).collect::<String>());
            let rows: Vec<(i32, f64, f64, f64, bool)> = ys.iter().map(|y| (y.year, y.income, y.price, y.ret, y.full)).collect();
            viz::split(&rows, &marks, &title)
        }
        "catch" => {
            // 주식 하락마다 한 줄: 같은 날짜 사이 채권 펀드 총수익 막대, 색 = 금리 방향. <stock.csv> --rates <dgs7.csv> --maturity 7 --threshold 0.10
            let rates = series::load(o.get("rates").ok_or("--rates <금리 csv> 가 필요")?)?;
            let cs = bond::catch(&pts, &rates, opt_f(o, "maturity", 7.0), opt_f(o, "threshold", 0.10));
            csv = format!("peak,low_date,stock_fall,bond_return,yield_change_pt,start_yield,open\n{}", cs.iter().map(|c| format!("{},{},{:.4},{:.4},{:.3},{:.2},{}\n", c.peak, c.low_date, c.fall, c.bond, c.dy, c.y0, c.open)).collect::<String>());
            let rows: Vec<(String, f64, f64, bool)> = cs.iter().map(|c| {
                let (a, b) = (&c.peak[..4], &c.low_date[..4]);
                // 한 해 안에 끝난 하락은 시작 달을 붙인다(같은 해에 두 줄이면 둘이 같은 하락으로 읽혔다, 2026-11-24 설계 검토)
                const MON: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
                let yrs = if a == b { format!("{} {a}", MON[c.peak[5..7].parse::<usize>().unwrap_or(1) - 1]) } else { format!("{a}–{}", &b[2..]) };
                (format!("{yrs} · {}{}", format!("{}%", (c.fall * 100.0).round()), if c.open { " so far" } else { "" }), c.bond, c.dy, c.open)
            }).collect();
            viz::catch(&rows, &title)
        }
        "speed" => {
            // 하락마다 점: 가로 = 기록에서 처음 threshold 아래 종가까지 날, 세로 = 끝난 깊이(진행 중이면 지금까지). --threshold 0.10 --deep 0.20 --marks 1987,2020
            let th = opt_f(o, "threshold", 0.10);
            let deep = opt_f(o, "deep", 0.20);
            let marks: Vec<String> = o.get("marks").map(|v| v.split(',').map(String::from).collect()).unwrap_or_default();
            let rows: Vec<(String, f64, f64, bool)> = episodes::drawdowns(&pts, th).iter().filter_map(|e| {
                let (p, c) = (series::day_number(&e.peak)?, series::day_number(&e.cross)?);
                Some((e.peak.clone(), (c - p) as f64, e.low, e.recovered.is_none()))
            }).collect();
            csv = format!("peak,days_record_to_first_close_past_threshold,depth,open\n{}", rows.iter().map(|r| format!("{},{},{:.4},{}\n", r.0, r.1, r.2, r.3)).collect::<String>());
            viz::speed(&rows, deep, &marks, &title)
        }
        "windows" => {
            // 최근 n년 구간마다 최저~최고, 중간값, 지금 값과 그 순위: --years 5,10,20 [--now-label "This week"] [--suffix %]
            let last = pts.last().ok_or("자료 없음")?;
            let mut rows = Vec::new();
            for yv in o.get("years").map(String::as_str).unwrap_or("5,10,20").split(',').filter_map(|v| v.trim().parse::<i64>().ok()) {
                let from = last.day - yv * 36525 / 100;
                let w: Vec<f64> = pts.iter().filter(|p| p.day > from).map(|p| p.value).collect();
                let (a, b) = (w.iter().cloned().fold(f64::MAX, f64::min), w.iter().cloned().fold(f64::MIN, f64::max));
                let med = stats::median(&w).unwrap_or(a);
                let rank = w.iter().filter(|&&v| v < last.value).count() as f64 / w.len().max(1) as f64;
                rows.push((format!("Last {yv} years"), a, b, med, last.value, rank));
            }
            csv = format!("window,low,high,median,now,share_of_weeks_below_now\n{}", rows.iter().map(|r| format!("{},{},{},{},{},{:.4}\n", r.0, r.1, r.2, r.3, r.4, r.5)).collect::<String>());
            viz::windows(&rows, o.get("now-label").map(String::as_str).unwrap_or("Now"), o.get("suffix").map(String::as_str).unwrap_or("%"), &title)
        }
        "shares" => {
            // 비중 쌓은 막대: 입력은 date,bucket,share 꼴 csv(--file), --buckets "이름=버킷;…"(아래부터 순서), --month 06(그 달 값만, 해마다 한 열)
            let file = o.get("file").ok_or("--file 가 필요")?;
            let text = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
            let specs: Vec<(String, String)> = o.get("buckets").ok_or("--buckets 가 필요")?.split(';').filter_map(|b| b.split_once('=')).map(|(n, k)| (n.to_string(), k.to_string())).collect();
            let month = o.get("month").cloned().unwrap_or("06".into());
            let mut by: std::collections::BTreeMap<String, HashMap<String, f64>> = std::collections::BTreeMap::new();
            for l in text.lines().skip(1) {
                let c: Vec<&str> = l.split(',').collect();
                if c.len() < 3 || c[0].get(5..7) != Some(month.as_str()) { continue; }
                if let Ok(v) = c[2].parse::<f64>() { by.entry(c[0][..4].to_string()).or_default().insert(c[1].to_string(), v); }
            }
            let cols: Vec<(String, Vec<f64>)> = by.into_iter().filter_map(|(y, m)| Some((y, specs.iter().map(|(_, k)| m.get(k).copied()).collect::<Option<Vec<f64>>>()?))).collect();
            if cols.is_empty() { return Err("맞는 시점이 없음".into()); }
            let names: Vec<String> = specs.iter().map(|(n, _)| n.clone()).collect();
            csv = format!("year,{}\n{}", names.join(","), cols.iter().map(|(y, v)| format!("{y},{}\n", v.iter().map(|x| format!("{x:.4}")).collect::<Vec<_>>().join(","))).collect::<String>());
            viz::shares(&cols, &names, &title)
        }
        "condbars" => {
            // cond 짝을 x 변화 구간으로 나눠, 구간마다 y가 내린 비율(%): --edges "-1,-0.5,0,0.5,1" (cond와 같은 --x --months --payment)
            let rows = cond_rows(path, o)?;
            let past = &rows[..rows.len() - 1];
            let edges: Vec<f64> = o.get("edges").map(String::as_str).unwrap_or("-1,-0.5,0,0.5,1").split(',').filter_map(|v| v.trim().parse().ok()).collect();
            let unit = o.get("xunit").cloned().unwrap_or(" pt".into());
            let mut bars: Vec<(String, f64)> = Vec::new();
            let mut lines = String::from("bucket,pairs,y_fell,share_y_fell\n");
            for k in 0..=edges.len() {
                let (lo, hi) = (if k == 0 { f64::MIN } else { edges[k - 1] }, if k == edges.len() { f64::MAX } else { edges[k] });
                let g: Vec<&(String, f64, f64)> = past.iter().filter(|r| r.1 > lo && r.1 <= hi).collect();
                if g.is_empty() { continue; }
                let fell = g.iter().filter(|r| r.2 < 0.0).count();
                let name = if k == 0 { format!("Fell more than {}{unit}", -edges[0]) } else if k == edges.len() && edges[k - 1] == 0.0 { "Rose".to_string() } else if k == edges.len() { format!("Rose more than {}{unit}", edges[k - 1]) } else if hi <= 0.0 { format!("Fell {} to {}{unit}", -hi, -lo) } else { format!("Rose up to {}{unit}", hi).replace("Rose up to", if lo >= 0.0 && lo > 0.0 { "Rose" } else { "Rose up to" }) };
                let name = if k > 0 && k < edges.len() && lo >= 0.0 { if lo == 0.0 { format!("Rose up to {hi}{unit}") } else { format!("Rose {lo} to {hi}{unit}") } } else if k > 0 && k < edges.len() && hi == 0.0 { format!("Fell up to {}{unit}", -lo) } else { name };
                let share = fell as f64 / g.len() as f64 * 100.0;
                lines.push_str(&format!("{name},{},{fell},{share:.1}\n", g.len()));
                bars.push((format!("{name} ({})", g.len()), share));
            }
            // 맨 아래에 전체(모든 짝) 막대를 더해 '전체로는 몇 %'가 그림에 보이게, 비율이라 + 부호 없이(콜드 리드 R1 두 독자, 2026-12-01)
            let all = past.iter().filter(|r| r.2 < 0.0).count() as f64 / past.len().max(1) as f64 * 100.0;
            let all_name = format!("All waits ({})", past.len());
            bars.push((all_name.clone(), all));
            csv = lines;
            viz::diverge(&bars, &all_name, "=%", &title)
        }
        "diverge" => {
            // 양쪽 가로 막대: --rows "이름:값;…" --highlight 이름 --unit "%" (입력 csv는 쓰지 않는다)
            let rows: Vec<(String, f64)> = o.get("rows").ok_or("--rows 가 필요")?.split(';').filter_map(|r| r.split_once(':')).filter_map(|(n, v)| Some((n.to_string(), v.trim().parse().ok()?))).collect();
            csv = format!("row,value\n{}", rows.iter().map(|(n, v)| format!("{n},{v}\n")).collect::<String>());
            viz::diverge(&rows, o.get("highlight").map_or("", String::as_str), o.get("unit").map_or("", String::as_str), &title)
        }
        "during-rates" => {
            // 여러 금리가 같은 침체들 동안(시작 달→끝 달) 얼마나 움직였나, 금리마다 점 띠. --series "이름=경로;이름=경로" --flag <usrec.csv> [--from YYYY-MM]. 첫 인자 계열은 쓰지 않는다(-)
            let mut rows: Vec<(String, Vec<(String, f64)>)> = Vec::new();
            for x in o.get("series").ok_or("--series 이름=경로;… 가 필요")?.split(';').filter(|x| !x.is_empty()) {
                let (name, p) = x.split_once('=').ok_or("--series 는 이름=경로")?;
                rows.push((name.to_string(), phase_rows(p, o)?.iter().map(|r| (ibond::label(r.start), r.during())).collect()));
            }
            csv = format!("rate,recession_start,change\n{}", rows.iter().flat_map(|(n, ps)| ps.iter().map(move |(d, v)| format!("{n},{d},{v:.4}\n"))).collect::<String>());
            viz::strips_with(&rows, " pt", None, o.get("up-word").map_or("fell in", |w| w), o.get("zero-word").map_or("no change", |w| w), &title).replace(">one case<", ">one recession<")
        }
        "waits" => {
            // 기다림이라는 내기: 가로 폭 = 침체가 온 기다림과 안 온 기다림의 몫, 세로 = 그중 같은 집 상환액이 낮아진 몫. --price 새.csv[,옛.csv] --flag --wait 12 --wait-from YYYY-MM
            let rate = ibond::monthly(&load_with(path, o)?);
            let flag = ibond::monthly(&series::load(o.get("flag").ok_or("--flag <usrec.csv> 가 필요")?)?);
            let p: Vec<&str> = o.get("price").ok_or("--price <집값.csv> 가 필요")?.split(',').collect();
            let new = series::load(p[0])?;
            let price = ibond::monthly(&match p.get(1) { Some(old) => series::splice(&new, &series::load(old)?), None => new });
            let from = o.get("wait-from").and_then(|d| ibond::month(d)).unwrap_or(i32::MIN);
            let (r, n) = phases::waits(&rate, &price, &flag, opt_f(o, "wait", 12.0) as i32, from, i32::MAX - 1200, &|x| monthly_payment(1.0, x, 30.0));
            let tally = |v: &[f64]| (v.len(), v.iter().filter(|x| **x < 0.0).count());
            let (r, n) = (tally(&r), tally(&n));
            csv = format!("wait,cases,payment_lower\nno recession came,{},{}\na recession came,{},{}\n", n.0, n.1, r.0, r.1);
            viz::mosaic(&[("No recession came".into(), n.0, n.1), ("A recession came".into(), r.0, r.1)], ("lower payment", "higher payment"), o.get("unit-name").map_or("waits", |u| u), &title)
        }
        "usual" => {
            // 침체 동안의 변화(점)를, 침체가 끼지 않은 같은 길이 구간 열 개 중 여덟이 든 범위(띠)와 그 중앙값(눈금) 위에 놓는다
            let rate = ibond::monthly(&load_with(path, o)?);
            let flag = ibond::monthly(&series::load(o.get("flag").ok_or("--flag <usrec.csv> 가 필요")?)?);
            let v: Vec<(String, f64, f64, f64, f64)> = phase_rows(path, o)?.iter().filter_map(|p| {
                let u = phases::usual(&rate, &flag, p.end - p.start);
                Some((phase_label(p), p.during(), need::quantile(&u, 0.1), stats::median(&u)?, need::quantile(&u, 0.9)))
            }).collect();
            csv = format!("recession,change,ordinary_p10,ordinary_median,ordinary_p90\n{}", v.iter().map(|r| format!("{},{:.4},{:.4},{:.4},{:.4}\n", r.0, r.1, r.2, r.3, r.4)).collect::<String>());
            viz::usual(&v, &title)
        }
        "phases" => {
            // 침체마다 금리 하락을 앞·중·뒤 세 칸 막대로. --since YYYY-MM: 그때부터의 몫을 맨 아래 줄에. --names "Before it began,During it,After it ended"
            let rows = phase_rows(path, o)?;
            let since = o.get("since").and_then(|d| ibond::month(d));
            let recent: Vec<phases::Phase> = rows.iter().filter(|p| since.map_or(false, |s| p.start >= s)).cloned().collect();
            let v: Vec<(String, f64, f64, f64)> = rows.iter().map(|p| (phase_label(p), p.before(), p.during(), p.after())).collect();
            csv = format!("recession,start,end,before,during,after\n{}", rows.iter().zip(&v).map(|(p, r)| format!("{},{},{},{:.4},{:.4},{:.4}\n", r.0, ibond::label(p.start), ibond::label(p.end), r.1, r.2, r.3)).collect::<String>());
            let names: Vec<String> = o.get("names").map(|n| n.split(',').map(String::from).collect()).unwrap_or_else(|| vec!["Before it began".into(), "During it".into(), "After it ended".into()]);
            viz::phases(&v, [&names[0], &names[1], &names[2]], phases::shares(&recent), phases::time_shares(&recent), since.map(|m| m / 12), &title)
        }
        "passon" => {
            // 사이클마다 연준이 내린 폭(회색) 안에 따라간 금리가 내린 폭(파랑), 올랐으면 0 왼쪽(주황). beta --spans와 같은 계산. --then 이어지는 정책 금리 csv, --names "연준,대출"
            let r = spans(&o.get("then").map_or(path.to_string(), |t| format!("{path},{t}")), o)?;
            let names = o.get("names").and_then(|n| n.split_once(',')).unwrap_or(("Fed cut", "Rate fell"));
            csv = format!("cycle,policy_change,follower_change,share\n{}", r.iter().map(|x| format!("{},{:.2},{:.2},{:.2}\n", x.0, x.1, x.2, x.2 / x.1)).collect::<String>());
            viz::passon(&r.iter().map(|x| (x.0.clone(), x.1, x.2)).collect::<Vec<_>>(), names, &title)
        }
        "hbars" => {
            // 가로 막대: --rows "1994:0.22;…" --line "0.25|The first hike" --highlight 2026 --unit " pt" (입력 csv는 쓰지 않는다)
            let rows: Vec<(String, f64)> = o.get("rows").ok_or("--rows 가 필요")?.split(';').filter_map(|r| r.split_once(':')).filter_map(|(n, v)| Some((n.to_string(), v.trim().parse().ok()?))).collect();
            let line = o.get("line").and_then(|l| l.split_once('|')).and_then(|(v, n)| Some((v.trim().parse().ok()?, n.to_string())));
            csv = format!("row,value\n{}", rows.iter().map(|(n, v)| format!("{n},{v}\n")).collect::<String>());
            viz::hbars(&rows, line, o.get("highlight").map_or("", String::as_str), o.get("unit").map_or("", String::as_str), &title)
        }
        "tiles" => {
            // 주 타일 지도: --rows "TX:0.31;CA:0.62;…" --breaks "0.25,0.3,0.4,0.5" [--unit share] (입력 csv는 쓰지 않는다)
            let rows: Vec<(String, f64)> = o.get("rows").ok_or("--rows 가 필요")?.split(';').filter_map(|r| r.split_once(':')).filter_map(|(n, v)| Some((n.trim().to_string(), v.trim().parse().ok()?))).collect();
            let breaks: Vec<f64> = o.get("breaks").ok_or("--breaks 가 필요")?.split(',').filter_map(|v| v.trim().parse().ok()).collect();
            if let Some((n, _)) = rows.iter().find(|r| viz::tile_pos(&r.0).is_none()) { return Err(format!("tiles: 모르는 주 {n}")); }
            csv = format!("state,value\n{}", rows.iter().map(|(n, v)| format!("{n},{v}\n")).collect::<String>());
            viz::tiles(&rows, &breaks, o.get("unit").map_or("", String::as_str), &title)
        }
        "flow" => {
            // 흐름 도식(차트가 아닌 그림): --rows "단계 이름:짧은 설명;…"(2~6단계, 설명은 없어도 된다), --notes "화살표 메모;…"(단계 사이, 빈칸 가능), --highlight 단계 이름, --vertical(4단계 이상은 저절로). 입력 csv는 쓰지 않는다(- 또는 생략)
            let nodes: Vec<(String, String)> = o.get("rows").ok_or("--rows 가 필요")?.split(';').map(str::trim).filter(|r| !r.is_empty())
                .map(|r| match r.split_once(':') { Some((a, b)) => (a.trim().to_string(), b.trim().to_string()), None => (r.to_string(), String::new()) }).collect();
            if !(2..=6).contains(&nodes.len()) { return Err(format!("flow 는 단계 2~6개 (지금 {})", nodes.len())); }
            let notes: Vec<String> = o.get("notes").map(|v| v.split(';').map(|x| x.trim().to_string()).collect()).unwrap_or_default();
            let hl = o.get("highlight").map_or("", String::as_str);
            if !hl.is_empty() && !nodes.iter().any(|n| n.0 == hl) { return Err(format!("--highlight {hl}: 그런 단계가 없다")); }
            let q = |t: &str| format!("\"{}\"", t.replace('"', "\"\""));
            csv = format!("step,label,sub,note_to_next\n{}", nodes.iter().enumerate().map(|(i, (a, b))| format!("{},{},{},{}\n", i + 1, q(a), q(b), q(if i + 1 < nodes.len() { notes.get(i).map_or("", String::as_str) } else { "" }))).collect::<String>());
            viz::flow(&nodes, &notes, hl, o.contains_key("vertical"), &title)
        }
        "timeline" => {
            // --items "해|사건|결과|good·mixed·bad;…" (글의 주장 장부에 출처가 있는 사실만 넣는다)
            let it: Vec<(String, String, String, String)> = o.get("items").ok_or("--items 가 필요")?.split(';').filter_map(|x| {
                let p: Vec<&str> = x.split('|').map(str::trim).collect();
                Some((p.first()?.to_string(), p.get(1)?.to_string(), p.get(2)?.to_string(), p.get(3).unwrap_or(&"mixed").to_string()))
            }).collect();
            csv = format!("year,event,outcome,tone\n{}", it.iter().map(|x| format!("{},\"{}\",\"{}\",{}\n", x.0, x.1, x.2, x.3)).collect::<String>());
            {
                // --legend "좋음|중간|나쁨": 점 색 이름(맨 아래 한 줄)
                let lg: Option<Vec<&str>> = o.get("legend").map(|v| v.split('|').collect());
                match lg.as_deref() { Some([a, b, c]) => viz::timeline_with(&it, Some([a, b, c]), &title), _ => viz::timeline(&it, &title) }
            }
        }
        _ => return Err(format!("모르는 프레임: {frame} (underwater|paths|band|dots|response|fan|cases|during|pictogram|timeline|calendar|gauge|multiples|strip|lead|board)")),
    };
    let out = o.get("out").ok_or("--out <svg 파일> 이 필요")?;
    std::fs::write(out, &svg).map_err(|e| format!("{out}: {e}"))?;
    if let Some(stem) = out.strip_suffix(".svg") {
        std::fs::write(format!("{stem}.csv"), &csv).map_err(|e| format!("{stem}.csv: {e}"))?;
        // 다시 그릴 수 있게: 그림을 만든 프레임·입력·옵션(갱신 페이지가 같은 명령으로 다시 그린다)
        let mut keys: Vec<_> = o.iter().filter(|(k, _)| *k != "out").collect();
        keys.sort();
        let params: Vec<String> = keys.iter().map(|(k, v)| format!("{}:{}", s(k), s(v))).collect();
        std::fs::write(format!("{stem}.json"), format!("{{\"frame\":{},\"input\":{},\"params\":{{{}}}}}\n", s(frame), s(path), params.join(",")))
            .map_err(|e| format!("{stem}.json: {e}"))?;
    }
    Ok(format!("{{\"frame\":{},\"out\":{},\"bytes\":{}}}", s(frame), s(out), svg.len()))
}

fn list(o: &HashMap<String, String>, k: &str, d: Vec<i64>) -> Vec<i64> {
    o.get(k).map(|v| v.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or(d)
}

/// 투자 붐 기준율(booms): 여러 계열(보통 GDP 대비 비중)에서 직전 window개 점의 최저보다 rise 이상 오른 첫 점(붐이 눈에 띈 때)마다,
/// 그 뒤 horizon개 점 안의 최고(꼭대기가 그 끝 4점 안이면 아직 오르는 중이라 4점씩 넓혀 찾는다, 최대 3×horizon)와,
/// 꼭대기 뒤 horizon개 점 안의 최저까지 하락(fall_window_complete: 그만큼 자료가 있나), 붐으로 오른 몫의 절반을 되돌렸나.
/// 다음 붐은 이 붐이 끝난 뒤(꼭대기에서 fall 이상 떨어진 첫 점, 없으면 하락 창 끝)부터 찾는다: 같은 붐을 두 번 세지 않고, 꺾인 뒤의 새 붐은 센다.
/// 끝까지 horizon이 안 찬 붐은 open으로 따로. 2026-11-29 AI 버블 글: 정점부터 재면 사후 선택 편향(늘 떨어진다)이 생겨, 눈에 띈 시점부터 잰다.
/// 하락을 '눈에 띈 뒤 horizon 안'에서만 재면 꼭대기가 늦은 붐의 하락이 잘린다(닷컴 컴퓨터 붐: -19%로 보였지만 꼭대기 뒤 6년 안은 -39%, 저자 인터뷰 Q-20261129-11).
/// 입력: "이름=경로[@시작일];…"(시작일 앞 점은 건너뜀, 예: 계열이 0에서 시작하는 초기 구간)
/// 주가와 매출의 꼭대기·바닥 시차(2026-11-30 마이크론 글): 매출(--other)이 기록에서 threshold 넘게 빠진 사례마다
/// 매출 꼭대기 앞 lookback일부터 뒤 183일 사이 주가 최고, 그 뒤 매출이 새 기록을 낼 때까지 주가 최저를 잰다.
/// 매출이 지금 기록이면(마지막 값이 최고) 열린 줄: 그 기록 앞 lookback일부터 끝까지 주가 최고와 지금 하락.
pub struct LagRow { pub rev_peak: i64, pub rev_peak_date: String, pub stock_top: (i64, String, f64), pub stock_low: Option<(i64, String, f64)>, pub rev_low: Option<(i64, String, f64)>, pub stock_at_rev_peak: f64, pub open_now: Option<(i64, f64)> }

pub fn leadlag_rows(path: &str, o: &HashMap<String, String>) -> Result<Vec<LagRow>, String> {
    let stock = series::load(path)?;
    let rev = series::load(o.get("other").ok_or("--other <매출 csv> 가 필요")?)?;
    let th = opt_f(o, "threshold", 0.20);
    let back: i64 = o.get("lookback").and_then(|v| v.parse().ok()).unwrap_or(730);
    let top_in = |a: i64, b: i64| stock.iter().filter(|p| p.day >= a && p.day <= b).fold(None::<&series::Point>, |m, p| match m { Some(x) if x.value >= p.value => Some(x), _ => Some(p) });
    let low_in = |a: i64, b: i64| stock.iter().filter(|p| p.day >= a && p.day <= b).fold(None::<&series::Point>, |m, p| match m { Some(x) if x.value <= p.value => Some(x), _ => Some(p) });
    let at = |d: i64| stock.iter().filter(|p| p.day <= d).last().map(|p| p.value);
    let mut out = Vec::new();
    for e in episodes::drawdowns(&rev, th) {
        let pk = series::day_number(&e.peak).ok_or("날짜")?;
        let Some(top) = top_in(pk - back, pk + 183) else { continue };
        let end = e.recovered.as_deref().and_then(series::day_number).unwrap_or(i64::MAX);
        let lo = low_in(top.day, end).ok_or("주가 없음")?;
        let rl = series::day_number(&e.low_date).ok_or("날짜")?;
        out.push(LagRow { rev_peak: pk, rev_peak_date: e.peak.clone(), stock_top: (top.day, top.date.clone(), top.value), stock_low: Some((lo.day, lo.date.clone(), lo.value / top.value - 1.0)), rev_low: Some((rl, e.low_date.clone(), e.low)), stock_at_rev_peak: at(pk).unwrap_or(top.value) / top.value - 1.0, open_now: None });
    }
    let last = rev.last().ok_or("매출 없음")?;
    if rev.iter().all(|p| p.value <= last.value) {
        let top = top_in(last.day - back, i64::MAX).ok_or("주가 없음")?;
        let now = stock.last().ok_or("주가 없음")?;
        out.push(LagRow { rev_peak: last.day, rev_peak_date: last.date.clone(), stock_top: (top.day, top.date.clone(), top.value), stock_low: None, rev_low: None, stock_at_rev_peak: at(last.day).unwrap_or(top.value) / top.value - 1.0, open_now: Some((now.day, now.value / top.value - 1.0)) });
    }
    Ok(out)
}

fn leadlag_cmd(path: &str, o: &HashMap<String, String>) -> Result<String, String> {
    let rows = leadlag_rows(path, o)?;
    let mo = |d: i64| (d as f64 / 30.44 * 10.0).round() / 10.0;
    let j: Vec<String> = rows.iter().map(|r| {
        let base = format!("\"revenue_peak\":{},\"stock_top\":{},\"stock_top_months_before_revenue_peak\":{},\"stock_at_revenue_peak_vs_top\":{}", s(&r.rev_peak_date), s(&r.stock_top.1), mo(r.rev_peak - r.stock_top.0), num(Some(r.stock_at_rev_peak)));
        match (&r.stock_low, &r.rev_low, r.open_now) {
            (Some(sl), Some(rl), _) => format!("{{{base},\"stock_low\":{},\"stock_fall\":{},\"revenue_low\":{},\"revenue_fall\":{},\"stock_low_months_before_revenue_low\":{}}}", s(&sl.1), num(Some(sl.2)), s(&rl.1), num(Some(rl.2)), mo(rl.0 - sl.0)),
            (_, _, Some((d, f))) => format!("{{{base},\"open\":true,\"stock_fall_now\":{},\"months_since_stock_top\":{}}}", num(Some(f)), mo(d - r.stock_top.0)),
            _ => format!("{{{base}}}"),
        }
    }).collect();
    let done: Vec<&LagRow> = rows.iter().filter(|r| r.open_now.is_none()).collect();
    let before = done.iter().filter(|r| r.stock_top.0 <= r.rev_peak).count();
    let low_first = done.iter().filter(|r| match (&r.stock_low, &r.rev_low) { (Some(a), Some(b)) => a.0 <= b.0, _ => false }).count();
    Ok(format!("{{\"cycles\":{},\"stock_topped_first\":{before},\"stock_bottomed_first\":{low_first},\"rows\":[{}]}}", done.len(), j.join(",")))
}

/// 예측 한 줄: 조사 분기(연, 분기), 그때 이번 분기 값 예상(now), n분기 뒤 예상(ahead), 실제(조사 분기 평균, n분기 뒤 평균; 아직 안 왔으면 None)
pub struct FRow { pub y: i64, pub q: i64, pub now: f64, pub ahead: f64, pub base: Option<f64>, pub then: Option<f64> }

/// 실제 계열(날짜,값)을 분기 평균으로 묶고, 예측 파일(머리에 year,quarter와 --now·--ahead-col 열)과 맞댄다.
/// 2026-11-30 대출 금리 글: 필라델피아 연준 전문가 조사(SPF) 10년 국채 예측 중앙값을 실제 분기 평균과 비교.
pub fn forecast_rows(path: &str, o: &HashMap<String, String>) -> Result<(Vec<FRow>, i64), String> {
    let pts = series::load(path)?;
    let mut qs: HashMap<i64, (f64, usize)> = HashMap::new();
    for p in &pts {
        let (y, m): (i64, i64) = (p.date[..4].parse().map_err(|_| "날짜")?, p.date[5..7].parse().map_err(|_| "날짜")?);
        let e = qs.entry(y * 4 + (m - 1) / 3).or_insert((0.0, 0));
        e.0 += p.value; e.1 += 1;
    }
    let avg = |k: i64| qs.get(&k).map(|(a, n)| a / *n as f64);
    let ahead: i64 = o.get("ahead").and_then(|v| v.parse().ok()).unwrap_or(4);
    let file = o.get("file").ok_or("--file 예측 csv가 필요")?;
    let text = std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
    let mut lines = text.lines();
    let head: Vec<String> = lines.next().ok_or("빈 파일")?.split(',').map(|h| h.trim().to_lowercase()).collect();
    let col = |n: &str| head.iter().position(|h| h == &n.to_lowercase()).ok_or(format!("열 {n} 없음"));
    let (cy, cq) = (col("year")?, col("quarter")?);
    let (cn, ca) = (col(o.get("now").map(String::as_str).unwrap_or("now"))?, col(o.get("ahead-col").map(String::as_str).unwrap_or("ahead"))?);
    let from: i64 = o.get("from").and_then(|v| v.get(..4)?.parse().ok()).unwrap_or(i64::MIN);
    let mut rows = Vec::new();
    for l in lines {
        let c: Vec<&str> = l.split(',').collect();
        let g = |i: usize| c.get(i).and_then(|v| v.trim().parse::<f64>().ok());
        let (Some(y), Some(q), Some(now), Some(ah)) = (g(cy), g(cq), g(cn), g(ca)) else { continue };
        let (y, q) = (y as i64, q as i64);
        if y < from { continue; }
        // --quarter n: 해마다 그 분기 조사 하나만(1년 예측끼리 기간이 겹치지 않게, 저자 인터뷰 Q-20261130-01)
        if o.get("quarter").and_then(|v| v.parse::<i64>().ok()).is_some_and(|w| w != q) { continue; }
        let k = y * 4 + q - 1;
        rows.push(FRow { y, q, now, ahead: ah, base: avg(k), then: avg(k + ahead) });
    }
    if rows.is_empty() { return Err("맞댈 예측이 없음".into()); }
    Ok((rows, ahead))
}

/// 예측 방향 채점: 조사 분기의 실제 평균에서 n분기 뒤 실제 평균이 예측한 쪽(ahead - now의 부호)으로 갔나.
/// 예측이 제자리(ahead == now)면 방향 집계에서 뺀다. 결과가 아직 없는 예측은 latest로.
fn forecasts_cmd(path: &str, o: &HashMap<String, String>) -> Result<String, String> {
    let (rows, ahead) = forecast_rows(path, o)?;
    let done: Vec<&FRow> = rows.iter().filter(|r| r.base.is_some() && r.then.is_some()).collect();
    let (mut up, mut up_rose, mut down, mut down_fell, mut flat, mut fell) = (0, 0, 0, 0, 0, 0);
    let mut miss: Vec<f64> = Vec::new();
    let mut list = Vec::new();
    for r in &done {
        let (b, t) = (r.base.unwrap(), r.then.unwrap());
        if t < b { fell += 1; }
        miss.push((r.ahead - t).abs());
        let call = if r.ahead > r.now { up += 1; if t > b { up_rose += 1; } "up" } else if r.ahead < r.now { down += 1; if t < b { down_fell += 1; } "down" } else { flat += 1; "flat" };
        list.push(format!("{{\"survey\":\"{}Q{}\",\"now\":{},\"ahead\":{},\"actual_base\":{},\"actual_then\":{},\"call\":\"{call}\",\"right\":{}}}",
            r.y, r.q, num(Some(r.now)), num(Some(r.ahead)), num(Some(b)), num(Some(t)), (call == "up" && t > b) || (call == "down" && t < b)));
    }
    miss.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let med = if miss.is_empty() { None } else { Some(if miss.len() % 2 == 1 { miss[miss.len() / 2] } else { (miss[miss.len() / 2 - 1] + miss[miss.len() / 2]) / 2.0 }) };
    let latest = rows.iter().rev().find(|r| r.then.is_none()).map(|r| format!("{{\"survey\":\"{}Q{}\",\"now\":{},\"ahead\":{},\"actual_base\":{}}}", r.y, r.q, num(Some(r.now)), num(Some(r.ahead)), num(r.base))).unwrap_or("null".into());
    Ok(format!("{{\"ahead_quarters\":{ahead},\"n\":{},\"called_up\":{up},\"called_up_rose\":{up_rose},\"called_up_fell_or_flat\":{},\"called_down\":{down},\"called_down_fell\":{down_fell},\"called_flat\":{flat},\"direction_right\":{},\"direction_called\":{},\"actual_fell\":{fell},\"median_abs_miss\":{},\"latest\":{latest},\"rows\":[{}]}}",
        done.len(), up - up_rose, up_rose + down_fell, up + down, num(med), list.join(",")))
}

/// 여러 해 앞 전망(2026-12-22 대출 금리 전망 글 갱신): 파일 머리 made,year,value — made 날짜에 낸 year 해의 전망.
/// 실제는 --actual end(그해 마지막 값, 연준 점도표처럼 연말 기준) 또는 avg(연평균, SPF 연간 10년 국채). --lower csv면 위·아래 범위의 가운데.
/// now = 낸 해(made 연도)에 대한 그 전망 자체의 값(그해 추정), base = 그해 실제. 방향은 전망(year) - now, 결과는 실제(year) - base, 둘 다 --flat(기본 0.125) 안이면 제자리.
pub struct PRow { pub made: String, pub my: i64, pub year: i64, pub now: f64, pub proj: f64, pub base: Option<f64>, pub then: Option<f64> }

pub fn projection_rows(path: &str, o: &HashMap<String, String>) -> Result<Vec<PRow>, String> {
    let mut pts = series::load(path)?;
    if let Some(lo) = o.get("lower") {
        let low: HashMap<String, f64> = series::load(lo)?.into_iter().map(|p| (p.date, p.value)).collect();
        pts.retain(|p| low.contains_key(&p.date));
        for p in pts.iter_mut() { p.value = (p.value + low[&p.date]) / 2.0; }
    }
    let last = pts.last().map(|p| p.date.clone()).ok_or("빈 계열")?;
    let avg_mode = o.get("actual").map(String::as_str) == Some("avg");
    let actual = |y: i64| -> Option<f64> {
        let ys = format!("{y}");
        let inyr: Vec<f64> = pts.iter().filter(|p| p.date.starts_with(&ys)).map(|p| p.value).collect();
        if inyr.is_empty() { return None; }
        // --annual: 해마다 값이 하나뿐인 계열(정해진 연 보험료 등)은 그 해 값이 있으면 확정
        if o.contains_key("annual") { return inyr.last().copied(); }
        if avg_mode {
            // 연평균은 해가 끝나야(다음 해 값이 있어야) 확정
            if last.as_str() < format!("{}-01-01", y + 1).as_str() { return None; }
            Some(inyr.iter().sum::<f64>() / inyr.len() as f64)
        } else {
            // 연말 값: 그해 12월 값이 있으면 확정(마지막 회의 뒤), 그 해 마지막 값
            if last.as_str() < format!("{y}-12-01").as_str() { return None; }
            inyr.last().copied()
        }
    };
    let file = o.get("file").ok_or("--file 전망 csv(made,year,value)가 필요")?;
    let text = std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
    let mut lines = text.lines();
    let head: Vec<String> = lines.next().ok_or("빈 파일")?.split(',').map(|h| h.trim().to_lowercase()).collect();
    let col = |n: &str| head.iter().position(|h| h == n).ok_or(format!("열 {n} 없음"));
    let (cm, cy, cv) = (col("made")?, col("year")?, col("value")?);
    let mut raw: Vec<(String, i64, f64)> = Vec::new();
    for l in lines {
        let c: Vec<&str> = l.split(',').collect();
        let (Some(m), Some(y), Some(v)) = (c.get(cm).map(|x| x.trim().to_string()), c.get(cy).and_then(|x| x.trim().parse::<i64>().ok()), c.get(cv).and_then(|x| x.trim().parse::<f64>().ok())) else { continue };
        raw.push((m, y, v));
    }
    let mut rows = Vec::new();
    for (m, y, v) in &raw {
        let my: i64 = m.get(..4).and_then(|x| x.parse().ok()).ok_or("made 날짜")?;
        if *y <= my { continue; }
        let Some(now) = raw.iter().find(|r| &r.0 == m && r.1 == my).map(|r| r.2) else { continue };
        rows.push(PRow { made: m.clone(), my, year: *y, now, proj: *v, base: actual(my), then: actual(*y) });
    }
    if rows.is_empty() { return Err("맞댈 전망이 없음".into()); }
    Ok(rows)
}

fn projections_cmd(path: &str, o: &HashMap<String, String>) -> Result<String, String> {
    let rows = projection_rows(path, o)?;
    let flat = opt_f(o, "flat", 0.125);
    let sign = |d: f64| if d > flat { 1 } else if d < -flat { -1 } else { 0 };
    let hmax = rows.iter().map(|r| r.year - r.my).max().unwrap_or(1);
    let mut out = Vec::new();
    for h in 1..=hmax {
        let done: Vec<&PRow> = rows.iter().filter(|r| r.year - r.my == h && r.base.is_some() && r.then.is_some()).collect();
        let (mut up, mut down, mut fl, mut right, mut above) = (0, 0, 0, 0, 0);
        let (mut abs, mut signed) = (Vec::new(), Vec::new());
        let mut list = Vec::new();
        for r in &done {
            let (b, t) = (r.base.unwrap(), r.then.unwrap());
            let call = sign(r.proj - r.now);
            let got = sign(t - b);
            match call { 1 => up += 1, -1 => down += 1, _ => fl += 1 }
            if call != 0 && call == got { right += 1; }
            if t > r.proj { above += 1; }
            abs.push((r.proj - t).abs()); signed.push(r.proj - t);
            list.push(format!("{{\"made\":{},\"year\":{},\"now\":{},\"projected\":{},\"actual_base\":{},\"actual\":{},\"call\":{},\"outcome\":{},\"right\":{}}}",
                s(&r.made), r.year, num(Some(r.now)), num(Some(r.proj)), num(Some(b)), num(Some(t)), s(["down", "flat", "up"][(call + 1) as usize]), s(["down", "flat", "up"][(got + 1) as usize]), call != 0 && call == got));
        }
        out.push(format!("{{\"horizon_years\":{h},\"n\":{},\"called_up\":{up},\"called_down\":{down},\"called_flat\":{fl},\"direction_right\":{right},\"direction_called\":{},\"actual_above_projection\":{above},\"median_abs_miss\":{},\"median_miss\":{},\"rows\":[{}]}}",
            done.len(), up + down, num(stats::median(&abs)), num(stats::median(&signed)), list.join(",")));
    }
    let open: Vec<String> = rows.iter().filter(|r| r.then.is_none()).map(|r| format!("{{\"made\":{},\"year\":{},\"now\":{},\"projected\":{}}}", s(&r.made), r.year, num(Some(r.now)), num(Some(r.proj)))).collect();
    Ok(format!("{{\"flat_band\":{flat},\"horizons\":[{}],\"open\":[{}]}}", out.join(","), open.join(",")))
}

fn booms_cmd(spec: &str, o: &HashMap<String, String>) -> Result<String, String> {
    let w: usize = o.get("window").and_then(|v| v.parse().ok()).unwrap_or(16);
    let rise = opt_f(o, "rise", 0.40);
    let h: usize = o.get("horizon").and_then(|v| v.parse().ok()).unwrap_or(24);
    let big = opt_f(o, "fall", 0.20);
    let (mut done, mut open) = (Vec::new(), Vec::new());
    let (mut ups, mut tops, mut falls_big, mut gave_half) = (Vec::new(), Vec::new(), 0usize, 0usize);
    for item in spec.split(';').filter(|x| !x.is_empty()) {
        let (name, rest) = item.split_once('=').ok_or("이름=경로 꼴이 필요")?;
        let (path, from) = match rest.split_once('@') { Some((p, f)) => (p, f.to_string()), None => (rest, String::new()) };
        let pts = series::load(path)?;
        let n = pts.len();
        let (mut i, mut floor) = (w, 0usize);
        while i < n {
            // 새 붐의 직전 최저는 앞 붐이 끝난 뒤의 점에서만 고른다(꺾이는 중인 앞 붐의 꼬리를 새 붐으로 세지 않게)
            let lo = pts[(i - w).max(floor)..i].iter().map(|p| p.value).fold(f64::MAX, f64::min);
            if !(lo > 0.0 && pts[i].value >= lo * (1.0 + rise)) { i += 1; continue; }
            if pts[i].date.as_str() < from.as_str() { i += 1 + h; continue; }
            let v0 = pts[i].value;
            if n - (i + 1) < h {
                open.push(format!("{{\"series\":{},\"seen\":{},\"seen_value\":{},\"prior_low\":{},\"latest\":{},\"points_since\":{}}}",
                    s(name), s(&pts[i].date), num(Some(v0)), num(Some(lo)), num(pts.last().map(|p| p.value)), n - 1 - i));
                break;
            }
            // 꼭대기: horizon 안 최고, 그 끝 4점 안이면 넓힌다
            let argmax = |a: usize, e: usize| (a..e).fold(a, |m, j| if pts[j].value > pts[m].value { j } else { m });
            let mut end = i + 1 + h;
            let mut ti = argmax(i + 1, end);
            while ti + 4 >= end && end < n && end < i + 1 + 3 * h { end = (end + 4).min(n); ti = argmax(i + 1, end); }
            let top = pts[ti].value;
            let fe = (ti + 1 + h).min(n);
            let after_min = pts[ti..fe].iter().map(|p| p.value).fold(f64::MAX, f64::min);
            let fall = after_min / top - 1.0;
            let half = after_min <= v0 - (v0 - lo) * 0.5;
            ups.push(top / v0 - 1.0); tops.push((ti - i) as f64);
            if fall <= -big { falls_big += 1; }
            if half { gave_half += 1; }
            done.push(format!("{{\"series\":{},\"seen\":{},\"seen_value\":{},\"prior_low\":{},\"top\":{},\"top_date\":{},\"points_to_top\":{},\"rise_to_top\":{},\"fall_from_top\":{},\"fall_window_complete\":{},\"gave_back_half\":{}}}",
                s(name), s(&pts[i].date), num(Some(v0)), num(Some(lo)), num(Some(top)), s(&pts[ti].date), ti - i, num(Some(top / v0 - 1.0)), num(Some(fall)), fe - ti - 1 == h, half));
            i = (ti + 1..fe).find(|&j| pts[j].value <= top * (1.0 - big)).unwrap_or(fe).max(i + 1);
            floor = i;
            i += 1;
        }
    }
    let n = done.len();
    Ok(format!("{{\"booms\":[{}],\"open\":[{}],\"summary\":{{\"n\":{n},\"median_rise_to_top\":{},\"median_points_to_top\":{},\"fell_big_from_top\":{falls_big},\"gave_back_half\":{gave_half},\"fall_threshold\":{big}}}}}",
        done.join(","), open.join(","), num(stats::median(&ups)), num(stats::median(&tops))))
}

fn spikes_cmd(path: &str, o: &HashMap<String, String>) -> Result<String, String> {
    let pts = load_with(path, o)?;
    let w = o.get("window").and_then(|v| v.parse().ok()).unwrap_or(63);
    let th = opt_f(o, "threshold", 0.30);
    let fwd = list(o, "forward", vec![91, 182, 365]);
    // --drops: 반대 방향(직전 window개 최고 대비 threshold 이상 내린 첫날, episodes::drops). top은 그 뒤 horizon 안 최저, fell_back은 다시 오른 수
    let down = o.contains_key("drops");
    let sp = if down { episodes::drops(&pts, w, th) } else { episodes::spikes(&pts, w, th) };
    let mut j = String::from("{\"spikes\":[");
    let mut gave = Vec::new();
    for (k, &(i, lo, g)) in sp.iter().enumerate() {
        let horizon = *fwd.last().unwrap_or(&365);
        let top = pts[i..].iter().take_while(|p| p.day - pts[i].day <= horizon).fold(&pts[i], |a, p| if (p.value > a.value) != down { p } else { a });
        let f: Vec<String> = fwd.iter().map(|d| format!("\"{d}\":{}", num(forward::after(&pts, pts[i].day, *d)))).collect();
        if let Some(x) = forward::after(&pts, pts[i].day, horizon) { gave.push(x); }
        let _ = write!(j, "{}{{\"start\":{},\"from_low_date\":{},\"gain_at_start\":{},\"top\":{},\"top_date\":{},\"top_gain_from_low\":{},\"forward\":{{{}}}}}",
                       if k > 0 { "," } else { "" }, s(&pts[i].date), s(&pts[lo].date), num(Some(g)), num(Some(top.value)), s(&top.date),
                       num(Some(top.value / pts[lo].value - 1.0)), f.join(","));
    }
    let _ = write!(j, "],\"summary\":{{\"direction\":{},\"n\":{},\"median_change_last_horizon\":{},\"fell_back\":{}}}}}", s(if down { "down" } else { "up" }), sp.len(), num(stats::median(&gave)), gave.iter().filter(|&&x| if down { x > 0.0 } else { x < 0.0 }).count());
    Ok(j)
}

fn monthly_avg(pts: &[series::Point]) -> Vec<(String, f64)> {
    let mut out: Vec<(String, f64, usize)> = Vec::new();
    for p in pts {
        match out.last_mut() {
            Some(l) if l.0 == p.date[..7] => { l.1 += p.value; l.2 += 1; }
            _ => out.push((p.date[..7].to_string(), p.value, 1)),
        }
    }
    out.into_iter().map(|(d, v, n)| (d, v / n as f64)).collect()
}

fn recession_cmd(path: &str, o: &HashMap<String, String>) -> Result<String, String> {
    let spread = monthly_avg(&load_with(path, o)?);
    let flag: HashMap<String, f64> = series::load(o.get("flag").ok_or("--flag <USREC csv> 가 필요")?)?.iter().map(|p| (p.date[..7].to_string(), p.value)).collect();
    let ahead = o.get("ahead").and_then(|v| v.parse().ok()).unwrap_or(12usize);
    let (mut x, mut y) = (vec![], vec![]);
    for (i, (_, v)) in spread.iter().enumerate() {
        if let Some(f) = spread.get(i + ahead).and_then(|(d, _)| flag.get(d)) {
            x.push(*v);
            y.push(*f);
        }
    }
    let (a, b, it) = probit::fit(&x, &y);
    let (d, now) = spread.last().unwrap();
    Ok(format!("{{\"a\":{},\"b\":{},\"iterations\":{it},\"n\":{},\"recession_months\":{},\"sample\":[{},{}],\"latest_month\":{},\"latest_spread\":{},\"probability\":{},\"ahead_months\":{ahead}}}",
               num(Some(a)), num(Some(b)), x.len(), y.iter().filter(|&&v| v >= 1.0).count(), s(&spread[0].0), s(&spread[x.len() - 1].0), s(d), num(Some(*now)),
               num(Some(probit::cdf(a + b * now)))))
}

fn analogs_cmd(paths: &str, o: &HashMap<String, String>) -> Result<String, String> {
    let yoy = o.get("mode").map(|m| m == "yoy").unwrap_or(true);
    let mut cols: Vec<HashMap<String, f64>> = Vec::new();
    for p in paths.split(',') {
        let m = turning::monthly(&series::load(p)?);
        let m = if yoy { series::change_over(&m, 12) } else { m };
        cols.push(m.into_iter().map(|p| (p.date[..7].to_string(), p.value)).collect());
    }
    let mut months: Vec<String> = cols[0].keys().filter(|d| cols.iter().all(|c| c.contains_key(*d))).cloned().collect();
    months.sort();
    let rows: Vec<Vec<f64>> = months.iter().map(|d| cols.iter().map(|c| c[d]).collect()).collect();
    if rows.len() < 30 { return Err("겹치는 달이 너무 적다".into()); }
    let k = o.get("k").and_then(|v| v.parse().ok()).unwrap_or(5);
    let ex = o.get("exclude").and_then(|v| v.parse().ok()).unwrap_or(24);
    let ahead = o.get("ahead").and_then(|v| v.parse().ok()).unwrap_or(12usize);
    let target: Option<HashMap<String, f64>> = match o.get("target") {
        Some(t) => Some(turning::monthly(&series::load(t)?).into_iter().map(|p| (p.date[..7].to_string(), p.value)).collect()),
        None => None,
    };
    let shift = |d: &str, n: usize| { let (y, m): (i32, i32) = (d[..4].parse().unwrap(), d[5..7].parse().unwrap()); let t = y * 12 + m - 1 + n as i32; format!("{}-{:02}", t / 12, t % 12 + 1) };
    let mut j = format!("{{\"now\":{},\"now_values\":[{}],\"analogs\":[", s(months.last().unwrap()), rows.last().unwrap().iter().map(|v| num(Some(*v))).collect::<Vec<_>>().join(","));
    for (n, (i, dist)) in analogs::nearest(&rows, k, ex).iter().enumerate() {
        let after = target.as_ref().and_then(|t| Some(t.get(&shift(&months[*i], ahead))? / t.get(&months[*i])? - 1.0));
        let _ = write!(j, "{}{{\"month\":{},\"distance\":{},\"values\":[{}],\"target_after\":{}}}", if n > 0 { "," } else { "" }, s(&months[*i]), num(Some(*dist)),
                       rows[*i].iter().map(|v| num(Some(*v))).collect::<Vec<_>>().join(","), num(after));
    }
    j.push_str("]}");
    Ok(j)
}

fn passthrough_cmd(path: &str, o: &HashMap<String, String>) -> Result<String, String> {
    let lead = load_with(path, o)?;
    let fol = series::load(o.get("follower").ok_or("--follower <csv> 가 필요")?)?;
    let (w, th) = (o.get("window").and_then(|v| v.parse().ok()).unwrap_or(63), opt_f(o, "threshold", 0.20));
    let hz = list(o, "forward", vec![14, 28, 56, 91]);
    let start = fol[0].day;
    let mut j = String::from("{");
    for (name, evs) in [("up", episodes::spikes(&lead, w, th)), ("down", episodes::drops(&lead, w, th))] {
        let evs: Vec<_> = evs.into_iter().filter(|e| lead[e.0].day >= start).collect();
        let _ = write!(j, "\"{name}\":{{\"n\":{},\"events\":[", evs.len());
        let mut by_h: Vec<Vec<f64>> = vec![vec![]; hz.len()];
        let mut lead_h: Vec<Vec<f64>> = vec![vec![]; hz.len()];
        let (mut moves, mut during, mut during_raw) = (vec![], vec![], vec![]);
        let mut raw_h: Vec<Vec<f64>> = vec![vec![]; hz.len()];
        for (k, &(i, ext, g)) in evs.iter().enumerate() {
            // 선행 지표가 움직이는 동안(직전 저점·고점 -> 문턱을 넘은 날) 후행 지표가 이미 따라온 몫
            if let Some(x) = forward::after(&fol, lead[ext].day, lead[i].day - lead[ext].day) { during.push(x / g.abs()); during_raw.push(x); }
            // 선행 지표가 문턱을 넘은 날(뉴스가 된 날)부터 후행 지표가 N일 동안 더 움직인 양. 반영 비율 = 그 양 / 선행 지표가 이미 움직인 폭
            moves.push(g);
            let f: Vec<String> = hz.iter().enumerate().map(|(h, d)| {
                let x = forward::after(&fol, lead[i].day, *d);
                let l = forward::after(&lead, lead[i].day, *d);
                if let (Some(x), Some(l)) = (x, l) { by_h[h].push(x / g.abs()); lead_h[h].push(l); raw_h[h].push(x); }
                format!("\"{d}\":{}", num(x))
            }).collect();
            let _ = write!(j, "{}{{\"date\":{},\"from\":{},\"lead_move\":{},\"follower\":{{{}}}}}", if k > 0 { "," } else { "" }, s(&lead[i].date), s(&lead[ext].date), num(Some(g)), f.join(","));
        }
        let med: Vec<String> = hz.iter().enumerate().map(|(h, d)| format!("\"{d}\":{{\"follower_change\":{},\"follower_per_lead_move\":{},\"leader_after\":{},\"n\":{}}}", num(stats::median(&raw_h[h])), num(stats::median(&by_h[h])), num(stats::median(&lead_h[h])), by_h[h].len())).collect();
        let _ = write!(j, "],\"median_lead_move\":{},\"median_during_per_lead_move\":{},\"median_during_change\":{},\"median\":{{{}}}}},", num(stats::median(&moves)), num(stats::median(&during)), num(stats::median(&during_raw)), med.join(","));
    }
    j.pop();
    j.push('}');
    Ok(j)
}

fn cycles_cmd(paths: &str, o: &HashMap<String, String>) -> Result<String, String> {
    let mut pts = Vec::new();
    for p in paths.split(',') {
        let mut q = series::load(p)?;
        if let Some(last) = pts.last().map(|x: &series::Point| x.day) {
            q.retain(|x| x.day > last);
        }
        pts.extend(q);
    }
    let flag = match o.get("flag") { Some(f) => series::load(f)?, None => vec![] };
    let within = o.get("within").and_then(|v| v.parse().ok()).unwrap_or(730i64);
    let mut j = String::from("{\"cycles\":[");
    let cs = cycles::cycles(&pts);
    for (k, c) in cs.iter().enumerate() {
        let a = series::day_number(&c.start).unwrap();
        // gap_days: 앞 사이클의 마지막 변화부터 이 사이클 첫 변화까지(마지막 인하 뒤 몇 날 만에 다시 올렸나)
        let gap = if k == 0 { "null".to_string() } else { (a - series::day_number(&cs[k - 1].end).unwrap()).to_string() };
        let rec = if flag.is_empty() { "null".to_string() } else {
            let last_flag = flag.last().map(|f| f.day).unwrap_or(0);
            if a + within > last_flag { "null".into() } else { flag.iter().any(|f| f.day > a && f.day <= a + within && f.value >= 1.0).to_string() }
        };
        // second_days: 첫 변화에서 같은 방향 두 번째 변화까지(첫 인상 뒤 얼마 만에 또 올렸나). 두 번째가 없으면 null
        let second_days = c.second.as_deref().and_then(series::day_number).map_or("null".to_string(), |d| (d - a).to_string());
        let _ = write!(j, "{}{{\"direction\":{},\"start\":{},\"end\":{},\"moves\":{},\"second\":{},\"second_days\":{second_days},\"from\":{},\"to\":{},\"gap_days\":{gap},\"recession_within\":{rec}}}",
                       if k > 0 { "," } else { "" }, s(if c.up { "up" } else { "down" }), s(&c.start), s(&c.end), c.moves, c.second.as_deref().map_or("null".to_string(), s), num(Some(c.from)), num(Some(c.to)));
    }
    j.push_str("]}");
    Ok(j)
}

/// 여러 파일을 이어 붙인다(앞 파일 마지막 날 뒤의 점만): 정책 금리(DFEDTAR+DFEDTARU), 은행 평균 금리(FDIC 옛·새 방식)
fn join_paths(paths: &str) -> Result<Vec<series::Point>, String> {
    let mut pts: Vec<series::Point> = Vec::new();
    for p in paths.split(',') {
        let mut q = series::load(p)?;
        if let Some(last) = pts.last().map(|x| x.day) { q.retain(|x| x.day > last); }
        pts.extend(q);
    }
    Ok(pts)
}

/// beta: 정책 금리 사이클마다 따라가는 금리(--follower, 쉼표로 이어 붙임)가 마지막 변화 뒤 after일까지 움직인 폭과 베타(예금 베타).
/// 따라가는 자료가 시작 전에 없으면 그 사이클은 뺀다. 방향별 베타 중앙값(끝난 사이클만).
/// --spans "1984-86=1984-09-20..1986-08-21;…": 사이클마다 (이름, 정책 변화, 첫 변화부터 따라간 변화, --before일 전부터, 마지막 변화 --after일 뒤까지)
fn spans(paths: &str, o: &HashMap<String, String>) -> Result<Vec<(String, f64, f64, f64, f64)>, String> {
    let (pol, f) = (join_paths(paths)?, join_paths(o.get("follower").ok_or("--follower <csv>[,<newer.csv>] 가 필요")?)?);
    let days = |k: &str, d: i64| o.get(k).and_then(|v| v.parse().ok()).unwrap_or(d);
    let (before, after) = (days("before", 91), days("after", 0));
    o.get("spans").ok_or("--spans 는 이름=시작..끝;…")?.split(';').filter(|x| !x.trim().is_empty()).map(|x| {
        let (n, r) = x.split_once('=').ok_or("--spans 는 이름=시작..끝")?;
        let (a, b) = r.split_once("..").ok_or("--spans 는 이름=시작..끝")?;
        let (dp, df, pre, post) = cycles::span(&pol, &f, a.trim(), b.trim(), before, after).ok_or(format!("{n}: 자료가 그 기간을 덮지 못함"))?;
        Ok((n.trim().to_string(), dp, df, pre, post))
    }).collect()
}

fn beta_cmd(paths: &str, o: &HashMap<String, String>) -> Result<String, String> {
    if o.contains_key("spans") {
        let r = spans(paths, o)?;
        let med = |g: &dyn Fn(&(String, f64, f64, f64, f64)) -> f64| num(stats::median(&r.iter().map(|x| g(x)).collect::<Vec<_>>()));
        let rows: Vec<String> = r.iter().map(|x| format!("{{\"cycle\":{},\"policy_change\":{},\"follower_change\":{},\"share\":{},\"with_run_up\":{},\"share_with_run_up\":{},\"with_follow_up\":{},\"share_with_follow_up\":{}}}", s(&x.0), num(Some(x.1)), num(Some(x.2)), num(Some(x.2 / x.1)), num(Some(x.3)), num(Some(x.3 / x.1)), num(Some(x.4)), num(Some(x.4 / x.1)))).collect();
        return Ok(format!("{{\"cycles\":[{}],\"median_share\":{},\"median_share_with_run_up\":{},\"median_share_with_follow_up\":{}}}", rows.join(","), med(&|x| x.2 / x.1), med(&|x| x.3 / x.1), med(&|x| x.4 / x.1)));
    }
    let pol = join_paths(paths)?;
    let f = join_paths(o.get("follower").ok_or("--follower <csv>[,<newer.csv>] 가 필요")?)?;
    let afters: Vec<i64> = o.get("after").map(|v| v.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or(vec![0, 182, 365]);
    let mut rows = Vec::new();
    let mut by_dir: HashMap<(bool, i64), Vec<f64>> = HashMap::new();
    for c in cycles::cycles(&pol) {
        let parts: Vec<String> = afters.iter().filter_map(|&a| {
            let (f0, f1, b, done) = cycles::beta(&c, &f, a)?;
            if done { by_dir.entry((c.up, a)).or_default().push(b); }
            Some(format!("{{\"after\":{a},\"from\":{},\"to\":{},\"change\":{},\"beta\":{},\"complete\":{done}}}", num(Some(f0)), num(Some(f1)), num(Some(f1 - f0)), num(Some(b))))
        }).collect();
        if parts.is_empty() { continue; }
        rows.push(format!("{{\"direction\":{},\"start\":{},\"end\":{},\"policy_from\":{},\"policy_to\":{},\"policy_change\":{},\"follower\":[{}]}}",
            s(if c.up { "up" } else { "down" }), s(&c.start), s(&c.end), num(Some(c.from)), num(Some(c.to)), num(Some(c.to - c.from)), parts.join(",")));
    }
    let med: Vec<String> = afters.iter().flat_map(|&a| [true, false].map(|up| {
        let v = by_dir.get(&(up, a)).cloned().unwrap_or_default();
        format!("{{\"direction\":{},\"after\":{a},\"n\":{},\"median_beta\":{}}}", s(if up { "up" } else { "down" }), v.len(), num(stats::median(&v)))
    })).collect();
    Ok(format!("{{\"cycles\":[{}],\"median\":[{}]}}", rows.join(","), med.join(",")))
}

fn annual_cmd(path: &str, o: &HashMap<String, String>) -> Result<String, String> {
    // 해마다 가격·배당 포함·물가 뒤 수익률과 요약(2026-12-09 S&P 500 연도별 수익률). --tr 총수익 지수, --div 연간 배당(달), --cpi 소비자물가(달)
    let price = annual::month_ends(&series::load(path)?);
    let tr = match o.get("tr") { Some(f) => annual::month_ends(&series::load(f)?), None => Default::default() };
    let div: std::collections::BTreeMap<String, f64> = match o.get("div") { Some(f) => series::load(f)?.into_iter().map(|p| (p.date[..7].to_string(), p.value)).collect(), None => Default::default() };
    let cpi: std::collections::BTreeMap<String, f64> = match o.get("cpi") { Some(f) => series::load(f)?.into_iter().map(|p| (p.date[..7].to_string(), p.value)).collect(), None => Default::default() };
    let tot = annual::total_index(&price, &tr, &div);
    let ys = annual::years(&price, &tot, &cpi);
    let from: i32 = o.get("from").and_then(|v| v.parse().ok()).unwrap_or(0);
    let near = opt_f(o, "near", 0.02);
    let w = opt_f(o, "bin", 0.10);
    let wins: Vec<usize> = o.get("windows").map(|v| v.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or(vec![5, 10, 20, 30, 50]);
    let full: Vec<&annual::Year> = ys.iter().filter(|y| !y.partial && y.year >= from).collect();
    let summary = |name: &str, get: &dyn Fn(&annual::Year) -> Option<f64>| -> String {
        let v: Vec<(i32, f64)> = full.iter().filter_map(|y| get(y).map(|r| (y.year, r))).collect();
        let rs: Vec<f64> = v.iter().map(|x| x.1).collect();
        if rs.is_empty() { return format!("{}:null", s(name)); }
        let mean = rs.iter().sum::<f64>() / rs.len() as f64;
        let best = v.iter().cloned().fold((0, f64::MIN), |a, b| if b.1 > a.1 { b } else { a });
        let worst = v.iter().cloned().fold((0, f64::MAX), |a, b| if b.1 < a.1 { b } else { a });
        let (nr, ns) = annual::longest_run(&v, |r| r < 0.0);
        let (pr, ps) = annual::longest_run(&v, |r| r >= 0.0);
        let bins: Vec<String> = annual::bins(&v, w).iter().map(|(k, yrs)| format!("{{\"from\":{},\"years\":[{}]}}", num(Some(*k as f64 * w)), yrs.iter().map(|y| y.to_string()).collect::<Vec<_>>().join(","))).collect();
        let windows: Vec<String> = wins.iter().filter(|&&n| n <= rs.len()).map(|&n| {
            // rolling: 같은 길이의 모든 구간(시작 해마다), 최근 구간 하나만으로는 시작 해 운을 못 본다
            let roll = annual::rolling(&v, n).map_or("null".to_string(), |(m, w, med, b, neg)| format!("{{\"count\":{m},\"worst\":[{},{}],\"median\":{},\"best\":[{},{}],\"negative\":{neg}}}", w.0, num(Some(w.1)), num(Some(med)), b.0, num(Some(b.1))));
            format!("{{\"years\":{n},\"from\":{},\"cagr\":{},\"negative\":{},\"rolling\":{roll}}}", v[v.len() - n].0, num(annual::cagr(&rs[rs.len() - n..])), rs[rs.len() - n..].iter().filter(|r| **r < 0.0).count())
        }).collect();
        format!("{}:{{\"n\":{},\"first\":{},\"last\":{},\"mean\":{},\"median\":{},\"cagr\":{},\"best\":[{},{}],\"worst\":[{},{}],\"negative\":{},\"near_mean\":{},\"neg_run\":[{nr},{ns}],\"pos_run\":[{pr},{ps}],\"bins\":[{}],\"windows\":[{}]}}",
            s(name), rs.len(), v[0].0, v[v.len() - 1].0, num(Some(mean)), num(stats::median(&rs)), num(annual::cagr(&rs)), best.0, num(Some(best.1)), worst.0, num(Some(worst.1)),
            rs.iter().filter(|r| **r < 0.0).count(), rs.iter().filter(|r| (**r - mean).abs() <= near).count(), bins.join(","), windows.join(","))
    };
    let rows: Vec<String> = ys.iter().map(|y| format!("{{\"year\":{},\"through\":{},\"price\":{},\"total\":{},\"exact\":{},\"inflation\":{},\"cpi_through\":{},\"real\":{},\"partial\":{}}}",
        y.year, s(&y.through), num(Some(y.price)), num(Some(y.total)), y.exact, num(y.inflation), y.cpi_through.as_deref().map_or("null".into(), s), num(y.real), y.partial)).collect();
    // --monthly: 계산기용 달마다 총수익 지수와 물가(첫 달부터, 물가 없는 달은 null)
    let monthly = if o.contains_key("monthly") {
        format!(",\"monthly\":{{\"start\":{},\"tr\":[{}],\"price\":[{}],\"cpi\":[{}]}}", s(tot.first().map_or("", |t| t.0.as_str())),
            tot.iter().map(|t| format!("{:.6}", t.1)).collect::<Vec<_>>().join(","), price.values().map(|p| format!("{:.4}", p.1)).collect::<Vec<_>>().join(","), tot.iter().map(|t| cpi.get(&t.0).map_or("null".into(), |c| format!("{c}"))).collect::<Vec<_>>().join(","))
    } else { String::new() };
    // 10년대마다(진행 중인 해 빼고) 가격·배당 포함·물가 뒤 연 복리와 배당이 더한 몫(배당 포함 - 가격)
    let mut dec: std::collections::BTreeMap<i32, Vec<&annual::Year>> = Default::default();
    for y in &full { dec.entry(y.year / 10 * 10).or_default().push(y); }
    let decades: Vec<String> = dec.iter().map(|(d, v)| {
        let c = |f: &dyn Fn(&annual::Year) -> Option<f64>| annual::cagr(&v.iter().filter_map(|y| f(y)).collect::<Vec<_>>());
        let (p, t, r) = (c(&|y| Some(y.price)), c(&|y| Some(y.total)), c(&|y| y.real));
        format!("{{\"decade\":{d},\"first\":{},\"last\":{},\"n\":{},\"price\":{},\"total\":{},\"real\":{},\"dividend_add\":{}}}", v[0].year, v[v.len() - 1].year, v.len(), num(p), num(t), num(r), num(t.zip(p).map(|(a, b)| a - b)))
    }).collect();
    // --lows 0.05,0.1,…: 해마다 작년 말 종가 아래 가장 깊은 곳(가격), 그 깊이를 찍은 해 중 손실(배당 포함)로 끝난 해, 손실 해 다음 해(2026-12-11 T59)
    let lows = match o.get("lows") {
        Some(ds) => {
            let daily = series::load(path)?;
            let lo = annual::ytd_lows(&daily);
            let hf: std::collections::HashMap<i32, (f64, String, f64)> = annual::high_falls(&daily).into_iter().map(|h| (h.0, (h.1, h.2, h.3))).collect();
            let by: std::collections::HashMap<i32, &annual::Year> = ys.iter().map(|y| (y.year, y)).collect();
            let rows: Vec<String> = lo.iter().filter(|l| l.0 >= from).map(|(y, low, d, end)| {
                let nx = by.get(&(y + 1)).filter(|n| !n.partial).map(|n| n.total);
                format!("{{\"year\":{y},\"low\":{},\"low_date\":{},\"price\":{},\"total\":{},\"real\":{},\"next_total\":{},\"partial\":{},\"high_fall\":{},\"high_fall_date\":{},\"high_fall_vs_prior\":{}}}", num(Some(*low)), s(d), num(Some(*end)), num(by.get(y).map(|v| v.total)), num(by.get(y).and_then(|v| v.real)), num(nx), by.get(y).map_or(true, |v| v.partial), num(hf.get(y).map(|h| h.0)), hf.get(y).map_or("null".into(), |h| s(&h.1)), num(hf.get(y).map(|h| h.2)))
            }).collect();
            let done: Vec<&(i32, f64, String, f64)> = lo.iter().filter(|l| l.0 >= from && by.get(&l.0).map_or(false, |v| !v.partial)).collect();
            let reach: Vec<String> = ds.split(',').filter_map(|x| x.parse::<f64>().ok()).map(|d| {
                let hit: Vec<i32> = done.iter().filter(|l| l.1 <= -d).map(|l| l.0).collect();
                let down: Vec<String> = hit.iter().filter(|y| by[y].total < 0.0).map(|y| y.to_string()).collect();
                let down_p = hit.iter().filter(|y| by[y].price < 0.0).count();
                // 같은 깊이를 그해 고점에서 잰 해 수(조정 글의 기준): 고점 대비로는 이 깊이였지만 작년 말 아래로는 안 간 해가 차이
                let from_high = done.iter().filter(|l| hf.get(&l.0).map_or(false, |h| h.0 <= -d)).count();
                format!("{{\"depth\":{},\"years\":[{}],\"ended_down\":[{}],\"ended_down_price\":{down_p},\"from_high_years\":{from_high}}}", num(Some(d)), hit.iter().map(|y| y.to_string()).collect::<Vec<_>>().join(","), down.join(","))
            }).collect();
            // 다음 해(둘 다 끝난 해): 손실 해 뒤와 이익 해 뒤
            let nexts = |f: &dyn Fn(f64) -> bool| -> String {
                let v: Vec<f64> = full.iter().filter(|y| f(y.total)).filter_map(|y| by.get(&(y.year + 1)).filter(|n| !n.partial).map(|n| n.total)).collect();
                format!("{{\"n\":{},\"up\":{},\"median\":{},\"worst\":{},\"best\":{}}}", v.len(), v.iter().filter(|r| **r >= 0.0).count(), num(stats::median(&v)), num(v.iter().cloned().reduce(f64::min)), num(v.iter().cloned().reduce(f64::max)))
            };
            // 손실 해의 크기(배당 포함 평균·중간값), 10년대마다 손실 해 수, 손실 없이 이어진 7년 이상, --rec(침체 달 0/1, NBER)로 해마다 침체 달 수
            let losses: Vec<f64> = full.iter().filter(|y| y.total < 0.0).map(|y| y.total).collect();
            let mut dec: std::collections::BTreeMap<i32, (usize, usize)> = Default::default();
            for y in &full { let e = dec.entry(y.year / 10 * 10).or_default(); e.0 += 1; if y.total < 0.0 { e.1 += 1; } }
            let mut runs: Vec<(i32, usize)> = Vec::new();
            let mut cur: Option<(i32, usize)> = None;
            for y in &full { if y.total >= 0.0 { cur = Some(cur.map_or((y.year, 1), |(a, n)| (a, n + 1))); } else if let Some(c) = cur.take() { runs.push(c); } }
            if let Some(c) = cur { runs.push(c); }
            // 손실이 2년 이상 이어진 구간과 그 구간의 누적 변화(배당 포함): 한 해 손실과 크기를 견준다
            let mut lruns: Vec<(i32, usize, f64)> = Vec::new();
            let mut lc: Option<(i32, usize, f64)> = None;
            for y in &full { if y.total < 0.0 { lc = Some(lc.map_or((y.year, 1, 1.0 + y.total), |(a, n, g)| (a, n + 1, g * (1.0 + y.total)))); } else if let Some(c) = lc.take() { lruns.push(c); } }
            if let Some(c) = lc { lruns.push(c); }
            let loss_runs: Vec<String> = lruns.iter().filter(|r| r.1 >= 2).map(|(a, n, g)| format!("{{\"start\":{a},\"years\":{n},\"total\":{}}}", num(Some(g - 1.0)))).collect();
            let rec: std::collections::BTreeMap<String, f64> = match o.get("rec") { Some(f) => series::load(f)?.into_iter().map(|p| (p.date[..7].to_string(), p.value)).collect(), None => Default::default() };
            let recs: Vec<String> = if rec.is_empty() { vec![] } else { full.iter().map(|y| format!("{{\"year\":{},\"months\":{}}}", y.year, (1..=12).filter(|m| rec.get(&format!("{}-{:02}", y.year, m)).map_or(false, |v| *v > 0.5)).count())).collect() };
            format!(",\"lows\":{{\"years\":[{}],\"reach\":[{}],\"after_loss\":{},\"after_gain\":{},\"loss_mean\":{},\"loss_median\":{},\"by_decade\":[{}],\"gain_runs\":[{}],\"loss_runs\":[{}],\"recession_months\":[{}]}}", rows.join(","), reach.join(","), nexts(&|r| r < 0.0), nexts(&|r| r >= 0.0),
                num(if losses.is_empty() { None } else { Some(losses.iter().sum::<f64>() / losses.len() as f64) }), num(stats::median(&losses)),
                dec.iter().map(|(d, (n, l))| format!("{{\"decade\":{d},\"years\":{n},\"losing\":{l}}}")).collect::<Vec<_>>().join(","),
                runs.iter().filter(|r| r.1 >= 7).map(|(a, n)| format!("{{\"start\":{a},\"years\":{n}}}")).collect::<Vec<_>>().join(","), loss_runs.join(","), recs.join(","))
        }
        None => String::new(),
    };
    Ok(format!("{{\"years\":[{}],{},{},{},\"decades\":[{}]{}{}}}", rows.join(","), summary("price", &|y| Some(y.price)), summary("total", &|y| Some(y.total)), summary("real", &|y| y.real), decades.join(","), monthly, lows))
}

fn follow_cmd(paths: &str, o: &HashMap<String, String>) -> Result<String, String> {
    let lead = join_paths(paths)?;
    let f = join_paths(o.get("follower").ok_or("--follower <csv> 가 필요")?)?;
    let window: i64 = o.get("window").and_then(|v| v.parse().ok()).unwrap_or(30);
    let since = o.get("split").cloned();
    let early: i64 = o.get("early").and_then(|v| v.parse().ok()).unwrap_or(1);
    let (rows, alone) = cycles::follow(&lead, &f, window, early);
    let part = |after: bool| -> String {
        let r: Vec<&cycles::Follow> = rows.iter().filter(|x| since.as_ref().map_or(!after, |s| (x.date.as_str() >= s.as_str()) == after)).collect();
        let lags: Vec<f64> = r.iter().filter_map(|x| x.lag.map(|v| v as f64)).collect();
        let same: Vec<&&cycles::Follow> = r.iter().filter(|x| x.follow_change.map_or(false, |y| (y - x.lead_change).abs() < 1e-9)).collect();
        let a: Vec<&(String, f64)> = alone.iter().filter(|(d, _)| since.as_ref().map_or(!after, |s| (d.as_str() >= s.as_str()) == after)).collect();
        format!("{{\"lead_changes\":{},\"followed\":{},\"within_1_day\":{},\"same_size\":{},\"median_lag\":{},\"max_lag\":{},\"follower_alone\":{}}}",
            r.len(), lags.len(), lags.iter().filter(|&&v| v <= 1.0).count(), same.len(), num(stats::median(&lags)), num(lags.iter().cloned().reduce(f64::max)), a.len())
    };
    let list: Vec<String> = rows.iter().map(|x| format!("{{\"date\":{},\"lead_change\":{},\"lag\":{},\"follow_change\":{}}}", s(&x.date), num(Some(x.lead_change)), x.lag.map_or("null".into(), |v| v.to_string()), num(x.follow_change))).collect();
    let al: Vec<String> = alone.iter().map(|(d, y)| format!("{{\"date\":{},\"change\":{}}}", s(d), num(Some(*y)))).collect();
    let summary = match &since { Some(sp) => format!("\"before\":{},\"since\":{},\"split\":{}", part(false), part(true), s(sp)), None => format!("\"all\":{}", part(false)) };
    Ok(format!("{{{summary},\"changes\":[{}],\"follower_alone\":[{}]}}", list.join(","), al.join(",")))
}

pub fn monthly_payment(loan: f64, annual_pct: f64, years: f64) -> f64 {
    let (r, n) = (annual_pct / 1200.0, years * 12.0);
    if r == 0.0 { loan / n } else { loan * r / (1.0 - (1.0 + r).powf(-n)) }
}

/// 월 상환액 pay로 갚을 수 있는 최대 대출(monthly_payment의 역)
fn max_loan(pay: f64, rate: f64, years: f64) -> f64 {
    let r = rate / 1200.0;
    let n = years * 12.0;
    if r == 0.0 { pay * n } else { pay * (1.0 - (1.0 + r).powf(-n)) / r }
}

#[cfg(test)]
mod max_loan_test {
    #[test]
    fn max_loan_inverts_payment() {
        let l = super::max_loan(2137.87, 7.21, 30.0);
        assert!((l - 314640.0).abs() < 5.0);
        assert!((super::monthly_payment(l, 7.21, 30.0) - 2137.87).abs() < 0.01);
    }
}

/// 기간 months개월 고정금리 할부의 (월 납입금, 총이자)
/// 그 몫(slice)의 월 납입금이 diff가 되는 연 금리(%). diff가 0 이하이거나 무이자보다 작으면 None
fn marginal_rate(slice: f64, diff: f64, years: f64) -> Option<f64> {
    if diff <= slice / (years * 12.0) { return None; }
    let (mut lo, mut hi) = (0.0_f64, 200.0_f64);
    for _ in 0..100 {
        let mid = (lo + hi) / 2.0;
        if slice / max_loan(1.0, mid, years) > diff { hi = mid } else { lo = mid }
    }
    Some((lo + hi) / 2.0)
}

#[cfg(test)]
mod marginal_test {
    #[test]
    fn slice_above_limit_costs_more_than_either_rate() {
        // 900,000 at 7.475 vs 855,400 at 7.136: about 13.4% on the last 44,600 (점보 글 계산)
        let pj = 900000.0 / super::max_loan(1.0, 7.475, 30.0);
        let pc = 855400.0 / super::max_loan(1.0, 7.136, 30.0);
        let r = super::marginal_rate(44600.0, pj - pc, 30.0).unwrap();
        assert!((r - 13.42).abs() < 0.02, "{r}");
        // 점보가 더 싸면 한도 위 몫은 무이자보다도 싸다: None
        let pj2 = 900000.0 / super::max_loan(1.0, 6.8, 30.0);
        assert!(super::marginal_rate(44600.0, pj2 - pc, 30.0).is_none());
    }
}

fn term_cost(loan: f64, annual_pct: f64, months: f64) -> (f64, f64) {
    let pay = monthly_payment(loan, annual_pct, months / 12.0);
    (pay, pay * months - loan)
}

/// 잔액 balance를 연이율 annual_pct로 달마다 pay씩 갚을 때 (걸린 달, 낸 이자). 이자가 납입금 이상이면 None(영영 못 갚음)
fn payoff(balance: f64, annual_pct: f64, pay: f64) -> Option<(u32, f64)> {
    let r = annual_pct / 100.0 / 12.0;
    if balance * r >= pay {
        return None;
    }
    let (mut b, mut months, mut interest) = (balance, 0u32, 0.0);
    while b > 1e-9 {
        let i = b * r;
        interest += i;
        b = b + i - pay.min(b + i);
        months += 1;
    }
    Some((months, interest))
}

#[cfg(test)]
mod term_cost_test {
    #[test]
    fn longer_term_lowers_payment_raises_interest() {
        let (p36, i36) = super::term_cost(30000.0, 7.47, 36.0);
        let (p60, i60) = super::term_cost(30000.0, 7.47, 60.0);
        assert!(p60 < p36 && i60 > i36);
        assert!((p60 - 601.0).abs() < 1.0, "{p60}");
        assert!((super::term_cost(1200.0, 0.0, 12.0).1).abs() < 1e-9);
    }

    #[test]
    fn payoff_matches_installment_and_flags_never() {
        // 할부 공식의 납입금으로 같은 금리 잔액을 갚으면 같은 달 수·같은 이자
        let (pay, int) = super::term_cost(10000.0, 11.9, 24.0);
        let (m, i) = super::payoff(10000.0, 11.9, pay).unwrap();
        assert_eq!(m, 24);
        assert!((i - int).abs() < 0.5, "{i} vs {int}");
        // 더 높은 금리는 같은 납입금으로 더 오래, 더 많은 이자
        let (m2, i2) = super::payoff(10000.0, 22.36, pay).unwrap();
        assert!(m2 > 24 && i2 > int);
        assert!(super::payoff(10000.0, 24.0, 200.0).is_none());
    }
}

fn payment_cmd(o: &HashMap<String, String>) -> Result<String, String> {
    let loan = opt_f(o, "loan", 300000.0);
    let years = opt_f(o, "years", 30.0);
    let rates: Vec<f64> = o.get("rates").ok_or("--rates a,b 가 필요")?.split(',').filter_map(|x| x.parse().ok()).collect();
    // --interest-only: 카드·HELOC처럼 이자만 내는 잔액의 달 이자(잔액 × 연이율 / 12). 금리가 오를 때 '월 얼마 더'를 보이려고(2026-11-18)
    if o.contains_key("interest-only") {
        let p: Vec<String> = rates.iter().map(|r| format!("{{\"rate\":{r},\"monthly_interest\":{}}}", num(Some((loan * r / 100.0 / 12.0 * 100.0).round() / 100.0)))).collect();
        return Ok(format!("{{\"balance\":{loan},\"payments\":[{}],\"method\":\"Interest-only monthly cost: balance x annual rate / 12.\"}}", p.join(",")));
    }
    // --incomes 50000,70000 [--share 0.3 --down 0.09]: 연 소득마다 원리금이 소득의 share가 되는 최대 대출·집값(계산기 반대 방향, 2026-12-03 첫 구매자 '연봉 7만 달러로 얼마짜리 집')
    if let Some(inc) = o.get("incomes") {
        // --other m: 세금·보험처럼 같은 몫에서 먼저 나가는 달 비용(원리금에 쓸 돈이 그만큼 준다)
        let (share, down, other) = (opt_f(o, "share", 0.3), opt_f(o, "down", 0.2), opt_f(o, "other", 0.0));
        let rows: Vec<String> = inc.split(',').filter_map(|x| x.trim().parse::<f64>().ok()).flat_map(|i| rates.iter().map(move |r| (i, *r))).map(|(i, r)| {
            let l = max_loan((i / 12.0 * share - other).max(0.0), r, years);
            format!("{{\"income\":{i},\"rate\":{r},\"payment\":{},\"loan\":{},\"price\":{}}}", (i / 12.0 * share - other).max(0.0).round(), l.round(), (l / (1.0 - down)).round())
        }).collect();
        return Ok(format!("{{\"share\":{share},\"down\":{down},\"years\":{years},\"rows\":[{}],\"method\":\"Largest loan whose fixed monthly payment equals share x income / 12: payment x (1 - (1 + r)^-n) / r; price = loan / (1 - down). Principal and interest only.\"}}", rows.join(",")));
    }
    // --limit 855400 --above-rate 7.475 --loans a,b: 한도를 넘는 대출(점보)은 전체에 높은 금리가 붙는다. 한도까지만 빌릴 때(--rates 첫 값)와 비교해
    // 한도 위 몫에 실제로 드는 연 금리(그 몫의 월 납입금 = 두 납입금의 차가 되는 금리, 이분법). 점보 금리 글(2026-12-18)
    if let Some(lim) = o.get("limit").and_then(|x| x.parse::<f64>().ok()) {
        let hi = opt_f(o, "above-rate", f64::NAN);
        if hi.is_nan() { return Err("--above-rate 가 필요".into()); }
        let lo = rates[0];
        let rows: Vec<String> = o.get("loans").ok_or("--loans a,b 가 필요")?.split(',').filter_map(|x| x.trim().parse::<f64>().ok()).filter(|l| *l > lim).map(|l| {
            let (pj, pc) = (l / max_loan(1.0, hi, years), lim / max_loan(1.0, lo, years));
            let slice = l - lim;
            let eff = marginal_rate(slice, pj - pc, years);
            format!("{{\"loan\":{l},\"monthly_above\":{},\"monthly_at_limit\":{},\"extra_down\":{slice},\"monthly_saving\":{},\"slice_rate\":{}}}", pj.round(), pc.round(), (pj - pc).round(), num(eff.map(|e| (e * 100.0).round() / 100.0)))
        }).collect();
        return Ok(format!("{{\"limit\":{lim},\"rate_at_limit\":{lo},\"rate_above\":{hi},\"years\":{years},\"rows\":[{}],\"method\":\"Whole loan at the above-limit rate vs a loan equal to the limit at the limit rate (the rest paid as extra down payment). slice_rate: the annual rate at which a loan the size of the slice above the limit has a monthly payment equal to the difference between the two payments (bisection); null if the difference is zero or less. Principal and interest only.\"}}", rows.join(",")));
    }
    // --terms 36,48,60,72: 기간(개월)마다 월 납입금과 총이자(자동차 대출: 월 납입금이 싼 긴 기간이 총이자로는 비싸다, 2026-12-12)
    if let Some(t) = o.get("terms") {
        let rows: Vec<String> = t.split(',').filter_map(|x| x.trim().parse::<f64>().ok()).flat_map(|m| rates.iter().map(move |r| (m, *r))).map(|(m, r)| {
            let (pay, int) = term_cost(loan, r, m);
            format!("{{\"months\":{m},\"rate\":{r},\"monthly\":{},\"total_interest\":{}}}", num(Some((pay * 100.0).round() / 100.0)), num(Some(int.round())))
        }).collect();
        // --versus 22.36: 같은 월 납입금으로 그 금리의 잔액(카드)을 갚을 때 걸리는 달과 이자(부채 통합: 개인 대출 대 카드, 2026-12-13)
        if let Some(v) = o.get("versus").and_then(|x| x.parse::<f64>().ok()) {
            let rows: Vec<String> = t.split(',').filter_map(|x| x.trim().parse::<f64>().ok()).flat_map(|m| rates.iter().map(move |r| (m, *r))).map(|(m, r)| {
                // --fee f: 대출 수수료(받는 돈에서 떼임)를 감안해 loan/(1-f)을 빌린다. 비용 = 이자 + 수수료, 카드는 같은 월 납입금으로
                let fee = opt_f(o, "fee", 0.0);
                let gross = loan / (1.0 - fee);
                let (pay, int) = term_cost(gross, r, m);
                let int = int + (gross - loan);
                let other = match payoff(loan, v, pay) { Some((n, i)) => format!("{{\"months\":{n},\"total_interest\":{}}}", num(Some(i.round()))), None => "null".into() };
                format!("{{\"months\":{m},\"rate\":{r},\"monthly\":{},\"total_interest\":{},\"versus\":{other}}}", num(Some((pay * 100.0).round() / 100.0)), num(Some(int.round())))
            }).collect();
            return Ok(format!("{{\"loan\":{loan},\"versus_rate\":{v},\"rows\":[{}],\"method\":\"Installment loan as in --terms; versus: the same balance at the versus rate, paid down with the same monthly payment, interest charged monthly on the remaining balance (no new charges, no fees), months until paid off and interest paid.\"}}", rows.join(",")));
        }
        return Ok(format!("{{\"loan\":{loan},\"rows\":[{}],\"method\":\"Fixed-rate installment loan: monthly payment = loan x r / (1 - (1 + r)^-n), r = annual rate / 12, n = months; total interest = payment x n - loan.\"}}", rows.join(",")));
    }
    let p: Vec<String> = rates.iter().map(|r| format!("{{\"rate\":{r},\"monthly\":{}}}", num(Some((monthly_payment(loan, *r, years) * 100.0).round() / 100.0)))).collect();
    Ok(format!("{{\"loan\":{loan},\"years\":{years},\"payments\":[{}],\"method\":\"Fixed-rate monthly payment: loan x r / (1 - (1 + r)^-n), r = annual rate / 12, n = months.\"}}", p.join(",")))
}

fn export_cmd(path: &str, o: &HashMap<String, String>) -> Result<String, String> {
    let mut m = turning::monthly(&load_with(path, o)?);
    if let Some(y) = o.get("from") {
        m.retain(|p| p.date[..4] >= y[..]);
    }
    let first = m.first().ok_or("자료 없음")?;
    let (mut y, mut mo) = (first.date[..4].parse::<i32>().unwrap(), first.date[5..7].parse::<i32>().unwrap());
    let mut vals = Vec::new();
    let mut k = 0;
    let mut last = first.value;
    while k < m.len() {
        let key = format!("{y}-{mo:02}");
        if m[k].date[..7] == key {
            last = m[k].value;
            k += 1;
        }
        vals.push(format!("{}", (last * 1e4).round() / 1e4));
        mo += 1;
        if mo > 12 { mo = 1; y += 1; }
    }
    let json = format!("{{\"start\":{},\"v\":[{}]}}", s(&first.date[..7]), vals.join(","));
    let out = o.get("out").ok_or("--out <json> 이 필요")?;
    std::fs::write(out, &json).map_err(|e| format!("{out}: {e}"))?;
    Ok(format!("{{\"out\":{},\"months\":{},\"start\":{}}}", s(out), vals.len(), s(&first.date[..7])))
}

/// yearly: 해마다 평균·최저·최고. --minus <csv> [--minus-window n]이면 같은 주들의 차이(금리 - 국채) 평균과 바탕(국채) 평균도.
/// rebounds: 정점(값 >= --peak) 뒤 바닥에서 --rise 이상 다시 오른 첫 점마다, 그 뒤 --forward 개 점 뒤 값과 그 사이 최고, --also 계열의 바닥→반등 변화
fn rebounds_cmd(path: &str, o: &HashMap<String, String>) -> Result<String, String> {
    let pts = load_with(path, o)?;
    let peak: f64 = o.get("peak").and_then(|v| v.parse().ok()).ok_or("--peak 가 필요")?;
    let rise: f64 = o.get("rise").and_then(|v| v.parse().ok()).unwrap_or(1.0);
    let cool: f64 = o.get("cool").and_then(|v| v.parse().ok()).unwrap_or(f64::INFINITY);
    let fwd: Vec<usize> = o.get("forward").map(|f| f.split(',').filter_map(|v| v.parse().ok()).collect()).unwrap_or(vec![12, 24]);
    let also = match o.get("also") { Some(c) => Some(load_with(c, o)?), None => None };
    let at = |s: &[series::Point], d: i64| s.iter().filter(|p| p.day <= d).last().filter(|p| d - p.day < 40).map(|p| p.value);
    let rows: Vec<String> = episodes::rebounds(&pts, peak, rise, cool).iter().map(|&(pk, lo, hit)| {
        let (p, l) = (&pts[pk], &pts[lo]);
        let tail = match hit {
            Some(h) => {
                let r = &pts[h];
                let f: Vec<String> = fwd.iter().map(|&n| {
                    let v = pts.get(h + n).map(|x| x.value);
                    let mx = if h + n < pts.len() { pts[h..=h + n].iter().fold(&pts[h], |a, x| if x.value > a.value { x } else { a }) } else { &pts[h] };
                    let av = pts.get(h + n).and_then(|x| also.as_deref().and_then(|a| at(a, x.day)));
                    format!("{{\"n\":{n},\"value\":{},\"max\":{},\"max_date\":{},\"also\":{}}}", num(v), num(v.map(|_| mx.value)), if v.is_some() { s(&mx.date) } else { "null".into() }, num(av))
                }).collect();
                let (al, ar) = (also.as_deref().and_then(|a| at(a, l.day)), also.as_deref().and_then(|a| at(a, r.day)));
                format!("\"rebound\":{},\"rebound_value\":{},\"months_low_to_rebound\":{},\"after\":[{}],\"also_low\":{},\"also_rebound\":{},\"also_change\":{},\"last\":{},\"last_date\":{},\"also_last\":{}",
                    s(&r.date), num(Some(r.value)), h - lo, f.join(","), num(al), num(ar), num(al.zip(ar).map(|(a, b)| b - a)), num(pts.last().map(|x| x.value)), s(&pts.last().unwrap().date), num(also.as_deref().and_then(|a| at(a, pts.last().unwrap().day))))
            }
            None => format!("\"rebound\":null,\"ongoing\":true,\"now\":{},\"now_date\":{}", num(pts.last().map(|x| x.value)), s(&pts.last().unwrap().date)),
        };
        format!("{{\"peak\":{},\"peak_date\":{},\"low\":{},\"low_date\":{},\"months_peak_to_low\":{},{tail}}}", num(Some(p.value)), s(&p.date), num(Some(l.value)), s(&l.date), lo - pk)
    }).collect();
    Ok(format!("{{\"peak\":{peak},\"rise\":{rise},\"cool\":{},\"n\":{},\"cases\":[{}]}}", num(cool.is_finite().then_some(cool)), rows.len(), rows.join(",")))
}

fn yearly_cmd(path: &str, o: &HashMap<String, String>) -> Result<String, String> {
    // --afford면 몫 계열로 해마다(구매 부담 지수 연도 표, 2026-12-03)
    let pts = if o.contains_key("afford") { load_with(path, o)? } else { series::load(path)? };
    // --prepend <옛.csv>: 단위가 같은 옛 계열을 앞에 잇는다. --times k: 값에 k를 곱한다(세후 금리 = 금리 × (1 - 세율), 2026-12-07)
    let pts = match o.get("prepend") { Some(old) if !o.contains_key("afford") => series::prepend(&pts, &series::load(old)?), _ => pts };
    let pts: Vec<series::Point> = match o.get("times").and_then(|v| v.parse::<f64>().ok()) { Some(k) if !o.contains_key("afford") => pts.into_iter().map(|p| series::Point { value: p.value * k, ..p }).collect(), _ => pts };
    let gap = match o.get("minus") {
        Some(c) => {
            // --minus-scale k: 빼는 계열에 k를 곱한다(휘발유 - 원유/42)
            let k: f64 = o.get("minus-scale").and_then(|v| v.parse().ok()).unwrap_or(1.0);
            let by = series::load(c)?;
            let by = if o.contains_key("fill-gaps") { series::fill_months(&by) } else { by };
            // --minus-pct-change n: 빼는 계열을 n달 변화율(%)로(예금 금리 - 1년 물가 = 해마다 실질 수익률, 2026-12-07 CD 금리 역사)
            let by = match o.get("minus-pct-change").and_then(|v| v.parse().ok()) {
                Some(n) => series::change_over(&by, n).into_iter().map(|p| series::Point { value: p.value * 100.0, ..p }).collect(),
                None => by,
            };
            let by: Vec<series::Point> = by.into_iter().map(|p| series::Point { value: p.value * k, ..p }).collect();
            Some(match o.get("minus-window").and_then(|v| v.parse().ok()) { Some(n) => series::minus_window(&pts, &by, n), None => series::minus(&pts, &by) })
        }
        None => None,
    };
    let last = pts.last().ok_or("자료 없음")?;
    // --decades: 10년대마다 평균·가장 낮은 주와 높은 주(날짜 포함). 'interest rates in the 1970s', 'highest mortgage rates in history'(2026-12-09 대출 금리 역사 갱신)
    if o.contains_key("decades") {
        let mut d: std::collections::BTreeMap<i32, Vec<&series::Point>> = Default::default();
        for p in &pts { d.entry(p.date[..4].parse::<i32>().unwrap_or(0) / 10 * 10).or_default().push(p); }
        let rows: Vec<String> = d.iter().map(|(k, v)| {
            let lo = v.iter().min_by(|a, b| a.value.partial_cmp(&b.value).unwrap()).unwrap();
            let hi = v.iter().max_by(|a, b| a.value.partial_cmp(&b.value).unwrap()).unwrap();
            format!("{{\"decade\":{k},\"n\":{},\"first\":{},\"last\":{},\"mean\":{},\"low\":{},\"low_date\":{},\"high\":{},\"high_date\":{}}}", v.len(), s(&v[0].date), s(&v[v.len() - 1].date),
                num(Some(v.iter().map(|p| p.value).sum::<f64>() / v.len() as f64)), num(Some(lo.value)), s(&lo.date), num(Some(hi.value)), s(&hi.date))
        }).collect();
        return Ok(format!("{{\"last\":{},\"decades\":[{}]}}", s(&last.date), rows.join(",")));
    }
    let gy: HashMap<i32, (usize, f64)> = gap.as_deref().map(series::by_year).unwrap_or_default().into_iter().map(|r| (r.0, (r.1, r.2))).collect();
    let rows: Vec<String> = series::by_year(&pts).iter().map(|r| {
        let g = gy.get(&r.0);
        format!("{{\"year\":{},\"n\":{},\"mean\":{},\"low\":{},\"high\":{},\"gap_mean\":{},\"base_mean\":{}}}", r.0, r.1, num(Some(r.2)), num(Some(r.3)), num(Some(r.4)),
            num(g.map(|x| x.1)), num(g.filter(|x| x.0 == r.1).map(|x| r.2 - x.1)))
    }).collect();
    Ok(format!("{{\"last\":{},\"years\":[{}]}}", s(&last.date), rows.join(",")))
}

/// cond: 두 계열을 달 평균으로 맞추고 n개월 변화를 짝짓는다. x는 차이(금리 %p), y는 변화율. (달, x 변화, y 변화)
fn cond_rows(path: &str, o: &HashMap<String, String>) -> Result<Vec<(String, f64, f64)>, String> {
    let n: usize = o.get("months").and_then(|v| v.parse().ok()).unwrap_or(12);
    let mut y: HashMap<String, f64> = monthly_avg(&series::load(path)?).into_iter().collect();
    let xs = monthly_avg(&series::load(o.get("x").ok_or("--x <csv> 가 필요")?)?);
    // --payment: 주 계열(집값)을 그달 금리(--x, 연 %)의 30년 고정 월 상환액으로 바꾼다 = 집값 × r/(1-(1+r)^-360)
    // '금리가 내려도 집값이 오르면 실제 상환액은?'(2026-12-01 기다릴까 글)
    if o.contains_key("payment") {
        let xr: HashMap<&String, f64> = xs.iter().map(|(m, v)| (m, *v)).collect();
        y = y.into_iter().filter_map(|(m, p)| { let r = xr.get(&m)? / 1200.0; Some((m, p * r / (1.0 - (1.0 + r).powi(-360)))) }).collect();
    }
    let mut out = Vec::new();
    for i in n..xs.len() {
        let (m, m0) = (&xs[i].0, &xs[i - n].0);
        if let (Some(a), Some(b)) = (y.get(m0), y.get(m)) { out.push((m.clone(), xs[i].1 - xs[i - n].1, b / a - 1.0)); }
    }
    if out.is_empty() { return Err("겹치는 달이 없음".into()); }
    Ok(out)
}

fn cond_cmd(path: &str, o: &HashMap<String, String>) -> Result<String, String> {
    let rows = cond_rows(path, o)?;
    let at = opt_f(o, "at", 1.0);
    let past = &rows[..rows.len() - 1];
    let grp = |f: &dyn Fn(f64) -> bool| { let v: Vec<f64> = past.iter().filter(|r| f(r.1)).map(|r| r.2).collect(); format!("{{\"n\":{},\"y_up\":{},\"y_median\":{}}}", v.len(), v.iter().filter(|&&g| g > 0.0).count(), num(stats::median(&v))) };
    let xv: Vec<f64> = past.iter().map(|r| r.1).collect();
    let yv: Vec<f64> = past.iter().map(|r| r.2).collect();
    let (mx, my) = (xv.iter().sum::<f64>() / xv.len() as f64, yv.iter().sum::<f64>() / yv.len() as f64);
    let cov: f64 = xv.iter().zip(&yv).map(|(a, b)| (a - mx) * (b - my)).sum();
    let corr = cov / (xv.iter().map(|a| (a - mx).powi(2)).sum::<f64>().sqrt() * yv.iter().map(|b| (b - my).powi(2)).sum::<f64>().sqrt());
    let last = rows.last().unwrap();
    Ok(format!("{{\"months\":{},\"first\":{},\"pairs\":{},\"x_fell\":{},\"x_rose\":{},\"x_between\":{},\"corr\":{},\"now\":{{\"month\":{},\"x_change\":{},\"y_change\":{}}}}}",
        o.get("months").map(String::as_str).unwrap_or("12"), s(&rows[0].0), past.len(), grp(&|v| v <= -at), grp(&|v| v >= at), grp(&|v| v > -at && v < at), num(Some(corr)), s(&last.0), num(Some(last.1)), num(Some(last.2))))
}

/// 방법 한 줄(글 끝 "How we did this"의 재료)과 재현 정보.
fn with_meta(j: String, cmd: &str, path: &str, o: &HashMap<String, String>) -> String {
    let method = match cmd {
        "drawdowns" => "Episodes: every close at least the threshold below the prior record, followed to the lowest close and to a new record (peak-to-trough drawdown). 'Back' is the first later close above the threshold line before a new record; back_before_deep counts completed episodes that got back above it before reaching the deep line, back_then_deep those that still reached it later.",
        "position" => "Rank of the latest value among all observations in the period; 'last at or below' is the most recent earlier date with an equal or lower value.",
        "turning" => "Bull and bear phases dated with the Pagan and Sossounov (2003) rules on month-end values; the last turning point is provisional.",
        "sahm" => "Sahm rule: three-month average unemployment rate minus its low over the prior 12 months; 0.50 point or more signals recession (Sahm 2019).",
        "booms" => "For each series, the first point that rose the threshold or more above its lowest value of the prior window (when a boom became visible); then its highest value over the next horizon points (searched further while it is still making new highs), the fall from that top to the lowest value over the horizon after the top, and whether that low gave back half the rise from the prior low. A new boom is looked for only after the last one ended (its first fall of the threshold from the top, or the end of the window), so one boom is not counted twice. Booms whose horizon has not finished are listed as open.",
        "spikes" => "Spikes: first day a series closed the threshold or more above its low of the prior window, then its high and later changes.",
        "recession-prob" => "Probit model of a recession the given months ahead on the monthly average 10-year minus 3-month Treasury spread (Estrella and Mishkin form), fitted on our FRED data; in-sample.",
        "analogs" => "Nearest past months to today on the standardized values of the listed series, at least the exclusion window apart (nearest-neighbor analogs).",
        "passthrough" => "For every rise or fall of the threshold or more in the leading series within the window, the later change in the following series from the day the threshold was crossed, divided by the size of the leading move (pass-through).",
        "follow" => "For every change in the lead series (a policy target), the first change in the follower series in the same direction from --early days before (default 1: a target is often dated the day after the announcement, when banks have already moved) to the window days after; lag is days from the lead change; same size means the follower moved by exactly the lead's change. Follower changes with no lead change within the window before or after are counted as moving alone. With --split, the counts are given before and since that date.",
        "layers" => "Each bar splits the total on that date into the given parts (each series at its latest value on or before the date) and what is left over; parts are drawn in order and the leftover last.",
        "passon" => "For each easing cycle, from the day of the first cut to the day of the last: how far the policy rate fell (day before the first cut to the last cut) and how far the follower rate moved over the same stretch, measured from its last reading on or before each date; the share is the second divided by the first.",
        "beta" => "Deposit beta: for every policy-rate cycle (consecutive target changes in one direction), the change in the follower rate from the day before the first move to the given days after the last move, divided by the policy change; cycles the follower does not cover from the start are left out; medians use completed windows only.",
        "cycles" => "Policy-rate cycles: consecutive target-rate changes in the same direction grouped together; a new cycle starts when the direction reverses.",
        "export" => "Month-end values for the reader tool, carried forward over gaps.",
        "closer" => "For every month with both forecasts, the absolute gap between each forecast (--a, --b) and the target n months later (--ahead); reported as the mean gap of each and the share of months forecast a was closer. With --change n, all three are n-month percent changes; --min-gap keeps only months where forecast b exceeded forecast a by at least that much. --also adds more forecasts scored on the same months (only months where every forecast exists), each with its mean gap, the share of months it was closer than a and than b, and the share it was the closest of all.",
        "revisions" => "For every month with both estimates, revision = later estimate minus first print. Reported: mean, mean and median absolute revision, 10th-90th percentile, share revised down, months whose sign flipped, the mean of each calendar year with at least ten months, and that range added to a new first print (--now).",
        "fit" => "Ordinary least squares on monthly averages: the coefficients come from the training months only; every month then gets the value those conditions usually went with (expected) and the actual minus expected (gap). With --change, an input is its percent change from n months earlier; with --ahead n, each month's inputs explain the value n months later; --y-change n turns the explained series into its n-month percent change too.",
        "dca" => "For each start date, an account that buys the same dollar amount every month from that month on, at each month's last value of the series (a total return index reinvests dividends): the first month after it falls below the money paid in when its value is back at or above it, in months from the start, and the deepest shortfall; with --lows (one date per start), the return only counts after the month of that low.",
        "regain" => "For each start date, the value on that date (or the last observation before it), the lowest value after it, and the first date after that low when the series is back at or above the start value, counted in days from the start date; with --lows (one date per start), the start value is the highest value from the start date to that low and the return only counts after it; with --splice and --deflate, the same for a spliced or inflation-adjusted series.",
        "spells" => "Every stretch of consecutive observations at or above the threshold (or at or below it), with its first and last date, length and most extreme value; the last one may still be under way.",
        "lead" => "Signal episodes: consecutive days at or below the threshold (or at or above it), joined when the gap between them is the gap window or less and no event started in between; days inside an event do not count as signal; lead is the time from an episode's first day to the next start of the event series (a 0-to-1 step, e.g. NBER recession months). For each event start, the first day the signal was on from --before months before to --after months after (12 and 3 by default); none means missed.",
        "during-rates" => "Each rate's monthly average in the last month of an NBER recession minus its monthly average in the business-cycle peak month, one dot per recession (quarterly series: the last value in the three months up to the start and the first in the three months from the end). The bar marks the median.",
        "waits" => "Every wait of the given number of months since the start month: the payment on the same home (home price index times the payment per dollar borrowed at that month's rate) at the end against the start. Column width: share of waits with and without a recession month between the first and last month. Height: share in which the payment was lower.",
        "usual" => "Each recession's change in the monthly average rate (first to last month) over the range that held eight in ten of the changes over the same number of months in stretches without a recession month; the tick is their median. Stretches overlap.",
        "phases" => "Monthly averages of the rate around each NBER recession. 'Usual' compares the change with every stretch of the same number of months that contains no recession month (they overlap). 'Drop' counts, among months followed by no recession month within the horizon, those after which some month was lower by the given points. Drop_by_window: [months, starts with the drop, ordinary months, their share] for 6, 12, 18 and 24 months. Near_by_width: [months on each side, months near a recession, change, other months, change]. Pace: the average change per month over the 12 months before the starts, the recession months, and the 12 months after the ends. Start = the business-cycle peak month (the month before the first flagged month); end = the last flagged month. Before = the start value minus the highest month in the given months before the start (never earlier than the end of the previous recession); during = end minus start; after = the lowest month in the given months after the end (never later than the start of the next recession) minus the end value. Shares divide the summed falls of the recessions since the given month. Quarterly series use the last value in the three months up to the start and the first in the three months from the end. At the official date: the last reading published by that day. Payments: a 30-year fixed loan at the given rate moved by the same number of points. With --price, the payment on the same home bought in the start month and in the last month (home price index times the payment per dollar borrowed, same share down). In the figure, bars to the left are rises.",
        "recessions" => "Each run of months flagged 1 in the event series (NBER recession months), with its length; with --claims (weekly initial claims, 4-week average), the peak from the start to a year after the end and the first week after it when the average was back below the midpoint between its low of the year before the start and that peak, and the months from then until jobs were back; with a second series, its value the month before the start and its highest value from the start to the given months after the end (or to the next recession start, if sooner); with --recover, the first month after the end when that series is back at its highest level of the 12 months up to the start (payroll jobs back), counted in months from the end.",
        "together" => "Each signal is on in a month if any of its readings that month crossed its threshold. Episodes are runs of months with at least k signals on, starting outside the event (NBER recession) and outside the settle months after an event ends; for each, the months to the next event start. For each event start, whether at least k were on together in the window months before.",
        "cond" => "Both series averaged by month; for every month, the change in --x over the last n months (difference, in its own units) paired with the percent change in the main series over the same months. Months are grouped by whether --x fell or rose by at least --at; the latest month is reported separately and not counted. Correlation is Pearson's over the counted months.",
        "rebounds" => "Every run at or above --peak; from its highest point, the running low after it, and the first later observation at least --rise above that running low (a rebound); with --cool, only a running low at or below --cool counts, and until then a higher value moves the peak. For each rebound: the value n observations later and the highest value in between (and the second series then); with --also, the same-transform value of a second series at the low and at the rebound. The next peak is searched only after the rebound; a peak with no rebound yet is reported as under way.",
        "annual" => "Calendar-year returns: price change from the last close of the prior December to the last close of the year; total return from a total return index where it covers both month-ends of every month, otherwise month by month as (month-end close + yearly dividend / 12) / prior month-end close (dividends from Robert Shiller's data); after inflation, total return deflated by the change in the consumer price index from December to December. The latest year is year to date, with inflation through the latest month published. Averages are simple means of calendar years; compound rates are the product of yearly returns to the power of one over the number of years.",
        "yearly" => "Calendar-year mean, lowest and highest of every observation in the year (the last year may be partial). With --minus, the mean gap over the same observations and the mean of the subtracted series (mean minus mean gap; for weekly survey rates the subtracted yield is averaged over each survey week).",
        "need" => "Each week pairs the 30-year mortgage rate with the 10-year Treasury yield averaged over the days its survey covers; the gap is the difference. For each target rate, the 10-year yield it needs is the target minus the median gap (range: minus the 90th and 10th percentile gaps), with the share of weeks the 10-year was that low. Similar starts are weeks whose rate was within the given distance of this week's, with the full horizon after them in the data, and the lowest rate each reached within it.",
        "catch" => "Every decline of the stock index at least the threshold below its prior record close (record-based, so a later fall that stays below the old record belongs to the same decline), from the record to the lowest close (for the decline under way, the lowest close so far). Over the same dates, the total return of a constant-maturity Treasury fund repriced every observation day: it holds a par note bought at the prior day's yield, prices it at the new yield with that much less time to maturity (semiannual compounding) and adds interest for the days between; yield change is the end yield minus the start yield, in points.",
        "split" => "The same constant-maturity Treasury fund as cushion. Each month's return is split into interest (the index times the prior month's yield divided by 12) and price (the rest); a year's interest and price parts are the sums over its months divided by the index at the end of the prior December, so interest plus price equals the year's total return. The latest year is year to date.",
        "cushion" => "A constant-maturity Treasury fund (par bond bought each month at that month's last yield, repriced a month later, interest added). For each calendar year: the cushion is the yield at the end of the prior December divided by the modified duration of a par bond at that yield, roughly how far yields can rise over the year before the price loss uses up the year's interest; compared with the actual change in the yield from December to December and the fund's total return over the same months. The latest year is year to date.",
        "hbars" => "Values given on the command line, one horizontal bar per row, with an optional reference line; bars at or past the line are dark, bars short of it light, the highlighted row blue.",
        "misses" => "Every earlier month of the same calendar month (from the start date) was treated as missing and filled two ways, with the geometric mean of the months before and after it and with the month before raised by one-twelfth of the prior 12-month change; each dot is the filled n-month change minus the actual one, in percentage points. Dots to the right of zero mean the fill made that year's rate too high.",
        "versus" => "Values given on the command line: for each measure, today's value divided by the same measure at the earlier era's peak, drawn as a bar against a dashed line at 100%.",
        "eras" => "Each era is the series from its start date for the given number of years, drawn as a level (not a change) against years since its start, so two booms sit on one clock; the earlier era's highest point and the latest value are marked.",
        "uses" => "For each date, two stacked bars from the same four-quarter totals: money in (cash from operations, plus net borrowing when positive) and money out (capital spending, buybacks, dividends, plus net debt repaid when borrowing is negative). The gap between the bars is cash left over or drawn from savings.",
        "climbs" => "Each policy-rate cycle in one direction (consecutive target changes, as in cycles) drawn as a staircase: how many percentage points the target had moved from its level before the first change, against years since that first change; the latest cycle is drawn last. With --follower, the lines show another rate's change from its last value before the first move.",
        "arrows" => "Values given on the command line, one row per item: an arrow from the first value to the second on one percentage axis, blue when the second is lower, orange when higher, gray dashed for rows still under way.",
        "tiles" => "Values given on the command line, one square per state in a grid that keeps each state near its place on the map; the shade of blue is the value's band (legend), and the value is printed in the square.",
        "flow" => "A diagram, not data: the steps, notes and highlight are given on the command line and drawn as a chain of labeled steps joined by arrows.",
        "leadlag" => "For every fall of the threshold or more in the other series (quarterly revenue) from its prior record: the highest close of the main series (stock) from lookback days before that revenue peak to 183 days after it, and its lowest close from that high until revenue set a new record; months are counted from the revenue peak (negative = before). If revenue is at a record now, an open row gives the stock's highest close since lookback days before that record and its fall since.",
        "forecasts" => "Each survey's forecast for n quarters ahead against what happened: the actual quarterly average in the survey quarter and n quarters later. A forecast called the direction right when the actual average moved the way the forecast did (ahead minus the survey's current-quarter estimate); forecasts of no change are left out of the direction count. Miss = forecast minus the actual average n quarters later, in points. The newest forecast whose outcome has not arrived is reported separately.",
        "windows" => "For each lookback (last n years to the latest observation): lowest and highest value, median, the latest value, and the share of observations below the latest value.",
        "shares" => "Stacked shares per year from a date,bucket,share file (one month per year, --month), buckets stacked bottom to top in the order given; the last bucket in orange.",
        "condbars" => "Pairs from cond (change in x over n months against the percent change in the main series, or the monthly payment with --payment) grouped by the x change; each bar is the share of pairs in which the main series fell; the latest pair is not counted.",
        "lagsteps" => "A price index and a payment that rises once a year by a set percentage, both set to 100 in the first month; the payment is a step line that moves only in the month each raise takes effect, and months when the price index is above the payment are shaded.",
        "afterhike" => "For each Fed hiking cycle (first and last hike month given), the 12-month change in the price index from the first hike: its highest value within the window (capped before the next cycle's first hike), counted as a peak only if it rose at least --min-rise points above the first-hike level, and the month it first fell back to that level; bars mark the months the Fed was raising; a cycle under way shows the latest value.",
        "signbars" => "Each month's average gap between two rates as a bar: above zero when the first rate is higher, below when lower; counts of months on each side.",
        "levelgap" => "Each week as a dot: the higher rate across, the gap between the two rates up; chosen periods colored, with each period's average gap.",
        "spread" => "Two rates on the same dates: the upper and lower lines, the gap between them shaded, and the gap in percentage points marked on chosen dates.",
        "diverge" => "Values given on the command line: one bar per row from a zero line, falls to the left in orange, rises to the right (the highlighted row in blue).",
        "ibonds" | "ibond-rates" | "hurdle" => "Series I savings bonds rebuilt from Treasury's published fixed rates and half-year inflation rates. The composite is fixed + 2 x half-year + fixed x half-year, never below zero, rounded to 0.01%. A bond takes the setting in force in the month of purchase and again every six months after it, and interest is added to principal twice a year; months inside a half-year are compounded. Holds under five years lose the last three months of interest. The same-month Treasury is held to maturity with interest reinvested at its own yield; one-year Treasuries are bought again every 12 months at that month's average yield. The hurdle is the Treasury yield minus the bond's fixed rate in the month of purchase. Before tax. Values are per dollar, so a bond's redemption value can differ by cents.",
        "vintage" | "vintages" | "linepaths" => "For each date a variable-rate line could be opened: its margin is the quoted rate minus the index on that date and stays for the life of the line, so its rate is the index plus that margin; the average over the given years is weighted by days (each index value lasts until the next). It is set against the fixed rate on the opening date (the last value on or before it). Lines whose years are not over are averaged to the last day of the index and marked unfinished; lines under a year old are left out. breakeven_margin is the margin at which the average would have equaled the fixed rate. Fees, caps, floors, introductory rates and changes in the balance are not included; --shift adds the given points to every margin. peak is the highest rate inside the window and days_above_fixed the share of its days above the fixed rate. ahead puts a path of year-end index values (--path, plus --plus) on a line opened at the last quote: straight lines between year ends, then flat.",
        "floors" => "For each state (and D.C.), the higher of the federal minimum wage and the state's own on Jan. 1 (or the month given with --at), averaged with the state's nonfarm payroll jobs in that month as weights; real values in dollars of the latest consumer price month. States without a law of their own, or below the federal rate, count at the federal rate. at_peak lists the states whose floor buys at least what the federal minimum bought at its highest month.",
        "projections" => "Each projection made on a date for the end of a later year (or that year's average, with --actual avg) against what happened. Horizon = target year minus the year the projection was made. The call is the projection minus the same release's estimate for its own year; the outcome is the actual value in the target year minus the actual value in the year the projection was made; moves within the flat band (default 0.125 point) count as no change. Miss = projection minus actual. A target year counts as settled once the series has a value in its December (year-end) or in the next year (average).",
        "projected" => "Actual month-end value as a line; each release's projected path drawn in blue from its date through its projections for later year-ends (mid-year for annual averages); the newest release, whose outcome has not arrived, in dashed black. With --unit usd the axis is in dollars.",
        "hits" => "One dot per survey (one survey a year with --quarter): blue when the actual average moved the way the forecast did, orange when it did not, a hollow ring for a forecast of no change, a dashed ring when the outcome has not arrived; the headline counts forecasts that called a direction.",
        "hedgehog" => "Actual quarterly average as a line; each survey's forecast drawn as a short line from its current-quarter estimate to its forecast n quarters ahead; blue when the actual average then moved the way the forecast did, orange when it did not, dashed black for the newest forecast whose outcome has not arrived.",
        "boomfalls" => "Values given on the command line (from booms): one row per kind of investment, one dot per finished boom at the largest fall from its top within the horizon; dots past the dashed threshold are orange, others blue; a dashed gray ring at zero marks a row whose current boom has not finished; the right column counts booms that fell past the threshold.",
        "worktime" => "Each item's price divided by the hourly wage, in minutes of work: a year means the average of that year's monthly ratios, a month means that month. An item with no full year at the start uses its first full year, shown in the row name.",
        "rowdots" => "Values given on the command line, one row per item, drawn on one percentage axis (or, with --unit pt, an axis of percentage points) with a zero line; each row's marks are joined by a light bar from lowest to highest.",
        "starts" => "For each start year, the compound yearly change from that December to the December n years later (after the CPI when given). A start is shaded when its December value was higher than the given share of all earlier months (no later data used).",
        "holds" => "Calendar-year returns as in annual (the year in progress left out). For each holding period of n calendar years, every run of n consecutive years (start year moved one at a time) compounded per year: the worst, best and median run, and the run ending in the latest full year, and how many runs lost money.",
        "decades" => "Calendar-year returns as in annual (the year in progress left out), compounded within each decade: the price return, the dividends added (return with dividends minus price return) and the return after inflation, all per year.",
        "fates" => "For each calendar year, the lowest close measured against the prior year's last close (price only); years are grouped by how far below that close they went, and a year counts as ended down when its return with dividends reinvested (as in annual) was below zero. The year in progress is left out.",
        "yearbins" => "Calendar-year returns as in annual (the year in progress left out), each year a box stacked in its 10-point band of return; the dashed line is the simple average of those years, and blue boxes are the years within the given distance of it.",
        "intrayear" => "For each calendar year: the deepest fall from that year's highest close to a later close in the same year, and the change from the prior year's last close to the year's last close (the first year starts from its first close; the latest year is year to date).",
        "ladder" => "Every completed decline of at least the first depth from a prior record close (peak to trough, then a new record): how many reached each deeper depth, and the median days from peak to new record for declines whose trough fell between that depth and the next, and the median days from that record to the trough. The decline still under way is reported separately and not counted.",
        "breadth" => "For each event start, first_turn gives, per series in --series order, if the series was down (at least the drop below its own high of the window) in the start month, the first month of that unbroken run, up to --lead months before (negative = before); otherwise the first later month it was down, up to --lead months after; null if none. For each month where every listed series has a value, the number of series at least the drop below their own highest value of the last window months (that month included); compared with the count in each month an event (NBER recession) began and three months later, and with how often months outside events reached each count.",
        "catchup" => "For every drawdown of the bond fund index (threshold below the prior high), the no-change path grows from the high at the yield of that month (semiannual compounding); catch-up is the first later month the actual index is back at or above that path, compared with the modified duration of a par bond at that yield. Months to a new high are counted from the same high.",
        "accel" => "Pace: the change over the last n months, annualized, compared with the 12-month change. For every month the pace ran at least the gap above the 12-month change, we looked up the 12-month change the given months later and counted how often it was higher.",
        "gapfill" => "A missing month is filled with the geometric mean of the months before and after it (the approximation BLS describes for missing CPI data), and, separately, with the month before it raised by one-twelfth of the prior 12-month change (Treasury's fallback rule for inflation-protected bonds); the n-month change is measured from each filled value. To test each method, every earlier same calendar month with data was treated as missing in the same way and its filled change compared with the actual one; the mean error is the method's usual bias, and its smallest and largest errors give the range.",
        "holdgap" => "For a month the survey skipped and filled by carrying the prior month forward: (a) the shortfall = the typical monthly change (median of the window months before) compounded over two months, against the actual change across the skipped month; (b) the catch-up excess = the change in the catch-up month against the typical change of the window months on either side after the skipped month. Mid is their average. Each weight (relative importance as a share of the parent index) times the shortfall gives the approximate lift to the parent's 12-month change for months whose year-earlier base sits between the skipped month and the catch-up month.",
        "seasonal" => "Each month's average as a percent above or below that calendar year's average, for every complete year; then the median by month and the share of years each month was above its year's average. With --detrend, each month is instead divided by a centered 2x12 moving average (classical ratio-to-moving-average decomposition), which removes steady trends; --base and --ahead then give, year by year, the change from the base month to each later month net of trend, reported as the median and the share of years it fell.",
        "during" => "For every fall of the threshold or more in the other series (peak to lowest close), the change in this series over the same dates.",
        "around" => "For each date, the first observation on or after it is the first day; every change is measured from the last observation before that day (the pivot): the window before runs from the last observation on or before the given days before the first day to the pivot; the first-day change is the first day against the pivot; each later window runs from the pivot to the last observation on or before n days after the first day.",
        "events" => "Change over each window after every event date, compared with the same-length change from all start dates (base rate).",
        _ => "Chart frame drawn from the same data.",
    };
    let pts = series::load(path).ok();
    let (rows, first, last) = pts.as_ref().map(|p| (p.len(), p[0].date.clone(), p.last().unwrap().date.clone())).unwrap_or_default();
    let mut keys: Vec<_> = o.iter().filter(|(k, _)| *k != "out").collect();
    keys.sort();
    let params: Vec<String> = keys.iter().map(|(k, v)| format!("{}:{}", s(k), s(v))).collect();
    let mut j = j;
    j.pop();
    format!("{j},\"method\":{},\"provenance\":{{\"engine\":{},\"input\":{},\"rows\":{rows},\"first\":{},\"last\":{},\"params\":{{{}}}}}}}",
            s(method), s(env!("CARGO_PKG_VERSION")), s(path), s(&first), s(&last), params.join(","))
}

fn main() {
    let (pos, opt) = args();
    let cmd = pos.first().map(String::as_str).unwrap_or("");
    let out = match (cmd, pos.get(1), pos.get(2)) {
        ("drawdowns", Some(p), _) => drawdowns(p, &opt).map(|j| with_meta(j, cmd, p, &opt)),
        ("position", Some(p), _) => position(p, &opt).map(|j| with_meta(j, cmd, p, &opt)),
        ("turning", Some(p), _) => turning_cmd(p, &opt).map(|j| with_meta(j, cmd, p, &opt)),
        ("sahm", Some(p), _) => sahm_cmd(p).map(|j| with_meta(j, cmd, p, &opt)),
        ("lead", Some(p), _) => lead_cmd(p, &opt).map(|j| with_meta(j, cmd, p, &opt)),
        ("recessions", Some(p), _) => recessions_cmd(p, &opt).map(|j| with_meta(j, cmd, p, &opt)),
        ("phases", Some(p), _) => phases_cmd(p, &opt).map(|j| with_meta(j, cmd, p, &opt)),
        ("closer", Some(p), _) => closer_cmd(p, &opt).map(|j| with_meta(j, cmd, p, &opt)),
        ("revisions", Some(p), _) => revisions_cmd(p, &opt).map(|j| with_meta(j, cmd, p, &opt)),
        ("fit", Some(p), _) => fit_cmd(p, &opt).map(|j| with_meta(j, cmd, p, &opt)),
        ("dca", Some(p), _) => dca_cmd(p, &opt).map(|j| with_meta(j, cmd, p, &opt)),
        ("regain", Some(p), _) => regain_cmd(p, &opt).map(|j| with_meta(j, cmd, p, &opt)),
        ("spells", Some(p), _) => spells_cmd(p, &opt).map(|j| with_meta(j, cmd, p, &opt)),
        ("accel", Some(p), _) => accel_cmd(p, &opt).map(|j| with_meta(j, cmd, p, &opt)),
        ("gapfill", Some(p), _) => gapfill_cmd(p, &opt).map(|j| with_meta(j, cmd, p, &opt)),
        ("holdgap", Some(p), _) => holdgap_cmd(p, &opt).map(|j| with_meta(j, cmd, p, &opt)),
        ("seasonal", Some(p), _) => seasonal_cmd(p, &opt).map(|j| with_meta(j, cmd, p, &opt)),
        ("during", Some(p), _) => during_cmd(p, &opt).map(|j| with_meta(j, cmd, p, &opt)),
        ("events", Some(p), _) => events_cmd(p, &opt).map(|j| with_meta(j, cmd, p, &opt)),
        ("around", Some(p), _) => around_cmd(p, &opt).map(|j| with_meta(j, cmd, p, &opt)),
        ("spikes", Some(p), _) => spikes_cmd(p, &opt).map(|j| with_meta(j, cmd, p, &opt)),
        ("leadlag", Some(p), _) => leadlag_cmd(p, &opt).map(|j| with_meta(j, cmd, p, &opt)),
        ("vintage", Some(p), _) => vintage_cmd(p, &opt).map(|j| with_meta(j, cmd, p, &opt)),
        ("ibonds", Some(p), _) => ibond_cmd(p, &opt).map(|j| with_meta(j, cmd, p, &opt)),
        ("floors", Some(p), _) => floors_cmd(p, &opt).map(|j| with_meta(j, cmd, p, &opt)),
        ("projections", Some(p), _) => projections_cmd(p, &opt).map(|j| with_meta(j, cmd, p, &opt)),
        ("forecasts", Some(p), _) => forecasts_cmd(p, &opt).map(|j| with_meta(j, cmd, p, &opt)),
        ("booms", Some(p), _) => booms_cmd(p, &opt).map(|j| with_meta(j, cmd, p.split(';').next().unwrap_or(p).split('=').nth(1).unwrap_or(p).split('@').next().unwrap_or(p), &opt)),
        ("recession-prob", Some(p), _) => recession_cmd(p, &opt).map(|j| with_meta(j, cmd, p, &opt)),
        ("analogs", Some(p), _) => analogs_cmd(p, &opt).map(|j| with_meta(j, cmd, p.split(',').next().unwrap(), &opt)),
        ("passthrough", Some(p), _) => passthrough_cmd(p, &opt).map(|j| with_meta(j, cmd, p, &opt)),
        ("follow", Some(p), _) => follow_cmd(p, &opt).map(|j| with_meta(j, cmd, p.split(',').next().unwrap(), &opt)),
        ("beta", Some(p), _) => beta_cmd(p, &opt).map(|j| with_meta(j, cmd, p.split(',').next().unwrap(), &opt)),
        ("cycles", Some(p), _) => cycles_cmd(p, &opt).map(|j| with_meta(j, cmd, p.split(',').next().unwrap(), &opt)),
        ("payment", _, _) => payment_cmd(&opt),
        ("catchup", Some(p), _) => catchup_cmd(p, &opt).map(|j| with_meta(j, cmd, p, &opt)),
        ("breadth", Some(p), _) => breadth_cmd(p, &opt).map(|j| with_meta(j, cmd, p, &opt)),
        ("together", Some(p), _) => together_cmd(p, &opt).map(|j| with_meta(j, cmd, p, &opt)),
        ("cond", Some(p), _) => cond_cmd(p, &opt).map(|j| with_meta(j, cmd, p, &opt)),
        ("rebounds", Some(p), _) => rebounds_cmd(p, &opt).map(|j| with_meta(j, cmd, p, &opt)),
        ("annual", Some(p), _) => annual_cmd(p, &opt).map(|j| with_meta(j, cmd, p, &opt)),
        ("yearly", Some(p), _) => yearly_cmd(p, &opt).map(|j| with_meta(j, cmd, p, &opt)),
        ("need", Some(p), _) => need_cmd(p, &opt).map(|j| with_meta(j, cmd, p, &opt)),
        ("ladder", Some(p), _) => ladder_cmd(p, &opt).map(|j| with_meta(j, cmd, p, &opt)),
        ("cushion", Some(p), _) => cushion_cmd(p, &opt).map(|j| with_meta(j, cmd, p, &opt)),
        ("bond", _, _) => bond_cmd(&opt).map(|j| { let mut j = j; j.pop(); format!("{j},\"method\":{}}}", s("A bond fund's value drops at once by about its duration times the rise in yields (duration times the rise; no convexity), then compounds at the higher yield; the no-change path compounds at the old yield. Simplified: the fund's yield moves with the market at once and yields then stay put. Break-even is when the two paths meet.")) }),
        ("export", Some(p), _) => export_cmd(p, &opt).map(|j| with_meta(j, cmd, p, &opt)),
        ("figure", Some(f), Some(p)) => figure_cmd(f, p, &opt).map(|j| with_meta(j, cmd, p, &opt)),
        ("figure", Some(f), None) if f == "flow" => figure_cmd(f, "-", &opt).map(|j| with_meta(j, cmd, "-", &opt)),
        _ => Err("사용: mkviz-engine drawdowns|position|turning|sahm|events <csv> [옵션] | figure <frame> <csv> --out <svg> (main.rs 머리 주석)".into()),
    };
    match out {
        Ok(j) => println!("{j}"),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod cond_test {
    #[test]
    fn groups_by_x_change() {
        let dir = std::env::temp_dir();
        let (y, x) = (dir.join("cond_y.csv"), dir.join("cond_x.csv"));
        // x는 매달 0.5씩 오른다(12개월 변화 6), y는 매달 1% 내린다
        let mut ys = String::from("date,v\n"); let mut xs = String::from("date,v\n");
        for k in 0..30 { let d = format!("{}-{:02}-01", 2000 + k / 12, k % 12 + 1); ys.push_str(&format!("{d},{}\n", 100.0 * 0.99f64.powi(k))); xs.push_str(&format!("{d},{}\n", 0.5 * k as f64)); }
        std::fs::write(&y, ys).unwrap(); std::fs::write(&x, xs).unwrap();
        let mut o = std::collections::HashMap::new();
        o.insert("x".to_string(), x.to_string_lossy().to_string());
        let rows = super::cond_rows(&y.to_string_lossy(), &o).unwrap();
        assert_eq!(rows.len(), 18);
        assert!((rows[0].1 - 6.0).abs() < 1e-9 && rows[0].2 < 0.0);
        let j = super::cond_cmd(&y.to_string_lossy(), &o).unwrap();
        assert!(j.contains("\"x_rose\":{\"n\":17,\"y_up\":0"));
    }
}

#[cfg(test)]
mod payment_test {
    #[test]
    fn known_payment() {
        // $300,000, 30년, 6% -> $1,798.65 (표준 상환표 값)
        assert!((super::monthly_payment(300000.0, 6.0, 30.0) - 1798.65).abs() < 0.01);
    }
}

#[cfg(test)]
mod closer_test {
    use std::collections::HashMap;
    #[test]
    fn also_scores_on_same_months() {
        // 목표 t: 달마다 1씩 오르는 지수 대신 수준 그대로(--change 없음), 1달 뒤를 맞힌다. a=정답보다 1 낮음, b=3 높음, c=정답, d는 한 달 빠짐
        let dir = std::env::temp_dir().join("mkviz_closer_test");
        std::fs::create_dir_all(&dir).unwrap();
        let w = |name: &str, vals: &[(&str, f64)]| {
            let p = dir.join(name);
            std::fs::write(&p, format!("date,close,unit,source\n{}", vals.iter().map(|(d, v)| format!("{d},{v},x,x\n")).collect::<String>())).unwrap();
            p.to_str().unwrap().to_string()
        };
        let t = w("t.csv", &[("2020-01-01", 10.0), ("2020-02-01", 11.0), ("2020-03-01", 12.0), ("2020-04-01", 13.0)]);
        let a = w("a.csv", &[("2020-01-01", 10.0), ("2020-02-01", 11.0), ("2020-03-01", 12.0)]);
        let b = w("b.csv", &[("2020-01-01", 14.0), ("2020-02-01", 15.0), ("2020-03-01", 16.0)]);
        let c = w("c.csv", &[("2020-01-01", 11.0), ("2020-02-01", 12.0), ("2020-03-01", 13.0)]);
        let d = w("d.csv", &[("2020-01-01", 11.0), ("2020-03-01", 13.0)]);
        let o: HashMap<String, String> = [("a", a), ("b", b), ("ahead", "1".into()), ("also", format!("{c},{d}"))].into_iter().map(|(k, v)| (k.to_string(), v)).collect();
        let rows = super::closer_rows(&t, &o).unwrap();
        assert_eq!(rows.len(), 2, "d가 없는 2월은 빠진다");
        assert!(rows.iter().all(|r| (r.1 - 1.0).abs() < 1e-9 && (r.2 - 3.0).abs() < 1e-9 && r.3 == vec![0.0, 0.0]));
        let j = super::closer_cmd(&t, &o).unwrap();
        assert!(j.contains("\"share_closer_than_a\":1") && j.contains("\"share_best\":1"), "{j}");
    }
}

#[cfg(test)]
mod recessions_test {
    use std::collections::HashMap;
    #[test]
    fn recover_counts_months_after_end() {
        // 침체 3~4월, 일자리 고점 100(2월), 5월 98, 6월 99, 7월 100 → 끝(4월)에서 3달 뒤
        let dir = std::env::temp_dir().join("mkviz_recessions_test");
        std::fs::create_dir_all(&dir).unwrap();
        let w = |name: &str, vals: &[(&str, f64)]| {
            let p = dir.join(name);
            std::fs::write(&p, format!("date,close,unit,source\n{}", vals.iter().map(|(d, v)| format!("{d},{v},x,x\n")).collect::<String>())).unwrap();
            p.to_str().unwrap().to_string()
        };
        let ev = w("ev.csv", &[("2020-01-01", 0.0), ("2020-02-01", 0.0), ("2020-03-01", 1.0), ("2020-04-01", 1.0), ("2020-05-01", 0.0), ("2020-06-01", 0.0), ("2020-07-01", 0.0)]);
        let jobs = w("jobs.csv", &[("2020-01-01", 99.0), ("2020-02-01", 100.0), ("2020-03-01", 97.0), ("2020-04-01", 95.0), ("2020-05-01", 98.0), ("2020-06-01", 99.0), ("2020-07-01", 100.0)]);
        let o: HashMap<String, String> = [("recover".to_string(), jobs.clone())].into_iter().collect();
        let j = super::recessions_cmd(&ev, &o).unwrap();
        assert!(j.contains("\"back_date\":\"2020-07-01\",\"back_after_end\":3"), "{j}");
        // 주간 청구: 1월 평균 100, 4월 400까지 올랐다가 6월에 250(절반) 아래로 → 일자리 회복(7월)까지 1달
        let mut wk = vec![];
        for (d, v) in [("2019-12-07", 100.0), ("2019-12-14", 100.0), ("2019-12-21", 100.0), ("2019-12-28", 100.0), ("2020-01-04", 100.0),
                       ("2020-03-07", 400.0), ("2020-03-14", 400.0), ("2020-03-21", 400.0), ("2020-03-28", 400.0),
                       ("2020-06-06", 100.0), ("2020-06-13", 100.0), ("2020-06-20", 100.0), ("2020-06-27", 100.0)] { wk.push((d, v)); }
        let cl = w("claims.csv", &wk);
        let o2: HashMap<String, String> = [("recover".to_string(), jobs.clone()), ("claims".to_string(), cl)].into_iter().collect();
        let j2 = super::recessions_cmd(&ev, &o2).unwrap();
        assert!(j2.contains("\"half_to_jobs_back\":1"), "{j2}");
    }
}

#[cfg(test)]
mod phases_cmd_test {
    use std::collections::HashMap;
    #[test]
    fn payment_combines_the_rate_and_the_price() {
        // 2000년 1~12월, 침체 표시 5~7월(정점 4월). 금리 8% → 6%, 집값 100 → 110
        let dir = std::env::temp_dir().join("mkviz_phases_test");
        std::fs::create_dir_all(&dir).unwrap();
        let w = |name: &str, f: &dyn Fn(usize) -> f64| {
            let p = dir.join(name);
            std::fs::write(&p, format!("date,close,unit,source\n{}", (1..=12).map(|m| format!("2000-{m:02}-01,{},x,x\n", f(m))).collect::<String>())).unwrap();
            p.to_str().unwrap().to_string()
        };
        let rate = w("rate.csv", &|m| if m < 5 { 8.0 } else if m < 8 { 6.0 } else { 5.0 });
        let flag = w("rec.csv", &|m| if (5..=7).contains(&m) { 1.0 } else { 0.0 });
        let price = w("price.csv", &|m| if m < 7 { 100.0 } else { 110.0 });
        let o: HashMap<String, String> = [("flag", flag.as_str()), ("price", price.as_str()), ("now", "7"), ("official", "2000-06-15"), ("pace", "2")].iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
        let j = super::phases_cmd(&rate, &o).unwrap();
        let want = 1.1 * super::monthly_payment(1.0, 6.0, 30.0) / super::monthly_payment(1.0, 8.0, 30.0) - 1.0; // 상환액 −10.1%
        assert!(j.contains("\"start\":\"2000-04\",\"end\":\"2000-07\"") && j.contains("\"price_pct\":0.1,") && j.contains(&format!("\"payment_pct\":{}", super::num(Some(want)))), "{j}");
        assert!(j.contains("\"at_official\":6") && j.contains("\"from_starts\":[1]"), "{j}");
    }
}

#[cfg(test)]
mod regain_test {
    use crate::series::{day_number, Point};
    fn p(d: &str, v: f64) -> Point { Point { date: d.into(), day: day_number(d).unwrap(), value: v } }
    #[test]
    fn back_only_after_a_fall() {
        // 1월 100 → 2월 101(아직 안 내려감, 되찾음 아님) → 3월 80 → 4월 99 → 5월 100(되찾음)
        let s = vec![p("2000-01-01", 100.0), p("2000-02-01", 101.0), p("2000-03-01", 80.0), p("2000-04-01", 99.0), p("2000-05-01", 100.0)];
        let r = super::regain_rows(&s, &["2000-01-15"], &[]);
        assert_eq!(r[0].4.as_deref(), Some("2000-05-01"));
        assert!((r[0].2 + 0.2).abs() < 1e-9);
        assert_eq!(r[0].3, "2000-03-01");
        // 아직 못 되찾으면 None
        let r = super::regain_rows(&s[..4], &["2000-01-15"], &[]);
        assert!(r[0].4.is_none());
        // --lows: 출발값은 그날~바닥 사이 최고(2월 101), 되찾음은 바닥(3월) 뒤 101 이상인 6월
        let mut s2 = s.clone();
        s2.push(p("2000-06-01", 102.0));
        let r = super::regain_rows(&s2, &["2000-01-15"], &["2000-03-01"]);
        assert_eq!(r[0].4.as_deref(), Some("2000-06-01"));
        assert!((r[0].1 - 101.0).abs() < 1e-9);
    }
}

#[cfg(test)]
mod dca_test {
    use crate::series::{day_number, Point};
    fn p(d: &str, v: f64) -> Point { Point { date: d.into(), day: day_number(d).unwrap(), value: v } }
    #[test]
    fn back_in_the_green_before_the_index() {
        // 100 → 50 → 50 → 80: 산 단위 0.01+0.02+0.02+0.0125=0.0625, 4달 낸 돈 4, 80*0.0625=5 >= 4 → 4번째 달(3달 뒤), 지수는 아직 100 아래
        let s = vec![p("2000-01-03", 90.0), p("2000-01-31", 100.0), p("2000-02-28", 50.0), p("2000-03-31", 50.0), p("2000-04-28", 80.0)];
        let r = super::dca_rows(&s, &["2000-01-15"], &[]);
        assert_eq!(r[0].1.as_deref(), Some("2000-04"));
        assert_eq!(r[0].2, Some(3));
        assert!((r[0].3 + 0.25).abs() < 1e-9); // 2월: 0.03 단위 * 50 = 1.5 / 2 - 1 = -0.25
        // 바닥이 4월이면 4월은 세지 않는다 → 자료 안에서 못 되찾음
        let r = super::dca_rows(&s, &["2000-01-15"], &["2000-04-28"]);
        assert!(r[0].1.is_none());
    }
}

#[cfg(test)]
mod breadth_first_turn_test {
    #[test]
    fn first_turn_before_and_after_start() {
        let dir = std::env::temp_dir();
        let (ev, a, b) = (dir.join("bt_ev.csv"), dir.join("bt_a.csv"), dir.join("bt_b.csv"));
        // 침체 시작 2001-01. a는 2000-11부터 꺾여 있다(-2), b는 2001-03에 처음 꺾인다(+2)
        let (mut e, mut sa, mut sb) = (String::from("date,v\n"), String::from("date,v\n"), String::from("date,v\n"));
        for k in 0..24 {
            let d = format!("{}-{:02}-01", 2000 + k / 12, k % 12 + 1);
            e.push_str(&format!("{d},{}\n", if k >= 12 { 1 } else { 0 }));
            sa.push_str(&format!("{d},{}\n", if k >= 10 { 90 } else { 100 }));
            sb.push_str(&format!("{d},{}\n", if k >= 14 { 90 } else { 100 }));
        }
        std::fs::write(&ev, e).unwrap(); std::fs::write(&a, sa).unwrap(); std::fs::write(&b, sb).unwrap();
        let mut o = std::collections::HashMap::new();
        o.insert("series".to_string(), format!("{},{}", a.to_string_lossy(), b.to_string_lossy()));
        o.insert("names".to_string(), "a,b".to_string());
        let j = super::breadth_cmd(&ev.to_string_lossy(), &o).unwrap();
        assert!(j.contains("\"first_turn\":[-2,2]"), "{j}");
        assert!(j.contains("{\"name\":\"a\",\"median\":-2,\"at_or_before\":1,\"n\":1}"), "{j}");
    }
}

#[cfg(test)]
mod minus_scale_test {
    #[test]
    fn subtracts_scaled_series() {
        let dir = std::env::temp_dir();
        let (a, b) = (dir.join("ms_a.csv"), dir.join("ms_b.csv"));
        std::fs::write(&a, "date,v\n2020-01-08,3.0\n2020-01-15,3.0\n").unwrap();
        std::fs::write(&b, "date,v\n2020-01-06,84\n2020-01-07,84\n2020-01-13,84\n").unwrap();
        let mut o = std::collections::HashMap::new();
        o.insert("minus".to_string(), b.to_string_lossy().to_string());
        o.insert("minus-scale".to_string(), (1.0 / 42.0).to_string());
        o.insert("minus-window".to_string(), "7".to_string());
        let p = super::load_with(&a.to_string_lossy(), &o).unwrap();
        assert!((p[0].value - 1.0).abs() < 1e-9); // 3.0 - 84/42
    }
}

#[cfg(test)]
mod position_to_test {
    #[test]
    fn to_limits_window() {
        let f = std::env::temp_dir().join("pos_to.csv");
        std::fs::write(&f, "date,v\n2020-01-01,1\n2020-02-01,5\n2020-03-01,9\n").unwrap();
        let mut o = std::collections::HashMap::new();
        o.insert("to".to_string(), "2020-02-15".to_string());
        let j = super::position(&f.to_string_lossy(), &o).unwrap();
        assert!(j.contains("\"value\":5") && j.contains("\"n\":2"), "{j}");
    }
}

#[cfg(test)]
mod real_rate_test {
    use std::collections::HashMap;
    #[test]
    fn minus_pct_change_subtracts_inflation_and_cycles_gap() {
        // 금리 5%, 물가지수는 1년에 2% 오른다 → 실질 금리 3%. 사이클: 1월 인하, 2월 인하, 5월 인상 → 인상 사이클 gap_days = 2월 1일~5월 1일
        let dir = std::env::temp_dir().join("mkviz_real_rate_test");
        std::fs::create_dir_all(&dir).unwrap();
        let w = |name: &str, body: String| { let p = dir.join(name); std::fs::write(&p, body).unwrap(); p.to_str().unwrap().to_string() };
        let rate = w("r.csv", "date,v\n2020-01-01,5\n2021-01-01,5\n".into());
        let cpi = w("c.csv", "date,v\n2020-01-01,100\n2021-01-01,102\n".into());
        let o: HashMap<String, String> = [("minus", cpi), ("minus-pct-change", "12".to_string())].into_iter().map(|(k, v)| (k.to_string(), v)).collect();
        let pts = super::load_with(&rate, &o).unwrap();
        assert_eq!(pts.len(), 1);
        assert!((pts[0].value - 3.0).abs() < 1e-9);
        let t = w("t.csv", "date,v\n2020-01-01,3\n2020-01-15,2.5\n2020-02-01,2\n2020-05-01,2.25\n".into());
        let j = super::cycles_cmd(&t, &HashMap::new()).unwrap();
        assert!(j.contains("\"gap_days\":null") && j.contains("\"gap_days\":90"), "{j}");
        assert!(j.contains("\"second_days\":17") && j.contains("\"second_days\":null"), "{j}"); // 1월 15일 첫 인하→2월 1일 두 번째 인하, 인상은 한 번뿐
    }
}

#[cfg(test)]
mod booms_test {
    use std::collections::HashMap;
    fn run(name: &str, v: &[f64], h: &str) -> String { run_w(name, v, h, "3") }
    fn run_w(name: &str, v: &[f64], h: &str, w: &str) -> String {
        let f = std::env::temp_dir().join(name);
        let body: String = v.iter().enumerate().map(|(k, x)| format!("{}-01-01,{x}\n", 2000 + k)).collect();
        std::fs::write(&f, format!("date,v\n{body}")).unwrap();
        let o: HashMap<String, String> = [("window", w), ("rise", "0.4"), ("horizon", h)].into_iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
        super::booms_cmd(&format!("x={}", f.to_string_lossy()), &o).unwrap()
    }
    #[test]
    fn one_boom_counted_once_despite_a_dip() {
        // 1에서 1.5로 붐이 보이고, 1.3으로 살짝 내려갔다 다시 오른다: 같은 붐 안의 출렁임이라 한 번만 센다
        let j = run("mkviz_booms_dip.csv", &[1.0, 1.0, 1.0, 1.5, 1.3, 1.5, 1.6, 1.7, 1.4, 1.3, 1.3, 1.3, 1.3], "4");
        assert!(j.contains("\"n\":1,") && j.contains("\"top\":1.7"), "{j}");
    }
    #[test]
    fn fall_after_a_late_top_is_measured_from_the_top() {
        // 꼭대기가 horizon 끝에 와도(아직 오르는 중) 넓혀 찾고, 하락은 꼭대기 뒤 horizon 안에서 잰다
        let j = run("mkviz_booms_late.csv", &[1.0, 1.0, 1.0, 1.5, 1.6, 1.7, 1.8, 1.9, 2.0, 1.2, 1.1, 1.1, 1.1, 1.1], "4");
        assert!(j.contains("\"top\":2,") && j.contains("\"fall_from_top\":-0.45"), "{j}");
    }
    #[test]
    fn a_new_boom_after_a_bust_is_counted() {
        let j = run("mkviz_booms_two.csv", &[1.0, 1.0, 1.0, 1.5, 1.6, 1.0, 1.0, 1.0, 1.5, 1.6, 1.0, 1.0, 1.0, 1.0], "3");
        assert!(j.contains("\"n\":2,") && j.contains("\"fell_big_from_top\":2"), "{j}");
        // 앞 붐이 꺾이는 중(1.6 → 1.25 → 1.5)인 꼬리는 새 붐이 아니다: 새 붐의 최저는 꺾인 뒤의 점에서만
        let k = run_w("mkviz_booms_tail.csv", &[1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.5, 1.6, 1.25, 1.45, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2], "3", "6");
        assert!(k.contains("\"n\":1,"), "{k}");
    }
}

#[cfg(test)]
mod projections_tests {
    #[test]
    fn scores_year_end_projections_by_horizon() {
        let dir = std::env::temp_dir().join("mkviz_projections_test");
        std::fs::create_dir_all(&dir).unwrap();
        let (a, f) = (dir.join("a.csv"), dir.join("f.csv"));
        // 실제 연말 값: 2015 0.4, 2016 0.6, 2017 1.4, 2018 2.4 (2019는 12월 값이 없어 미확정)
        std::fs::write(&a, "date,value\n2015-12-31,0.4\n2016-12-31,0.6\n2017-12-31,1.4\n2018-12-31,2.4\n2019-06-30,2.4\n").unwrap();
        std::fs::write(&f, "made,year,value\n2015-12-16,2015,0.4\n2015-12-16,2016,1.4\n2015-12-16,2017,2.4\n2016-12-14,2016,0.6\n2016-12-14,2017,1.4\n2016-12-14,2019,2.9\n").unwrap();
        let mut o = std::collections::HashMap::new();
        o.insert("file".to_string(), f.to_string_lossy().to_string());
        let j = super::projections_cmd(a.to_str().unwrap(), &o).unwrap();
        // 1년: 2015→2016 오른다 했고 0.2 올라 맞힘(미스 0.8), 2016→2017 맞힘(미스 0); 2년: 2015→2017 맞힘, 미스 1.0; 2016→2019는 미확정
        assert!(j.contains("\"horizon_years\":1,\"n\":2,\"called_up\":2,\"called_down\":0,\"called_flat\":0,\"direction_right\":2"), "{j}");
        assert!(j.contains("\"horizon_years\":2,\"n\":1"), "{j}");
        assert!(j.contains("\"open\":[{\"made\":\"2016-12-14\",\"year\":2019"), "{j}");
    }
}

#[cfg(test)]
mod fill_base_test {
    #[test]
    fn a_missing_month_in_the_subtracted_index_is_filled_before_the_yearly_change() {
        // 2025-10이 빠진 물가: 2026-10의 1년 변화는 메운 값(기하평균)으로 잰다
        let dir = std::env::temp_dir().join("mkviz_fill_base_test");
        std::fs::create_dir_all(&dir).unwrap();
        let (rate, cpi) = (dir.join("rate.csv"), dir.join("cpi.csv"));
        std::fs::write(&rate, "date,close\n2026-09-01,7\n2026-10-01,7\n").unwrap();
        std::fs::write(&cpi, "date,close\n2025-09-01,100\n2025-11-01,121\n2026-09-01,110\n2026-10-01,132\n").unwrap();
        let mut o: std::collections::HashMap<String, String> = [("minus", cpi.to_str().unwrap()), ("minus-pct-change", "12")].into_iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
        let last = |o: &std::collections::HashMap<String, String>| super::load_with(rate.to_str().unwrap(), o).unwrap().last().unwrap().value;
        assert!((last(&o) - (7.0 - 10.0)).abs() < 1e-6); // 메우지 않으면 9월 값(10%)이 남는다
        o.insert("fill-gaps".into(), "1".into());
        assert!((last(&o) - (7.0 - 20.0)).abs() < 1e-6 && super::load_with(rate.to_str().unwrap(), &o).unwrap().len() == 2);
    }
}
