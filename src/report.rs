use crate::Counts;
use serde_json::json;
use std::fmt::Write;

const FROM: [&str; 4] = ["browser", "crawler", "tool", "scanner"];
const TO: [&str; 3] = ["served", "redirected", "refused"];
const INK: [&str; 3] = ["#6ce5bf", "#f7c668", "#ff9287"];

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

impl Counts {
    fn total(&self) -> u64 {
        self.flows.iter().flatten().sum()
    }
    fn column(&self, j: usize) -> u64 {
        self.flows.iter().map(|row| row[j]).sum()
    }
    pub fn summary(&self, json: bool) -> String {
        if json {
            let mut data = json!({"total":self.total(),"malformed":self.malformed,"flows":{}});
            for (name, row) in FROM.iter().zip(self.flows) {
                for (label, n) in TO.iter().zip(row) {
                    data["flows"][name][label] = json!(n);
                }
            }
            return format!("{data}\n");
        }
        let mut s = format!(
            "{:<10}{:>10}{:>12}{:>10}{:>10}\n",
            "source", "served", "redirected", "refused", "total"
        );
        for (name, [a, b, c]) in FROM.iter().zip(self.flows) {
            writeln!(s, "{name:<10}{a:>10}{b:>12}{c:>10}{:>10}", a + b + c).unwrap();
        }
        writeln!(
            s,
            "{:<10}{:>10}{:>12}{:>10}{:>10}\nmalformed: {}",
            "total",
            self.column(0),
            self.column(1),
            self.column(2),
            self.total(),
            self.malformed
        )
        .unwrap();
        s
    }

    pub fn graphic(&self, html: bool) -> String {
        let mut s = String::new();
        if html {
            s.push_str(r#"<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>ketuk | Request flows</title><style>body{margin:0;background:#08121b;color:#eaf5fa;font-family:system-ui}main{max-width:840px;margin:4vh auto;padding:8px}svg{display:block;width:100%;border-radius:14px}table{width:100%;border-collapse:collapse;font-size:clamp(12px,3vw,16px);font-variant-numeric:tabular-nums}td,th{padding:10px 2px;text-align:right;border-bottom:1px solid #254052}th:first-child{text-align:left}thead,p{color:#adbfca}p{font-size:14px;line-height:1.5}</style><main>"#);
        }
        s.push_str(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 600 460" role="img" aria-labelledby="title"><title id="title">ketuk | Request flows</title>
<style>text{fill:#eaf5fa;font-family:system-ui,sans-serif;font-size:21px;font-variant-numeric:tabular-nums}.small{font-size:16px;letter-spacing:1px;fill:#acc5d2}.count{font-size:24px;font-weight:650}@media(prefers-reduced-motion:no-preference){.run{animation:flow 3s linear infinite}}@keyframes flow{to{stroke-dashoffset:-60}}</style>
<rect width="600" height="460" fill="#10212e"/>
<path d="M24 69H576M24 406H576" stroke="#385161"/>
<text x="24" y="46" style="font-size:32px;font-weight:750">ketuk</text>
<text x="24" y="99" class="small">SOURCE</text><text x="576" y="99" text-anchor="end" class="small">OUTCOME</text>"##);
        let total = self.total();
        writeln!(
            s,
            r#"<text x="576" y="44" text-anchor="end">{total} requests</text>"#
        )
        .unwrap();
        for (i, name) in FROM.iter().enumerate() {
            let y = 144 + i * 74;
            let n: u64 = self.flows[i].iter().sum();
            writeln!(
                s,
                r#"<text x="24" y="{}">{}</text><text class="count" x="24" y="{}">{n}</text>"#,
                y - 4,
                escape(name),
                y + 23
            )
            .unwrap();
            for (j, &value) in self.flows[i].iter().enumerate() {
                if value == 0 {
                    continue;
                }
                let start = y + j * 10 - 10;
                let end = 151 + j * 101 + i * 10;
                let color = INK[j];
                let width = 2.0 + 17.0 * value as f64 / total as f64;
                writeln!(s,r#"<g fill="none" stroke="{color}" stroke-linecap="round"><title>{} to {} · {value}</title><path d="M150 {start} C290 {start} 310 {end} 450 {end}" opacity=".36" stroke-width="{width:.2}"/><path class="run" d="M150 {start} C290 {start} 310 {end} 450 {end}" stroke-width="2.5" stroke-dasharray="5 25"/></g>"#,escape(name),escape(TO[j])).unwrap();
            }
        }
        for (j, label) in TO.iter().enumerate() {
            let y = 166 + j * 101;
            writeln!(s,r#"<text x="576" y="{}" text-anchor="end">{}</text><text class="count" style="fill:{}" x="576" y="{}" text-anchor="end">{}</text>"#,y-4,escape(label),INK[j],y+23,self.column(j)).unwrap();
        }
        writeln!(s,r#"<text class="small" x="24" y="439">Malformed lines · {}</text><text class="small" x="576" y="439" text-anchor="end">Requests, not people</text></svg>"#,self.malformed).unwrap();
        if html {
            s.push_str("<table><thead><tr><th>source</th><th>served</th><th>redirected</th><th>refused</th></tr></thead><tbody>");
            for (name, [a, b, c]) in FROM.iter().zip(self.flows) {
                write!(
                    s,
                    "<tr><th>{}</th><td>{a}</td><td>{b}</td><td>{c}</td></tr>",
                    escape(name)
                )
                .unwrap();
            }
            s.push_str("</tbody></table><p>Wider lines mean more requests. Bots can imitate browser names. Tool includes unknown agents.</p></main></html>\n");
        }
        s
    }
}

#[test]
fn markup() {
    assert_eq!(escape("<&>\"'"), "&lt;&amp;&gt;&quot;&#39;");
}
