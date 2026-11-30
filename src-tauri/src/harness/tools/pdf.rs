//! 读 PDF（v1.4.0）：工具是 engine-pdf 的 8 个只读工具（[`super::PDF_TOOLS`]），名字、说明、参数、结果都用引擎的原文
//! （站主 2026-11-27、11-29 定；引擎那边见 engine-pdf 的 `docs/toolkit.md`）。Peck 只管接线：
//!
//! - **读哪些文件**照 `read_file`：项目里、项目的其他文件夹、这个任务落盘的和附的文件（[`resolve`]）。
//! - **页图**只给能看图的模型，一次几张按窗口算（[`image_budget`]，填成 `pdf_read` 的 `max_images` 的默认值和上限）；
//!   看不了图的不给 `pdf_render`（`for_model`），`pdf_read` 不画图。
//! - **引擎交回的附件**：页图附在这一轮工具结果后面；长页的全文、表格落进这个任务的落盘目录，结果里换成那里的路径。
//! - **进度**（读到第几页）推成这一步的输出；STOP 停掉引擎（引擎每页查一次）。
//! - 不开 PDFium。加了密码的 PDF 读不了：Peck 不收 PDF 的密码。
//!
//! Mathpix 的 `ocr_pdf` 还是 Peck 自己的（Phase 3 换成引擎的 `pdf_mathpix`），拆页、数页已经用引擎的（[`split_pages`]）。

use super::{str_arg, ToolContext};
use crate::gateway::ImageInput;
use engine_pdf::tools::{Approve, AttachmentContent, Ctx, Files, Keys, Output, Override, Overrides, Prices, Progress, Quote, ToolError, ToolSpec, Toolkit};
use engine_pdf::{mathpix, Cancel, Document};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};
use zeroize::Zeroizing;

/// `ocr_pdf` 一次最多识别几页；`web_fetch` 拿到的 PDF 读前几页。
pub const MAX_PAGES: usize = 20;
/// 一次最多附几张页图（`pdf_read` 一次最多 20 页）。
const MAX_IMAGES: usize = 20;
/// 不知道窗口多大时一次最多附几张页图。
const DEFAULT_IMAGES: usize = 6;
/// 窗口每这么多 token 给一张页图（一张约 1600 token，合起来约占窗口的 3%）。
const TOKENS_PER_IMAGE: u64 = 50_000;
/// 进度最快多久推一次（文字页一毫秒一页，不必每页一条）。
const PROGRESS_EVERY: Duration = Duration::from_millis(300);

/// 一次最多附几张页图（v1.1.12）：按模型的上下文窗口，每 5 万 token 一张，至少 2 张、最多 20 张——
/// 100 万的一次给满 20 张，20 万的 4 张；不知道窗口的 6 张。看不了图的模型是 0（由调用方定）。
pub fn image_budget(window: Option<u64>) -> usize {
    match window {
        Some(w) => usize::try_from(w / TOKENS_PER_IMAGE).unwrap_or(MAX_IMAGES).clamp(2, MAX_IMAGES),
        None => DEFAULT_IMAGES,
    }
}

/// 照这次最多附几张页图改过 `pdf_read` 的工具包（0 是模型看不了图：默认不画图）。每个张数建一次。
fn kit(images: usize) -> Arc<Toolkit<mathpix::Options>> {
    static KITS: LazyLock<Mutex<HashMap<usize, Arc<Toolkit<mathpix::Options>>>>> = LazyLock::new(Default::default);
    let images = images.min(MAX_IMAGES);
    let mut kits = KITS.lock().unwrap_or_else(|e| e.into_inner());
    kits.entry(images)
        .or_insert_with(|| {
            let mut defaults = serde_json::Map::new();
            defaults.insert("max_images".into(), json!(images));
            if images == 0 {
                defaults.insert("images".into(), json!(false));
            }
            let mut limits = serde_json::Map::new();
            limits.insert("max_images".into(), json!({ "maximum": images }));
            let read = Override { defaults: Some(defaults), limits: Some(limits), ..Default::default() };
            let overrides: Overrides = [(super::PDF_READ.to_string(), read)].into();
            let kit = engine_pdf::tools::toolkit_with_mathpix(mathpix::Options::default());
            Arc::new(kit.with_overrides(&overrides).expect("pdf_read 的覆盖只收紧上限、改默认值"))
        })
        .clone()
}

/// 给模型的工具定义（照这个模型一次能附几张页图）。
pub fn spec(name: &str, images: usize) -> Option<crate::gateway::ToolSpec> {
    let kit = kit(images);
    let spec: &ToolSpec = kit.manifest().iter().find(|s| s.name == name)?;
    Some(crate::gateway::ToolSpec { name: spec.name.clone(), description: spec.description.clone(), input_schema: spec.params.clone() })
}

/// 模型给的路径 → 能读的文件：和 `read_file` 一样，项目里（含其他文件夹）的，或这个任务落盘的、附的。
pub fn resolve(ctx: &ToolContext, raw: &str) -> Result<PathBuf, String> {
    let given = Path::new(raw.trim());
    let file = if given.is_absolute() && ctx.is_spill(given) && !raw.contains("..") { given.to_path_buf() } else { ctx.resolve_path(raw, false)? };
    if file.is_dir() {
        return Err(format!("{} 是文件夹。", ctx.rel(&file)));
    }
    Ok(file)
}

/// 引擎读文件走这里：权限照 [`resolve`]。
struct PeckFiles<'a>(&'a ToolContext);

impl Files for PeckFiles<'_> {
    fn read(&self, path: &str) -> Result<Vec<u8>, ToolError> {
        let file = resolve(self.0, path).map_err(|e| ToolError::new("file", e, "项目里的文件写相对路径；附的文件、落盘的文件写完整路径。", false))?;
        std::fs::read(&file).map_err(|_| ToolError::new("file", format!("读不到 {}（不存在或没权限）。", self.0.rel(&file)), "检查路径。", false))
    }

    fn local_path(&self, path: &str) -> Option<PathBuf> {
        resolve(self.0, path).ok()
    }
}

/// 只读工具用不到密钥（Mathpix 在 Phase 3 接），也不收 PDF 的密码。
struct NoKeys;

impl Keys for NoKeys {
    fn get(&self, _: &str) -> Option<Zeroizing<String>> {
        None
    }
}

/// 只读工具都不用确认；真有要问的一律不批。
struct NoApprove;

impl Approve for NoApprove {
    fn ask(&self, _: &ToolSpec, _: Option<&Quote>) -> bool {
        false
    }
}

/// 调一个 `pdf_*` 工具（在工作线程里调：引擎的 PDF 不跨线程）。`images` 是这次最多附几张页图（看不了图是 0），
/// `progress` 收「已读取第 3 页。」这样的一句，`cancel` 是这一步的停止。给回给模型的话和要附的页图。
pub fn call(ctx: &ToolContext, name: &str, input: &Value, images: usize, cancel: &Cancel, progress: &dyn Fn(String)) -> Result<(String, Vec<ImageInput>), String> {
    let images = images.min(MAX_IMAGES);
    let mut args = input.clone();
    if let Some(args) = args.as_object_mut().filter(|_| name == super::PDF_READ) {
        // 要得比这个模型能看的多，就照能看的给（不报错，超出的页引擎会写明怎么拿图）。
        if args.get("max_images").and_then(Value::as_u64).is_some_and(|n| n > images as u64) {
            args.insert("max_images".into(), json!(images));
        }
        if images == 0 {
            args.insert("images".into(), json!(false));
        }
    }
    let last: Mutex<Option<Instant>> = Mutex::new(None);
    let report = |p: Progress| {
        let mut last = last.lock().unwrap_or_else(|e| e.into_inner());
        if last.is_some_and(|t| t.elapsed() < PROGRESS_EVERY) {
            return;
        }
        *last = Some(Instant::now());
        progress(p.message);
    };
    let (files, prices) = (PeckFiles(ctx), Prices::new());
    let engine = Ctx { cancel, keys: &NoKeys, files: &files, approve: &NoApprove, prices: &prices, progress: &report };
    let out = kit(images).call(name, &args, &engine).map_err(|e| failure(&e))?;
    Ok(finish(ctx, name, out, images > 0))
}

/// 引擎的错误 → 给模型的一句（原因 + 下一步）。
fn failure(e: &ToolError) -> String {
    match (e.message.trim(), e.hint.trim()) {
        (m, "") => m.to_string(),
        (m, h) => format!("{m}{h}"),
    }
}

/// 引擎的结果 → 给模型的：页图附在这一轮工具结果后面（只给能看图的），别的附件落盘、结果里换成那里的路径，
/// 还没读完的写明下一次怎么调。
fn finish(ctx: &ToolContext, name: &str, out: Output, vision: bool) -> (String, Vec<ImageInput>) {
    let mut text = out.text.trim_end().to_string();
    let mut images = Vec::new();
    let mut pictured: Vec<String> = Vec::new();
    let mut dir: Option<PathBuf> = None;
    for a in out.attachments {
        let bytes = match a.content {
            AttachmentContent::Bytes(b) => b,
            AttachmentContent::TempFile(f) => std::fs::read(f.path()).unwrap_or_default(),
        };
        if a.mime_type.starts_with("image/") {
            if vision {
                if let Ok(image) = (ImageInput { media_type: a.mime_type.clone(), data: crate::files::base64(&bytes) }).checked() {
                    images.push(image);
                    pictured.push(a.filename);
                }
            }
            continue;
        }
        let dir = dir.get_or_insert_with(|| {
            let n = ctx.spill_count.fetch_add(1, Ordering::SeqCst) + 1;
            ctx.spill_dir.join(format!("{n}-pdf"))
        });
        let Some(file) = Path::new(&a.filename).file_name() else { continue };
        let path = dir.join(file);
        if std::fs::create_dir_all(&*dir).and_then(|_| std::fs::write(&path, &bytes)).is_err() {
            continue;
        }
        let quoted = format!("`{}`", a.filename);
        let shown = format!("`{}`", path.display());
        if text.contains(&quoted) {
            text = text.replace(&quoted, &shown);
        } else {
            text.push_str(&format!("\n附件 {quoted}：{shown}"));
        }
    }
    if !images.is_empty() {
        let pages = pictured_pages(&out.data, &pictured);
        let which = if pages.is_empty() { String::new() } else { format!("（第 {} 页）", page_list(&pages)) };
        text.push_str(&format!("\n\n附了 {} 张页图{which}，在这一轮工具结果后面。", images.len()));
    }
    if let Some(next) = out.next {
        text.push_str(&format!("\n\n还没读完：接着用这些参数调 {name}：{next}"));
    }
    (text, images)
}

/// 附了图的是哪几页：`pdf_read` 的 `pages[].image_attachment`、`pdf_render` 的 `attachment`。
fn pictured_pages(data: &Value, pictured: &[String]) -> Vec<u32> {
    let has = |v: &Value| v.as_str().is_some_and(|n| pictured.iter().any(|p| p == n));
    let mut pages: Vec<u32> = data["pages"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|p| has(&p["image_attachment"]))
        .filter_map(|p| p["index"].as_u64().map(|i| i as u32))
        .collect();
    if has(&data["attachment"]) {
        pages.extend(data["page"].as_u64().map(|i| i as u32));
    }
    pages
}

/// `[1, 2, 3, 5]` → `1–3、5`。
pub fn page_list(pages: &[u32]) -> String {
    let mut parts: Vec<String> = Vec::new();
    let mut i = 0;
    while i < pages.len() {
        let start = pages[i];
        let mut end = start;
        while i + 1 < pages.len() && pages[i + 1] == end + 1 {
            i += 1;
            end = pages[i];
        }
        parts.push(if start == end { start.to_string() } else { format!("{start}–{end}") });
        i += 1;
    }
    parts.join("、")
}

/// `web_fetch` 拿到的 PDF（存在这个任务的落盘目录里）：读前几页的字（不画图），和 `pdf_read` 给的一样。
pub fn read_text(ctx: &ToolContext, file: &Path) -> Result<String, String> {
    let total = Document::open(file).map_err(|e| e.to_string())?.page_count();
    if total == 0 {
        return Err("这份 PDF 一页都没有。".into());
    }
    let pages: Vec<u32> = (1..=total.min(MAX_PAGES as u32)).collect();
    let input = json!({ "file": file.to_string_lossy(), "pages": pages, "images": false });
    let (text, _) = call(ctx, super::PDF_READ, &input, 0, &Cancel::new(), &|_| {})?;
    let shown = if pages.len() == 1 { "第 1 页".to_string() } else { format!("第 1–{} 页", pages.len()) };
    Ok(format!("共 {total} 页，下面是{shown}。\n\n{text}"))
}

/// `ocr_pdf`（Phase 3 换掉）：模型给的 `path`、`pages` → 显示路径、总页数、要识别的页、只有这几页的一份 PDF。
pub fn split_pages(ctx: &ToolContext, input: &Value) -> Result<(String, u32, Vec<u32>, Vec<u8>), String> {
    let raw = str_arg(input, "path").ok_or("缺 path。")?;
    let file = resolve(ctx, raw)?;
    let doc = Document::open(&file).map_err(|e| e.to_string())?;
    let total = doc.page_count();
    let pages = engine_pdf::pages::parse(str_arg(input, "pages"), total, MAX_PAGES).map_err(|e| e.to_string())?;
    let part = doc.split(&pages, &Cancel::new()).map_err(|e| e.to_string())?;
    Ok((ctx.rel(&file), total, pages, part))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn image_budget_follows_the_window() {
        assert_eq!(image_budget(Some(1_000_000)), 20, "100 万的一次给满 20 张");
        assert_eq!(image_budget(Some(1_048_576)), 20, "多出来的不超过一次读的页数");
        assert_eq!(image_budget(Some(400_000)), 8);
        assert_eq!(image_budget(Some(200_000)), 4);
        assert_eq!(image_budget(Some(128_000)), 2);
        assert_eq!(image_budget(Some(32_000)), 2, "再小也给 2 张");
        assert_eq!(image_budget(None), 6, "不知道窗口的照旧 6 张");
    }

    #[test]
    fn page_lists_fold_runs() {
        assert_eq!(page_list(&[1, 2, 3, 5]), "1–3、5");
        assert_eq!(page_list(&[8]), "8");
        assert_eq!(page_list(&[]), "");
    }

    /// 定义照窗口改：`pdf_read` 的 `max_images` 默认值和上限是这次能附的张数，看不了图的默认不画图；说明是引擎原文。
    #[test]
    fn specs_follow_the_image_budget() {
        let read = spec(super::super::PDF_READ, 4).unwrap();
        assert_eq!(read.input_schema["properties"]["max_images"]["default"], 4);
        assert_eq!(read.input_schema["properties"]["max_images"]["maximum"], 4);
        assert_eq!(read.input_schema["properties"]["images"]["default"], true);
        let blind = spec(super::super::PDF_READ, 0).unwrap();
        assert_eq!(blind.input_schema["properties"]["images"]["default"], false);
        assert!(read.description.contains("物理页"), "说明用引擎的中文原文：{}", read.description);
        for name in super::super::PDF_TOOLS {
            assert!(spec(name, 4).is_some(), "{name}");
        }
    }

    #[cfg(target_os = "macos")]
    mod engine {
        use super::super::*;
        use crate::harness::tools::testing::TempProject;
        use engine_pdf::samples::Sample;

        fn read(ctx: &ToolContext, input: Value, images: usize) -> Result<(String, Vec<ImageInput>), String> {
            call(ctx, super::super::super::PDF_READ, &input, images, &Cancel::new(), &|_| {})
        }

        /// 读哪些文件照 `read_file`：项目里的、这个任务落盘的能读，项目外、`..` 不行；坏的、加密的、不是 PDF 的说得清。
        #[test]
        fn files_follow_read_file_and_errors_are_plain() {
            let p = TempProject::new();
            let ctx = p.ctx();
            std::fs::write(p.dir.join("mixed.pdf"), Sample::Mixed.generate().unwrap()).unwrap();
            assert!(read(&ctx, json!({"file": "mixed.pdf", "pages": [1]}), 2).unwrap().0.contains("morning tide"));
            std::fs::create_dir_all(&ctx.spill_dir).unwrap();
            let spilled = ctx.spill_dir.join("attached.pdf");
            std::fs::write(&spilled, Sample::TextEn.generate().unwrap()).unwrap();
            assert!(read(&ctx, json!({"file": spilled.to_string_lossy(), "pages": [1]}), 2).is_ok(), "附的、落盘的能读");
            assert!(read(&ctx, json!({"file": "../x.pdf"}), 2).unwrap_err().contains(".."));
            assert!(read(&ctx, json!({"file": "/etc/hosts"}), 2).unwrap_err().contains("只能用项目里的文件"));
            for (sample, words) in [(Sample::Damaged, "损坏"), (Sample::Locked, "密码"), (Sample::NotPdf, "不是 PDF")] {
                std::fs::write(p.dir.join(sample.filename()), sample.generate().unwrap()).unwrap();
                let e = read(&ctx, json!({"file": sample.filename()}), 2).unwrap_err();
                assert!(e.contains(words), "{e}");
            }
        }

        /// 看不了图的不画图（模型要了也不给）；能看的照张数给，满了写明；长页的全文落盘、结果里是那里的路径；没读完的写下一次怎么调。
        #[test]
        fn images_follow_the_budget_and_long_pages_spill() {
            let p = TempProject::new();
            let ctx = p.ctx();
            std::fs::write(p.dir.join("mixed.pdf"), Sample::Mixed.generate().unwrap()).unwrap();
            let (text, images) = read(&ctx, json!({"file": "mixed.pdf", "pages": [1, 2], "images": true, "max_images": 5}), 0).unwrap();
            assert!(images.is_empty() && !text.contains("附了"), "{text}");
            let (text, images) = read(&ctx, json!({"file": "mixed.pdf", "pages": [1, 2, 4], "max_images": 9}), 2).unwrap();
            assert_eq!(images.len(), 2, "要得多也只给这个模型能看的");
            assert!(text.contains("附了 2 张页图（第 1–2 页）") && text.contains("单独读这一页能拿到图"), "{text}");
            let (text, _) = read(&ctx, json!({"file": "mixed.pdf"}), 2).unwrap();
            assert!(text.contains("还没读完：接着用这些参数调 pdf_read") && text.contains("\"start_page\":6"), "{text}");

            // cupsfilter 一行排 80 个字、一页六十多行：每行 79 个字，第一页才过引擎摘录的 4000 字。
            let line: String = "Peck spills the rest of long pages. ".repeat(3).chars().take(79).collect();
            p.write("long.txt", &format!("{line}\n").repeat(70));
            let pdf = std::process::Command::new("/usr/sbin/cupsfilter").arg(p.dir.join("long.txt")).output().unwrap();
            if !pdf.stdout.starts_with(b"%PDF-") {
                eprintln!("cupsfilter 出不了 PDF，跳过长页那段");
                return;
            }
            std::fs::write(p.dir.join("long.pdf"), &pdf.stdout).unwrap();
            let (text, _) = read(&ctx, json!({"file": "long.pdf", "pages": [1]}), 0).unwrap();
            let path = text.split("全文见附件 `").nth(1).and_then(|s| s.split('`').next()).unwrap_or_else(|| panic!("{text}"));
            assert!(Path::new(path).starts_with(&ctx.spill_dir), "{path}");
            assert!(std::fs::read_to_string(path).unwrap().contains("spills the rest of long pages"));
        }
    }
}
