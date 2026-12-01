//! 读 PDF（v1.4.0）：工具是 engine-pdf 的 8 个只读工具（[`super::PDF_TOOLS`]）和 Mathpix 的两个（[`super::MATHPIX_TOOLS`]），
//! 名字、说明、参数、结果都用引擎的原文（站主 2026-11-27、11-29 定；引擎那边见 engine-pdf 的 `docs/toolkit.md`）。
//! Peck 只管接线：
//!
//! - **读哪些文件**照 `read_file`：项目里、项目的其他文件夹、这个任务落盘的和附的文件（[`resolve`]）。
//! - **页图**只给能看图的模型，一次几张按窗口算（[`image_budget`]，填成 `pdf_read` 的 `max_images` 的默认值和上限）；
//!   看不了图的不给 `pdf_render`（`for_model`），`pdf_read` 不画图。
//! - **引擎交回的附件**：页图附在这一轮工具结果后面；长页的全文、表格落进这个任务的落盘目录，结果里换成那里的路径。
//! - **进度**（读到第几页）推成这一步的输出；STOP 停掉引擎（引擎每页查一次）。
//! - **Mathpix**（[`Mathpix`]）：TOOL KEYS 填了两样（或模拟模式）才给。照引擎的花钱规矩：`pdf_mathpix` 先在本机报价、照
//!   所有 App 共用的账本定要不要问（一次超过 $0.5、算不出、或 24 小时合计超过 $5），要问的由循环弹审批卡片，站主点了 ALLOW
//!   才上传；不用问的直接跑。账本只由引擎记；交回的用量照旧进这个任务的花费和月花费上限。模拟模式用引擎的假 Mathpix。
//! - 不开 PDFium。加了密码的 PDF 读不了：Peck 不收 PDF 的密码。

use super::ToolContext;
use crate::gateway::ImageInput;
use engine_pdf::mathpix::spend::{Ledger, Why};
use engine_pdf::tools::{Approve, AttachmentContent, Ctx, Files, Keys, Output, Override, Overrides, Prepared, Prices, Progress, Quote, ToolError, ToolSpec, Toolkit, Usage};
use engine_pdf::{mathpix, Cancel, Document};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};
use zeroize::Zeroizing;

/// `web_fetch` 拿到的 PDF 读前几页（v1.4.3 从 20 放开）。
pub const WEB_PAGES: u32 = 50;
/// `pdf_read` 一次最多读几页（引擎的上限）。
const READ_PAGES: u32 = 20;
/// 一次最多附几张页图（一次最多读 20 页）。
const MAX_IMAGES: usize = READ_PAGES as usize;
/// 不知道窗口多大时一次最多附几张页图。
const DEFAULT_IMAGES: usize = 6;
/// 窗口每这么多 token 给一张页图（一张约 1600 token，合起来约占窗口的 3%）。
const TOKENS_PER_IMAGE: u64 = 50_000;
/// 进度最快多久推一次（文字页一毫秒一页，不必每页一条）。
const PROGRESS_EVERY: Duration = Duration::from_millis(300);
/// 页图最长边（照 v1.1.12 起的做法，JPEG）：再大、PNG 容易超过模型服务对单张图的上限。
const MAX_SIDE: u64 = super::IMAGE_SIDE;
/// 引擎读的文件最大多少（整份读进内存）。
const MAX_FILE: u64 = 1 << 30;
/// Mathpix 的全文最多放多少进结果（再多的在落盘的文件里）。
const MMD_BYTES: usize = 100 * 1024;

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
            limits.insert("max_side".into(), json!({ "maximum": MAX_SIDE }));
            let read = Override { defaults: Some(defaults), limits: Some(limits), ..Default::default() };
            let mut side = serde_json::Map::new();
            side.insert("max_side".into(), json!({ "maximum": MAX_SIDE }));
            let render = Override { limits: Some(side), ..Default::default() };
            let overrides: Overrides = [(super::PDF_READ.to_string(), read), (super::PDF_RENDER.to_string(), render)].into();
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
    /// 只读普通文件（命名管道这类会卡住读的不读）、不超过 [`MAX_FILE`]、开头 1 KB 里有 `%PDF`（不是 PDF 的不整份读进来）。
    fn read(&self, path: &str) -> Result<Vec<u8>, ToolError> {
        use std::io::Read;
        let file = resolve(self.0, path).map_err(|e| ToolError::new("file", e, "项目里的文件写相对路径；附的文件、落盘的文件写完整路径。", false))?;
        let unreadable = || ToolError::new("file", format!("读不到 {}（不存在或没权限）。", self.0.rel(&file)), "检查路径。", false);
        let meta = std::fs::metadata(&file).map_err(|_| unreadable())?;
        if !meta.is_file() {
            return Err(ToolError::new("file", format!("{} 不是普通文件。", self.0.rel(&file)), "换一份 PDF。", false));
        }
        if meta.len() > MAX_FILE {
            return Err(ToolError::new("too_large", format!("{} 超过 1 GB，读不了。", self.0.rel(&file)), "请站主拆小一点再读。", false));
        }
        let mut bytes = Vec::with_capacity(meta.len() as usize);
        std::fs::File::open(&file).and_then(|f| f.take(MAX_FILE).read_to_end(&mut bytes)).map_err(|_| unreadable())?;
        if !bytes[..bytes.len().min(1024)].windows(4).any(|w| w == b"%PDF") {
            return Err(ToolError::of("not_pdf"));
        }
        Ok(bytes)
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

/// 调一个只读的 `pdf_*` 工具或 `pdf_mathpix_quote`（在工作线程里调：引擎的 PDF 不跨线程）。`images` 是这次最多附几张
/// 页图（看不了图是 0），`progress` 收「已读取第 3 页。」这样的一句，`cancel` 是这一步的停止，`mathpix` 是这个任务的
/// Mathpix（报价要它的账本）。给回给模型的话和要附的页图。`pdf_mathpix` 不走这里（要先问，见 [`mathpix_prepare`]）。
pub fn call(ctx: &ToolContext, name: &str, input: &Value, images: usize, cancel: &Cancel, progress: &dyn Fn(String), mathpix: Option<&Mathpix>) -> Result<(String, Vec<ImageInput>), String> {
    let images = images.min(MAX_IMAGES);
    let mut args = input.clone();
    // 页图照旧是 JPEG、长边不超过 1568（PNG、大图可能超过模型服务对单张图的上限，留在对话里以后每次请求都失败）。
    if let Some(args) = args.as_object_mut().filter(|_| name == super::PDF_READ || name == super::PDF_RENDER) {
        if args.get("max_side").and_then(Value::as_u64).is_some_and(|n| n > MAX_SIDE) {
            args.insert("max_side".into(), json!(MAX_SIDE));
        }
        args.insert("format".into(), json!("jpeg"));
    }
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
    let (kit, keys): (Arc<Toolkit<mathpix::Options>>, &dyn Keys) = if name == super::PDF_MATHPIX_QUOTE {
        let m = mathpix.ok_or_else(no_mathpix)?;
        (m.kit(), m)
    } else {
        (kit(images), &NoKeys)
    };
    let engine = Ctx { cancel, keys, files: &files, approve: &NoApprove, prices: &prices, progress: &report };
    let out = kit.call(name, &args, &engine).map_err(|e| failure(&e))?;
    Ok(finish(ctx, name, out, images > 0))
}

/// 这个任务手上的 Mathpix（v1.4.0 Phase 3）：TOOL KEYS 里两样都填了，或模拟模式（用引擎的假 Mathpix，不联网、不记账）。
#[derive(Clone)]
pub struct Mathpix {
    id: Zeroizing<String>,
    key: Zeroizing<String>,
    mock: bool,
}

impl Mathpix {
    pub fn of(keys: &crate::gateway::search::Keys) -> Option<Self> {
        if keys.mock {
            return Some(Self { id: Zeroizing::new(String::new()), key: Zeroizing::new(String::new()), mock: true });
        }
        keys.mathpix.as_ref().map(|(id, key)| Self { id: id.clone(), key: key.clone(), mock: false })
    }

    /// 每次一份（模拟的假 Mathpix 记着收到的请求，不跨调用留着）。
    fn kit(&self) -> Arc<Toolkit<mathpix::Options>> {
        let mut options = mathpix::Options { app: "Peck".into(), ledger: ledger(), ..Default::default() };
        if self.mock {
            options.transport = Arc::new(mathpix::FakeTransport::echo());
        }
        Arc::new(engine_pdf::tools::toolkit_with_mathpix(options))
    }
}

impl Keys for Mathpix {
    fn get(&self, name: &str) -> Option<Zeroizing<String>> {
        match name {
            "mathpix_app_id" => Some(self.id.clone()),
            "mathpix_app_key" => Some(self.key.clone()),
            _ => None,
        }
    }
}

/// 花钱的账本：正式版用所有 App 共用的那份（引擎的规矩按它算、也记在那）；开发版、测试、隔离的数据目录记在
/// Peck 自己的数据目录下（引擎的规矩：App 的开发版和测试不碰共用的账本）。
fn ledger() -> Ledger {
    if cfg!(test) {
        // 测试不看任何真账本（开发版 24 小时真花过 $5 时，「一页不用问」的测试会弹卡片）。
        return Ledger::Off;
    }
    if cfg!(debug_assertions) || std::env::var_os("PECK_DATA_DIR").is_some() {
        Ledger::At(crate::mode::app_data_dir())
    } else {
        Ledger::Shared
    }
}

fn no_mathpix() -> String {
    "这个任务没有 Mathpix（设置 → PROVIDERS → TOOL KEYS 填两样 Key 才有）。用 pdf_read、pdf_ocr。".into()
}

/// 准备好的一次 `pdf_mathpix`：参数校验过、本机报过价、定了要不要问。
pub struct MathpixCall {
    kit: Arc<Toolkit<mathpix::Options>>,
    prepared: Prepared,
    mathpix: Mathpix,
}

/// `pdf_mathpix` 第一步（工作线程里，不联网）：校验参数、在本机报价、照共用的账本定要不要问站主。
pub fn mathpix_prepare(ctx: &ToolContext, input: &Value, mathpix: &Mathpix) -> Result<MathpixCall, String> {
    let kit = mathpix.kit();
    let (files, prices) = (PeckFiles(ctx), Prices::new());
    let progress = |_: Progress| {};
    let engine = Ctx { cancel: &Cancel::new(), keys: mathpix, files: &files, approve: &NoApprove, prices: &prices, progress: &progress };
    let prepared = kit.prepare(super::PDF_MATHPIX, input, &engine).map_err(|e| failure(&e))?;
    Ok(MathpixCall { kit, prepared, mathpix: mathpix.clone() })
}

impl MathpixCall {
    /// 照花钱的规矩要先问站主。
    pub fn needs_confirm(&self) -> bool {
        self.prepared.needs_confirm()
    }

    /// 审批卡片：标题（哪份、几页、多少钱）和为什么问（一个小标签）。
    pub fn card(&self) -> (String, String) {
        let args = self.prepared.args();
        let file = args["file"].as_str().unwrap_or("");
        let mut pages: Vec<u32> = args["pages"].as_array().into_iter().flatten().filter_map(|p| p.as_u64().map(|p| p as u32)).collect();
        pages.sort_unstable();
        pages.dedup();
        let usd = self.prepared.quote().map(|q| q.usd).unwrap_or(0.0);
        // 页码连成一段时「第 1–120 页」就说清了几页；不连续的再补一个页数。
        let list = page_list(&pages);
        let count = if list.contains('、') { format!(" · {} 页", pages.len()) } else { String::new() };
        let title = format!("用 Mathpix 识别 {file} 第 {list} 页{count} · ${usd:.3}");
        let why = match self.prepared.why() {
            Some(Why::Over { .. }) => "一次超过 $0.5".to_string(),
            Some(Why::Day { .. }) => "24 小时合计超过 $5".to_string(),
            Some(Why::UnknownCost) => "算不出花多少".to_string(),
            None => "要你确认".to_string(),
        };
        (title, why)
    }

    /// 为什么要问的整句（给模型看，问不了时用）。
    pub fn why(&self) -> String {
        self.prepared.why().map(|w| w.to_string()).unwrap_or_default()
    }

    /// 站主点了 ALLOW。
    pub fn approve(mut self) -> Self {
        self.prepared = self.prepared.approve();
        self
    }

    /// 第二步：只上传选中的那几页、等 Mathpix 认完、取回（要问的得先 [`approve`](Self::approve)，不然一个请求都不发）。
    /// 给回给模型的话和这次真花的（上传后失败的也算）；模拟的不算钱。
    pub fn run(self, ctx: &ToolContext, cancel: &Cancel, progress: &dyn Fn(String)) -> (Result<String, String>, Option<Usage>) {
        let report = |p: Progress| progress(p.message);
        let (files, prices) = (PeckFiles(ctx), Prices::new());
        let engine = Ctx { cancel, keys: &self.mathpix, files: &files, approve: &NoApprove, prices: &prices, progress: &report };
        let real = |u: Option<Usage>| u.filter(|_| !self.mathpix.mock);
        match self.kit.run(self.prepared, &engine) {
            Ok(mut out) => {
                let usage = real(out.usage.take());
                // 引擎的结果里每页只有一段摘要：全文（最多 100KB）也放进来，省模型再读一次文件。
                let mmd = out.attachments.iter().find(|a| a.filename == "mathpix.mmd").and_then(|a| match &a.content {
                    AttachmentContent::Bytes(b) => Some(String::from_utf8_lossy(b).into_owned()),
                    AttachmentContent::TempFile(f) => std::fs::read_to_string(f.path()).ok(),
                });
                let kept = out.data["remote_deleted"] == Value::Bool(false);
                let mut text = finish(ctx, super::PDF_MATHPIX, out, false).0;
                if let Some(mmd) = mmd.filter(|m| !m.trim().is_empty()) {
                    let body = super::clip_bytes(mmd.trim(), MMD_BYTES);
                    let cut = if body.len() < mmd.trim().len() { "\n（超过 100KB，后面截掉了；全文在上面的文件里）" } else { "" };
                    text.push_str(&format!("\n\n全文（Mathpix Markdown，公式是 LaTeX）：\n\n{body}{cut}"));
                }
                if kept {
                    text.push_str("\n\n（Mathpix 那边的这几页没删成：要删请站主到 Mathpix 的控制台。）");
                }
                (Ok(text), usage)
            }
            Err(e) => (Err(failure(&e)), real(e.usage.map(|u| *u))),
        }
    }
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

/// `web_fetch` 拿到的 PDF（存在这个任务的落盘目录里）：读前 50 页的字（不画图），和 `pdf_read` 给的一样（一次 20 页，分几次读）。
pub fn read_text(ctx: &ToolContext, file: &Path) -> Result<String, String> {
    let total = Document::open(file).map_err(|e| e.to_string())?.page_count();
    if total == 0 {
        return Err("这份 PDF 一页都没有。".into());
    }
    let last = total.min(WEB_PAGES);
    let mut texts = Vec::new();
    for start in (1..=last).step_by(READ_PAGES as usize) {
        let pages: Vec<u32> = (start..=last.min(start + READ_PAGES - 1)).collect();
        let input = json!({ "file": file.to_string_lossy(), "pages": pages, "images": false });
        texts.push(call(ctx, super::PDF_READ, &input, 0, &Cancel::new(), &|_| {}, None)?.0);
    }
    let shown = if last == 1 { "第 1 页".to_string() } else { format!("第 1–{last} 页") };
    Ok(format!("共 {total} 页，下面是{shown}。\n\n{}", texts.join("\n\n")))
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
            call(ctx, super::super::super::PDF_READ, &input, images, &Cancel::new(), &|_| {}, None)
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

        /// 审查找到的（v1.4.0）：命名管道这类不是普通文件的不读（以前会卡死），不是 PDF 的不整份读进来；页图照旧是 JPEG。
        #[test]
        fn odd_files_are_refused_and_page_images_stay_jpeg() {
            let p = TempProject::new();
            let ctx = p.ctx();
            let fifo = p.dir.join("pipe.pdf");
            assert!(std::process::Command::new("/usr/bin/mkfifo").arg(&fifo).status().unwrap().success());
            assert!(read(&ctx, json!({"file": "pipe.pdf"}), 2).unwrap_err().contains("不是普通文件"));
            p.write("notes.pdf", "just text, no header");
            assert!(read(&ctx, json!({"file": "notes.pdf"}), 2).unwrap_err().contains("不是 PDF"));
            std::fs::write(p.dir.join("mixed.pdf"), Sample::Mixed.generate().unwrap()).unwrap();
            let render = |args: Value| call(&ctx, super::super::super::PDF_RENDER, &args, 2, &Cancel::new(), &|_| {}, None);
            let (_, images) = render(json!({"file": "mixed.pdf", "page": 1, "format": "png", "max_side": 4000})).unwrap();
            assert_eq!(images.len(), 1);
            assert_eq!(images[0].media_type, "image/jpeg", "要 PNG 也给 JPEG");
            let spec = spec(super::super::super::PDF_RENDER, 2).unwrap();
            assert_eq!(spec.input_schema["properties"]["max_side"]["maximum"], 1568);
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
