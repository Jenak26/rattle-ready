//! Walks a Rust source file's syntax tree and records findings and proof-obligation counts.

use crate::rules::{RuleId, BUILTIN_ATTRIBUTES, SUPPORTED_DERIVES, TOOL_NAMESPACES};
use proc_macro2::Span;
use serde::Serialize;
use std::collections::BTreeSet;
use std::path::Path;
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{Attribute, BinOp, Expr, Token, Type, UnOp};

#[derive(Clone, Debug, Serialize)]
pub struct Finding {
    pub rule: RuleId,
    pub file: String,
    pub line: usize,
    pub column: usize,
    pub detail: String,
    /// For derive/attribute findings: the macro's name, so a local `macro_rules!` can clear it.
    #[serde(skip)]
    pub key: Option<String>,
}

/// Counts of what plain Rattle (no Rust dialect) would ask you to prove or decide.
/// They are lower bounds: code inside most macro calls isn't parsed.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Costs {
    /// `+ - *`, unary `-` and their compound assignments: prove no overflow.
    pub arithmetic: usize,
    /// `/ %` and their compound assignments: prove a non-zero divisor and no overflow.
    pub division: usize,
    /// `<< >>` and their compound assignments: prove the shift is in range.
    pub shifts: usize,
    /// `a[i]`: prove the index is in bounds.
    pub indexing: usize,
    /// `a[i..j]`: prove the range is in bounds (and on char boundaries for strings).
    pub slicing: usize,
    /// `x as T`: prove the value fits.
    pub casts: usize,
    /// `unsafe { .. }` blocks: hand-written proofs in separation logic.
    pub unsafe_blocks: usize,
    /// `unsafe fn` and `unsafe impl` / `unsafe trait`.
    pub unsafe_items: usize,
    /// Structs and enums without `Copy`: linear by default, so each needs `#[derive(Drop)]` or must be consumed exactly once.
    pub linear_types: usize,
    /// Functions and methods with a body: each could carry a contract.
    pub functions: usize,
}

impl Costs {
    pub fn add(&mut self, o: &Costs) {
        self.arithmetic += o.arithmetic;
        self.division += o.division;
        self.shifts += o.shifts;
        self.indexing += o.indexing;
        self.slicing += o.slicing;
        self.casts += o.casts;
        self.unsafe_blocks += o.unsafe_blocks;
        self.unsafe_items += o.unsafe_items;
        self.linear_types += o.linear_types;
        self.functions += o.functions;
    }
    /// Operator obligations: each one is a goal the compiler leaves for you or a tactic.
    pub fn obligations(&self) -> usize {
        self.arithmetic + self.division + self.shifts + self.indexing + self.slicing + self.casts
    }
}

pub struct FileScan {
    pub findings: Vec<Finding>,
    pub costs: Costs,
    /// Names of types with a hand-written `impl Drop for X`.
    pub drop_impls: BTreeSet<String>,
    /// Names of non-`Copy` structs and enums, so `drop_impls` can be subtracted later.
    pub linear_names: BTreeSet<String>,
    /// Names of `macro_rules!` macros defined in this file. Rattle accepts derive and
    /// attribute macros written with `macro_rules!`.
    pub macro_names: BTreeSet<String>,
}

pub fn scan_file(path: &Path, display: &str, include_tests: bool) -> Result<FileScan, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{display}: {e}"))?;
    let file = syn::parse_file(&text).map_err(|e| {
        let at = e.span().start();
        format!("{display}:{}:{}: could not parse: {e}", at.line, at.column + 1)
    })?;
    let mut s = Scanner {
        file: display.to_string(),
        include_tests,
        findings: Vec::new(),
        costs: Costs::default(),
        drop_impls: BTreeSet::new(),
        linear_names: BTreeSet::new(),
        macro_names: BTreeSet::new(),
        conditional_depth: 0,
    };
    s.visit_file(&file);
    Ok(FileScan {
        findings: s.findings,
        costs: s.costs,
        drop_impls: s.drop_impls,
        linear_names: s.linear_names,
        macro_names: s.macro_names,
    })
}

struct Scanner {
    file: String,
    include_tests: bool,
    findings: Vec<Finding>,
    costs: Costs,
    drop_impls: BTreeSet<String>,
    linear_names: BTreeSet<String>,
    macro_names: BTreeSet<String>,
    /// Depth of modules behind a non-test `cfg`, which Rattle may erase.
    conditional_depth: usize,
}

const ALLOWED_ABIS: &[&str] = &["C", "Rust", "Rattle"];

impl Scanner {
    fn push(&mut self, rule: RuleId, span: Span, detail: impl Into<String>) {
        let at = span.start();
        self.findings.push(Finding {
            rule,
            file: self.file.clone(),
            line: at.line,
            column: at.column + 1,
            detail: detail.into(),
            key: None,
        });
    }

    fn push_keyed(&mut self, rule: RuleId, span: Span, detail: impl Into<String>, key: String) {
        self.push(rule, span, detail);
        if let Some(f) = self.findings.last_mut() {
            f.key = Some(key);
        }
    }

    fn is_test_only(attrs: &[Attribute]) -> bool {
        attrs.iter().any(|a| {
            (a.path().is_ident("cfg") && meta_tokens(a).trim() == "test") || a.path().is_ident("test")
        })
    }

    /// Checks attributes on an item: derives, reprs, cfgs and possible procedural macros.
    fn check_item_attrs(&mut self, attrs: &[Attribute], kind: ItemKind<'_>) {
        // `#[serde(..)]` and friends are helpers of an external derive, which is reported once already.
        let external_derive = attrs.iter().filter(|a| a.path().is_ident("derive")).any(|a| {
            a.parse_args_with(Punctuated::<syn::Path, Token![,]>::parse_terminated)
                .map(|l| l.iter().any(|d| {
                    let last = d.segments.last().map(|s| s.ident.to_string()).unwrap_or_default();
                    !SUPPORTED_DERIVES.contains(&last.as_str())
                }))
                .unwrap_or(false)
        });
        // Rattle erases code behind a false `cfg` before it looks at any other attribute.
        let conditional = self.conditional_depth > 0 || has_cfg(attrs);
        for a in attrs {
            let path = a.path();
            let name = path_string(path);
            if path.is_ident("derive") {
                if let Ok(list) = a.parse_args_with(Punctuated::<syn::Path, Token![,]>::parse_terminated) {
                    for d in list {
                        let last = d.segments.last().map(|s| s.ident.to_string()).unwrap_or_default();
                        if !SUPPORTED_DERIVES.contains(&last.as_str()) {
                            self.push_keyed(RuleId::R008ExternalDerive, d.span(), format!("derive({})", path_string(&d)), last);
                        }
                    }
                }
            } else if path.is_ident("repr") {
                self.check_repr(a, kind);
            } else if path.is_ident("cfg") || path.is_ident("cfg_attr") {
                if meta_tokens(a).contains("target_feature") {
                    self.push(RuleId::R104TargetFeature, a.span(), format!("#[{name}({})]", compact(&meta_tokens(a))));
                }
            } else if !is_known_attribute(path) && !(external_derive && path.segments.len() == 1) && !conditional {
                let last = path.segments.last().map(|s| s.ident.to_string()).unwrap_or_default();
                self.push_keyed(RuleId::R009AttributeMacro, a.span(), format!("#[{name}]"), last);
            }
        }
    }

    fn check_repr(&mut self, a: &Attribute, kind: ItemKind<'_>) {
        let mut reprs: Vec<(String, Option<String>)> = Vec::new();
        let _ = a.parse_nested_meta(|meta| {
            let n = path_string(&meta.path);
            let mut arg = None;
            if meta.input.peek(syn::token::Paren) {
                let content;
                syn::parenthesized!(content in meta.input);
                let t: proc_macro2::TokenStream = content.parse()?;
                arg = Some(t.to_string());
            }
            reprs.push((n, arg));
            Ok(())
        });
        let what = match kind {
            ItemKind::Enum => "an enum",
            ItemKind::Struct(_) => "a struct",
            ItemKind::Other => "an item",
        };
        for (r, arg) in &reprs {
            let ok = match kind {
                ItemKind::Struct(_) => matches!(r.as_str(), "C" | "transparent" | "align"),
                ItemKind::Enum => matches!(
                    r.as_str(),
                    "u8" | "u16" | "u32" | "u64" | "i8" | "i16" | "i32" | "i64" | "usize" | "isize"
                ),
                ItemKind::Other => true,
            };
            if !ok {
                self.push(RuleId::R003Repr, a.span(), format!("repr({r}) on {what}"));
            }
            if r == "align" {
                let n: Option<u64> = arg.as_deref().and_then(|x| x.trim().parse().ok());
                if let Some(n) = n {
                    if !n.is_power_of_two() || n > 4096 {
                        self.push(RuleId::R003Repr, a.span(), format!("repr(align({n})): must be a power of two, up to 4096"));
                    }
                }
            }
        }
        if reprs.iter().any(|(r, _)| r == "transparent") {
            if reprs.len() > 1 {
                self.push(RuleId::R003Repr, a.span(), "repr(transparent) must be the only repr".to_string());
            }
            if let ItemKind::Struct(Some(fields)) = kind {
                let real = fields.iter().filter(|f| !is_zero_sized_marker(&f.ty)).count();
                if real != 1 {
                    self.push(RuleId::R003Repr, a.span(), format!("repr(transparent) with {real} non-marker fields"));
                }
            }
        }
    }

    fn check_abi(&mut self, abi: &syn::Abi, defined_fn: bool) {
        let name = abi.name.as_ref().map(|l| l.value()).unwrap_or_else(|| "C".to_string());
        let bad = if defined_fn { name != "C" && name != "Rust" } else { !ALLOWED_ABIS.contains(&name.as_str()) };
        if bad {
            self.push(RuleId::R012ExternAbi, abi.span(), format!("extern \"{name}\""));
        }
    }

    fn check_path_like(&mut self, segs: &[String], span: Span) {
        let joined = segs.join("::");
        if segs.len() >= 2 && (segs[0] == "core" || segs[0] == "std") && segs[1] == "arch" {
            self.push(RuleId::R005ArchIntrinsics, span, joined.clone());
        }
        if segs.windows(2).any(|w| w[0] == "process" && w[1] == "Command") {
            self.push(RuleId::R015SpawnProcess, span, joined.clone());
        }
        if segs.last().map(|l| l == "catch_unwind" || l == "resume_unwind").unwrap_or(false)
            && segs.iter().any(|s| s == "panic")
        {
            self.push(RuleId::R101CatchUnwind, span, joined);
        }
    }

    fn collect_use(&mut self, prefix: &mut Vec<String>, tree: &syn::UseTree) {
        match tree {
            syn::UseTree::Path(p) => {
                prefix.push(p.ident.to_string());
                self.collect_use(prefix, &p.tree);
                prefix.pop();
            }
            syn::UseTree::Name(n) => {
                let mut v = prefix.clone();
                v.push(n.ident.to_string());
                self.check_path_like(&v, n.span());
            }
            syn::UseTree::Rename(r) => {
                // `use std::default::Default as Fresh;` makes `#[derive(Fresh)]` a built-in derive.
                if SUPPORTED_DERIVES.contains(&r.ident.to_string().as_str()) {
                    self.macro_names.insert(r.rename.to_string());
                }
                let mut v = prefix.clone();
                v.push(r.ident.to_string());
                self.check_path_like(&v, r.span());
            }
            syn::UseTree::Glob(g) => {
                // `use std::arch::x86_64::*;` still pulls in intrinsics.
                let mut v = prefix.clone();
                v.push("*".into());
                self.check_path_like(&v, g.span());
            }
            syn::UseTree::Group(g) => {
                for t in &g.items {
                    self.collect_use(prefix, t);
                }
            }
        }
    }
}

#[derive(Clone, Copy)]
enum ItemKind<'a> {
    Struct(Option<&'a syn::Fields>),
    Enum,
    Other,
}

impl<'ast> Visit<'ast> for Scanner {
    fn visit_item(&mut self, i: &'ast syn::Item) {
        if !self.include_tests {
            let attrs: &[Attribute] = match i {
                syn::Item::Mod(m) => &m.attrs,
                syn::Item::Fn(f) => &f.attrs,
                syn::Item::Impl(x) => &x.attrs,
                _ => &[],
            };
            if Self::is_test_only(attrs) {
                return;
            }
        }
        visit::visit_item(self, i);
    }

    fn visit_item_macro(&mut self, i: &'ast syn::ItemMacro) {
        if i.mac.path.is_ident("macro_rules") {
            if let Some(id) = &i.ident {
                self.macro_names.insert(id.to_string());
            }
        }
        visit::visit_item_macro(self, i);
    }

    fn visit_item_union(&mut self, i: &'ast syn::ItemUnion) {
        self.push(RuleId::R001Union, i.union_token.span, format!("union {}", i.ident));
        self.check_item_attrs(&i.attrs, ItemKind::Other);
        visit::visit_item_union(self, i);
    }

    fn visit_item_static(&mut self, i: &'ast syn::ItemStatic) {
        if matches!(i.mutability, syn::StaticMutability::Mut(_)) {
            self.push(RuleId::R002StaticMut, i.static_token.span, format!("static mut {}", i.ident));
        }
        self.check_item_attrs(&i.attrs, ItemKind::Other);
        visit::visit_item_static(self, i);
    }

    fn visit_item_struct(&mut self, i: &'ast syn::ItemStruct) {
        self.check_item_attrs(&i.attrs, ItemKind::Struct(Some(&i.fields)));
        if !derives(&i.attrs, "Copy") {
            self.linear_names.insert(i.ident.to_string());
            if derives(&i.attrs, "Drop") {
                self.drop_impls.insert(i.ident.to_string());
            }
        }
        visit::visit_item_struct(self, i);
    }

    fn visit_item_enum(&mut self, i: &'ast syn::ItemEnum) {
        self.check_item_attrs(&i.attrs, ItemKind::Enum);
        if !derives(&i.attrs, "Copy") {
            self.linear_names.insert(i.ident.to_string());
            if derives(&i.attrs, "Drop") {
                self.drop_impls.insert(i.ident.to_string());
            }
        }
        visit::visit_item_enum(self, i);
    }

    fn visit_item_fn(&mut self, i: &'ast syn::ItemFn) {
        self.check_item_attrs(&i.attrs, ItemKind::Other);
        self.costs.functions += 1;
        if i.sig.unsafety.is_some() {
            self.costs.unsafe_items += 1;
        }
        if let Some(abi) = &i.sig.abi {
            self.check_abi(abi, true);
        }
        visit::visit_item_fn(self, i);
    }

    fn visit_impl_item_fn(&mut self, i: &'ast syn::ImplItemFn) {
        if !self.include_tests && Self::is_test_only(&i.attrs) {
            return;
        }
        self.check_item_attrs(&i.attrs, ItemKind::Other);
        self.costs.functions += 1;
        if i.sig.unsafety.is_some() {
            self.costs.unsafe_items += 1;
        }
        if let Some(abi) = &i.sig.abi {
            self.check_abi(abi, true);
        }
        visit::visit_impl_item_fn(self, i);
    }

    fn visit_trait_item_fn(&mut self, i: &'ast syn::TraitItemFn) {
        if i.default.is_some() {
            self.costs.functions += 1;
        }
        if i.sig.unsafety.is_some() {
            self.costs.unsafe_items += 1;
        }
        visit::visit_trait_item_fn(self, i);
    }

    fn visit_item_impl(&mut self, i: &'ast syn::ItemImpl) {
        self.check_item_attrs(&i.attrs, ItemKind::Other);
        if i.unsafety.is_some() {
            self.costs.unsafe_items += 1;
        }
        if let Some((_, trait_path, _)) = &i.trait_ {
            if let Type::TraitObject(t) = &*i.self_ty {
                let tr = path_string(trait_path);
                let dyn_ty = compact(&quote::quote!(#t).to_string());
                self.push(RuleId::R014ImplForDyn, i.impl_token.span, format!("impl {tr} for {dyn_ty}"));
            }
            if trait_path.segments.last().map(|s| s.ident == "Drop").unwrap_or(false) {
                if let Type::Path(p) = &*i.self_ty {
                    if let Some(seg) = p.path.segments.last() {
                        self.drop_impls.insert(seg.ident.to_string());
                    }
                }
            }
        }
        visit::visit_item_impl(self, i);
    }

    fn visit_item_trait(&mut self, i: &'ast syn::ItemTrait) {
        self.check_item_attrs(&i.attrs, ItemKind::Other);
        if i.unsafety.is_some() {
            self.costs.unsafe_items += 1;
        }
        visit::visit_item_trait(self, i);
    }

    fn visit_item_mod(&mut self, i: &'ast syn::ItemMod) {
        self.check_item_attrs(&i.attrs, ItemKind::Other);
        let conditional = has_cfg(&i.attrs);
        self.conditional_depth += conditional as usize;
        visit::visit_item_mod(self, i);
        self.conditional_depth -= conditional as usize;
    }

    fn visit_item_foreign_mod(&mut self, i: &'ast syn::ItemForeignMod) {
        self.check_abi(&i.abi, false);
        let n = i.items.len();
        self.push(
            RuleId::R105ForeignCode,
            i.abi.extern_token.span,
            format!("extern block with {n} item{}", if n == 1 { "" } else { "s" }),
        );
        for item in &i.items {
            if let syn::ForeignItem::Static(s) = item {
                self.push(RuleId::R013ExternStatic, s.static_token.span, format!("static {}", s.ident));
            }
        }
        visit::visit_item_foreign_mod(self, i);
    }

    fn visit_type_bare_fn(&mut self, t: &'ast syn::TypeBareFn) {
        if let Some(abi) = &t.abi {
            self.check_abi(abi, false);
        }
        visit::visit_type_bare_fn(self, t);
    }

    fn visit_item_use(&mut self, i: &'ast syn::ItemUse) {
        let mut prefix = Vec::new();
        self.collect_use(&mut prefix, &i.tree);
        visit::visit_item_use(self, i);
    }

    fn visit_expr_path(&mut self, e: &'ast syn::ExprPath) {
        let segs: Vec<String> = e.path.segments.iter().map(|s| s.ident.to_string()).collect();
        self.check_path_like(&segs, e.span());
        visit::visit_expr_path(self, e);
    }

    fn visit_type_path(&mut self, t: &'ast syn::TypePath) {
        let segs: Vec<String> = t.path.segments.iter().map(|s| s.ident.to_string()).collect();
        if segs.len() >= 2 && (segs[0] == "core" || segs[0] == "std") && segs[1] == "arch" {
            self.push(RuleId::R005ArchIntrinsics, t.span(), segs.join("::"));
        }
        visit::visit_type_path(self, t);
    }

    fn visit_macro(&mut self, m: &'ast syn::Macro) {
        let name = m.path.segments.last().map(|s| s.ident.to_string()).unwrap_or_default();
        match name.as_str() {
            "asm" | "global_asm" | "naked_asm" => self.push(RuleId::R004InlineAsm, m.span(), format!("{name}!")),
            "include_bytes" => self.push(RuleId::R006IncludeBytes, m.span(), format!("include_bytes!({})", compact(&m.tokens.to_string()))),
            "env" | "option_env" => self.push(RuleId::R103EnvMacro, m.span(), format!("{name}!({})", compact(&m.tokens.to_string()))),
            "cfg" if m.tokens.to_string().contains("target_feature") => {
                self.push(RuleId::R104TargetFeature, m.span(), format!("cfg!({})", compact(&m.tokens.to_string())))
            }
            n if n.starts_with("is_") && n.ends_with("_feature_detected") => {
                self.push(RuleId::R104TargetFeature, m.span(), format!("{n}!"))
            }
            _ => {}
        }
        // Most macros take expressions (`assert!`, `vec![..]`, `println!`). Count what's inside when they parse.
        if let Ok(args) = m.parse_body_with(Punctuated::<Expr, Token![,]>::parse_terminated) {
            for a in &args {
                self.visit_expr(a);
            }
        }
        visit::visit_macro(self, m);
    }

    fn visit_expr_binary(&mut self, e: &'ast syn::ExprBinary) {
        match e.op {
            BinOp::Add(_) | BinOp::Sub(_) | BinOp::Mul(_) | BinOp::AddAssign(_) | BinOp::SubAssign(_) | BinOp::MulAssign(_) => {
                self.costs.arithmetic += 1
            }
            BinOp::Div(_) | BinOp::Rem(_) | BinOp::DivAssign(_) | BinOp::RemAssign(_) => self.costs.division += 1,
            BinOp::Shl(_) | BinOp::Shr(_) | BinOp::ShlAssign(_) | BinOp::ShrAssign(_) => self.costs.shifts += 1,
            _ => {}
        }
        visit::visit_expr_binary(self, e);
    }

    fn visit_expr_unary(&mut self, e: &'ast syn::ExprUnary) {
        if matches!(e.op, UnOp::Neg(_)) && !matches!(&*e.expr, Expr::Lit(_)) {
            self.costs.arithmetic += 1;
        }
        visit::visit_expr_unary(self, e);
    }

    fn visit_expr_index(&mut self, e: &'ast syn::ExprIndex) {
        if matches!(&*e.index, Expr::Range(_)) {
            self.costs.slicing += 1;
        } else {
            self.costs.indexing += 1;
        }
        visit::visit_expr_index(self, e);
    }

    fn visit_expr_cast(&mut self, e: &'ast syn::ExprCast) {
        self.costs.casts += 1;
        visit::visit_expr_cast(self, e);
    }

    fn visit_expr_unsafe(&mut self, e: &'ast syn::ExprUnsafe) {
        self.costs.unsafe_blocks += 1;
        visit::visit_expr_unsafe(self, e);
    }
}

fn derives(attrs: &[Attribute], name: &str) -> bool {
    attrs.iter().filter(|a| a.path().is_ident("derive")).any(|a| {
        a.parse_args_with(Punctuated::<syn::Path, Token![,]>::parse_terminated)
            .map(|l| l.iter().any(|p| p.segments.last().map(|s| s.ident == name).unwrap_or(false)))
            .unwrap_or(false)
    })
}

/// `()` or `PhantomData<..>`, which `repr(transparent)` allows beside its one real field.
fn is_zero_sized_marker(t: &Type) -> bool {
    match t {
        Type::Tuple(t) => t.elems.is_empty(),
        Type::Path(p) => p.path.segments.last().map(|s| s.ident == "PhantomData").unwrap_or(false),
        _ => false,
    }
}

/// A `cfg` other than `cfg(test)`, outer or inner.
fn has_cfg(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|a| a.path().is_ident("cfg") && meta_tokens(a).trim() != "test")
}

fn is_known_attribute(path: &syn::Path) -> bool {
    let segs: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
    match segs.as_slice() {
        [one] => BUILTIN_ATTRIBUTES.contains(&one.as_str()),
        // Rattle erases any tool's `skip`, e.g. `#[formatter::skip]`.
        [first, rest @ ..] => TOOL_NAMESPACES.contains(&first.as_str()) || rest.iter().any(|s| s == "skip"),
        [] => true,
    }
}

fn meta_tokens(a: &Attribute) -> String {
    match &a.meta {
        syn::Meta::List(l) => l.tokens.to_string(),
        _ => String::new(),
    }
}

fn path_string(p: &syn::Path) -> String {
    p.segments.iter().map(|s| s.ident.to_string()).collect::<Vec<_>>().join("::")
}

/// Shortens token text for display.
fn compact(s: &str) -> String {
    let s = s
        .replace(" :: ", "::")
        .replace(" ,", ",")
        .replace(" (", "(")
        .replace("( ", "(")
        .replace(" )", ")")
        .replace(" !", "!");
    if s.chars().count() > 60 {
        format!("{}…", s.chars().take(57).collect::<String>())
    } else {
        s
    }
}
