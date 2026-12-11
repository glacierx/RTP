#!/usr/bin/env python3
"""Generate vendor trader-API adapter modules for rtpx dynload from adapter manifests.

Standard library only.

  gen_adapter.py emit     --config <manifest.txt> --out <.rs> --adapter-type-path <Rust path>
  gen_adapter.py emit-all --config-dir <dir> --out-dir <dir> --adapter-type-path <Rust path>
  gen_adapter.py emit-types --config-dir <dir> --out <.rs>
  gen_adapter.py verify   --config <manifest.txt> --lib <library> --flow-dir <dir>
  gen_adapter.py diff     --old <.h> --new <.h> [--old-encoding gbk|utf-8] [--new-encoding gbk|utf-8]

Manifest: one adapter = one vendor x version x platform. One `key = value` per line; lines starting
with `#` and empty lines are ignored. An unknown key, a repeated key or a missing required key is an
error. The file name without `.txt` must equal the adapter id `<vendor>-<version>-<platform>`.

  vendor                        required  lower-case letters / digits ("ctp", "atp")
  version                       required  x.y.z
  version_prefix                required  the library's self-reported version must start with it
  platform                      required  "linux" (the only platform implemented)
  header_dir                    required  relative to the manifest's directory
  encoding                      required  "gbk" or "utf-8"; both headers are decoded strictly with it
  md5.ThostFtdcTraderApi.h      required  must equal the header's md5
  md5.ThostFtdcUserApiDataType.h required must equal the header's md5
  lib_md5                       optional  only used by verify
  lib_version                   optional  only used by verify (the full self-reported version)

The manifest never names a library path.

emit writes one adapter module (`use <adapter-type-path>::{Adapter, FieldKind, FieldLayout,
StructLayout};`). emit-all writes one module per `*.txt` in the config directory (module name = id
with every non-alphanumeric character replaced by `_`) plus `mod.rs` (`pub mod ...;` and
`pub static ADAPTERS`, ordered by id); every other file in the output directory except `types.rs`
(the emit-types output, which is kept as it is) is removed, so it holds exactly this run's files.
Paths written into generated files are relative to the generated file's directory, so the output does
not depend on the working directory.

Struct layouts: every struct of ThostFtdcUserApiStruct.h (read from `header_dir` with the manifest's
encoding; its md5 is written into the generated file, the manifest has no key for it) is laid out by
the x86-64 C rules: a member is aligned to its natural alignment, the struct's alignment is the largest
member alignment, the size is padded to a multiple of it. Every member must be declared with a
data-type typedef of `char`, `char[N]`, `short`, `int` or `double` (kinds Char, Bytes, I16, I32, F64);
anything else is an error. Each adapter carries `STRUCTS` (all structs, ordered by name).

The slice: the 14 requests and 32 callbacks rtpx calls / handles (REQUESTS / CALLBACKS below); the
slice structs are the struct types of their parameters. emit-types writes one Rust type per slice
struct for the manifests of the config directory: name = C name without `CThostFtdc`; fields = the
union by name of that struct's fields over the manifests, in the order of the ctp-6.7.7-linux
manifest, then the other manifests' extra fields in order of first appearance (manifests by id); a
field of different kinds in two manifests is an error. Each type implements `Wire` (decode / encode by
a layout table) and `Fields` (its field table, get / set by C field name).

verify is a development-time check on a machine that has the library: library md5 equals `lib_md5`
(when given); the self-reported version starts with `version_prefix` and equals `lib_version` (when
given); one object is created (no Init, no front) and every API vtable slot is resolved with dladdr,
demangled with c++filt and, without its class qualifier, compared with the header's signature for that
slot. The first mismatch is printed and the exit code is 1; all equal -> exit code 0 and the slot count
is printed. The object is not released: the process ends with os._exit (on some hosts Release() of a
never-started object crashes the process). Callback slots are not checked (the library has no names
for them).

Slot rule: inside `class CThostFtdcTraderSpi` and `class ... CThostFtdcTraderApi`, every `virtual`
member function gets a vtable slot numbered by declaration order, starting at 0. Non-virtual members,
static members and a non-virtual destructor take no slot. A virtual destructor is an error (its slot
layout is ABI-specific; no guessing). Overloads are told apart by "name(parameter type list)"; a
duplicate signature is an error. The two static entry points (CreateFtdcTraderApi, GetApiVersion) are
mangled (Itanium C++ ABI) from their declarations; an unsupported parameter type is an error. The slots
the start / stop path calls are looked up by function name (missing or repeated -> error), and
THOST_TERT_RESTART / _RESUME / _QUICK are read from `enum THOST_TE_RESUME_TYPE` in the data-type header.

Errors exit with code 2.
"""
import argparse
import hashlib
import os
import re
import sys

SPI_CLASS = "CThostFtdcTraderSpi"
API_CLASS = "CThostFtdcTraderApi"
API_HEADER = "ThostFtdcTraderApi.h"
DATATYPE_HEADER = "ThostFtdcUserApiDataType.h"
STRUCT_HEADER = "ThostFtdcUserApiStruct.h"
KEYWORD_TYPES = {"void", "bool", "char", "short", "int", "long", "float", "double",
                 "unsigned", "signed", "const", "volatile"}
# Must equal `ADAPTER_LAYOUT_REV` in src/dynload/adapter.rs; written into every generated adapter.
LAYOUT_REV = 2
# The slice: the requests and callbacks rtpx calls / handles.
REQUESTS = ["ReqAuthenticate", "ReqUserLogin", "ReqUserLogout", "ReqSettlementInfoConfirm",
            "ReqQrySettlementInfo", "ReqOrderInsert", "ReqOrderAction", "ReqQryInstrument",
            "ReqQryInstrumentCommissionRate", "ReqQryInstrumentMarginRate", "ReqQryInvestorPosition",
            "ReqQryOrder", "ReqQryTrade", "ReqQryTradingAccount"]
CALLBACKS = ["OnFrontConnected", "OnFrontDisconnected", "OnHeartBeatWarning", "OnRspAuthenticate",
             "OnRspUserLogin", "OnRspUserLogout", "OnRspError", "OnRspSettlementInfoConfirm",
             "OnRspQrySettlementInfo", "OnRspOrderInsert", "OnRspOrderAction", "OnErrRtnOrderInsert",
             "OnErrRtnOrderAction", "OnRtnOrder", "OnRtnTrade", "OnRspQryInstrument",
             "OnRspQryInstrumentCommissionRate", "OnRspQryInstrumentMarginRate", "OnRspQryInvestor",
             "OnRspQryInvestorPosition", "OnRspQryInvestorPositionDetail",
             "OnRspQryInvestorPositionCombineDetail", "OnRspQryOrder", "OnRspQryTrade",
             "OnRspQryTradingAccount", "OnRspQryTradingCode", "OnRtnFromBankToFutureByBank",
             "OnRtnFromFutureToBankByBank", "OnRtnRepealFromBankToFutureByBank",
             "OnRtnRepealFromFutureToBankByBank", "OnRtnFromBankToFutureByFuture",
             "OnRtnFromFutureToBankByFuture"]
# emit-types: the manifest whose field order the unified types follow; the file emit-all keeps.
TYPES_ORDER_BASE = "ctp-6.7.7-linux"
TYPES_FILE = "types.rs"
STRUCT_PREFIX = "CThostFtdc"
# kind -> (Rust type, wire suffix, size, align)
KINDS = {"Char": ("u8", "char", 1, 1), "Bytes": ("Text", "bytes", None, 1), "I16": ("i16", "i16", 2, 2),
         "I32": ("i32", "i32", 4, 4), "F64": ("f64", "f64", 8, 8)}
RUST_KEYWORDS = set("as break const continue crate else enum extern false fn for if impl in let loop match mod "
                    "move mut pub ref return self Self static struct super trait true type unsafe use where "
                    "while async await dyn abstract become box do final macro override priv typeof unsized "
                    "virtual yield try".split())
ENCODINGS = ("gbk", "utf-8")
REQUIRED_KEYS = ("vendor", "version", "version_prefix", "platform", "header_dir", "encoding",
                 "md5." + API_HEADER, "md5." + DATATYPE_HEADER)
OPTIONAL_KEYS = ("lib_md5", "lib_version")


def die(msg):
    sys.stderr.write("gen_adapter: error: %s\n" % msg)
    sys.exit(2)


def read_header(path, encoding):
    """Read a header, decoding it strictly with `encoding` (only comments carry non-ASCII text)."""
    if encoding not in ENCODINGS:
        die("encoding must be one of %s, not %r" % (" / ".join(ENCODINGS), encoding))
    try:
        raw = open(path, "rb").read()
    except OSError as e:
        die("cannot read %s: %s" % (path, e))
    try:
        text = raw.decode(encoding)
    except UnicodeDecodeError as e:
        die("%s is not valid %s: %s" % (path, encoding, e))
    return raw, text.replace("\r\n", "\n").replace("\r", "\n")


def strip_comments(text):
    out = []
    i, n = 0, len(text)
    while i < n:
        c = text[i]
        if c == '"' or c == "'":
            j = i + 1
            while j < n and text[j] != c:
                j += 2 if text[j] == "\\" else 1
            out.append(text[i:j + 1])
            i = j + 1
        elif text.startswith("//", i):
            j = text.find("\n", i)
            i = n if j < 0 else j
        elif text.startswith("/*", i):
            j = text.find("*/", i + 2)
            if j < 0:
                die("unterminated block comment")
            out.append(" ")
            i = j + 2
        else:
            out.append(c)
            i += 1
    return "".join(out)


def strip_preprocessor(text):
    return "\n".join("" if l.lstrip().startswith("#") else l for l in text.split("\n"))


def class_body(text, name):
    m = re.search(r"\bclass\s+(?:\w+\s+)*?" + name + r"\b[^;{]*\{", text)
    if not m:
        die("class %s not found" % name)
    i = m.end()
    depth, j = 1, i
    while depth:
        if j >= len(text):
            die("class %s body is not closed" % name)
        if text[j] == "{":
            depth += 1
        elif text[j] == "}":
            depth -= 1
        j += 1
    if re.search(r"\bclass\s+(?:\w+\s+)*?" + name + r"\b[^;{]*\{", text[j:]):
        die("class %s is defined more than once" % name)
    return text[i:j - 1]


def statements(body):
    """Split a class body into member declarations (an inline body {...} ends one)."""
    body = re.sub(r"\b(public|protected|private)\s*:", " ", body)
    stmts, cur, paren, brace = [], [], 0, 0
    for c in body:
        cur.append(c)
        if c == "(":
            paren += 1
        elif c == ")":
            paren -= 1
        elif c == "{":
            brace += 1
        elif c == "}":
            brace -= 1
            if brace == 0 and paren == 0:
                stmts.append("".join(cur))
                cur = []
        elif c == ";" and brace == 0 and paren == 0:
            s = "".join(cur)
            if s.strip() != ";":
                stmts.append(s)
            cur = []
    if "".join(cur).strip():
        die("trailing text in class body: %r" % "".join(cur).strip()[:80])
    return [" ".join(s.split()) for s in stmts if s.strip() and s.strip() != ";"]


def split_top(s, sep):
    parts, cur, depth = [], [], 0
    for c in s:
        if c in "(<[":
            depth += 1
        elif c in ")>]":
            depth -= 1
        if c == sep and depth == 0:
            parts.append("".join(cur))
            cur = []
        else:
            cur.append(c)
    parts.append("".join(cur))
    return parts


def param_type(p):
    p = split_top(p, "=")[0].strip()
    toks = re.findall(r"[A-Za-z_]\w*|\*|&|\[\s*\w*\s*\]|::", p)
    if not toks:
        die("cannot parse parameter %r" % p)
    idents = [k for k, t in enumerate(toks) if re.match(r"[A-Za-z_]", t)]
    last = idents[-1]
    if len(idents) >= 2 and toks[last] not in KEYWORD_TYPES:
        toks = toks[:last] + toks[last + 1:]  # drop the parameter name
    out = ""
    for t in toks:
        if re.match(r"[A-Za-z_]", t):
            out += (" " if out and out[-1] not in "*&:" else "") + t
        elif t.startswith("["):
            out += "[]"
        else:
            out += t
    return out


def parse_function(stmt):
    """Return (name, [param types], prefix, suffix) for a member-function declaration."""
    head = re.sub(r"\{.*\}\s*$", "", stmt).strip()
    head = re.sub(r"=\s*0\s*;?\s*$", "", head).strip().rstrip(";").strip()
    lp = head.find("(")
    if lp < 0:
        return None
    depth, rp = 0, -1
    for k in range(lp, len(head)):
        if head[k] == "(":
            depth += 1
        elif head[k] == ")":
            depth -= 1
            if depth == 0:
                rp = k
                break
    if rp < 0:
        die("unbalanced parentheses in %r" % stmt)
    m = re.search(r"(~?\s*[A-Za-z_]\w*)\s*$", head[:lp])
    if not m:
        die("no function name in %r" % stmt)
    name = m.group(1).replace(" ", "")
    plist = head[lp + 1:rp].strip()
    params = [] if plist in ("", "void") else [param_type(p) for p in split_top(plist, ",")]
    return name, params, head[:m.start()].strip(), head[rp + 1:].strip()


def slots_of(body, cls):
    slots, seen, statics = [], set(), {}
    for st in statements(body):
        words = st.split()
        is_virtual = "virtual" in words[:3]
        is_static = words[0] == "static"
        f = parse_function(st)
        if f is None:
            continue
        name, params, prefix, _suffix = f
        if name.startswith("~"):
            if is_virtual:
                die("class %s has a virtual destructor; slot layout is ABI-specific, refusing to guess" % cls)
            continue
        if is_static:
            statics[name] = (params, prefix)
            continue
        if not is_virtual:
            continue
        sig = "%s(%s)" % (name, ", ".join(params))
        if sig in seen:
            die("duplicate virtual signature %s in %s" % (sig, cls))
        seen.add(sig)
        slots.append(sig)
    return slots, statics


MANGLE_PARAM = {"const char*": "PKc", "char*": "Pc", "int": "i", "bool": "b"}


def mangle_static(cls, name, params):
    enc = "".join(MANGLE_PARAM.get(p) or die("cannot mangle parameter type %r of %s::%s" % (p, cls, name))
                  for p in params) or "v"
    return "_ZN%d%s%d%sE%s" % (len(cls), cls, len(name), name, enc)


def analyse(path, encoding):
    raw, text = read_header(path, encoding)
    text = strip_preprocessor(strip_comments(text))
    spi, _ = slots_of(class_body(text, SPI_CLASS), SPI_CLASS)
    api, statics = slots_of(class_body(text, API_CLASS), API_CLASS)
    return raw, spi, api, statics


RESUME_ENUM = "THOST_TE_RESUME_TYPE"
RESUME_RESTART = "THOST_TERT_RESTART"
RESUME_RESUME = "THOST_TERT_RESUME"
RESUME_QUICK = "THOST_TERT_QUICK"

# (Rust constant, Adapter field, slot table, function name)
NAMED_SLOTS = [
    ("SLOT_INIT", "slot_init", "api", "Init"),
    ("SLOT_REGISTER_FRONT", "slot_register_front", "api", "RegisterFront"),
    ("SLOT_REGISTER_SPI", "slot_register_spi", "api", "RegisterSpi"),
    ("SLOT_SUBSCRIBE_PRIVATE_TOPIC", "slot_subscribe_private_topic", "api", "SubscribePrivateTopic"),
    ("SLOT_SUBSCRIBE_PUBLIC_TOPIC", "slot_subscribe_public_topic", "api", "SubscribePublicTopic"),
    ("SPI_SLOT_ON_FRONT_CONNECTED", "spi_slot_on_front_connected", "spi", "OnFrontConnected"),
    ("SPI_SLOT_ON_FRONT_DISCONNECTED", "spi_slot_on_front_disconnected", "spi", "OnFrontDisconnected"),
    ("SPI_SLOT_ON_HEART_BEAT_WARNING", "spi_slot_on_heart_beat_warning", "spi", "OnHeartBeatWarning"),
]


def slot_by_name(slots, name, cls):
    hits = [k for k, s in enumerate(slots) if s.split("(", 1)[0] == name]
    if len(hits) != 1:
        die("%s must appear exactly once among %s virtuals (found %d)" % (name, cls, len(hits)))
    return hits[0]


def enum_value(text, path, enum_name, enumerator):
    """Value of `enumerator` in `enum enum_name { ... }` (C rules: implicit = previous + 1, first = 0)."""
    text = strip_preprocessor(strip_comments(text))
    pat = r"\benum\s+" + enum_name + r"\s*\{([^}]*)\}"
    found = re.findall(pat, text)
    if len(found) != 1:
        die("enum %s must be defined exactly once in %s (found %d)" % (enum_name, path, len(found)))
    values, nxt = {}, 0
    for item in [x.strip() for x in found[0].split(",")]:
        if not item:
            continue
        m = re.fullmatch(r"([A-Za-z_]\w*)\s*(?:=\s*(.+))?", item)
        if not m:
            die("cannot parse enumerator %r of %s" % (item, enum_name))
        if m.group(2) is not None:
            init = m.group(2).strip()
            if not re.fullmatch(r"[+-]?\d+", init):
                die("enumerator %s of %s has a non-integer initializer %r" % (m.group(1), enum_name, init))
            nxt = int(init)
        if m.group(1) in values:
            die("enumerator %s appears twice in %s" % (m.group(1), enum_name))
        values[m.group(1)] = nxt
        nxt += 1
    if enumerator not in values:
        die("enumerator %s not found in enum %s" % (enumerator, enum_name))
    return values[enumerator]


# ---------------------------------------------------------------- struct layouts

def datatypes(text, path):
    """{typedef name: (kind, size, align)} of the data-type header; a typedef of anything other than
    char / char[N] / short / int / double is an error."""
    text = strip_preprocessor(strip_comments(text))
    out = {}
    for m in re.finditer(r"\btypedef\b([^;]*);", text):
        d = " ".join(m.group(1).split())
        t = re.fullmatch(r"(char|short|int|double)\s+([A-Za-z_]\w*)\s*(?:\[\s*(\d+)\s*\])?", d)
        if not t:
            die("%s: typedef %r is not char / char[N] / short / int / double" % (path, d))
        base, name, n = t.group(1), t.group(2), t.group(3)
        if n is not None:
            if base != "char" or int(n) < 1:
                die("%s: typedef %r: only char arrays of N >= 1 are supported" % (path, d))
            val = ("Bytes", int(n), 1)
        else:
            kind = {"char": "Char", "short": "I16", "int": "I32", "double": "F64"}[base]
            val = (kind, KINDS[kind][2], KINDS[kind][3])
        # C++ allows a typedef to be repeated with the same type; a different type is an error.
        if name in out and out[name] != val:
            die("%s: typedef %s defined twice with different types" % (path, name))
        out[name] = val
    return out


def align_up(x, a):
    return (x + a - 1) // a * a


def struct_layouts(stext, spath, dts):
    """[{name, size, align, fields: [(name, offset, size, kind)]}] in declaration order, laid out by the
    x86-64 C rules."""
    text = strip_preprocessor(strip_comments(stext))
    out, seen = [], set()
    for m in re.finditer(r"\bstruct\s+([A-Za-z_]\w*)\s*\{([^{}]*)\}\s*;", text):
        name, body = m.group(1), m.group(2)
        if name in seen:
            die("%s: struct %s defined twice" % (spath, name))
        seen.add(name)
        fields, names, off, align = [], set(), 0, 1
        for decl in body.split(";"):
            d = " ".join(decl.split())
            if not d:
                continue
            fm = re.fullmatch(r"([A-Za-z_]\w*)\s+([A-Za-z_]\w*)", d)
            if not fm:
                die("%s: struct %s: cannot parse member %r" % (spath, name, d))
            ftype, fname = fm.group(1), fm.group(2)
            if ftype not in dts:
                die("%s: struct %s: member %s has type %s, not a data-type typedef" % (spath, name, fname, ftype))
            if fname in names:
                die("%s: struct %s: member %s declared twice" % (spath, name, fname))
            names.add(fname)
            kind, size, a = dts[ftype]
            off = align_up(off, a)
            fields.append((fname, off, size, kind))
            off += size
            align = max(align, a)
        if not fields:
            die("%s: struct %s has no members (empty-struct layout is not handled)" % (spath, name))
        out.append({"name": name, "size": align_up(off, align), "align": align, "fields": fields})
    rest = re.sub(r"\bstruct\s+[A-Za-z_]\w*\s*\{[^{}]*\}\s*;", " ", text)
    if re.search(r"\b(struct|union|class)\b", rest):
        die("%s: a struct / union / class declaration the layout parser does not handle" % spath)
    if not out:
        die("%s: no struct found" % spath)
    return out


def struct_header(m):
    """(path, raw, layouts) of the manifest's ThostFtdcUserApiStruct.h."""
    hdir = os.path.join(os.path.dirname(os.path.abspath(m["path"])), m["kv"]["header_dir"])
    sp = os.path.join(hdir, STRUCT_HEADER)
    sraw, stext = read_header(sp, m["kv"]["encoding"])
    dp, _draw, dtext = m["headers"][DATATYPE_HEADER]
    return sp, sraw, struct_layouts(stext, sp, datatypes(dtext, dp))


def trader_slots(m):
    """(spi slots, api slots, statics, pure-virtual api statements) of the manifest's trader header."""
    _hp, _raw, text = m["headers"][API_HEADER]
    text_c = strip_preprocessor(strip_comments(text))
    spi, _ = slots_of(class_body(text_c, SPI_CLASS), SPI_CLASS)
    api, statics = slots_of(class_body(text_c, API_CLASS), API_CLASS)
    return spi, api, statics, text_c


def slice_structs(m):
    """Sorted C names of the struct types of the parameters of REQUESTS and CALLBACKS."""
    spi, api, _statics, _t = trader_slots(m)
    out = set()
    for names, slots, cls in ((REQUESTS, api, API_CLASS), (CALLBACKS, spi, SPI_CLASS)):
        for n in names:
            sig = slots[slot_by_name(slots, n, cls)]
            inner = sig[sig.index("(") + 1:-1]
            for p in [x.strip() for x in inner.split(",")] if inner else []:
                if p.endswith("*"):
                    if not p.startswith(STRUCT_PREFIX):
                        die("%s: parameter %s of %s is not a %s struct pointer" % (m["id"], p, n, STRUCT_PREFIX))
                    out.add(p[:-1])
    return sorted(out)


def rust_field_name(c_name):
    s = re.sub(r"([A-Z]+)([A-Z][a-z])", r"\1_\2", c_name)
    s = re.sub(r"([a-z0-9])([A-Z])", r"\1_\2", s).lower()
    return "r#" + s if s in RUST_KEYWORDS else s


def rs_str(s):
    return '"' + s.replace("\\", "\\\\").replace('"', '\\"') + '"'


def rel(path, start_dir):
    return os.path.relpath(os.path.abspath(path), os.path.abspath(start_dir)).replace(os.sep, "/")


# ---------------------------------------------------------------- manifests

def read_manifest(path):
    """Parse and check one manifest; returns a dict with the parsed values and both headers."""
    try:
        lines = open(path, "rb").read().decode("utf-8").splitlines()
    except (OSError, UnicodeDecodeError) as e:
        die("cannot read manifest %s: %s" % (path, e))
    kv = {}
    for n, line in enumerate(lines, 1):
        s = line.strip()
        if not s or s.startswith("#"):
            continue
        if "=" not in s:
            die("%s:%d: expected `key = value`, got %r" % (path, n, s))
        k, v = (x.strip() for x in s.split("=", 1))
        if k not in REQUIRED_KEYS and k not in OPTIONAL_KEYS:
            die("%s:%d: unknown key %r" % (path, n, k))
        if k in kv:
            die("%s:%d: key %r given twice" % (path, n, k))
        if not v:
            die("%s:%d: key %r has an empty value" % (path, n, k))
        kv[k] = v
    for k in REQUIRED_KEYS:
        if k not in kv:
            die("%s: required key %r missing" % (path, k))
    if not re.fullmatch(r"[a-z0-9]+", kv["vendor"]):
        die("%s: vendor must be lower-case letters / digits, not %r" % (path, kv["vendor"]))
    if not re.fullmatch(r"\d+\.\d+\.\d+", kv["version"]):
        die("%s: version must be x.y.z, not %r" % (path, kv["version"]))
    if kv["platform"] != "linux":
        die("%s: platform: only linux is implemented, not %r" % (path, kv["platform"]))
    if kv["encoding"] not in ENCODINGS:
        die("%s: encoding must be one of %s, not %r" % (path, " / ".join(ENCODINGS), kv["encoding"]))
    for k in ("md5." + API_HEADER, "md5." + DATATYPE_HEADER, "lib_md5"):
        if k in kv and not re.fullmatch(r"[0-9a-f]{32}", kv[k]):
            die("%s: %s must be 32 lower-case hex digits, not %r" % (path, k, kv[k]))
    if os.path.isabs(kv["header_dir"]):
        die("%s: header_dir must be relative to the manifest's directory, not %r" % (path, kv["header_dir"]))
    adapter_id = "%s-%s-%s" % (kv["vendor"], kv["version"], kv["platform"])
    base = os.path.basename(path)
    if not base.endswith(".txt") or base[:-4] != adapter_id:
        die("%s: file name must be %s.txt (the adapter id), not %s" % (path, adapter_id, base))
    hdir = os.path.join(os.path.dirname(os.path.abspath(path)), kv["header_dir"])
    headers = {}
    for h in (API_HEADER, DATATYPE_HEADER):
        hp = os.path.join(hdir, h)
        raw, text = read_header(hp, kv["encoding"])
        got = hashlib.md5(raw).hexdigest()
        if got != kv["md5." + h]:
            die("%s: md5 of %s is %s, manifest says %s" % (path, hp, got, kv["md5." + h]))
        headers[h] = (hp, raw, text)
    return {"path": path, "kv": kv, "id": adapter_id, "headers": headers}


def module_name(adapter_id):
    return re.sub(r"[^A-Za-z0-9]", "_", adapter_id)


# ---------------------------------------------------------------- emit

def adapter_source(m, out_path, type_path):
    kv = m["kv"]
    hp, raw, text = m["headers"][API_HEADER]
    text_c = strip_preprocessor(strip_comments(text))
    spi, _ = slots_of(class_body(text_c, SPI_CLASS), SPI_CLASS)
    api, statics = slots_of(class_body(text_c, API_CLASS), API_CLASS)
    rel_ = [k for k, s in enumerate(api) if s == "Release()"]
    if len(rel_) != 1:
        die("Release() must appear exactly once among %s virtuals (found %d)" % (API_CLASS, len(rel_)))
    for need in ("CreateFtdcTraderApi", "GetApiVersion"):
        if need not in statics:
            die("static %s::%s not declared" % (API_CLASS, need))
    sym_create = mangle_static(API_CLASS, "CreateFtdcTraderApi", statics["CreateFtdcTraderApi"][0])
    sym_ver = mangle_static(API_CLASS, "GetApiVersion", statics["GetApiVersion"][0])
    named = [(const, field, slot_by_name(api if table == "api" else spi, fname,
                                          API_CLASS if table == "api" else SPI_CLASS), fname, table)
             for const, field, table, fname in NAMED_SLOTS]
    dp, draw, dtext = m["headers"][DATATYPE_HEADER]
    resume = [(c, enum_value(dtext, dp, RESUME_ENUM, c)) for c in (RESUME_RESTART, RESUME_RESUME, RESUME_QUICK)]
    quick = resume[2][1]
    _sp, sraw, layouts = struct_header(m)
    layouts = sorted(layouts, key=lambda s: s["name"])
    have = {s["name"] for s in layouts}
    for s in slice_structs(m):
        if s not in have:
            die("%s: slice struct %s is not defined in %s" % (m["id"], s, STRUCT_HEADER))
    out_dir = os.path.dirname(os.path.abspath(out_path))
    L = []
    L.append("// GENERATED FILE - DO NOT EDIT BY HAND. Regenerate with rtpx dynload/tools/gen_adapter.py.")
    L.append("// manifest: %s" % rel(m["path"], out_dir))
    L.append("// adapter: %s  version prefix: %s  encoding: %s" % (m["id"], kv["version_prefix"], kv["encoding"]))
    L.append("// %s md5 %s" % (API_HEADER, hashlib.md5(raw).hexdigest()))
    L.append("// %s md5 %s" % (DATATYPE_HEADER, hashlib.md5(draw).hexdigest()))
    L.append("// %s md5 %s" % (STRUCT_HEADER, hashlib.md5(sraw).hexdigest()))
    L.append("// %s virtual slots: %d; %s virtual slots: %d; structs: %d."
             % (API_CLASS, len(api), SPI_CLASS, len(spi), len(layouts)))
    L.append("// layout_rev: %d" % LAYOUT_REV)
    L.append("")
    L.append("use %s::{Adapter, FieldKind, FieldLayout, StructLayout};" % type_path)
    L.append("")
    L.append("/// `%s` vtable, slot = index, in declaration order." % API_CLASS)
    L.append("pub const API_SLOTS: [&str; %d] = [" % len(api))
    L += ["    %s, // %d" % (rs_str(s), k) for k, s in enumerate(api)]
    L.append("];")
    L.append("")
    L.append("/// `%s` vtable, slot = index, in declaration order." % SPI_CLASS)
    L.append("pub const SPI_SLOTS: [&str; %d] = [" % len(spi))
    L += ["    %s, // %d" % (rs_str(s), k) for k, s in enumerate(spi)]
    L.append("];")
    L.append("")
    L.append("/// Index of `Release()` in `API_SLOTS`.")
    L.append("pub const SLOT_RELEASE: usize = %d;" % rel_[0])
    L.append("")
    for const, _field, k, fname, table in named:
        L.append("/// Index of `%s` in `%s`." % (api[k] if table == "api" else spi[k],
                                                  "API_SLOTS" if table == "api" else "SPI_SLOTS"))
        L.append("pub const %s: usize = %d;" % (const, k))
    L.append("")
    for c, v in resume:
        L.append("/// `%s` in `enum %s` (%s)." % (c, RESUME_ENUM, DATATYPE_HEADER))
        L.append("pub const %s: i32 = %d;" % (c, v))
    L.append("")
    L.append("/// Every struct of `%s`, ordered by name; fields in declaration order (x86-64 C layout)."
             % STRUCT_HEADER)
    L.append("pub static STRUCTS: &[StructLayout] = &[")
    for s in layouts:
        L.append("    StructLayout { name: %s, size: %d, align: %d, fields: &[" % (rs_str(s["name"]), s["size"], s["align"]))
        for fname, off, size, kind in s["fields"]:
            L.append("        FieldLayout { name: %s, offset: %d, size: %d, kind: FieldKind::%s }," % (rs_str(fname), off, size, kind))
        L.append("    ] },")
    L.append("];")
    L.append("")
    L.append("pub static ADAPTER: Adapter = Adapter {")
    L.append("    id: %s," % rs_str(m["id"]))
    L.append("    vendor: %s," % rs_str(kv["vendor"]))
    L.append("    version_prefix: %s," % rs_str(kv["version_prefix"]))
    L.append("    platform: %s," % rs_str(kv["platform"]))
    L.append("    layout_rev: %d," % LAYOUT_REV)
    L.append('    sym_create: b"%s\\0",' % sym_create)
    L.append('    sym_get_api_version: b"%s\\0",' % sym_ver)
    L.append("    api_slots: &API_SLOTS,")
    L.append("    spi_slots: &SPI_SLOTS,")
    L.append("    slot_release: SLOT_RELEASE,")
    for const, field, _k, _fname, _table in named:
        L.append("    %s: %s," % (field, const))
    L.append("    tert_restart: %s," % RESUME_RESTART)
    L.append("    tert_resume: %s," % RESUME_RESUME)
    L.append("    tert_quick: %s," % RESUME_QUICK)
    L.append("    structs: STRUCTS,")
    L.append("};")
    summary = ("%s: api %d slots, spi %d slots, release slot %d, %s; %s; structs %d"
               % (m["id"], len(api), len(spi), rel_[0],
                  " ".join("%s=%d" % (c, k) for c, _f, k, _n, _t in named),
                  " ".join("%s=%d" % cv for cv in resume), len(layouts)))
    return ("\n".join(L) + "\n").encode("utf-8"), summary


def write(path, data):
    with open(path, "wb") as f:
        f.write(data)


def check_type_path(p):
    if not re.fullmatch(r"[A-Za-z_]\w*(::[A-Za-z_]\w*)*", p):
        die("--adapter-type-path must be a Rust path like crate::dynload, not %r" % p)


def emit(args):
    check_type_path(args.adapter_type_path)
    m = read_manifest(args.config)
    data, summary = adapter_source(m, args.out, args.adapter_type_path)
    write(args.out, data)
    sys.stderr.write("gen_adapter: wrote %s (%s)\n" % (args.out, summary))


def emit_all(args):
    check_type_path(args.adapter_type_path)
    if not os.path.isdir(args.config_dir):
        die("--config-dir %s is not a directory" % args.config_dir)
    if not os.path.isdir(args.out_dir):
        die("--out-dir %s is not a directory" % args.out_dir)
    configs = sorted(f for f in os.listdir(args.config_dir) if f.endswith(".txt"))
    if not configs:
        die("no *.txt manifest in %s" % args.config_dir)
    ms = sorted((read_manifest(os.path.join(args.config_dir, f)) for f in configs), key=lambda m: m["id"])
    mods = [module_name(m["id"]) for m in ms]
    if len(set(mods)) != len(mods):
        die("two manifests map to the same module name: %s" % mods)
    outputs = {}
    for m, mod in zip(ms, mods):
        outputs[mod + ".rs"], summary = adapter_source(m, os.path.join(args.out_dir, mod + ".rs"),
                                                       args.adapter_type_path)
        sys.stderr.write("gen_adapter: %s.rs (%s)\n" % (mod, summary))
    L = ["// GENERATED FILE - DO NOT EDIT BY HAND. Regenerate with rtpx dynload/tools/gen_adapter.py emit-all.",
         "// manifests: %s (%d)" % (rel(args.config_dir, args.out_dir), len(ms)),
         "",
         "use %s::Adapter;" % args.adapter_type_path,
         ""]
    L += ["pub mod %s;" % mod for mod in mods]
    L.append("")
    L.append("/// Every adapter generated from the manifests, ordered by id.")
    L.append("pub static ADAPTERS: &[&Adapter] = &[")
    L += ["    &%s::ADAPTER," % mod for mod in mods]
    L.append("];")
    outputs["mod.rs"] = ("\n".join(L) + "\n").encode("utf-8")
    removed = []
    for f in sorted(os.listdir(args.out_dir)):
        p = os.path.join(args.out_dir, f)
        if f not in outputs and f != TYPES_FILE:
            if not os.path.isfile(p):
                die("%s in the output directory is not a file; refusing to touch it" % p)
            os.remove(p)
            removed.append(f)
    for f, data in sorted(outputs.items()):
        write(os.path.join(args.out_dir, f), data)
    sys.stderr.write("gen_adapter: emit-all wrote %s into %s; removed %s\n"
                     % (" ".join(sorted(outputs)), args.out_dir, " ".join(removed) or "nothing"))


# ---------------------------------------------------------------- emit-types

def unified_types(ms):
    """{C struct name: [(c field, kind, {adapter id: size})]} over the manifests `ms` (slice structs
    only), in the emit-types field order; a kind conflict is an error."""
    base = [m for m in ms if m["id"] == TYPES_ORDER_BASE]
    if len(base) != 1:
        die("emit-types: the manifests must include %s (its field order is the base)" % TYPES_ORDER_BASE)
    order = base + sorted((m for m in ms if m["id"] != TYPES_ORDER_BASE), key=lambda m: m["id"])
    slices = {m["id"]: slice_structs(m) for m in order}
    names = slices[TYPES_ORDER_BASE]
    for m in order:
        if slices[m["id"]] != names:
            die("emit-types: slice structs of %s differ from %s: %s vs %s"
                % (m["id"], TYPES_ORDER_BASE, slices[m["id"]], names))
    per = {m["id"]: {s["name"]: s for s in struct_header(m)[2]} for m in order}
    out = {}
    for sname in names:
        fields, index = [], {}
        for m in order:
            s = per[m["id"]].get(sname)
            if s is None:
                die("emit-types: %s: struct %s missing" % (m["id"], sname))
            for fname, _off, size, kind in s["fields"]:
                if fname not in index:
                    index[fname] = len(fields)
                    fields.append((fname, kind, {}))
                k = fields[index[fname]]
                if k[1] != kind:
                    die("emit-types: %s.%s is %s in an earlier manifest and %s in %s"
                        % (sname, fname, k[1], kind, m["id"]))
                k[2][m["id"]] = size
        rnames = [rust_field_name(f) for f, _k, _p in fields]
        if len(set(rnames)) != len(rnames):
            die("emit-types: %s: two fields map to the same Rust name: %s" % (sname, rnames))
        out[sname] = fields
    return [m["id"] for m in order], out


def types_source(ms, out_path):
    ids, types = unified_types(ms)
    L = ["// GENERATED FILE - DO NOT EDIT BY HAND. Regenerate with rtpx dynload/tools/gen_adapter.py emit-types.",
         "// manifests: %s; field order: %s, then the other manifests' extra fields in order of first"
         % (", ".join(ids), TYPES_ORDER_BASE),
         "// appearance. One type per slice struct (the parameter structs of the requests / callbacks rtpx",
         "// calls / handles); a field absent from an adapter's layout decodes to its default and is not encoded.",
         "",
         "use super::layout::{FieldKind, StructLayout};",
         "use super::types::Text;",
         "use super::wire::{self, FieldValue, Fields, Wire};",
         ""]
    for sname, fields in types.items():
        tname = sname[len(STRUCT_PREFIX):]
        L.append("/// `%s`." % sname)
        L.append("#[derive(Debug, Clone, Default, PartialEq)]")
        L.append("pub struct %s {" % tname)
        for fname, kind, sizes in fields:
            where = ", ".join("%s %s" % (i, sizes[i]) if kind == "Bytes" else i for i in ids if i in sizes)
            note = "" if len(sizes) == len(ids) else " Only in: %s." % where
            if kind == "Bytes" and len(sizes) == len(ids):
                note = " char[N]: %s." % where
            L.append("    /// `%s` (%s).%s" % (fname, kind, note))
            L.append("    pub %s: %s," % (rust_field_name(fname), KINDS[kind][0]))
        L.append("}")
        L.append("")
        L.append("impl Wire for %s {" % tname)
        L.append("    const C_NAME: &'static str = %s;" % rs_str(sname))
        L.append("    fn decode(layout: &StructLayout, bytes: &[u8]) -> Self {")
        L.append("        let mut v = Self::default();")
        L.append("        for f in layout.fields {")
        L.append("            match f.name {")
        for fname, kind, _s in fields:
            L.append("                %s => if let Some(x) = wire::get_%s(f, bytes) { v.%s = x }," % (
                rs_str(fname), KINDS[kind][1], rust_field_name(fname)))
        L.append("                _ => {}")
        L.append("            }")
        L.append("        }")
        L.append("        v")
        L.append("    }")
        L.append("    fn encode(&self, layout: &StructLayout, out: &mut [u8]) {")
        L.append("        for f in layout.fields {")
        L.append("            match f.name {")
        for fname, kind, _s in fields:
            arg = ("&self.%s" if kind == "Bytes" else "self.%s") % rust_field_name(fname)
            L.append("                %s => wire::put_%s(f, out, %s)," % (rs_str(fname), KINDS[kind][1], arg))
        L.append("                _ => {}")
        L.append("            }")
        L.append("        }")
        L.append("    }")
        L.append("}")
        L.append("")
        L.append("impl Fields for %s {" % tname)
        L.append("    const FIELDS: &'static [(&'static str, FieldKind)] = &[")
        for fname, kind, _s in fields:
            L.append("        (%s, FieldKind::%s)," % (rs_str(fname), kind))
        L.append("    ];")
        L.append("    fn get(&self, c_name: &str) -> Option<FieldValue> {")
        L.append("        match c_name {")
        for fname, kind, _s in fields:
            val = ("self.%s.clone()" if kind == "Bytes" else "self.%s") % rust_field_name(fname)
            L.append("            %s => Some(FieldValue::%s(%s))," % (rs_str(fname), kind, val))
        L.append("            _ => None,")
        L.append("        }")
        L.append("    }")
        L.append("    fn set(&mut self, c_name: &str, value: FieldValue) -> bool {")
        L.append("        match (c_name, value) {")
        for fname, kind, _s in fields:
            L.append("            (%s, FieldValue::%s(x)) => { self.%s = x; true }" % (
                rs_str(fname), kind, rust_field_name(fname)))
        L.append("            _ => false,")
        L.append("        }")
        L.append("    }")
        L.append("}")
        L.append("")
    summary = "%d types, %d fields in all (manifests: %s)" % (
        len(types), sum(len(f) for f in types.values()), ", ".join(ids))
    return ("\n".join(L).rstrip("\n") + "\n").encode("utf-8"), summary


def emit_types(args):
    if not os.path.isdir(args.config_dir):
        die("--config-dir %s is not a directory" % args.config_dir)
    configs = sorted(f for f in os.listdir(args.config_dir) if f.endswith(".txt"))
    if not configs:
        die("no *.txt manifest in %s" % args.config_dir)
    ms = [read_manifest(os.path.join(args.config_dir, f)) for f in configs]
    data, summary = types_source(ms, args.out)
    write(args.out, data)
    sys.stderr.write("gen_adapter: emit-types wrote %s (%s)\n" % (args.out, summary))


# ---------------------------------------------------------------- verify

def verify(args):
    import ctypes
    import subprocess

    def mismatch(msg):
        print("VERIFY MISMATCH: %s" % msg, flush=True)
        os._exit(1)

    m = read_manifest(args.config)
    kv = m["kv"]
    hp, raw, text = m["headers"][API_HEADER]
    text_c = strip_preprocessor(strip_comments(text))
    api, _ = slots_of(class_body(text_c, API_CLASS), API_CLASS)
    lib_path = os.path.abspath(args.lib)
    print("manifest %s (adapter %s)" % (args.config, m["id"]))
    print("library  %s" % lib_path)
    try:
        lib_md5 = hashlib.md5(open(lib_path, "rb").read()).hexdigest()
    except OSError as e:
        die("cannot read %s: %s" % (lib_path, e))
    print("library md5 %s" % lib_md5)
    if "lib_md5" in kv and lib_md5 != kv["lib_md5"]:
        mismatch("library md5 %s, manifest lib_md5 %s" % (lib_md5, kv["lib_md5"]))
    sym_ver = mangle_static(API_CLASS, "GetApiVersion", [])
    sym_create = mangle_static(API_CLASS, "CreateFtdcTraderApi", ["const char*"])
    try:
        lib = ctypes.CDLL(lib_path, mode=2)  # RTLD_NOW | RTLD_LOCAL
    except OSError as e:
        die("cannot load %s: %s" % (lib_path, e))
    try:
        gv, create = getattr(lib, sym_ver), getattr(lib, sym_create)
    except AttributeError as e:
        mismatch("entry point missing: %s" % e)
    gv.restype, gv.argtypes = ctypes.c_char_p, []
    create.restype, create.argtypes = ctypes.c_void_p, [ctypes.c_char_p]
    v = gv()
    version = v.decode("utf-8", "replace") if v else ""
    print("self-reported version %r" % version)
    if not version.startswith(kv["version_prefix"]):
        mismatch("self-reported version %r does not start with version_prefix %r" % (version, kv["version_prefix"]))
    if "lib_version" in kv and version != kv["lib_version"]:
        mismatch("self-reported version %r, manifest lib_version %r" % (version, kv["lib_version"]))
    os.makedirs(args.flow_dir, exist_ok=True)
    obj = create((os.path.abspath(args.flow_dir).rstrip("/") + "/").encode())
    if not obj:
        mismatch("CreateFtdcTraderApi returned null")

    class DlInfo(ctypes.Structure):
        _fields_ = [("dli_fname", ctypes.c_char_p), ("dli_fbase", ctypes.c_void_p),
                    ("dli_sname", ctypes.c_char_p), ("dli_saddr", ctypes.c_void_p)]

    libc = ctypes.CDLL(None)
    libc.dladdr.argtypes = [ctypes.c_void_p, ctypes.POINTER(DlInfo)]
    vtable = ctypes.cast(obj, ctypes.POINTER(ctypes.c_void_p))[0]
    slots = ctypes.cast(vtable, ctypes.POINTER(ctypes.c_void_p))
    mangled = []
    for k in range(len(api)):
        addr = slots[k]
        info = DlInfo()
        if not libc.dladdr(addr, ctypes.byref(info)) or not info.dli_sname or info.dli_saddr != addr:
            mismatch("API slot %d: no exported symbol starts at the slot's address (header: %s)" % (k, api[k]))
        if os.path.realpath(info.dli_fname.decode()) != os.path.realpath(lib_path):
            mismatch("API slot %d: symbol %s is not in the library" % (k, info.dli_sname.decode()))
        mangled.append(info.dli_sname.decode())
    dem = subprocess.run(["c++filt"], input="\n".join(mangled) + "\n", capture_output=True,
                         text=True, check=True).stdout.split("\n")
    for k, sig in enumerate(api):
        d = dem[k]
        lp = d.find("(")
        if lp < 0:
            mismatch("API slot %d: %s does not demangle to a function (header: %s)" % (k, mangled[k], sig))
        got = d[:lp].rsplit("::", 1)[-1] + d[lp:]
        if got != sig:
            mismatch("API slot %d: library %s (%s), header %s" % (k, got, d, sig))
    print("VERIFY OK: %s, %d API slots equal the header (object created, not started, not released)"
          % (m["id"], len(api)), flush=True)
    os._exit(0)


# ---------------------------------------------------------------- diff

def diff_one(label, old, new):
    print("== %s: %d -> %d slots" % (label, len(old), len(new)))
    po = {s: k for k, s in enumerate(old)}
    pn = {s: k for k, s in enumerate(new)}
    added = [s for s in new if s not in po]
    removed = [s for s in old if s not in pn]
    moved = [s for s in old if s in pn and po[s] != pn[s]]
    print("-- added (%d)" % len(added))
    for s in added:
        print("   + [%d] %s" % (pn[s], s))
    print("-- removed (%d)" % len(removed))
    for s in removed:
        print("   - [%d] %s" % (po[s], s))
    print("-- moved (%d)" % len(moved))
    for s in moved:
        print("   ~ [%d -> %d] %s" % (po[s], pn[s], s))
    print("-- unchanged position (%d)" % (len(old) - len(removed) - len(moved)))


def diff(args):
    oraw, ospi, oapi, _ = analyse(args.old, args.old_encoding)
    nraw, nspi, napi, _ = analyse(args.new, args.new_encoding)
    print("old: %s  md5 %s  read as %s" % (args.old, hashlib.md5(oraw).hexdigest(), args.old_encoding))
    print("new: %s  md5 %s  read as %s" % (args.new, hashlib.md5(nraw).hexdigest(), args.new_encoding))
    diff_one(API_CLASS, oapi, napi)
    diff_one(SPI_CLASS, ospi, nspi)


def main():
    ap = argparse.ArgumentParser(prog="gen_adapter.py")
    sub = ap.add_subparsers(dest="cmd", required=True)
    e = sub.add_parser("emit")
    e.add_argument("--config", required=True)
    e.add_argument("--out", required=True)
    e.add_argument("--adapter-type-path", required=True)
    ea = sub.add_parser("emit-all")
    ea.add_argument("--config-dir", required=True)
    ea.add_argument("--out-dir", required=True)
    ea.add_argument("--adapter-type-path", required=True)
    et = sub.add_parser("emit-types")
    et.add_argument("--config-dir", required=True)
    et.add_argument("--out", required=True)
    v = sub.add_parser("verify")
    v.add_argument("--config", required=True)
    v.add_argument("--lib", required=True)
    v.add_argument("--flow-dir", required=True)
    d = sub.add_parser("diff")
    d.add_argument("--old", required=True)
    d.add_argument("--new", required=True)
    d.add_argument("--old-encoding", default="gbk", choices=ENCODINGS)
    d.add_argument("--new-encoding", default="gbk", choices=ENCODINGS)
    a = ap.parse_args()
    {"emit": emit, "emit-all": emit_all, "emit-types": emit_types,
     "verify": verify, "diff": diff}[a.cmd](a)
    return 0


if __name__ == "__main__":
    sys.exit(main())
