use crate::paths;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScriptDef {
    pub id: String,
    /// 脚本名称（「脚本」指令后的标识，如「合并考勤数据」）
    pub name: String,
    pub description: String,
    pub builtin: bool,
    /// Rhai 脚本正文
    pub script: String,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct ScriptDb {
    scripts: Vec<ScriptDef>,
}

fn save_db(db: &ScriptDb) -> Result<(), String> {
    std::fs::create_dir_all(paths::app_data_dir()).map_err(|e| e.to_string())?;
    let data = serde_json::to_string_pretty(db).map_err(|e| e.to_string())?;
    std::fs::write(paths::scripts_file(), data).map_err(|e| e.to_string())
}

fn merge_missing_builtins(scripts: &mut Vec<ScriptDef>) -> bool {
    let mut changed = false;
    for def in super::builtin::default_scripts() {
        if !scripts.iter().any(|s| s.id == def.id) {
            scripts.push(def);
            changed = true;
        }
    }
    changed
}

/// 修复/同步内置「合并考勤数据」脚本正文
fn refresh_builtin_merge_attendance(scripts: &mut Vec<ScriptDef>) -> bool {
    let mut changed = false;
    if let Some(s) = scripts
        .iter_mut()
        .find(|c| c.id == "builtin_merge_attendance" && c.builtin)
    {
        let embedded = crate::rhai_runtime::FILL_ATTENDANCE_SCRIPT;
        if s.script != embedded
            && (s.script.contains("(?!")
                || s.script.contains(r#"find_file("files", "^.*考勤汇总"#)
                || s.script.contains("copy_file(template")
                || s.script.contains(r#"find_template("^.*考勤汇总"#)
                || s.script.contains(r#"find_file("docs""#)
                || s.script.contains(r#"find_file("result""#)
                || !s.script.contains("track_output")
                || !s.script.contains("load_hr_info")
                || !s.script.contains("fill_header")
                || s.script.contains("if org == department")
                || !s.script.contains("excel_serial_ymd")
                || !s.script.contains("find_ot_cols")
                || !s.script.contains("一次插入全部行")
                || !s.script.contains("merge_employees")
                || !s.script.contains("load_frontline_people")
                || !s.script.contains("default_frontline_daily")
                || !s.script.contains("find_file_optional")
                || !s.script.contains("find_template_optional")
                || s.script.contains(r#""出勤": """#)
                || !s.script.contains(r#""出勤": "√""#)
                || !s.script.contains("未找到考勤月报，本次不生成考勤记录表")
                || !s.script.contains("load_leave_register")
                || !s.script.contains("load_ot_schedule")
                || !s.script.contains("load_daily_status")
                || !s.script.contains("resolve_day_symbol")
                || !s.script.contains("按请假登记 / 加班排班 / 日报刷新日历格")
                || !s.script.contains("（非全）")
                || !s.script.contains("name_dept_key")
                || !s.script.contains("normalize_name")
                || !s.script.contains(r#""产假": "Q""#)
                || !s.script.contains("build_other_leave_remark")
                || !s.script.contains("ws_remove_columns")
                || !s.script.contains(r#""外出": "√""#)
                || !s.script.contains(r#""出差": "√""#)
                || !s.script.contains("禁止姓名兜底")
                || s.script.contains("请再执行「脚本日报补充考勤」"))
        {
            s.script = embedded.to_string();
            changed = true;
        }
        if s.name != "合并考勤数据" {
            s.name = "合并考勤数据".into();
            changed = true;
        }
        let want_desc = super::builtin::merge_attendance_description();
        if s.description != want_desc {
            s.description = want_desc.into();
            changed = true;
        }
    }
    changed
}

/// 修复/同步内置「考勤数据对比」脚本正文
fn refresh_builtin_compare_attendance(scripts: &mut Vec<ScriptDef>) -> bool {
    let mut changed = false;
    if let Some(s) = scripts
        .iter_mut()
        .find(|c| c.id == "builtin_compare_attendance" && c.builtin)
    {
        let embedded = crate::rhai_runtime::COMPARE_ATTENDANCE_SCRIPT;
        if s.script != embedded
            && (s.script.is_empty()
                || !s.script.contains("extract_zip")
                || !s.script.contains("sum_attendance_ot_hours")
                || !s.script.contains("read_ot_summary_total")
                || !s.script.contains("考勤数据对比审核意见"))
        {
            s.script = embedded.to_string();
            changed = true;
        }
        if s.name != "考勤数据对比" {
            s.name = "考勤数据对比".into();
            changed = true;
        }
        let want_desc = super::builtin::compare_attendance_description();
        if s.description != want_desc {
            s.description = want_desc.into();
            changed = true;
        }
    }
    changed
}

/// 同步内置「OCR验证道路清扫」临时脚本正文
fn refresh_builtin_ocr_road_clean_classify(scripts: &mut Vec<ScriptDef>) -> bool {
    let mut changed = false;
    if let Some(s) = scripts
        .iter_mut()
        .find(|c| c.id == "builtin_ocr_road_clean_classify" && c.builtin)
    {
        let embedded = crate::rhai_runtime::OCR_ROAD_CLEAN_CLASSIFY_SCRIPT;
        if s.script != embedded {
            s.script = embedded.to_string();
            changed = true;
        }
        if s.name != "OCR验证道路清扫" {
            s.name = "OCR验证道路清扫".into();
            changed = true;
        }
        let want_desc = super::builtin::ocr_road_clean_classify_description();
        if s.description != want_desc {
            s.description = want_desc.into();
            changed = true;
        }
    }
    changed
}

fn refresh_builtin_scene_pair_score(scripts: &mut Vec<ScriptDef>) -> bool {
    let mut changed = false;
    if let Some(s) = scripts
        .iter_mut()
        .find(|c| c.id == "builtin_scene_pair_score" && c.builtin)
    {
        let embedded = crate::rhai_runtime::SCENE_PAIR_SCORE_SCRIPT;
        if s.script != embedded {
            s.script = embedded.to_string();
            changed = true;
        }
        if s.name != "场景配对打分" {
            s.name = "场景配对打分".into();
            changed = true;
        }
        let want_desc = super::builtin::scene_pair_score_description();
        if s.description != want_desc {
            s.description = want_desc.into();
            changed = true;
        }
    }
    changed
}

/// 移除已废弃的内置脚本（含日报拆分版、旧「合并考勤数据含日报」、网球场地样例、微信图片监控）
fn remove_obsolete_builtin_scripts(scripts: &mut Vec<ScriptDef>) -> bool {
    let before = scripts.len();
    scripts.retain(|s| {
        s.id != "builtin_merge_attendance_daily"
            && s.id != "builtin_patch_attendance_daily"
            && s.id != "builtin_tennis_venue"
            && s.id != "builtin_watch_wechat_images"
            && s.id != "builtin_find_wechat_group"
    });
    scripts.len() != before
}

/// 从旧 commands.json 中迁移「合并考勤数据」到脚本库（保留用户改过的正文）
fn migrate_from_legacy_command(scripts: &mut Vec<ScriptDef>) -> bool {
    let cmd_path = paths::commands_file();
    if !cmd_path.exists() {
        return false;
    }
    let Ok(data) = std::fs::read_to_string(&cmd_path) else {
        return false;
    };
    let Ok(v) = serde_json::from_str::<serde_json::Value>(&data) else {
        return false;
    };
    let Some(arr) = v.get("commands").and_then(|x| x.as_array()) else {
        return false;
    };
    let Some(legacy) = arr.iter().find(|c| {
        c.get("id").and_then(|x| x.as_str()) == Some("builtin_merge_attendance")
    }) else {
        return false;
    };
    let legacy_script = legacy
        .get("script")
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string();
    if legacy_script.is_empty() {
        return false;
    }

    if let Some(existing) = scripts
        .iter_mut()
        .find(|s| s.id == "builtin_merge_attendance")
    {
        let default = crate::rhai_runtime::FILL_ATTENDANCE_SCRIPT;
        // 仅当脚本库仍是默认、而旧指令已定制时，迁入定制正文
        if existing.script == default && legacy_script != default {
            existing.script = legacy_script;
            existing.updated_at = Utc::now();
            return true;
        }
        return false;
    }

    scripts.push(ScriptDef {
        id: "builtin_merge_attendance".into(),
        name: legacy
            .get("name")
            .and_then(|x| x.as_str())
            .unwrap_or("合并考勤数据")
            .into(),
        description: legacy
            .get("description")
            .and_then(|x| x.as_str())
            .unwrap_or("用法：脚本合并考勤数据")
            .into(),
        builtin: true,
        script: legacy_script,
        updated_at: Utc::now(),
    });
    true
}

fn finalize_db(mut db: ScriptDb) -> Result<ScriptDb, String> {
    let mut changed = false;
    if db.scripts.is_empty() {
        db.scripts = super::builtin::default_scripts();
        changed = true;
    } else {
        if merge_missing_builtins(&mut db.scripts) {
            changed = true;
        }
        if migrate_from_legacy_command(&mut db.scripts) {
            changed = true;
        }
        if refresh_builtin_merge_attendance(&mut db.scripts) {
            changed = true;
        }
        if refresh_builtin_compare_attendance(&mut db.scripts) {
            changed = true;
        }
        if refresh_builtin_ocr_road_clean_classify(&mut db.scripts) {
            changed = true;
        }
        if refresh_builtin_scene_pair_score(&mut db.scripts) {
            changed = true;
        }
        if super::builtin::refresh_example_builtins(&mut db.scripts) {
            changed = true;
        }
        if remove_obsolete_builtin_scripts(&mut db.scripts) {
            changed = true;
        }
    }
    if changed {
        save_db(&db)?;
    }
    Ok(db)
}

fn load_db() -> Result<ScriptDb, String> {
    let path = paths::scripts_file();
    if !path.exists() {
        let mut db = ScriptDb {
            scripts: super::builtin::default_scripts(),
        };
        let _ = migrate_from_legacy_command(&mut db.scripts);
        save_db(&db)?;
        return Ok(db);
    }
    let data = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
    match serde_json::from_str::<ScriptDb>(&data) {
        Ok(db) => finalize_db(db),
        Err(e) => {
            let bak = path.with_extension("json.bak");
            let _ = std::fs::copy(&path, &bak);
            eprintln!("scripts.json 已损坏，已恢复内置脚本（备份 scripts.json.bak）。原错误: {e}");
            let db = ScriptDb {
                scripts: super::builtin::default_scripts(),
            };
            save_db(&db)?;
            Ok(db)
        }
    }
}

pub fn list_scripts() -> Result<Vec<ScriptDef>, String> {
    let mut db = load_db()?;
    db.scripts.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(db.scripts)
}

/// 微信本地资源相关脚本：不经 Host/`webclaw-lite scripts` 对外暴露（桌面「脚本…」菜谱仍可用）。
pub fn is_wechat_local_script(s: &ScriptDef) -> bool {
    const HIDDEN_IDS: &[&str] = &[
        "builtin_ocr_road_clean_classify",
        "builtin_watch_wechat_images",
        "builtin_find_wechat_group",
    ];
    if HIDDEN_IDS.iter().any(|id| s.id == *id) {
        return true;
    }
    let blob = format!("{} {}\n{}", s.name, s.description, s.script);
    blob.contains("wechat_dat_decrypt")
        || blob.contains("wechat_resolve_image_key")
        || blob.contains("wechat_img_cache_dir")
        || blob.contains("xwechat_files")
        || blob.contains("微信账号根")
        || blob.contains("微信本地")
}

/// 管理端/网关偶发把 `<` `>` `&` 存成 HTML 实体；不还原则 Rhai compile 必挂。
pub fn normalize_script_source(source: &str) -> String {
    if !source.contains('&') {
        return source.to_string();
    }
    source
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
}

/// 正文能否作为 Rhai 编译（语法层）。用于挡掉企业网关里的说明文/JS「伪脚本」。
/// 判定=引擎 `compile`，不是「服务端存的是不是文本」。
pub fn rhai_syntax_ok(source: &str) -> Result<(), String> {
    let source = normalize_script_source(source);
    let trimmed = source.trim_start();
    if trimmed.is_empty() {
        return Err("脚本正文为空".into());
    }
    // 常见误入库：自然语言 + markdown/JS，首字即炸（如「用 node 运行…」）
    if trimmed.starts_with("用 ")
        || trimmed.starts_with("请")
            && (trimmed.contains("```") || trimmed.contains("node ") || trimmed.contains("python "))
    {
        return Err("正文不像 Rhai（更像说明/其它语言），请用内置业务脚本".into());
    }
    let mut engine = rhai::Engine::new();
    engine.set_max_expr_depths(128, 64);
    engine
        .compile(&source)
        .map(|_| ())
        .map_err(|e| format!("{e}"))
}

/// Host 可列/可跑：非微信本地，且 Rhai 语法可编译。
pub fn is_host_runnable_script(s: &ScriptDef) -> bool {
    !is_wechat_local_script(s) && rhai_syntax_ok(&s.script).is_ok()
}

/// Host / lite `scripts list` 可见脚本（排除微信本地资源类与非 Rhai 正文）。
/// 有企业会话时合并云端公开 Rhai 脚本（管理端脚本库），避免 list 只有本机内置、模型误判「脚本不存在」。
pub fn list_scripts_for_host() -> Result<Vec<ScriptDef>, String> {
    let mut items = list_scripts()?;
    items.retain(is_host_runnable_script);
    let local_names: std::collections::HashSet<String> =
        items.iter().map(|s| s.name.clone()).collect();
    match crate::zhj_remote::list_public_scripts() {
        Ok(remote) => {
            for row in remote {
                if local_names.contains(&row.name) {
                    continue;
                }
                if rhai_syntax_ok(&row.content).is_err() {
                    continue;
                }
                match crate::zhj_remote::cache_remote_script(&row) {
                    Ok(def) => {
                        if is_host_runnable_script(&def)
                            && !items.iter().any(|s| s.name == def.name)
                        {
                            items.push(def);
                        }
                    }
                    Err(_) => {
                        let def = ScriptDef {
                            id: if row.script_id.is_empty() {
                                format!("remote_{}", row.name)
                            } else {
                                format!("remote_{}", row.script_id)
                            },
                            name: row.name,
                            description: if row.remark.is_empty() {
                                "云端公开脚本".into()
                            } else {
                                row.remark
                            },
                            builtin: false,
                            script: row.content,
                            updated_at: Utc::now(),
                        };
                        if is_host_runnable_script(&def) {
                            items.push(def);
                        }
                    }
                }
            }
        }
        Err(e) => {
            eprintln!("[scripts] 合并云端公开脚本失败: {e}");
        }
    }
    Ok(items)
}

pub fn get_script(id: &str) -> Result<Option<ScriptDef>, String> {
    Ok(list_scripts()?.into_iter().find(|s| s.id == id))
}

pub fn get_by_name(name: &str) -> Result<Option<ScriptDef>, String> {
    let name = name.trim();
    Ok(list_scripts()?.into_iter().find(|s| s.name == name))
}

/// 解析「脚本」指令参数：最长脚本名匹配 + 剩余作为 ARGS。
/// 有 `corp-session.json` / `WEBCLAW_ZHJ_*` 时优先从 agent 网关拉正文，并下载关联模板。
pub fn resolve_invocation(args: &str) -> Result<(ScriptDef, String), String> {
    let args = args.trim();
    if args.is_empty() {
        return Err("请指定脚本名称，如：脚本合并考勤数据".into());
    }
    let all = list_scripts()?;
    let mut best: Option<&ScriptDef> = None;
    for s in &all {
        if args == s.name || args.starts_with(&format!("{} ", s.name)) {
            if best.map(|b| b.name.chars().count()).unwrap_or(0) < s.name.chars().count() {
                best = Some(s);
            }
        }
    }
    let local = best.cloned();
    let name_hint = local
        .as_ref()
        .map(|s| s.name.clone())
        .unwrap_or_else(|| {
            // 无本地命中时，用首段非空 token 去云端查（支持「合并考勤数据 山西阳泉 2026-07」）
            args.split_whitespace()
                .next()
                .unwrap_or(args)
                .to_string()
        });

    if let Ok(Some(remote)) =
        crate::zhj_remote::resolve_script_prefer_remote(local.clone(), &name_hint)
    {
        if let Err(e) = rhai_syntax_ok(&remote.script) {
            let preview: String = remote
                .script
                .chars()
                .take(120)
                .collect::<String>()
                .replace('\n', "\\n");
            eprintln!(
                "[scripts] 云端脚本「{}」Rhai compile 失败（{e}），忽略云端正文。预览: {preview}",
                remote.name
            );
            // 若本地同名也是这份坏正文，后面 resolve 仍会失败；Host list 已过滤。
        } else if args == remote.name || args.starts_with(&format!("{} ", remote.name)) {
            let rest = args[remote.name.len()..].trim().to_string();
            return Ok((remote, rest));
        } else if args.starts_with(&remote.name) {
            // 云端名与本地最长匹配不一致时，仍优先云端名（若 args 以云端名开头）
            let rest = args[remote.name.len()..].trim().to_string();
            return Ok((remote, rest));
        }
    }

    let script = local.ok_or_else(|| {
        let names: Vec<_> = all.iter().map(|s| s.name.as_str()).collect();
        let hint = if crate::zhj_remote::load_corp_session().is_some() {
            "（已尝试企业网关，仍未命中；检查脚本名 / isPublic / token）"
        } else {
            "（无 corp-session.json，仅查本地脚本库）"
        };
        format!(
            "未找到脚本「{}」。已登记: {} {}",
            args.split_whitespace().next().unwrap_or(args),
            if names.is_empty() {
                "（无）".into()
            } else {
                names.join("、")
            },
            hint
        )
    })?;
    let rest = args[script.name.len()..].trim().to_string();
    Ok((script, rest))
}

pub fn save_script(mut script: ScriptDef) -> Result<ScriptDef, String> {
    if script.name.trim().is_empty() {
        return Err("脚本名称不能为空".into());
    }
    script.name = script.name.trim().to_string();
    script.updated_at = Utc::now();

    let mut db = load_db()?;
    let idx = db.scripts.iter().position(|s| s.id == script.id);
    if let Some(idx) = idx {
        let existing_builtin = db.scripts[idx].builtin;
        if existing_builtin {
            // 内置：允许改说明与脚本正文，名称保持
            script.name = db.scripts[idx].name.clone();
            script.builtin = true;
        } else if db
            .scripts
            .iter()
            .any(|s| s.id != script.id && s.name == script.name)
        {
            return Err(format!("脚本名称「{}」已存在", script.name));
        }
        db.scripts[idx] = script.clone();
    } else {
        if db.scripts.iter().any(|s| s.name == script.name) {
            return Err(format!("脚本名称「{}」已存在", script.name));
        }
        if script.id.is_empty() {
            script.id = Uuid::new_v4().to_string();
        }
        script.builtin = false;
        db.scripts.push(script.clone());
    }
    save_db(&db)?;
    Ok(script)
}

pub fn delete_script(id: &str) -> Result<(), String> {
    let mut db = load_db()?;
    let s = db.scripts.iter().find(|s| s.id == id).ok_or("脚本不存在")?;
    if s.builtin {
        return Err("内置脚本不可删除，可编辑后保存或恢复默认".into());
    }
    db.scripts.retain(|s| s.id != id);
    save_db(&db)
}

pub fn reset_builtin_script(id: &str) -> Result<ScriptDef, String> {
    let def = super::builtin::default_scripts()
        .into_iter()
        .find(|s| s.id == id)
        .ok_or("非内置脚本")?;
    save_script(def)
}

/// 前端从脚本接口拉取后传入的条目（用于运行时本地镜像）
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteScriptInput {
    pub script_id: String,
    pub name: String,
    pub content: String,
    #[serde(default)]
    pub remark: Option<String>,
}

/// 用云端脚本覆盖非内置条目，保留内置脚本供离线执行。
pub fn sync_remote_scripts(remote: Vec<RemoteScriptInput>) -> Result<Vec<ScriptDef>, String> {
    let mut db = load_db()?;
    db.scripts.retain(|s| s.builtin);
    let now = Utc::now();
    let mut seen = std::collections::HashSet::new();
    for r in remote {
        let id = r.script_id.trim().to_string();
        let name = r.name.trim().to_string();
        if id.is_empty() || name.is_empty() || !seen.insert(id.clone()) {
            continue;
        }
        db.scripts.push(ScriptDef {
            id,
            name,
            description: r.remark.unwrap_or_default(),
            builtin: false,
            script: normalize_script_source(&r.content),
            updated_at: now,
        });
    }
    save_db(&db)?;
    list_scripts()
}
