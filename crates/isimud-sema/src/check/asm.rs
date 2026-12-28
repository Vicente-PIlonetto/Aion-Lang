//! The built-in function `asm`, which only low-level files have.

use super::Checker;
use crate::hir::{self, Type};
use isimud_ast as ast;
use isimud_diagnostics::{Diagnostic, Span};

const ASM: &str = "asm";
/// The arguments of `asm` that do not name a register.
const OUT: &str = "out";
const CHANGES: &str = "changes";

impl Checker<'_> {
    pub(super) fn is_asm(&self, path: &[ast::Name], callee: &ast::Name) -> bool {
        self.is_low()
            && path.is_empty()
            && callee.text == ASM
            && !self.scope.contains_key(ASM)
            && self.item_named(ASM).is_none()
    }

    /// Checks a call such as `asm::<u8>("in al, dx", out: "al", dx: port)`.
    pub(super) fn asm(
        &mut self,
        result: Option<&ast::TypeRef>,
        args: &[ast::Arg],
        span: Span,
    ) -> Option<(hir::ExprKind, Type)> {
        self.needs_unsafe(span, "`asm`");
        let Some((text, rest)) = args.split_first().filter(|(text, _)| text.name.is_none()) else {
            let help = "write them first, as in `asm(\"hlt\")`";
            self.diagnostics.push(
                Diagnostic::error(span, "`asm` needs the instructions, as a string")
                    .with_help(help),
            );
            return None;
        };
        let text = self.plain_text(&text.value);
        let ty = match result {
            Some(written) => self.value_type(written).filter(|ty| {
                let fits = fits_register(*ty);
                if !fits {
                    self.needs_register(*ty, written.name.span);
                }
                fits
            }),
            None => Some(Type::Void),
        };
        let mut output = None;
        let mut changes = Vec::new();
        let mut inputs: Vec<(String, hir::Expr)> = Vec::new();
        let errors = self.diagnostics.len();
        for arg in rest {
            let Some(name) = &arg.name else {
                self.diagnostics.push(
                    Diagnostic::error(arg.value.span, "each value goes in a register")
                        .with_help("name it, as in `rax: value`"),
                );
                continue;
            };
            match name.text.as_str() {
                OUT => {
                    let register = self.plain_text(&arg.value);
                    if output.is_some() {
                        self.error(name.span, "there is only one result");
                    }
                    output = register.filter(|name| self.is_register(name, arg.value.span));
                }
                CHANGES => {
                    let text = self.plain_text(&arg.value).unwrap_or_default();
                    for register in text.split_whitespace() {
                        if self.is_register(register, arg.value.span) {
                            changes.push(register.to_string());
                        }
                    }
                }
                register => {
                    self.is_register(register, name.span);
                    let same = |known: &str| whole_register(known) == whole_register(register);
                    if let Some((known, _)) = inputs.iter().find(|(known, _)| same(known)) {
                        let message = if known == register {
                            format!("`{register}` already has a value")
                        } else {
                            format!("`{register}` is in the same register as `{known}`")
                        };
                        self.error(name.span, message);
                    }
                    let Some(value) = self.expr(&arg.value, None) else {
                        continue;
                    };
                    if fits_register(value.ty) {
                        inputs.push((register.to_string(), value));
                    } else {
                        self.needs_register(value.ty, value.span);
                    }
                }
            }
        }
        let ty = ty?;
        if self.diagnostics.len() > errors {
            return None;
        }
        if output.is_some() != (ty != Type::Void) {
            self.diagnostics.push(
                Diagnostic::error(span, "a result needs both its type and its register")
                    .with_help("write them as in `asm::<u8>(\"in al, dx\", out: \"al\")`"),
            );
            return None;
        }
        if let Some(output) = &output {
            changes.retain(|register| whole_register(register) != whole_register(output));
        }
        // The rest of the compiler compares names, so a register has only one.
        for change in &mut changes {
            let mut names = inputs.iter().map(|(name, _)| name);
            let known = names.find(|name| whole_register(name) == whole_register(change));
            *change = known.map_or_else(|| whole_register(change), Clone::clone);
        }
        changes.sort();
        changes.dedup();
        let asm = hir::Asm {
            text: text?,
            output,
            inputs,
            changes,
        };
        Some((hir::ExprKind::Asm(asm), ty))
    }

    /// A string that is known while compiling.
    fn plain_text(&mut self, value: &ast::Expr) -> Option<String> {
        if let ast::ExprKind::Str(text) = &value.kind {
            return Some(text.clone());
        }
        self.error(value.span, "this must be a string without values in it");
        None
    }

    fn is_register(&mut self, name: &str, span: Span) -> bool {
        let is_name = !name.is_empty()
            && name
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit());
        if !is_name {
            self.error(span, format!("`{name}` is not the name of a register"));
        }
        is_name
    }

    fn needs_register(&mut self, ty: Type, span: Span) {
        let shown = self.show(ty);
        self.diagnostics.push(
            Diagnostic::error(span, format!("`{shown}` does not go in a register"))
                .with_help("integers of up to 64 bits and pointers do"),
        );
    }
}

/// The name of the whole register that this one is a part of, such as `rax` for `al` and `x0`
/// for `w0`.
fn whole_register(name: &str) -> String {
    let is_number = |text: &str| !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
    if let Some(number) = name.strip_prefix('w').filter(|rest| is_number(rest)) {
        return format!("x{number}");
    }
    if let Some(rest) = name.strip_prefix('r') {
        let number = rest.trim_end_matches(['d', 'w', 'b']);
        if is_number(number) {
            return format!("r{number}");
        }
    }
    let letters = match name {
        "al" | "ah" | "ax" | "eax" => "ax",
        "bl" | "bh" | "bx" | "ebx" => "bx",
        "cl" | "ch" | "cx" | "ecx" => "cx",
        "dl" | "dh" | "dx" | "edx" => "dx",
        "sil" | "si" | "esi" => "si",
        "dil" | "di" | "edi" => "di",
        "bpl" | "bp" | "ebp" => "bp",
        "spl" | "sp" | "esp" if name != "sp" => "sp",
        _ => return name.to_string(),
    };
    format!("r{letters}")
}

#[cfg(test)]
#[test]
fn parts_of_a_register_have_one_name() {
    for (name, whole) in [
        ("al", "rax"),
        ("rax", "rax"),
        ("dil", "rdi"),
        ("r8d", "r8"),
        ("r10", "r10"),
        ("w9", "x9"),
        ("x9", "x9"),
        ("xmm1", "xmm1"),
    ] {
        assert_eq!(whole_register(name), whole);
    }
}

fn fits_register(ty: Type) -> bool {
    match ty {
        Type::Int(int) => int.bits <= 64,
        Type::Pointer(_) | Type::Function(_) => true,
        _ => false,
    }
}
