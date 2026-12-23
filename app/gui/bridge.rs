//! The phone's bridge, made from the interface's own definition (ui/common.slint: its
//! structs and `global Api`), so the desktop's Slint and the phone's Kotlin screens always
//! have the same one.
//!
//! Rust side (`api.rs`, included by src/lib.rs): the structs, and an `Api` with the methods
//! Slint would generate (get_, set_, on_, invoke_), which remembers what changed and writes
//! it for Kotlin. Kotlin side (`Api.kt`): the same structs as data classes and an `Api`
//! whose properties are Compose state and whose functions call the Rust callbacks.
//! Properties and callbacks go by their position here; src/ui.rs describes the bytes.

use std::fmt::Write;

#[derive(Clone, PartialEq)]
enum Ty {
    Int,
    Float,
    Bool,
    Str,
    Color,
    Image,
    Enum,
    Struct(String),
    List(Box<Ty>),
}

struct Prop {
    name: String,
    ty: Ty,
    /// the phone's screens may set it
    out: bool,
    default: Option<String>,
}

struct Call {
    name: String,
    /// (name, type)
    args: Vec<(String, Ty)>,
    ret: Option<Ty>,
}

/// Words of the definition: names, numbers and strings, punctuation one by one. A comment
/// of one name is kept as a `/name` word: `int /* slot */` names the argument.
fn words(text: &str) -> Vec<String> {
    let c: Vec<char> = text.chars().collect();
    let (mut out, mut i) = (vec![], 0);
    while i < c.len() {
        if c[i].is_whitespace() {
            i += 1;
        } else if c[i..].starts_with(&['/', '/']) {
            while i < c.len() && c[i] != '\n' {
                i += 1;
            }
        } else if c[i..].starts_with(&['/', '*']) {
            let end = (i..c.len()).find(|&k| c[k..].starts_with(&['*', '/'])).expect("an open comment");
            let text: String = c[i + 2..end].iter().collect();
            let name = text.split(',').next().unwrap_or_default().trim();
            if name.starts_with(|x: char| x.is_ascii_lowercase()) && name.chars().all(|x| x.is_ascii_alphanumeric()) {
                out.push(format!("/{name}"));
            }
            i = end + 2;
        } else if c[i] == '"' {
            let end = (i + 1..c.len()).find(|&k| c[k] == '"' && c[k - 1] != '\\').expect("an open string");
            out.push(c[i..=end].iter().collect());
            i = end + 1;
        } else if c[i].is_ascii_alphanumeric() || c[i] == '_' || (c[i] == '-' && c.get(i + 1).is_some_and(char::is_ascii_digit)) {
            let end = (i + 1..c.len()).find(|&k| !(c[k].is_ascii_alphanumeric() || c[k] == '_' || c[k] == '-' || c[k] == '.')).unwrap_or(c.len());
            out.push(c[i..end].iter().collect());
            i = end;
        } else {
            out.push(c[i].into());
            i += 1;
        }
    }
    out
}

struct Parser {
    w: Vec<String>,
    i: usize,
}

impl Parser {
    fn next(&mut self) -> &str {
        self.i += 1;
        &self.w[self.i - 1]
    }

    fn eat(&mut self, s: &str) -> bool {
        let hit = self.w.get(self.i).is_some_and(|w| w == s);
        self.i += hit as usize;
        hit
    }

    fn want(&mut self, s: &str) {
        assert!(self.eat(s), "ui/common.slint: expected {s:?} at {:?}", &self.w[self.i.saturating_sub(4)..(self.i + 4).min(self.w.len())]);
    }

    /// None: a type only the desktop has (a drag's data)
    fn ty(&mut self) -> Option<Ty> {
        if self.eat("[") {
            let t = self.ty()?;
            self.want("]");
            return Some(Ty::List(Box::new(t)));
        }
        Some(match self.next() {
            "int" => Ty::Int,
            // (the lists' row places, in dp)
            "float" | "length" => Ty::Float,
            "bool" => Ty::Bool,
            "string" => Ty::Str,
            "color" => Ty::Color,
            "image" => Ty::Image,
            "Confidence" => Ty::Enum,
            "data-transfer" => return None,
            s => Ty::Struct(s.to_string()),
        })
    }
}

pub struct Bridge {
    structs: Vec<(String, Vec<(String, Ty)>)>,
    props: Vec<Prop>,
    calls: Vec<Call>,
}

pub fn parse(text: &str) -> Bridge {
    let mut p = Parser { w: words(text), i: 0 };
    let mut b = Bridge { structs: vec![], props: vec![], calls: vec![] };
    let mut api = false;
    while p.i < p.w.len() {
        if !p.eat("export") {
            p.i += 1;
            continue;
        }
        if p.eat("struct") {
            let name = p.next().to_string();
            p.want("{");
            let mut fields = vec![];
            while !p.eat("}") {
                let f = p.next().to_string();
                p.want(":");
                fields.push((f, p.ty().expect("a struct's field has a known type")));
                p.eat(",");
            }
            b.structs.push((name, fields));
        } else if p.eat("global") && p.next() == "Api" {
            api = true;
            p.want("{");
            while !p.eat("}") {
                member(&mut p, &mut b);
            }
        }
    }
    assert!(api, "ui/common.slint has no global Api");
    b
}

/// `in property <type> name: default;` or `callback name(type, type) -> type;`
fn member(p: &mut Parser, b: &mut Bridge) {
    let pure_ = p.eat("pure");
    if p.eat("callback") {
        let name = p.next().to_string();
        let (mut args, mut known) = (vec![], true);
        p.want("(");
        while !p.eat(")") {
            let ty = p.ty();
            known &= ty.is_some();
            let n = args.len();
            let word = p.w[p.i].strip_prefix('/').map(str::to_string);
            p.i += word.is_some() as usize;
            let word = word.filter(|w| args.iter().all(|(a, _)| a != w)).unwrap_or(format!("a{n}"));
            args.push((word, ty.unwrap_or(Ty::Int)));
            p.eat(",");
        }
        let mut ret = None;
        if p.eat("-") {
            p.want(">");
            ret = p.ty();
        }
        p.want(";");
        if known {
            b.calls.push(Call { name, args, ret });
        }
        return;
    }
    assert!(!pure_, "ui/common.slint: Api holds callbacks and properties only");
    let out = p.next() == "in-out";
    p.want("property");
    p.want("<");
    let ty = p.ty().expect("a property has a known type");
    p.want(">");
    let name = p.next().to_string();
    let mut default = None;
    if p.eat(":") {
        let mut s = String::new();
        while !p.eat(";") {
            s.push_str(p.next());
        }
        default = Some(s);
    } else {
        p.want(";");
    }
    b.props.push(Prop { name, ty, out, default });
}

// --- Rust ---------------------------------------------------------------------------------

fn snake(s: &str) -> String {
    let s = s.replace('-', "_");
    if ["where", "type", "move", "match", "ref", "use", "in", "loop", "box"].contains(&s.as_str()) { format!("r#{s}") } else { s }
}

fn rust_ty(t: &Ty) -> String {
    match t {
        Ty::Int => "i32".into(),
        Ty::Float => "f32".into(),
        Ty::Bool => "bool".into(),
        Ty::Str => "SharedString".into(),
        Ty::Color => "Color".into(),
        Ty::Image => "Image".into(),
        Ty::Enum => "Confidence".into(),
        Ty::Struct(s) => s.clone(),
        Ty::List(t) => format!("ModelRc<{}>", rust_ty(t)),
    }
}

fn rust_default(p: &Prop) -> String {
    let Some(d) = &p.default else { return "Default::default()".into() };
    match &p.ty {
        Ty::Str => format!("{d}.into()"),
        Ty::List(_) => format!("ModelRc::from(vec!{d})"),
        _ => d.clone(),
    }
}

pub fn rust(b: &Bridge) -> String {
    let mut s = String::from("// Made by build.rs (bridge.rs) from ui/common.slint.\nuse crate::ui::{Color, Image, Reader, Wire};\n");
    for (name, fields) in &b.structs {
        writeln!(s, "#[derive(Clone, Debug, Default, PartialEq)]\npub struct {name} {{").unwrap();
        for (f, t) in fields {
            writeln!(s, "    pub {}: {},", snake(f), rust_ty(t)).unwrap();
        }
        writeln!(s, "}}\nimpl Wire for {name} {{\n    fn put(&self, w: &mut Vec<u8>) {{").unwrap();
        for (f, _) in fields {
            writeln!(s, "        self.{}.put(w);", snake(f)).unwrap();
        }
        s.push_str("    }\n}\n");
    }
    let n = b.props.len();
    s.push_str("pub struct ApiState {\n");
    writeln!(s, "    changed: [std::cell::Cell<bool>; {n}],").unwrap();
    for p in &b.props {
        writeln!(s, "    {}: std::cell::RefCell<{}>,", snake(&p.name), rust_ty(&p.ty)).unwrap();
    }
    for c in &b.calls {
        writeln!(s, "    on_{}: std::cell::RefCell<Option<std::rc::Rc<{}>>>,", snake(&c.name), closure(c)).unwrap();
    }
    s.push_str("}\nimpl Default for ApiState {\n    fn default() -> Self {\n        Self {\n");
    writeln!(s, "            changed: [const {{ std::cell::Cell::new(false) }}; {n}],").unwrap();
    for p in &b.props {
        writeln!(s, "            {}: std::cell::RefCell::new({}),", snake(&p.name), rust_default(p)).unwrap();
    }
    for c in &b.calls {
        writeln!(s, "            on_{}: Default::default(),", snake(&c.name)).unwrap();
    }
    s.push_str("        }\n    }\n}\n#[derive(Clone, Default)]\npub struct Api(std::rc::Rc<ApiState>);\n#[allow(dead_code)]\nimpl Api {\n");
    for (i, p) in b.props.iter().enumerate() {
        let (f, t) = (snake(&p.name), rust_ty(&p.ty));
        writeln!(s, "    pub fn get_{f}(&self) -> {t} {{ self.0.{f}.borrow().clone() }}").unwrap();
        writeln!(s, "    pub fn set_{f}(&self, v: {t}) {{ if *self.0.{f}.borrow() != v {{ *self.0.{f}.borrow_mut() = v; self.0.changed[{i}].set(true); }} }}")
            .unwrap();
    }
    for c in &b.calls {
        let f = snake(&c.name);
        let ret = c.ret.as_ref().map_or(String::new(), |t| format!(" -> {}", rust_ty(t)));
        let params: String = c.args.iter().enumerate().map(|(i, (_, t))| format!(", a{i}: {}", rust_ty(t))).collect();
        let args: Vec<String> = (0..c.args.len()).map(|i| format!("a{i}")).collect();
        writeln!(
            s,
            "    pub fn on_{f}(&self, f: impl {} + 'static) {{ *self.0.on_{f}.borrow_mut() = Some(std::rc::Rc::new(f)); }}",
            closure(c).trim_start_matches("dyn ")
        )
        .unwrap();
        writeln!(
            s,
            "    pub fn invoke_{f}(&self{params}){ret} {{ let f = self.0.on_{f}.borrow().clone(); f.map(|f| f({})).unwrap_or_default() }}",
            args.join(", ")
        )
        .unwrap();
    }
    // what changed since the last time: each property's position, then its value
    s.push_str("    pub fn take_changes(&self, w: &mut Vec<u8>) {\n");
    for (i, p) in b.props.iter().enumerate() {
        writeln!(s, "        if self.0.changed[{i}].replace(false) {{ w.extend({i}u16.to_le_bytes()); self.0.{}.borrow().put(w); }}", snake(&p.name)).unwrap();
    }
    s.push_str("    }\n    /// Every property sent again, for a screen that has none yet.\n    pub fn all_changed(&self) { self.0.changed.iter().for_each(|c| c.set(true)); }\n");
    s.push_str("    pub fn set_from(&self, prop: u16, r: &mut Reader) {\n        match prop {\n");
    for (i, p) in b.props.iter().enumerate().filter(|(_, p)| p.out) {
        writeln!(s, "            {i} => self.set_{}(r.take()),", snake(&p.name).trim_start_matches("r#")).unwrap();
    }
    s.push_str("            _ => panic!(\"no property {prop} to set\"),\n        }\n    }\n");
    s.push_str("    pub fn call(&self, call: u16, r: &mut Reader) -> Vec<u8> {\n        let mut w = vec![];\n        match call {\n");
    for (i, c) in b.calls.iter().enumerate() {
        // (Rust evaluates arguments from the left: they are read in their order)
        let args: Vec<&str> = c.args.iter().map(|_| "r.take()").collect();
        writeln!(s, "            {i} => self.invoke_{}({}).put(&mut w),", snake(&c.name), args.join(", ")).unwrap();
    }
    s.push_str("            _ => panic!(\"no callback {call}\"),\n        }\n        w\n    }\n}\n");
    s
}

fn closure(c: &Call) -> String {
    let args: Vec<String> = c.args.iter().map(|(_, t)| rust_ty(t)).collect();
    let ret = c.ret.as_ref().map_or(String::new(), |t| format!(" -> {}", rust_ty(t)));
    format!("dyn Fn({}){ret}", args.join(", "))
}

// --- Kotlin -------------------------------------------------------------------------------

fn camel(s: &str) -> String {
    let mut up = false;
    let mut out = String::new();
    for c in s.chars() {
        if c == '-' {
            up = true;
        } else {
            out.push(if up { c.to_ascii_uppercase() } else { c });
            up = false;
        }
    }
    if ["when", "val", "is", "in", "object", "fun"].contains(&out.as_str()) { format!("`{out}`") } else { out }
}

fn kt_ty(t: &Ty) -> String {
    match t {
        Ty::Int => "Int".into(),
        Ty::Float => "Float".into(),
        Ty::Bool => "Boolean".into(),
        Ty::Str => "String".into(),
        Ty::Color => "Color".into(),
        Ty::Image => "Picture".into(),
        Ty::Enum => "Confidence".into(),
        Ty::Struct(s) => s.clone(),
        Ty::List(t) => format!("List<{}>", kt_ty(t)),
    }
}

/// Reading a value from `r` (Wire.kt).
fn kt_read(t: &Ty) -> String {
    match t {
        Ty::Int => "r.int()".into(),
        Ty::Float => "r.float()".into(),
        Ty::Bool => "r.bool()".into(),
        Ty::Str => "r.string()".into(),
        Ty::Color => "r.color()".into(),
        Ty::Image => "r.picture()".into(),
        Ty::Enum => "Confidence.entries[r.int()]".into(),
        Ty::Struct(s) => format!("{s}(r)"),
        Ty::List(t) => format!("r.list {{ {} }}", kt_read(t)),
    }
}

fn kt_write(t: &Ty, v: &str) -> String {
    match t {
        Ty::Int => format!("int({v})"),
        Ty::Float => format!("float({v})"),
        Ty::Bool => format!("bool({v})"),
        Ty::Str => format!("string({v})"),
        Ty::List(t) => format!("list({v}) {{ {} }}", kt_write(t, "it")),
        _ => panic!("the phone's screens don't hand over a value of this type"),
    }
}

fn kt_default(t: &Ty, d: Option<&String>) -> String {
    match (t, d) {
        (Ty::List(_), Some(d)) => format!("listOf({})", d.trim_matches(['[', ']'])),
        (_, Some(d)) => d.clone(),
        (Ty::Int, _) => "0".into(),
        (Ty::Float, _) => "0f".into(),
        (Ty::Bool, _) => "false".into(),
        (Ty::Str, _) => "\"\"".into(),
        (Ty::Color, _) => "Color.Transparent".into(),
        (Ty::Image, _) => "Picture.None".into(),
        (Ty::Enum, _) => "Confidence.Confirmed".into(),
        (Ty::Struct(s), _) => format!("{s}()"),
        (Ty::List(_), _) => "emptyList()".into(),
    }
}

pub fn kotlin(b: &Bridge) -> String {
    let mut s = String::from(
        "// Made by app/gui/build.rs (bridge.rs) from app/gui/ui/common.slint, which says what each\n// name is for.\npackage io.github.scrimas.mhgusaveeditor.bridge\n\nimport androidx.compose.runtime.Immutable\nimport androidx.compose.runtime.mutableStateOf\nimport androidx.compose.ui.graphics.Color\n\nenum class Confidence { Confirmed, Derived, Unresolved }\n",
    );
    for (name, fields) in &b.structs {
        writeln!(s, "\n@Immutable\ndata class {name}(").unwrap();
        for (f, t) in fields {
            writeln!(s, "    val {}: {} = {},", camel(f), kt_ty(t), kt_default(t, None)).unwrap();
        }
        writeln!(s, ") {{\n    internal constructor(r: In) : this(").unwrap();
        for (_, t) in fields {
            writeln!(s, "        {},", kt_read(t)).unwrap();
        }
        s.push_str("    )\n}\n");
    }
    s.push_str("\n@Suppress(\"unused\")\nclass Api internal constructor(private val link: Link) {\n");
    for (i, p) in b.props.iter().enumerate() {
        let (f, t) = (camel(&p.name), kt_ty(&p.ty));
        writeln!(s, "    private val p{i} = mutableStateOf<{t}>({})", kt_default(&p.ty, p.default.as_ref())).unwrap();
        if p.out {
            writeln!(s, "    var {f}: {t}\n        get() = p{i}.value\n        set(v) = link.set({i}) {{ {} }}", kt_write(&p.ty, "v")).unwrap();
        } else {
            writeln!(s, "    val {f}: {t} get() = p{i}.value").unwrap();
        }
    }
    for (i, c) in b.calls.iter().enumerate() {
        let params: Vec<String> = c.args.iter().map(|(n, t)| format!("{}: {}", camel(n), kt_ty(t))).collect();
        let args: Vec<String> = c.args.iter().map(|(n, t)| kt_write(t, &camel(n))).collect();
        let body = if args.is_empty() { String::new() } else { format!(" {{ {} }}", args.join("; ")) };
        let (name, params) = (camel(&c.name), params.join(", "));
        match &c.ret {
            None => writeln!(s, "    fun {name}({params}) = link.call({i}){body}").unwrap(),
            Some(t) => writeln!(s, "    suspend fun {name}({params}): {} = link.ask({i}){body}.let {{ r -> {} }}", kt_ty(t), kt_read(t)).unwrap(),
        }
    }
    s.push_str("\n    internal fun read(prop: Int, r: In) {\n        when (prop) {\n");
    for (i, p) in b.props.iter().enumerate() {
        writeln!(s, "            {i} -> p{i}.value = {}", kt_read(&p.ty)).unwrap();
    }
    s.push_str("            else -> error(\"no property $prop\")\n        }\n    }\n}\n");
    s
}
