// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The PRE-MIXERS rack plugs in /api/premix.

use wbs_plugin::reply::loads_obj;
use wbs_plugin::{json_reply, Plugin, RouteResult};

struct PremixPlugin;

impl Plugin for PremixPlugin {
    wbs_plugin::endpoints!();
    fn name(&self) -> &'static str {
        "premix"
    }

    fn devices(&self) -> Vec<wbs_plugin::Device> {
        crate::devices()
    }

    fn get(&self, path: &str, _query: &str) -> Option<RouteResult> {
        match path {
            "/api/premix" => Some(Ok(json_reply(&crate::status()))),
            _ => None,
        }
    }

    fn post(&self, path: &str, body: &str) -> Option<RouteResult> {
        match path {
            "/api/premix" => Some(loads_obj(body).and_then(|d| crate::post(&d)).map(|v| json_reply(&v))),
            _ => None,
        }
    }
}

/// Plug the pre-mixers into the host.
pub fn plug() {
    wbs_plugin::register(&PremixPlugin);
    wbs_plugin::path::provide(hop);
    wbs_plugin::params::declare(params());
    // the rack receives and transmits once the MXL engine is up
    std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_secs(3));
        crate::start();
    });
}

/// The signal path of the rack's flows (wbs_plugin::path): which inputs each bus sums and at what settings.
fn hop(flow: &str) -> Option<wbs_plugin::path::Hop> {
    use wbs_plugin::path::Hop;
    if !flow.starts_with("wbs-premix-") {
        return None;
    }
    let st = crate::status();
    let db = |v: &serde_json::Value| format!("{:+.1} dB", v.as_f64().unwrap_or(0.0));
    for (id, m) in st["mixers"].as_object()? {
        for bus in ["a", "b"] {
            if crate::out_id(id, bus) != flow {
                continue;
            }
            let mut h = Hop::new();
            let mut on = Vec::new();
            for (k, i) in m["inputs"].as_array()?.iter().enumerate() {
                let f = i["flow"].as_str().unwrap_or("");
                if f.is_empty() || !i[bus].as_bool().unwrap_or(false) {
                    continue;
                }
                h = h.flow(f);
                on.push(format!("INPUT {} SENSITIVITY {} MIXER LEVEL {}", k + 1, db(&i["sens_db"]), db(&i["level_db"])));
            }
            let what = if on.is_empty() { "no input assigned".to_string() } else { on.join(", ") };
            return Some(h.step(format!("{id} 4x2 Pre-Mixer: {what}, summed onto bus {}", bus.to_uppercase())));
        }
    }
    for bus in ["a", "b"] {
        if crate::master_id(bus) != flow {
            continue;
        }
        let c = &st["master"][bus];
        let b = bus.to_uppercase();
        let lvl = db(&c["level_db"]);
        return Some(if c["source"] == "ext" {
            Hop::new().flow(c["ext"].as_str().unwrap_or("")).step(format!("M457A Pre-Mixer Master {b}: EXTERNAL input, MASTER LEVEL {lvl}"))
        } else {
            Hop::new()
                .flow(crate::out_id("M457", bus))
                .flow(crate::out_id("M457.2", bus))
                .step(format!("M457A Pre-Mixer Master {b}: MIX of the two M457 bus {b}s, MASTER LEVEL {lvl}"))
        });
    }
    None
}

/// The PRE-MIX rack's parameters, for the registry (wbs_plugin::params: IS-07, IS-12, the API card, LOGIC): each M457's
/// four inputs (premix/<m457|m457-2>/<n>/…) and the M457A master's two channels (premix/master/<a|b>/…).
pub fn params() -> Vec<wbs_plugin::params::Param> {
    use wbs_plugin::params::Param;
    const M: &str = "premix";
    const A: &str = "/api/premix";
    let (s, l) = (crate::SENS_RANGE, crate::LEVEL_RANGE);
    let mut v = Vec::new();
    for id in crate::MIXERS {
        let key = id.to_lowercase().replace('.', "-");
        for n in 1..=4 {
            let (p, lb, r) = (format!("premix/{key}/{n}"), format!("{id} INPUT {n}"), format!("/mixers/{id}/inputs/{}", n - 1));
            let b = |k: &str| format!(r#"{{"id": "{id}", "input": {n}, "{k}": $v}}"#);
            v.push(Param::number(M, format!("{p}/sens"), format!("{lb} · SENSITIVITY"), s[0], s[1], "dB", 0.1).read(A, format!("{r}/sens_db")).write(A, b("sens_db")));
            v.push(Param::number(M, format!("{p}/level"), format!("{lb} · LEVEL"), l[0], l[1], "dB", 0.1).read(A, format!("{r}/level_db")).write(A, b("level_db")).on_air());
            v.push(Param::boolean(M, format!("{p}/a"), format!("{lb} · A")).read(A, format!("{r}/a")).write(A, b("a")).on_air());
            v.push(Param::boolean(M, format!("{p}/b"), format!("{lb} · B")).read(A, format!("{r}/b")).write(A, b("b")).on_air());
            v.push(Param::text(M, format!("{p}/input"), format!("{lb} · SOURCE")).read(A, format!("{r}/flow")).write(A, b("flow")).on_air());
        }
    }
    for ch in ["a", "b"] {
        let (p, lb, r) = (format!("premix/master/{ch}"), format!("M457A MASTER {}", ch.to_uppercase()), format!("/master/{ch}"));
        let b = |k: &str| format!(r#"{{"id": "M457A", "ch": "{ch}", "{k}": $v}}"#);
        v.push(Param::options(M, format!("{p}/source"), format!("{lb} · SOURCE"), &["mix", "ext"]).read(A, format!("{r}/source")).write(A, b("source")).on_air());
        v.push(Param::text(M, format!("{p}/ext"), format!("{lb} · EXT")).read(A, format!("{r}/ext")).write(A, b("ext")).on_air());
        v.push(Param::number(M, format!("{p}/level"), format!("{lb} · LEVEL"), l[0], l[1], "dB", 0.1).read(A, format!("{r}/level_db")).write(A, b("level_db")).on_air());
    }
    v
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_parameter_reads_a_value_and_its_body_parses() {
        let st = crate::status();
        for p in super::params() {
            let (_, ptr) = p.get.as_ref().unwrap();
            assert!(st.pointer(ptr).is_some(), "{} reads nothing at {ptr}", p.path);
            let probe = match &p.kind {
                wbs_plugin::params::Kind::Enum(o) => serde_json::json!(o[0]),
                wbs_plugin::params::Kind::Text => serde_json::json!(""),
                _ => serde_json::json!(0),
            };
            p.body(&probe).unwrap_or_else(|e| panic!("{e}"));
        }
    }
}
