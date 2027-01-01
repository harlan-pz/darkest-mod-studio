//! The game can skip subscribed items while importing -mod_profile, even
//! after Steam has acknowledged installation. Only intercept that specific
//! failure during the initial import, before the campaign starts loading.
use super::*;
use std::io::Read;
use std::process::Child;
use std::time::{Duration, Instant};

fn skipped(text: &str, pid: u32, file: &str, mods: &[Value]) -> Option<Vec<u64>> {
    if !text.contains(&format!("PID: {pid} Name:"))
        || !text.contains(&format!("-mod_profile: accepted '{file}'"))
        || text.contains("LoadProfile()")
        || text.contains("Time loading heroes")
    {
        return None;
    }
    let report = launch_report(text, file)?;
    let skips = report["skipped"].as_array()?;
    if skips.is_empty() || report["applied"].as_u64()? + skips.len() as u64 != mods.len() as u64 {
        return None;
    }
    let mut missing = BTreeSet::new();
    for item in skips {
        let id = item
            .as_str()?
            .strip_prefix('\'')?
            .strip_suffix("' (Steam)")?;
        if !mods
            .iter()
            .any(|m| m["source"] == "Steam" && m["name"] == id)
            || !missing.insert(id.parse::<u64>().ok()?)
        {
            return None;
        }
    }
    Some(missing.into_iter().collect())
}

fn read_log(path: &Path) -> Option<String> {
    let mut bytes = Vec::new();
    fs::File::open(path)
        .ok()?
        .take(1_000_000)
        .read_to_end(&mut bytes)
        .ok()?;
    if bytes.len() >= 1_000_000 {
        return None;
    }
    Some(String::from_utf8_lossy(&bytes).replace('\\', "/"))
}

// No action on a timeout, an unrelated log, a local mod error, or a
// changed save. Normal post-launch diagnostics still handle those cases.
pub fn check_import(
    child: &mut Child,
    log: &Path,
    file: &Path,
    mods: &[Value],
    slot: &Path,
    token: &str,
    started: Instant,
    known_pending: &[u64],
) -> Result<Vec<u64>, String> {
    let file = file.to_string_lossy().replace('\\', "/");
    let deadline = started + Duration::from_secs(20);
    while Instant::now() < deadline && matches!(child.try_wait(), Ok(None)) {
        let text = read_log(log).unwrap_or_default();
        if text.contains("-mod_profile: applied ")
            && text.contains(&file)
            && text.contains(&format!("PID: {} Name:", child.id()))
        {
            let Some(ids) = skipped(&text, child.id(), &file, mods) else {
                break;
            };
            if ids.iter().all(|id| known_pending.contains(id)) {
                // A restart cannot install these items. Let the player continue.
                break;
            }
            if saves::verify(slot, token).is_err() {
                break;
            }
            // Recheck the phase after hashing; never interrupt an active campaign.
            if Instant::now() >= deadline
                || !read_log(log).is_some_and(|s| skipped(&s, child.id(), &file, mods).is_some())
            {
                break;
            }
            if child.kill().is_err() {
                break;
            }
            child.wait().map_err(err)?;
            return Ok(ids);
        }
        std::thread::sleep(Duration::from_millis(35));
    }
    Ok(vec![])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_early_confirmed_workshop_skips_can_restart() {
        let log = "PID: 42 Name: Rules\n-mod_profile: accepted 'one.json'; loadout will be applied before mods mount\n-mod_profile: mod '99' (Steam) is not installed; skipping\n-mod_profile: applied 1 mods from 'one.json'\n";
        let mods = [
            json!({"name":"99","source":"Steam"}),
            json!({"name":"A","source":"mod_local_source"}),
        ];
        let check = |text: &str| skipped(text, 42, "one.json", &mods);
        assert_eq!(check(log), Some(vec![99]));
        for other in [
            log.replace("42", "142"),
            log.replace("one.json", "two.json"),
            log.replace("99", "98"),
            log.replace("Steam", "mod_local_source"),
            log.replace("1 mods", "0 mods"),
            format!("{log}as_load_campaign - LoadProfile()"),
            format!("{log}Time loading heroes"),
        ] {
            assert_eq!(check(&other), None);
        }
    }

    #[test]
    fn a_full_375_item_skip_is_recognized_as_a_single_import_failure() {
        let mut mods: Vec<_> = (1..=375)
            .map(|id| json!({"name":id.to_string(),"source":"Steam"}))
            .collect();
        mods.extend(
            (1..=9).map(|id| json!({"name":format!("Local{id}"),"source":"mod_local_source"})),
        );
        let mut log = "PID: 42 Name: Rules\n-mod_profile: accepted 'one.json'; loadout will be applied before mods mount\n".to_owned();
        for id in 1..=375 {
            log.push_str(&format!(
                "-mod_profile: mod '{id}' (Steam) is not installed; skipping\n"
            ));
        }
        log.push_str("-mod_profile: applied 9 mods from 'one.json'\n");
        assert_eq!(skipped(&log, 42, "one.json", &mods).unwrap().len(), 375);
        log.push_str("as_load_campaign - LoadProfile()\n");
        assert!(skipped(&log, 42, "one.json", &mods).is_none());
    }
}
