/**
 * Promote webclaw run deliverables into the DSH workspace `outputs/` folder
 * and best-effort mark them in Fengxing's library-artifact-index.json.
 *
 * Opt-in model:
 * - Always: downloads/ + files/ (browser downloads & attachments)
 * - Plus: paths listed in run_dir/library-manifest.jsonl (user「截图」、AI 报告、有行 CSV…)
 * - Never blind-scan documents/ or screenshots/ (failure dumps / 页面采集 md stay in run dir)
 */
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, renameSync, statSync, writeFileSync, } from 'node:fs';
import { homedir } from 'node:os';
import { basename, extname, join, relative, resolve } from 'node:path';
const ALWAYS_DIRS = ['downloads', 'files'];
const LIBRARY_MANIFEST = 'library-manifest.jsonl';
const ALLOWED_EXT = new Set([
    '.docx',
    '.doc',
    '.xlsx',
    '.xls',
    '.xlsm',
    '.pptx',
    '.ppt',
    '.pdf',
    '.csv',
    '.zip',
    '.png',
    '.jpg',
    '.jpeg',
    '.gif',
    '.webp',
    '.svg',
    '.md',
    '.txt',
    '.html',
    '.htm',
    '.json',
]);
const DENY_NAMES = new Set([
    'readme.md',
    'live-preview.png',
    'live-preview.json',
    'live-timeline.json',
    'library-manifest.jsonl',
    'thumbs.db',
    'desktop.ini',
    '.ds_store',
]);
const MAX_FILES = 80;
function normalizeArtifactPath(value) {
    return value.replace(/\//g, '\\').replace(/\\+$/, '').toLowerCase();
}
function productRoot() {
    const appData = process.env.APPDATA?.trim();
    if (appData)
        return join(appData, 'Fengxing');
    if (process.platform === 'darwin') {
        return join(homedir(), 'Library', 'Application Support', 'Fengxing');
    }
    return join(homedir(), '.local', 'share', 'Fengxing');
}
/** Resolve Fengxing dsh-home (same rules as corp-auth library.ts). */
export function resolveFengxingDshHome() {
    const fromEnv = process.env.DSH_HOME?.trim();
    if (fromEnv)
        return fromEnv;
    const desktopJson = join(productRoot(), 'desktop.json');
    try {
        const raw = readFileSync(desktopJson, 'utf8');
        const parsed = JSON.parse(raw);
        if (typeof parsed.dshHome === 'string' && parsed.dshHome.trim() !== '') {
            return parsed.dshHome.trim();
        }
    }
    catch {
        /* ignore */
    }
    return join(productRoot(), 'dsh-home');
}
/** Exported for unit tests. */
export function isDeliverableFile(name) {
    const base = name.trim();
    if (!base || base.startsWith('.'))
        return false;
    const lower = base.toLowerCase();
    if (DENY_NAMES.has(lower))
        return false;
    if (lower.endsWith('.crdownload') || lower.endsWith('.tmp') || lower.endsWith('.partial')) {
        return false;
    }
    if (lower.startsWith('live-'))
        return false;
    const ext = extname(lower);
    return ALLOWED_EXT.has(ext);
}
function listDirDeliverables(runDir, sub) {
    const dir = join(runDir, sub);
    if (!existsSync(dir))
        return [];
    let entries;
    try {
        entries = readdirSync(dir);
    }
    catch {
        return [];
    }
    const out = [];
    for (const name of entries) {
        if (!isDeliverableFile(name))
            continue;
        const full = join(dir, name);
        try {
            const st = statSync(full);
            if (!st.isFile() || st.size <= 0)
                continue;
        }
        catch {
            continue;
        }
        out.push(full);
    }
    return out;
}
/** Resolve manifest paths to absolute files still under runDir. Exported for tests. */
export function listManifestDeliverables(runDir) {
    const manifestPath = join(runDir, LIBRARY_MANIFEST);
    if (!existsSync(manifestPath))
        return [];
    let body;
    try {
        body = readFileSync(manifestPath, 'utf8');
    }
    catch {
        return [];
    }
    const runResolved = resolve(runDir);
    const out = [];
    const seen = new Set();
    for (const line of body.split(/\r?\n/)) {
        const trimmed = line.trim();
        if (!trimmed)
            continue;
        let rel = '';
        try {
            const parsed = JSON.parse(trimmed);
            if (typeof parsed.path === 'string')
                rel = parsed.path.trim();
        }
        catch {
            continue;
        }
        if (!rel || rel.includes('..') || rel.startsWith('/') || /^[a-zA-Z]:/.test(rel))
            continue;
        const full = resolve(runDir, rel);
        const relCheck = relative(runResolved, full);
        if (!relCheck || relCheck.startsWith('..'))
            continue;
        const key = full.toLowerCase();
        if (seen.has(key))
            continue;
        if (!existsSync(full))
            continue;
        try {
            const st = statSync(full);
            if (!st.isFile() || st.size <= 0)
                continue;
        }
        catch {
            continue;
        }
        if (!isDeliverableFile(basename(full)))
            continue;
        seen.add(key);
        out.push(full);
    }
    return out;
}
/** Collect paths to promote. Exported for unit tests. */
export function listPromoteSources(runDir) {
    const out = [];
    const seen = new Set();
    const push = (full) => {
        const key = full.toLowerCase();
        if (seen.has(key))
            return;
        seen.add(key);
        out.push(full);
    };
    for (const sub of ALWAYS_DIRS) {
        for (const f of listDirDeliverables(runDir, sub)) {
            push(f);
            if (out.length >= MAX_FILES)
                return out;
        }
    }
    for (const f of listManifestDeliverables(runDir)) {
        push(f);
        if (out.length >= MAX_FILES)
            return out;
    }
    return out;
}
function stampFolder(runDir) {
    const base = basename(runDir).replace(/[^\w\u4e00-\u9fff.-]+/g, '_').slice(0, 48);
    const now = new Date();
    const pad = (n) => String(n).padStart(2, '0');
    const ts = `${now.getFullYear()}${pad(now.getMonth() + 1)}${pad(now.getDate())}-${pad(now.getHours())}${pad(now.getMinutes())}${pad(now.getSeconds())}`;
    return `webclaw-${ts}${base ? `-${base}` : ''}`;
}
function uniqueDest(dir, name) {
    const dest = join(dir, name);
    if (!existsSync(dest))
        return dest;
    const ext = extname(name);
    const stem = ext ? name.slice(0, -ext.length) : name;
    for (let i = 2; i < 1000; i++) {
        const cand = join(dir, `${stem}-${i}${ext}`);
        if (!existsSync(cand))
            return cand;
    }
    return join(dir, `${stem}-${Date.now()}${ext}`);
}
function markProductPaths(dshHome, paths, sessionId) {
    const sid = sessionId.trim();
    if (!sid || paths.length === 0)
        return 0;
    const indexPath = join(dshHome, 'library-artifact-index.json');
    let doc = { version: 1, entries: {} };
    try {
        if (existsSync(indexPath)) {
            const parsed = JSON.parse(readFileSync(indexPath, 'utf8'));
            if (parsed.version === 1 && parsed.entries && typeof parsed.entries === 'object') {
                doc = { version: 1, entries: { ...parsed.entries } };
            }
        }
    }
    catch {
        doc = { version: 1, entries: {} };
    }
    let marked = 0;
    const markedAt = new Date().toISOString();
    for (const absolutePath of paths) {
        const path = absolutePath.trim();
        if (!path)
            continue;
        const key = normalizeArtifactPath(path);
        const name = basename(path);
        const nameKey = name.toLowerCase();
        let mtimeMs;
        try {
            mtimeMs = statSync(path).mtimeMs;
        }
        catch {
            /* ignore */
        }
        // Drop sibling present rows for the same session+name (agent present of a
        // copy + promote of outputs/ otherwise shows as duplicates in 资料库).
        for (const [otherKey, other] of Object.entries(doc.entries)) {
            if (otherKey === key)
                continue;
            if (other.source !== 'present')
                continue;
            if (other.sessionId !== sid)
                continue;
            const otherName = (other.name || basename(other.path || otherKey)).toLowerCase();
            if (otherName !== nameKey)
                continue;
            delete doc.entries[otherKey];
        }
        // 资料库「生成文件」只认 source=present；tool/run 会被 Host 丢弃。
        // promote 是脚本/跑批的正式交付，必须按 present 写入。
        doc.entries[key] = {
            sessionId: sid,
            markedAt,
            path,
            source: 'present',
            name,
            ...(typeof mtimeMs === 'number' ? { mtimeMs } : {}),
        };
        marked += 1;
    }
    mkdirSync(dshHome, { recursive: true });
    const tmp = `${indexPath}.${process.pid}.tmp`;
    writeFileSync(tmp, `${JSON.stringify(doc, null, 2)}\n`, 'utf8');
    renameSync(tmp, indexPath);
    return marked;
}
/**
 * Copy important run artifacts into `{cwd}/outputs/webclaw-…/` and mark for 资料库.
 * No-op when cwd/runDir missing or no deliverables. Never throws to callers.
 */
export function promoteRunDeliverables(opts) {
    const runDir = opts.runDir?.trim();
    const cwd = opts.cwd?.trim();
    if (!runDir || !cwd || !existsSync(runDir)) {
        return { outputs: [], marked: 0, skipped: 0 };
    }
    try {
        const sources = listPromoteSources(runDir);
        if (sources.length === 0) {
            return { outputs: [], marked: 0, skipped: 0 };
        }
        const outRoot = join(cwd, 'outputs');
        const workspaceDir = join(outRoot, stampFolder(runDir));
        mkdirSync(workspaceDir, { recursive: true });
        const outputs = [];
        let skipped = 0;
        for (const src of sources) {
            try {
                const name = basename(src);
                const dest = uniqueDest(workspaceDir, name);
                copyFileSync(src, dest);
                const rel = relative(cwd, dest).replace(/\\/g, '/');
                outputs.push({ name: basename(dest), path: dest, rel });
            }
            catch {
                skipped += 1;
            }
        }
        let marked = 0;
        const sessionId = opts.sessionId?.trim() || '';
        if (sessionId && outputs.length > 0) {
            try {
                marked = markProductPaths(resolveFengxingDshHome(), outputs.map((o) => o.path), sessionId);
            }
            catch {
                marked = 0;
            }
        }
        return { workspaceDir, outputs, marked, skipped };
    }
    catch {
        return { outputs: [], marked: 0, skipped: 0 };
    }
}
