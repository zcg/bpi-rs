#!/usr/bin/env python3
"""从源码生成 `docs/agent-api-index.md`（Agent 快速查阅用 API 索引）。

用法（仓库根目录执行）：

    python tools/gen_api_doc.py

输出：按模块分组的表格 —— 函数名 / HTTP 方法 / endpoint URL / 用途。

关键实现细节（改这个脚本前先读）：

**URL 常量必须按文件解析。** 仓库里存在大量跨文件同名的 `XXX_ENDPOINT` 常量
（例如 `INFO_ENDPOINT` 在 6 个模块里各自指向不同 URL）。早期版本把常量收进一个
全局字典、后扫描者覆盖前者，于是 `live.area_list` 的 URL 被写成了另一个模块的
接口——索引本身成了错误来源，而 AGENTS.md 又要求"优先查阅本索引"，等于持续误导。
现在按 `(文件, 常量名)` 建表，函数体里的常量引用只在自己的文件里查；同文件找不到
才逐级回退，并在输出里标注"来源存疑"，让失真可见而不是静默出错。
"""

import os
import re
import sys

BPI = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SRC = os.path.join(BPI, "src")
OUT = os.path.join(BPI, "docs", "agent-api-index.md")

# ============================ 1. 收集 URL 常量 ============================

# 同一常量名在多个文件里合法且常见，按文件建表避免互相覆盖。
url_consts = {}  # (rel_path, CONST_NAME) -> url
name_to_urls = {}  # CONST_NAME -> {url, ...}（仅用于回退与诊断）

SINGLE_LINE_PATTERNS = [
    re.compile(r'const ([A-Z_0-9]+)_ENDPOINT: &str = "(https?://[^"]+)"'),
    re.compile(r'const ([A-Z_0-9]+): &str = "(https?://[^"]+)"'),
]
MULTI_LINE_PATTERN = re.compile(r'const ([A-Z_0-9]+): &str =\s*\n\s*"(https?://[^"]+)"')

rs_files = []
for root, _dirs, files in os.walk(SRC):
    for f in sorted(files):
        if f.endswith(".rs"):
            rs_files.append(os.path.join(root, f))

for fp in rs_files:
    rel = os.path.relpath(fp, BPI).replace("\\", "/")
    txt = open(fp, encoding="utf-8").read()
    for pattern in SINGLE_LINE_PATTERNS + [MULTI_LINE_PATTERN]:
        for m in pattern.finditer(txt):
            name, url = m.group(1), m.group(2)
            url_consts[(rel, name)] = url
            name_to_urls.setdefault(name, set()).add(url)

# ============================ 2. 提取公开方法 ============================

entries = []  # dict(module, file, fn, doc, url, method, url_source)

for fp in rs_files:
    f = os.path.basename(fp)
    if f in ("mod.rs", "lib.rs", "main.rs"):
        continue
    rel = os.path.relpath(fp, BPI).replace("\\", "/")
    lines = open(fp, encoding="utf-8").read().splitlines()

    parts = rel.split("/")
    module = parts[1] if len(parts) > 2 else parts[1][:-3]

    for i, line in enumerate(lines):
        m = re.match(r"\s*pub async fn (\w+)", line)
        if not m:
            continue
        fn_name = m.group(1)

        # doc 注释：向上收集整个 /// 块，取第一句有效文本
        doc = ""
        j = i - 1
        block = []
        while j >= 0 and (lines[j].strip().startswith("///") or lines[j].strip() == ""):
            if lines[j].strip().startswith("///"):
                block.append(lines[j].strip().lstrip("/").strip())
            j -= 1
        block.reverse()
        for d in block:
            if d and not d.startswith("#") and not d.startswith("[`") and not d.startswith("```"):
                doc = d
                break
        if doc:
            for sep in ("。", ". "):
                idx = doc.find(sep)
                if idx > 0:
                    doc = doc[: idx + 1]
                    break

        # 函数体（到下一个 pub fn 或文件尾）
        body = []
        k = i + 1
        while k < len(lines) and not re.match(r"\s*pub (async )?fn ", lines[k]):
            body.append(lines[k])
            k += 1
        body_txt = "\n".join(body)

        url = ""
        method = ""
        url_source = ""

        def from_const(const, verb=None):
            """在**本文件**里查常量；找不到再全库查（标注存疑）。"""
            if (rel, const) in url_consts:
                return url_consts[(rel, const)], False
            candidates = name_to_urls.get(const, set())
            if len(candidates) == 1:
                return next(iter(candidates)), True
            return "", False

        # 1) 常量引用（最精确）
        cm = re.search(r"\.(get|post|put|delete)\(([A-Z_0-9]+)\)", body_txt)
        if cm:
            method = cm.group(1).upper()
            found, fuzzy = from_const(cm.group(2))
            if found:
                url = found
                url_source = "fuzzy" if fuzzy else "const"

        # 2) 特殊发送器（原始字节等）
        if not url:
            cm2 = re.search(r"\.get_without_response_decoding\(([A-Z_0-9]+)\)", body_txt)
            if cm2:
                found, fuzzy = from_const(cm2.group(1))
                if found:
                    url, method = found, "GET"
                    url_source = "fuzzy" if fuzzy else "const"

        # 3) 分类搜索共用端点
        if not url and "typed_search(" in body_txt:
            found, fuzzy = from_const("TYPED_ENDPOINT")
            if found:
                url, method = found, "GET"
                url_source = "fuzzy" if fuzzy else "const"

        # 4) 内联 URL
        if not url:
            um = re.search(r'\.(get|post|put|delete)\(\s*"(https?://[^")]+)', body_txt)
            if um:
                url = um.group(2)
                method = method or um.group(1).upper()
                url_source = "inline"
            else:
                fm = re.search(r'format!\("(https?://[^"]+)"', body_txt)
                if fm:
                    url = fm.group(1) + "…"
                    url_source = "inline"

        # 5) doc 注释里的链接
        if not url and doc:
            dm = re.search(r"https?://[a-zA-Z0-9._/-]+", doc)
            if dm:
                url = dm.group(0)
                url_source = "doc"

        if not method:
            mm = re.search(r"\.(get|post)\(", body_txt)
            method = mm.group(1).upper() if mm else ""

        entries.append(
            {
                "module": module,
                "file": rel,
                "fn": fn_name,
                "doc": doc,
                "url": url,
                "method": method,
                "url_source": url_source,
            }
        )

# ============================ 3. 输出 ============================

by_module = {}
for e in entries:
    by_module.setdefault(e["module"], []).append(e)

ORDER = [
    "video", "video_ranking", "user", "login", "live", "dynamic", "comment", "danmaku",
    "search", "fav", "historytoview", "bangumi", "cheese", "article", "audio", "message",
    "misc", "electric", "opus", "note", "manga", "activity", "clientinfo", "vip", "wallet",
    "web_widget", "creativecenter", "sponsorblock",
]
# 内部模块不进入 Agent 索引（非领域 API）
INTERNAL_MODULES = {
    "transport", "probe", "testing", "utils", "models", "err", "response", "log", "sign",
    "session", "bin",
}


def render_module(mod):
    out = [f"## {mod}\n", "| 函数 | 方法 | Endpoint | 用途 |", "| --- | --- | --- | --- |"]
    seen = set()
    for e in by_module[mod]:
        key = (e["fn"], e["url"])
        if key in seen:
            continue
        seen.add(key)
        doc = (e["doc"] or "").replace("|", "\\|").replace("`", "")
        url = (e["url"] or "-").replace("|", "\\|")
        # 标注来源存疑的解析结果：宁可让人知道不确定，也不要给一个看似确凿的错 URL
        if e["url_source"] == "fuzzy":
            url += " ⚠️来源存疑"
        out.append(f"| `{e['fn']}` | {e['method'] or '-'} | `{url}` | {doc} |")
    out.append("")
    return out, len(seen)


out = [
    "# bpi-rs Agent API 索引\n",
    "> 本文件由脚本从源码自动提取生成（`tools/gen_api_doc.py`），供 Agent 快速查阅：",
    "> **模块 → 函数名 → HTTP 方法与 endpoint URL → 用途**。",
    "> 函数签名与参数细节以源码为准；Endpoint 与文档细节可查 `docs/api-index.md`。",
    "> 标注 ⚠️来源存疑 的条目表示该常量在本文件内找不到、跨文件兜底匹配，URL 可能不准，",
    "> 请以源码为准核对后再使用。\n",
]

total = 0
for mod in ORDER:
    if mod not in by_module:
        continue
    lines_out, count = render_module(mod)
    out.extend(lines_out)
    total += count

for mod in sorted(set(by_module) - set(ORDER) - INTERNAL_MODULES):
    lines_out, count = render_module(mod)
    out.extend(lines_out)
    total += count

out.append(f"\n---\n\n共 {total} 个公开方法。")

os.makedirs(os.path.dirname(OUT), exist_ok=True)
with open(OUT, "w", encoding="utf-8") as fh:
    fh.write("\n".join(out))
print(f"已生成 {os.path.relpath(OUT, BPI)}，共 {total} 个方法")

fuzzy = sum(1 for e in entries if e["url_source"] == "fuzzy")
if fuzzy:
    print(f"提示：{fuzzy} 个方法的 URL 来自跨文件兜底匹配（已标注 ⚠️来源存疑）", file=sys.stderr)
