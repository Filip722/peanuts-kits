// SPDX-License-Identifier: GPL-3.0-only
//! Validate the source tables before sealing a kit. Map indices span all parts of one set.
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};

fn key(s: &str) -> bool {
    s.len() == 16 && s.bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

fn fact(field: &str, v: &Value) -> bool {
    let int = |n: &Value| n.as_i64().is_some_and(|x| i32::try_from(x).is_ok());
    match field {
        "shared" => int(v) && v.as_u64().is_some(),
        "mesh_topology" | "gl_depth_spec" => int(v),
        "mesh" => v.as_array().is_some_and(|a| a.len() >= 3 && a.iter().all(int)),
        "local" => v
            .as_array()
            .is_some_and(|a| a.len() == 3 && a.iter().all(|n| matches!(n.as_u64(), Some(1..=65535)))),
        "pair" => v.as_array().is_some_and(|a| a.iter().all(|n| n.as_str().is_some_and(key))),
        "attr" | "fout" => v.as_object().is_some_and(|o| {
            o.iter().all(|(k, v)| {
                k.len() <= 2
                    && k.bytes().all(|b| b.is_ascii_digit())
                    && k.parse::<u8>().is_ok_and(|n| n < if field == "attr" { 32 } else { 8 })
                    && v.is_string()
            })
        }),
        "tex" | "img" => v.as_object().is_some_and(|o| {
            o.values()
                .all(|v| v.is_string() || v.is_object() && ["type", "fmt"].iter().all(|k| v.get(*k).is_none_or(Value::is_string)))
        }),
        _ => false,
    }
}

fn profile(text: &str, id: &str, needs: &[String]) -> Result<bool, String> {
    let mut fields = HashSet::new();
    for (i, line) in text.lines().enumerate() {
        if line.trim().is_empty() || line.trim_start().starts_with('#') {
            continue;
        }
        let err = |msg: &str| format!("profile/game.tsv:{}: {msg}", i + 1);
        let (k, raw) = line.split_once('\t').ok_or_else(|| err("expected a tab after the field name"))?;
        let k = k.trim();
        let v = raw.trim();
        match k {
            "title_id" | "program_id"
                if !v
                    .strip_prefix("0x")
                    .or_else(|| v.strip_prefix("0X"))
                    .unwrap_or(v)
                    .eq_ignore_ascii_case(id) =>
            {
                return Err(err(&format!("{k} differs from kit.toml")));
            }
            "shader_key_skip" => {
                let number = |s: &str| match s.trim().strip_prefix("0x").or_else(|| s.trim().strip_prefix("0X")) {
                    Some(h) => usize::from_str_radix(h, 16).is_ok(),
                    None => s.trim().parse::<usize>().is_ok(),
                };
                if !v.split_once('+').is_some_and(|(a, b)| number(a) && number(b)) {
                    return Err(err("invalid shader_key_skip"));
                }
            }
            "baseline" if v.parse::<u32>().is_err() => return Err(err("invalid baseline")),
            "title_id" | "program_id" | "name" | "modules" | "baseline" if v.is_empty() || !fields.insert(k) => {
                return Err(err(&format!("empty or repeated {k}")));
            }
            "guest_spirv" | "guest_vulkan" => {
                let hex = |s: &str, len: usize| s.len() == len && s.bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase());
                let valid = match raw.trim_matches(' ').split('\t').collect::<Vec<_>>().as_slice() {
                    [build] => k == "guest_vulkan" && hex(build, 32),
                    [build, "hagi"] if k == "guest_vulkan" && hex(build, 32) => {
                        if !needs.iter().any(|n| n == "vk.hagi") {
                            return Err(err("guest_vulkan hagi requires vk.hagi in kit.toml [abi] needs"));
                        }
                        true
                    }
                    [build, offset, size, digest] => {
                        k == "guest_spirv"
                            && hex(build, 32)
                            && hex(digest, 64)
                            && [offset, size].iter().all(|n| (1..=8).contains(&n.len()) && hex(n, n.len()))
                            && !size.starts_with('0')
                    }
                    _ => false,
                };
                if !valid || !fields.insert(k) {
                    return Err(err("invalid or repeated guest shader row"));
                }
            }
            _ => {}
        }
    }
    for k in ["title_id", "program_id", "name", "modules"] {
        if !fields.contains(k) {
            return Err(format!("profile/game.tsv: missing {k}"));
        }
    }
    Ok(fields.contains("guest_spirv") || fields.contains("guest_vulkan"))
}

fn map_row(line: &str, indices: &mut HashMap<String, usize>) -> Result<(), &'static str> {
    if line == "package\tindex\tstage\tdm_ctl_sha16\tsource" {
        return Ok(());
    }
    let mut cols = line.splitn(5, '\t');
    let (Some(pkg), Some(idx), Some(stage), Some(hash), Some(source)) = (cols.next(), cols.next(), cols.next(), cols.next(), cols.next())
    else {
        return Err("expected five columns");
    };
    let (prefix, group) = pkg.split_once('_').ok_or("invalid package")?;
    if !group.ends_with(".bin")
        || source.is_empty()
        || source.contains('\t')
        || !matches!(
            (prefix, stage),
            ("vs", "vertex")
                | ("ps", "pixel")
                | ("gs", "geometry")
                | ("hs", "hull")
                | ("ds", "domain")
                | ("cs", "compute")
                | ("ts", "task")
                | ("ms", "mesh")
        )
    {
        return Err("invalid package, stage or source");
    }
    if !key(hash) {
        return Err("invalid shader key");
    }
    if !indices.contains_key(pkg) {
        indices.insert(pkg.to_owned(), 0);
    }
    let next = indices.get_mut(pkg).unwrap();
    if idx.parse::<usize>() != Ok(*next) || idx.starts_with('+') || idx.len() > 1 && idx.starts_with('0') {
        return Err("non-sequential shader index");
    }
    *next += 1;
    Ok(())
}

fn table(path: &str, bytes: &[u8], indices: &mut HashMap<String, usize>) -> Result<(), String> {
    let name = path.rsplit('/').next().unwrap();
    let map = name == "shader_map.tsv" || name.starts_with("shader_map.part");
    if !map
        && !matches!(
            name,
            "shader_pairs.tsv" | "pso_pairs.tsv" | "shader_facts.tsv" | "shader_facts_manual.tsv" | "shader_optional.tsv"
        )
    {
        return Ok(());
    }
    let text = std::str::from_utf8(bytes).map_err(|_| format!("{path}: invalid UTF-8"))?;
    for (i, row) in text.split('\n').enumerate() {
        let err = |msg: &str| format!("{path}:{}: {msg}", i + 1);
        if map && row.contains('\r') {
            return Err(err("use LF line endings"));
        }
        if row.trim().is_empty() || row.starts_with('#') {
            continue;
        }
        if map {
            map_row(row, indices).map_err(err)?;
        } else if name.ends_with("pairs.tsv") {
            let mut words = row.split_whitespace();
            if !words.next().is_some_and(key) || !words.next().is_some_and(key) || words.next().is_some() {
                return Err(err("expected two shader keys"));
            }
        } else {
            let mut fields = row.splitn(2, '\t');
            if !key(fields.next().unwrap()) {
                return Err(err("invalid shader key"));
            }
            if name != "shader_optional.tsv" {
                let obj: serde_json::Map<String, Value> =
                    serde_json::from_str(fields.next().unwrap_or("")).map_err(|_| err("invalid shader facts JSON object"))?;
                for (k, v) in obj {
                    if !fact(&k, &v) {
                        return Err(err(&format!("invalid shader fact {k}")));
                    }
                }
            }
        }
    }
    Ok(())
}

pub fn validate<'a>(
    files: &[(String, Vec<u8>)],
    id: &str,
    needs: &[String],
    modes: impl Iterator<Item = &'a pnk_format::ShaderResolutionMode>,
) -> Result<(), String> {
    let mut sets = BTreeMap::<_, BTreeMap<_, _>>::new();
    let mut profile_text = None;
    for (path, bytes) in files {
        if let Some(name) = path.strip_prefix("profile/") {
            if matches!(
                name,
                "shader_map.tsv"
                    | "shader_pairs.tsv"
                    | "pso_pairs.tsv"
                    | "shader_facts.tsv"
                    | "shader_facts_manual.tsv"
                    | "shader_optional.tsv"
                    | "shader_seen.tsv"
            ) {
                return Err(format!("{path}: place shader tables under shaders/<set>/"));
            }
        }
        if path == "profile/game.tsv" {
            profile_text = Some(std::str::from_utf8(bytes).map_err(|_| "profile/game.tsv: invalid UTF-8")?);
        }
        if let Some((set, name)) = path.strip_prefix("shaders/").and_then(|p| p.split_once('/')) {
            sets.entry(set).or_default().insert(name, bytes);
        }
    }
    let text = profile_text.ok_or("profile/game.tsv: missing")?;
    let guest = profile(text, id, needs)?;
    let mut full = HashSet::new();
    for mode in modes {
        if mode.uses_base() {
            full.insert("base");
        }
        if let Some(dir) = mode.own_dir() {
            if !guest && !sets.contains_key(dir) {
                return Err(format!("shaders/{dir}: missing"));
            }
            if !mode.uses_base() {
                full.insert(dir);
            }
        }
    }
    if full.is_empty() {
        if sets.len() > 1 {
            return Err("kit.toml: multiple shader sets require builds".into());
        }
        full.insert(sets.keys().next().copied().unwrap_or("base"));
    }
    if !guest && full.contains("base") && !sets.contains_key("base") {
        return Err("shaders/base: missing".into());
    }
    for (set, files) in sets {
        let has = |name: &str| files.contains_key(name);
        let parts = files
            .keys()
            .filter(|n| n.starts_with("shader_map.part") && n.ends_with(".tsv"))
            .count();
        let mut indices = HashMap::new();
        if parts > 0 && has("shader_map.tsv") {
            return Err(format!("shaders/{set}: both whole and split shader map"));
        }
        for i in 1..=parts {
            let name = format!("shader_map.part{i}-of-{parts}.tsv");
            let path = format!("shaders/{set}/{name}");
            let bytes = files.get(name.as_str()).ok_or_else(|| format!("{path}: missing part"))?;
            if bytes.is_empty() || i < parts && !bytes.ends_with(b"\n") {
                return Err(format!("{path}: empty or incomplete map part"));
            }
            table(&path, bytes, &mut indices)?;
        }
        for (name, bytes) in &files {
            if !name.starts_with("shader_map.part") {
                table(&format!("shaders/{set}/{name}"), bytes, &mut indices)?;
            }
        }
        // Overlay sets inherit the base tables. Capture-only and selected-key kits can omit static tables.
        if !guest
            && (parts > 0 || has("shader_map.tsv"))
            && indices.is_empty()
            && !has("gl_capture.tsv")
            && !has("vk_capture.tsv")
            && !text
                .lines()
                .filter_map(|l| l.strip_prefix("shader_note\t"))
                .any(|note| note.to_ascii_lowercase().contains("no nvn shaders"))
        {
            return Err(format!("shaders/{set}/shader_map.tsv: no shader rows"));
        }
        if full.contains(set) && !guest && !has("gl_capture.tsv") && !has("vk_capture.tsv") {
            if parts == 0
                && !has("shader_map.tsv")
                && !files.get("shader_seen.tsv").is_some_and(|bytes| {
                    bytes.split(|b| *b == b'\n').any(|row| {
                        row.len() >= 16 && matches!(row.get(16), None | Some(b'\t')) && std::str::from_utf8(&row[..16]).is_ok_and(key)
                    })
                })
            {
                return Err(format!("shaders/{set}/shader_map.tsv: missing"));
            }
            if !has("shader_pairs.tsv") {
                return Err(format!("shaders/{set}/shader_pairs.tsv: missing"));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    const ROW: &str = "ps_main.bin\t0\tpixel\t0123456789abcdef\tmain\n";
    const PROFILE: &str = "title_id\ttest\nprogram_id\ttest\nname\tTest\nmodules\tmain\n";
    #[test]
    fn missing_inputs() {
        assert!(validate(&[], "test", &[], std::iter::empty()).unwrap_err().contains("game.tsv"));
        assert!(
            validate(
                &[("profile/game.tsv".into(), PROFILE.as_bytes().to_vec())],
                "test",
                &[],
                std::iter::empty()
            )
            .unwrap_err()
            .contains("shaders/base")
        );
        assert!(profile(&format!("{PROFILE} title_id\ttest"), "test", &[]).is_err());
        assert!(check(&[("shader_seen.tsv", ""), ("shader_pairs.tsv", "")]).is_err());
        assert!(check(&[("shader_map.tsv", "package\tbad"), ("shader_pairs.tsv", "")]).is_err());
    }
    fn check(files: &[(&str, &str)]) -> Result<(), String> {
        validate(
            &files
                .iter()
                .map(|(k, v)| (format!("shaders/base/{k}"), v.as_bytes().to_vec()))
                .chain([("profile/game.tsv".into(), PROFILE.as_bytes().to_vec())])
                .collect::<Vec<_>>(),
            "test",
            &[],
            std::iter::empty(),
        )
    }
    #[test]
    fn bad_rows_report_the_file_and_line() {
        for bad in [
            ROW.replace("\t0", "\t99"),
            ROW.replace("pixel", "vertex"),
            ROW.replace('\n', "\r\n"),
        ] {
            assert!(
                check(&[("shader_map.tsv", &bad), ("shader_pairs.tsv", "")])
                    .unwrap_err()
                    .contains("shader_map.tsv:1:")
            );
        }
        for (file, bad) in [
            ("shader_pairs.tsv", "bad\tbad"),
            ("shader_facts.tsv", "0000000000000000\t{oops}"),
            ("shader_facts.tsv", "0000000000000000\t{\"local\":[0,1,1]}"),
        ] {
            assert!(check(&[(file, bad)]).unwrap_err().contains(&format!("{file}:1:")));
        }
        assert!(check(&[("shader_map.tsv", ROW)]).unwrap_err().contains("shader_pairs.tsv"));
    }
    #[test]
    fn parts_share_indices_in_numeric_order() {
        let second = ROW.replacen("\t0\t", "\t1\t", 1);
        check(&[
            ("shader_map.part2-of-2.tsv", &second),
            ("shader_map.part1-of-2.tsv", ROW),
            ("shader_pairs.tsv", ""),
        ])
        .unwrap();
        assert!(check(&[("shader_map.part2-of-2.tsv", &second), ("shader_pairs.tsv", "")]).is_err());
        check(&[("gl_capture.tsv", ""), ("shader_map.tsv", "")]).unwrap();
        check(&[("shader_seen.tsv", "0123456789abcdef"), ("shader_pairs.tsv", "")]).unwrap();
    }
    #[test]
    fn overlay_inherits_pairs_but_standalone_does_not() {
        use pnk_format::ShaderResolutionMode::{BasePlus, Standalone};
        let files = [
            ("profile/game.tsv".into(), PROFILE.as_bytes().to_vec()),
            ("shaders/base/shader_map.tsv".into(), ROW.as_bytes().to_vec()),
            ("shaders/base/shader_pairs.tsv".into(), vec![]),
            ("shaders/update/shader_map.tsv".into(), ROW.as_bytes().to_vec()),
        ];
        validate(&files, "test", &[], [BasePlus("update".into())].iter()).unwrap();
        assert!(
            validate(&files, "test", &[], [Standalone("update".into())].iter())
                .unwrap_err()
                .contains("update/shader_pairs.tsv")
        );
    }
    #[test]
    fn profile_fields() {
        assert!(profile(&format!("{PROFILE}guest_vulkan\tx"), "test", &[]).is_err());
        assert!(profile(&format!("{PROFILE}shader_key_skip\t12+x"), "test", &[]).is_err());
        let p = "title_id\ttest\nprogram_id\ttest\nname\tTest\nmodules\tmain\nguest_vulkan\t00000000000000000000000000000000\n";
        assert!(profile(p, "test", &[]).unwrap());
        assert!(profile(p, "other", &[]).unwrap_err().contains("game.tsv:1:"));
        assert!(profile(&format!("{p}baseline\tbogus"), "test", &[]).unwrap_err().contains("game.tsv:6:"));
    }
    #[test]
    fn hagi_is_an_opt_in_guest_vulkan_mode() {
        let build = "00112233445566778899aabbccddeeff";
        let row = format!("guest_vulkan\t{build}\thagi");
        let needs = ["kit.guest_vulkan".into(), "vk.hagi".into()];
        let check = |rows: &str| profile(&format!("{PROFILE}{rows}"), "test", &needs);
        assert!(check(&row).unwrap());
        assert!(profile(&format!("{PROFILE}{row}"), "test", &needs[..1]).unwrap_err().contains("vk.hagi"));
        assert!(check(&format!("guest_spirv\t{build}\thagi")).is_err());
        assert!(check(&format!("{row}\n{row}")).is_err());
        assert!(check("guest_vulkan\tx\thagi").is_err());
        for suffix in ["HAGI", "other", "hagi\textra", "hagi\t", "\thagi", ""] {
            assert!(check(&format!("guest_vulkan\t{build}\t{suffix}")).is_err(), "{suffix:?}");
        }
    }
}
