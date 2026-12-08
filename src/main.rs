#![forbid(unsafe_code)]
//! sigmaos-adoption — technology adoption tracking CLI.
//!
//! Usage:
//!   sigmaos-adoption [--store f] tech add <name> <category> [description] |
//!                    tech list | tech get <name> | tech remove <name> |
//!                    tech update <name> <pct> <users> <orgs> |
//!                    tech by-stage <stage> | tech by-category <cat> | tech search <q>
//!   sigmaos-adoption [--store f] user add <id> <name> [tech1,tech2,...] | user list
//!   sigmaos-adoption [--store f] org add <id> <name> <industry> [size] [location] | org list
//!   sigmaos-adoption [--store f] metric add <name> <value> <percentage|count|rate|score> |
//!                     metric list [n] | trends <technology>
//!   sigmaos-adoption [--store f] score | stats
//!
//! Store: --store > $SIGMAOS_ADOPTION_STORE > XDG state sigmaos-adoption/adoption.json.

use adoption::{
    AdoptionMetric, AdoptionStage, AdoptionTracker, MetricType, OrganizationAdoptionProfile,
    TechnologyAdoption, TechnologyCategory, UserAdoptionProfile,
};
use std::path::PathBuf;
use std::process::ExitCode;

fn store_path(args: &[String]) -> PathBuf {
    if let Some(i) = args.iter().position(|a| a == "--store") {
        if let Some(p) = args.get(i + 1) {
            return PathBuf::from(p);
        }
    }
    if let Ok(p) = std::env::var("SIGMAOS_ADOPTION_STORE") {
        return PathBuf::from(p);
    }
    let base = std::env::var("XDG_STATE_HOME")
        .map(PathBuf::from)
        .or_else(|_| std::env::var("HOME").map(|h| PathBuf::from(h).join(".local/state")))
        .unwrap_or_else(|_| PathBuf::from("/tmp"));
    base.join("sigmaos-adoption").join("adoption.json")
}

fn strip_store(args: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut skip = false;
    for a in args {
        if skip {
            skip = false;
            continue;
        }
        if a == "--store" {
            skip = true;
            continue;
        }
        out.push(a.clone());
    }
    out
}

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("sigmaos-adoption: {msg}");
    ExitCode::FAILURE
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-adoption [--store f] tech|user|org|metric|score|stats");
    std::process::exit(2);
}

fn parse_category(s: &str) -> Option<TechnologyCategory> {
    Some(match s.to_ascii_lowercase().as_str() {
        "language" | "programming" => TechnologyCategory::ProgrammingLanguage,
        "framework" => TechnologyCategory::Framework,
        "library" => TechnologyCategory::Library,
        "tool" => TechnologyCategory::Tool,
        "platform" => TechnologyCategory::Platform,
        "service" => TechnologyCategory::Service,
        "protocol" => TechnologyCategory::Protocol,
        "standard" => TechnologyCategory::Standard,
        _ => return None,
    })
}

fn parse_stage(s: &str) -> Option<AdoptionStage> {
    Some(match s.to_ascii_lowercase().as_str() {
        "early-adopters" | "earlyadopters" => AdoptionStage::EarlyAdopters,
        "early-majority" | "earlymajority" => AdoptionStage::EarlyMajority,
        "late-majority" | "latemajority" => AdoptionStage::LateMajority,
        "laggards" => AdoptionStage::Laggards,
        "not-adopted" | "notadopted" => AdoptionStage::NotAdopted,
        _ => return None,
    })
}

fn parse_metric_type(s: &str) -> Option<MetricType> {
    Some(match s.to_ascii_lowercase().as_str() {
        "percentage" | "percent" => MetricType::Percentage,
        "count" => MetricType::Count,
        "rate" => MetricType::Rate,
        "score" => MetricType::Score,
        _ => return None,
    })
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn save(t: &AdoptionTracker, path: &std::path::Path) -> Result<(), String> {
    if let Some(p) = path.parent() {
        std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
    }
    t.save_to(path).map_err(|e| format!("save: {e}"))
}

fn main() -> ExitCode {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let path = store_path(&raw);
    let args = strip_store(&raw);
    let Some(cmd) = args.first() else { usage() };
    let rest = &args[1..];

    let mut t = AdoptionTracker::new();
    if let Err(e) = t.load_from(&path) {
        return fail(format!("load {}: {e}", path.display()));
    }

    let mut dirty = true;
    let result: Result<(), String> = match cmd.as_str() {
        "tech" => match rest.first().map(String::as_str) {
            Some("add") => {
                let (Some(name), Some(cat)) = (rest.get(1), rest.get(2)) else {
                    usage()
                };
                let Some(category) = parse_category(cat) else {
                    return fail("bad category (language|framework|library|tool|platform|service|protocol|standard)");
                };
                let desc = rest.get(3).cloned().unwrap_or_default();
                let tech = TechnologyAdoption {
                    name: name.clone(),
                    category,
                    stage: AdoptionStage::NotAdopted,
                    adoption_percentage: 0.0,
                    user_count: 0,
                    organization_count: 0,
                    first_adopted: now(),
                    last_updated: now(),
                    description: desc,
                    website: String::new(),
                    license: String::new(),
                    version: String::new(),
                };
                t.add_technology(tech);
                println!("{name}");
                Ok(())
            }
            Some("list") => {
                for tech in t.get_all_technologies() {
                    println!(
                        "{}\t{:?}\t{:?}\t{:.1}%\tusers={}\torgs={}",
                        tech.name,
                        tech.category,
                        tech.stage,
                        tech.adoption_percentage,
                        tech.user_count,
                        tech.organization_count
                    );
                }
                dirty = false;
                Ok(())
            }
            Some("get") => {
                let Some(name) = rest.get(1) else { usage() };
                match t.get_technology(name) {
                    Some(tech) => {
                        println!("name: {}", tech.name);
                        println!("category: {:?}", tech.category);
                        println!("stage: {:?}", tech.stage);
                        println!("adoption: {:.1}%", tech.adoption_percentage);
                        println!("users: {}", tech.user_count);
                        println!("orgs: {}", tech.organization_count);
                        println!("description: {}", tech.description);
                        dirty = false;
                        Ok(())
                    }
                    None => Err(format!("technology '{name}' not found")),
                }
            }
            Some("remove") => {
                let Some(name) = rest.get(1) else { usage() };
                if t.remove_technology(name) {
                    Ok(())
                } else {
                    Err(format!("technology '{name}' not found"))
                }
            }
            Some("update") => {
                let (Some(name), Some(pct), Some(users), Some(orgs)) =
                    (rest.get(1), rest.get(2), rest.get(3), rest.get(4))
                else {
                    usage()
                };
                let (Ok(pct), Ok(users), Ok(orgs)) = (
                    pct.parse::<f64>(),
                    users.parse::<u64>(),
                    orgs.parse::<u64>(),
                ) else {
                    return fail("pct/users/orgs must be numbers");
                };
                if t.update_technology_adoption(name, pct, users, orgs) {
                    println!(
                        "{name}: {pct}% -> {:?}",
                        t.get_technology(name).map(|x| &x.stage)
                    );
                    Ok(())
                } else {
                    Err(format!("technology '{name}' not found"))
                }
            }
            Some("by-stage") => {
                let Some(stage) = rest.get(1).and_then(|s| parse_stage(s)) else {
                    return fail("bad stage (early-adopters|early-majority|late-majority|laggards|not-adopted)");
                };
                for tech in t.get_technologies_by_stage(&stage) {
                    println!("{}\t{:.1}%", tech.name, tech.adoption_percentage);
                }
                dirty = false;
                Ok(())
            }
            Some("by-category") => {
                let Some(cat) = rest.get(1).and_then(|s| parse_category(s)) else {
                    return fail("bad category");
                };
                for tech in t.get_technologies_by_category(&cat) {
                    println!("{}\t{:?}", tech.name, tech.stage);
                }
                dirty = false;
                Ok(())
            }
            Some("search") => {
                let Some(q) = rest.get(1) else { usage() };
                for tech in t.search_technologies(q) {
                    println!("{}\t{:.1}%", tech.name, tech.adoption_percentage);
                }
                dirty = false;
                Ok(())
            }
            _ => usage(),
        },
        "user" => match rest.first().map(String::as_str) {
            Some("add") => {
                let (Some(id), Some(name)) = (rest.get(1), rest.get(2)) else {
                    usage()
                };
                let techs: Vec<String> = rest
                    .get(3)
                    .map(|s| s.split(',').map(|x| x.trim().to_string()).collect())
                    .unwrap_or_default();
                let p = UserAdoptionProfile {
                    user_id: id.clone(),
                    user_name: name.clone(),
                    technologies: techs,
                    stage: AdoptionStage::EarlyAdopters,
                    adoption_score: 0.0,
                    last_active: now(),
                    preferred_technologies: vec![],
                };
                t.add_user_profile(p);
                println!("{id}");
                Ok(())
            }
            Some("list") => {
                for p in t.get_all_user_profiles() {
                    println!(
                        "{}\t{}\t{} techs",
                        p.user_id,
                        p.user_name,
                        p.technologies.len()
                    );
                }
                dirty = false;
                Ok(())
            }
            _ => usage(),
        },
        "org" => match rest.first().map(String::as_str) {
            Some("add") => {
                let (Some(id), Some(name), Some(industry)) =
                    (rest.get(1), rest.get(2), rest.get(3))
                else {
                    usage()
                };
                let p = OrganizationAdoptionProfile {
                    org_id: id.clone(),
                    org_name: name.clone(),
                    technologies: vec![],
                    stage: AdoptionStage::NotAdopted,
                    adoption_score: 0.0,
                    industry: industry.clone(),
                    size: rest.get(4).cloned().unwrap_or_default(),
                    location: rest.get(5).cloned().unwrap_or_default(),
                };
                t.add_org_profile(p);
                println!("{id}");
                Ok(())
            }
            Some("list") => {
                for p in t.get_all_org_profiles() {
                    println!("{}\t{}\t{}", p.org_id, p.org_name, p.industry);
                }
                dirty = false;
                Ok(())
            }
            _ => usage(),
        },
        "metric" => match rest.first().map(String::as_str) {
            Some("add") => {
                let (Some(name), Some(value), Some(mtype)) =
                    (rest.get(1), rest.get(2), rest.get(3))
                else {
                    usage()
                };
                let (Ok(value), Some(mt)) = (value.parse::<f64>(), parse_metric_type(mtype)) else {
                    return fail("bad value or metric type");
                };
                t.add_metric(AdoptionMetric {
                    name: name.clone(),
                    value,
                    metric_type: mt,
                    timestamp: now(),
                    description: String::new(),
                });
                println!("{name} = {value}");
                Ok(())
            }
            Some("list") => {
                let n = rest.get(1).and_then(|s| s.parse().ok()).unwrap_or(10);
                for m in t.get_latest_metrics(n) {
                    println!("{}\t{}\t{:?}", m.name, m.value, m.metric_type);
                }
                dirty = false;
                Ok(())
            }
            _ => usage(),
        },
        "trends" => {
            let Some(name) = rest.first() else { usage() };
            for m in t.get_adoption_trends(name) {
                println!("{}\t{}", m.timestamp, m.value);
            }
            dirty = false;
            Ok(())
        }
        "score" => {
            println!("{:.3}", t.calculate_adoption_score());
            dirty = false;
            Ok(())
        }
        "stats" => {
            let s = t.get_statistics();
            println!("{s:?}");
            dirty = false;
            Ok(())
        }
        _ => usage(),
    };

    match result {
        Ok(()) => {
            if dirty {
                if let Err(e) = save(&t, &path) {
                    return fail(e);
                }
            }
            ExitCode::SUCCESS
        }
        Err(e) => fail(e),
    }
}
