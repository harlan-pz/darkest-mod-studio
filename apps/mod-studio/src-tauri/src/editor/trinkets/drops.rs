use super::*;

// Keep the scope of every roll. A rarity weight is not an item's drop rate.
pub(super) fn read(root: &Path, source: &str, out: &mut Vec<Value>) {
    for (name, p) in files(root, "campaign/town/buildings/nomad_wagon") {
        if !name.ends_with(".building.json") {
            continue;
        }
        let Some(doc) = catalog::json_file(&p) else {
            continue;
        };
        for store in array(&doc["data"]["stores"]) {
            let tiers = array(&store["data"]["rarity_generation_table"]);
            let total: f64 = tiers.iter().filter_map(|v| v["chance"].as_f64()).sum();
            for v in tiers
                .iter()
                .filter(|v| v["chance"].as_f64().unwrap_or_default() > 0.)
            {
                out.push(json!({"kind":"wagon","source":source,"file":format!("campaign/town/buildings/nomad_wagon/{name}"),"code":store["id"],"rarity":v["rarity"],"weight":v["chance"],"total":total}))
            }
        }
    }
    for (folder, suffix) in [
        ("loot", "loot.json"),
        ("campaign/quest", "quest.generation.json"),
        ("campaign/quest", "quest.plot_quests.json"),
        ("raid/flashback", "flashbacks.json"),
        ("trinkets", "starting.trinkets.json"),
    ] {
        for (name, path) in files(root, folder) {
            if !name.ends_with(suffix) {
                continue;
            }
            let Some(doc) = catalog::json_file(&path) else {
                continue;
            };
            let mut emit = |mut v: Value| {
                v["file"] = json!(format!("{folder}/{name}"));
                v["source"] = json!(source);
                out.push(v)
            };
            for table in array(&doc["loot_tables"]) {
                let entries = array(&table["entries"]);
                let total: f64 = entries
                    .iter()
                    .filter_map(|x| x["chances"].as_f64())
                    .filter(|v| *v > 0.)
                    .sum();
                for x in entries {
                    let d = &x["data"];
                    if x["chances"].as_f64().unwrap_or_default() <= 0. {
                        continue;
                    }
                    let mut row = json!({"kind":"loot","code":table["id"],"level":table["difficulty"],"area":table["dungeon"],"weight":x["chances"],"total":total,"amount":d["amount"]});
                    if x["type"] == "trinket" && d["rarity"].is_string() {
                        row["rarity"] = d["rarity"].clone()
                    } else if d["type"] == "trinket" && d["id"].is_string() {
                        row["item"] = d["id"].clone()
                    } else {
                        continue;
                    }
                    emit(row);
                }
            }
            for tier in array(&doc["generation"]["rewards"]["trinket_chance_table"]) {
                for (level, lengths) in array(&tier["chances"]).iter().enumerate() {
                    for (length, chance) in array(lengths).iter().enumerate() {
                        if chance.as_f64().unwrap_or_default() > 0. {
                            emit(
                                json!({"kind":"quest","rarity":tier["rarity"],"level":level,"length":length,"weight":chance,"code":"trinket_chance_table"}),
                            )
                        }
                    }
                }
            }
            for plot in array(&doc["plot_quests"]) {
                let q = &plot["quest"];
                for item in q["completion_reward"]["items_definition"]["items"]
                    .as_object()
                    .into_iter()
                    .flat_map(|m| m.values())
                {
                    if matches!(item["type"].as_str(), Some("trinket" | "trinket_unlock")) {
                        emit(
                            json!({"kind":"plot","code":plot["id"],"item":item["id"],"level":q["difficulty"],"area":q["dungeon"],"amount":item["amount"]}),
                        )
                    }
                }
                for reward in array(&plot["additional_trinket_completion_rewards"]) {
                    emit(
                        json!({"kind":"plot","code":plot["id"],"rarity":reward["rarity"],"level":q["difficulty"],"area":q["dungeon"],"amount":reward["amount"]}),
                    )
                }
            }
            for fb in array(&doc["flashbacks"]) {
                for item in array(&fb["results"]) {
                    if item["type"] == "trinket" && item["is_on_complete"] == true {
                        emit(json!({"kind":"flashback","code":fb["id"],"item":item["string_data"]}))
                    }
                }
            }
            for item in array(&doc["starting"]) {
                if let Some(id) = item.as_str().or_else(|| item["id"].as_str()) {
                    emit(json!({"kind":"start","code":"starting","item":id}))
                }
            }
        }
    }
}
