mod arrays;
mod asm;
mod assert;
mod choices;
mod classes;
mod closures;
mod complete;
mod constants;
mod enums;
mod errors;
mod facts;
mod foreign;
mod generics;
mod given;
mod globals;
mod guests;
mod interfaces;
mod items;
mod lists;
mod maps;
mod memory;
mod methods;
mod objects;
mod owners;
mod pointers;
mod reflection;
mod results;
mod run;
mod shared;
mod structs;
mod templates;
mod text;
mod threads;
mod tuples;
mod uses;

use assert::ASSERT;
use reflection::{BUILD, FIELDS, TYPE_NAME};
use std::collections::{BTreeSet, HashMap, HashSet};
use uses::Meaning;

use crate::hir::{
    self, ArithOp, CompareOp, FunctionId, Guest, IntType, InterfaceId, Local, LocalId, StructId,
    Type,
};
pub use choices::BUILTIN_FUNCTIONS;
use generics::{Generic, GenericId};
use isimud_ast::{self as ast, BinaryOp, UnaryOp};
use isimud_diagnostics::{Diagnostic, Span};
use items::{Item, Names, Signature, Struct};
use lists::EmptyLists;
use results::Body;
use structs::StepRef;
use templates::{Arguments, Template};

pub use assert::{TEST_PREFIX, check_tests, tests};
pub use complete::{Completion, FIELDS_DETAIL, MARKER, complete};
pub use facts::{Facts, Kind, Known, Place, Variable, Version, facts};
pub use text::STRING_METHODS;
pub use uses::{Use, uses};

/// The module of the library that lets a file below the high level use strings.
/// The module with the functions of strings.
pub const STRINGS: &str = "std.string";
const NEEDS_STRINGS: &str = "strings need `import std.string` at this level";
const PRINT: &str = "print";
const PRINTLN: &str = "println";
/// The functions that high-level files have without an import. This module is written in Isimud.
pub const BUILTINS: &str = "std.builtins";
const LEN: &str = "len";
const FIND_TYPE: &str = "find out the type of an `any` with `match`, as in `int as n`";
const QUOTE_CHAR: &str = "a `char` goes between single quotes, as in `'a'`";
const CHAR_AND_TEXT: &str = "text goes between double quotes and a `char` between single ones; \
                             `string(...)` converts a `char`";
const ENUMERATE: &str = "enumerate";
const ZIP: &str = "zip";
const RANGE: &str = "range";
const MAIN: &str = "main";
const SELF: &str = "self";

/// A parsed file and what its imports refer to.
#[derive(Debug, Clone)]
pub struct Module {
    /// Its dotted path, such as `app.math`. No two modules share one.
    pub name: String,
    pub program: ast::Program,
    /// The index of the module each of `program.imports` names, in order.
    pub imports: Vec<usize>,
}

/// Checks a complete program, whose first module has `main`. On failure, returns
/// every error found, each with the index of its module.
pub fn check(modules: &[Module]) -> Result<hir::Program, Vec<(usize, Diagnostic)>> {
    match check_items(modules) {
        (program, errors) if errors.is_empty() && program.main.is_some() => Ok(program),
        (program, errors) if program.main.is_some() => Err(errors),
        (_, mut errors) => {
            let help = if modules[0].program.level == ast::Level::High {
                "add statements outside the functions"
            } else {
                "add `fn main() { }`"
            };
            let error = Diagnostic::error(Span::new(0, 0), "program has no `main` function")
                .with_help(help);
            // After the other errors of the main file.
            let at = errors.partition_point(|(module, _)| *module == 0);
            errors.insert(at, (0, error));
            Err(errors)
        }
    }
}

/// Like `check`, for modules that need no `main` as they are not a program.
pub fn check_library(modules: &[Module]) -> Result<hir::Program, Vec<(usize, Diagnostic)>> {
    let (program, errors) = check_items(modules);
    if errors.is_empty() {
        Ok(program)
    } else {
        Err(errors)
    }
}

/// Returns the program, which may have no `main`, and all other errors in the order of
/// the modules. The program is only complete if there are none.
fn check_items(modules: &[Module]) -> (hir::Program, Vec<(usize, Diagnostic)>) {
    let mut checker = Checker::new(modules);
    let main = checker.items();

    let globals = checker.check_globals();
    let mut functions = checker.check_functions();
    checker.check_failures(&mut functions);
    checker.check_const_functions(&functions);
    if checker.reported.is_empty() {
        let unknown = std::mem::take(&mut checker.unknown_constants);
        checker.reported.extend(unknown);
    }
    let globals = checker.finish_shared(globals, &mut functions);
    if checker.reported.is_empty() {
        // Before, statements with errors are missing.
        checker.check_inits(&functions);
        checker.check_threads(&functions, &globals);
    }

    checker.describe_for_guest();
    let structs = checker.structs.iter().enumerate();
    let structs = structs.map(|(index, found)| hir::Struct {
        is_ordered: checker.is_ordered_tuple(Type::Struct(StructId(index))),
        is_cyclic: checker.is_cyclic(StructId(index)),
        ..found.lower()
    });
    let structs: Vec<_> = structs.collect();
    let left_out = checker.left_out(&functions, &structs);
    let mut errors = checker.reported;
    // Once for each file is enough.
    let mut without_strings = HashSet::new();
    errors.retain(|(module, error)| {
        error.message != NEEDS_STRINGS || without_strings.insert(*module)
    });
    if errors.is_empty() {
        errors.extend(checker.empty_lists.hidden.into_iter().take(1));
    }
    errors.sort_by_key(|(module, _)| *module);
    let program = hir::Program {
        modules: modules.iter().map(|module| module.name.clone()).collect(),
        names_sizes: modules
            .iter()
            .map(|module| module.program.level == ast::Level::Low)
            .collect(),
        keeps_variables: modules
            .iter()
            .map(|module| module.program.level == ast::Level::High)
            .collect(),
        structs,
        lists: checker.lists,
        maps: checker.maps,
        pointers: checker.pointers,
        arrays: checker.arrays,
        views: checker.views,
        syncs: checker.syncs,
        callables: checker.callables,
        globals,
        starts: checker.starts,
        functions,
        left_out,
        main,
        tests: Vec::new(),
        guests: checker.guests,
    };
    (program, errors)
}

#[derive(Clone, Copy)]
enum LocalKind {
    Let,
    Var,
    Param,
    Loop,
    /// Named by a pattern of a `match`.
    Pattern,
    /// The error in the handler of a `try`.
    Error,
    /// The copy of a variable that a function without a name has.
    Copied,
    /// Stands for a field, in a round of `for field in fields(...)`. It has no local.
    Field(reflection::FieldOf),
    /// Outside functions. The local is a pointer to it.
    Global {
        is_mutable: bool,
    },
}

/// What a name means inside the current function.
#[derive(Clone, Copy)]
struct Binding {
    kind: LocalKind,
    /// `None` if the type is unknown because of an error already reported.
    local: Option<(LocalId, Type)>,
    /// Where the file declares it. `None` for what the compiler adds.
    defined: Option<Span>,
}

#[derive(Clone, Copy, PartialEq)]
enum LoopKind {
    Loop,
    Switch,
    /// The block around a loop and its `else`, which a `break` of the loop leaves too.
    WithElse,
}

/// Something that `break` can leave.
struct LoopInfo<'a> {
    kind: LoopKind,
    label: Option<&'a str>,
    /// Whether it has an `else`, and so a `WithElse` around it.
    has_else: bool,
    /// Whether a `break` that can run leaves it.
    has_break: bool,
    /// Whether it has a `continue`.
    has_continue: bool,
    /// Whether any jump leaves it, also to something around it.
    is_left: bool,
    /// Whether the cases of this `switch` are being checked, so that one in them is another.
    is_done: bool,
}

/// What the blocks of an `if` or `match` leave behind.
#[derive(Default)]
struct Branches<'a> {
    /// The variables that got a value in every block whose end can be reached.
    /// `None` if there is no such block.
    variables: Option<HashSet<&'a str>>,
}

impl<'a> Branches<'a> {
    /// Adds a block whose end can be reached.
    fn add(&mut self, variables: HashSet<&'a str>) {
        self.variables = Some(match self.variables.take() {
            Some(mut common) => {
                common.retain(|name| variables.contains(name));
                common
            }
            None => variables,
        });
    }
}

/// A variable outside functions.
struct GlobalInfo<'a> {
    module: usize,
    name: &'a ast::Name,
    is_mutable: bool,
    /// `None` if it is wrong and already reported.
    ty: Option<Type>,
}

/// A variable outside the functions of a medium- or high-level file.
struct Shared<'a> {
    module: usize,
    name: &'a ast::Name,
    is_mutable: bool,
    /// `None` until it is found, or if it is wrong.
    ty: Option<Type>,
}

/// A function that C knows by name.
#[derive(PartialEq)]
struct InC {
    linkage: ast::Linkage,
    params: Vec<Option<Type>>,
    result: Option<Type>,
}

struct Checker<'a> {
    modules: &'a [Module],
    /// The classes of the values of each language that the program uses.
    guests: [Option<StructId>; Guest::ALL.len()],
    /// The index of the module being checked.
    module: usize,
    /// Indexed like `modules`.
    names: Vec<Names<'a>>,
    /// Indexed by `FunctionId`.
    bodies: Vec<Body<'a>>,
    /// Indexed like `bodies`.
    signatures: Vec<Signature>,
    /// Indexed by `GenericId`.
    generics: Vec<Generic<'a>>,
    has_too_many_versions: HashSet<GenericId>,
    /// Indexed by `StructId`.
    structs: Vec<Struct<'a>>,
    /// Indexed by `ListId`.
    lists: Vec<Type>,
    maps: Vec<(Type, Type)>,
    pointers: Vec<Type>,
    arrays: Vec<(Type, u64)>,
    views: Vec<Type>,
    /// The types of handles, as in `hir::Program`.
    syncs: Vec<(hir::SyncKind, Type)>,
    callables: Vec<(Vec<Type>, Type)>,
    closures: closures::Closures<'a>,
    globals: Vec<GlobalInfo<'a>>,
    /// They come after `globals` in the checked program.
    shared: Vec<Shared<'a>>,
    /// The functions that give them their first values, apart from `main`.
    starts: Vec<FunctionId>,
    /// The functions that C knows by name.
    in_c: HashMap<&'a str, InC>,
    /// Whether the types of all fields are known.
    has_fields: bool,
    /// What pointers in fields lead to, to check once all fields are known, with the module
    /// and place.
    unchecked_pointers: Vec<(usize, Span, Type)>,
    /// The same for types that cannot hold owners.
    unchecked_holders: Vec<(usize, Span, Type)>,
    /// Whether anything in the program has the type of an owner or loan.
    has_owners: bool,
    /// Whether the next type to resolve is of a parameter or variable, which can be a loan.
    can_be_loan: bool,
    /// Whether the current statement is in an `unsafe` block.
    in_unsafe: bool,
    /// The methods of each struct and enum, by its module and name.
    methods: HashMap<(usize, &'a str), HashMap<&'a str, Item>>,
    /// The constants of each type, in the same way.
    constants: HashMap<objects::OwnerKey<'a>, Vec<constants::Constant<'a>>>,
    /// Whether what was checked needs a constant whose value is not known yet.
    misses_constant: bool,
    /// Whether something wrong was left out of what was checked. The error can be elsewhere, as
    /// where a constant that it uses is declared.
    leaves_out: bool,
    /// The constants whose value cannot be found because of an error elsewhere.
    unknown_constants: Vec<(usize, Diagnostic)>,
    /// The functions that ran while compiling, and those being checked for that.
    known_functions: HashMap<FunctionId, std::rc::Rc<hir::Function>>,
    open_functions: Vec<FunctionId>,
    /// How far the constant whose value is being found has come.
    steps: u64,
    calls: usize,
    /// The type that declares the function being checked.
    owner: Option<objects::OwnerKey<'a>>,
    /// The values before the `.` of calls of methods, already checked, innermost last.
    receivers: Vec<hir::Expr>,
    /// The struct of each tuple of types that the program uses.
    tuples: HashMap<Vec<Type>, StructId>,
    /// What the `Unpack` being checked takes apart.
    unpacked: Option<tuples::Unpacked>,
    /// The class that each one extends, in the same way.
    bases: HashMap<objects::OwnerKey<'a>, classes::Base<'a>>,
    /// The methods that another class replaces, by the class that declares them and their name.
    is_replaced: HashSet<(objects::OwnerKey<'a>, &'a str)>,
    /// Indexed by `InterfaceId`.
    interfaces: Vec<interfaces::Interface<'a>>,
    /// The methods of interfaces that take types.
    interface_methods: HashSet<GenericId>,
    /// Versions whose types have to be checked once all interfaces are known, with the module
    /// and place.
    unchecked_bounds: Vec<(usize, Span, templates::TemplateId, Vec<Type>)>,
    /// The versions whose types are being checked, as a bound can name what it is for.
    open_bounds: Vec<(templates::TemplateId, Vec<Type>)>,
    /// The functions that stand for the methods of interfaces.
    dispatchers: HashMap<FunctionId, InterfaceId>,
    /// The types whose values became values of an interface.
    boxed_types: BTreeSet<(InterfaceId, usize)>,
    /// For each method that another class replaces, the function that finds out which to call.
    replaced: HashMap<FunctionId, FunctionId>,
    /// For each of those functions, the class and its own method.
    choosers: HashMap<FunctionId, (StructId, FunctionId)>,
    /// Structs and enums that take types.
    templates: Vec<Template<'a>>,
    /// The versions of those whose fields are not known yet.
    unresolved: Vec<StructId>,
    /// What the names of types mean in what takes them.
    type_arguments: Arguments<'a>,
    /// As in `Body`, for the function that is being checked.
    shares_fields: bool,
    /// The errors of modules already visited.
    reported: Vec<(usize, Diagnostic)>,
    /// The errors of the current module.
    diagnostics: Vec<Diagnostic>,

    // State of the function being checked.
    /// Every visible variable.
    scope: HashMap<&'a str, Binding>,
    /// What the names of variables outside the function mean where it has none of its own.
    outside: HashMap<&'a str, Binding>,
    /// Whether the type of one of those is not known yet.
    misses_shared: bool,
    /// Whether the types that are not known yet never will be.
    ignores_shared: bool,
    /// Whether this is what a file has outside its functions.
    is_script: bool,
    /// The names added to `scope` in the blocks around the current statement, in
    /// order. Some may have left it already.
    declared: Vec<&'a str>,
    /// In high-level files, every variable that got a value so far, even where it
    /// is out of scope. It keeps its type in the whole function.
    known: HashMap<&'a str, Option<(LocalId, Type)>>,
    locals: Vec<Local>,
    function: &'a str,
    result: Option<Type>,
    /// `None` for a function whose parameters have no types yet.
    current: Option<FunctionId>,
    /// Whether the current function leaves out its result type.
    is_inferred: bool,
    /// Whether the current function has no name.
    is_closure: bool,
    /// Whether the current function has a `return` with a value.
    returns_value: bool,
    /// Whether it leaves out its result type and has a `return null`.
    returns_null: bool,
    /// The functions whose result the current one uses before it is known.
    waits_for: Vec<FunctionId>,
    /// Whether to report such uses, as they can never be resolved.
    reports_cycles: bool,
    /// Whether the text about to be checked is printed, which builds no string.
    prints_text: bool,
    /// Whether a `return` can decide the result type though one before it could not.
    decides_late: bool,
    /// Whether the type of a `return` before this point is unknown.
    skipped_return: bool,
    /// What `break` and `continue` can leave around the current statement, innermost last.
    loops: Vec<LoopInfo<'a>>,
    /// The label in front of the loop or `switch` that is checked next.
    label: Option<&'a str>,
    /// Whether that loop has an `else`.
    has_else: bool,
    /// The keyword of the innermost `finally` or `defer` around the current statement.
    last_keyword: Option<&'static str>,
    /// Whether the current function has a `finally`.
    has_finally: bool,
    /// Whether any path leads to the current statement.
    reachable: bool,
    empty_lists: EmptyLists,
    /// In high-level files, the variables without a written type that something gives `null`,
    /// with the class of their other values. By the names that `name_in_round` gives.
    nullable: HashMap<String, StructId>,
    /// Whether one was added since the body was last checked.
    found_nullable: bool,
    /// The variables whose type comes from their first value.
    untyped: HashSet<String>,
    /// The rounds of `for field in fields(...)` around the current statement.
    rounds: Vec<reflection::Round<'a>>,
    /// For each variable with the text of an error, the one with the error itself.
    errors: Vec<(LocalId, LocalId)>,
    /// What could stand in place of `MARKER`, if that is asked for.
    completions: Option<Vec<Completion>>,
    /// What the names mean, if that is asked for.
    uses: Option<uses::Uses<'a>>,
    /// What the main file leaves out, if that is asked for.
    finding: Option<facts::Finding<'a>>,
    /// Where the variables of a high-level function get their first value.
    firsts: HashMap<&'a str, Span>,
}

/// Checks what runs in each round of a loop.
type Rounds<'r, 'a> = &'r mut dyn FnMut(&mut Checker<'a>) -> Vec<hir::Stmt>;

impl<'a> Checker<'a> {
    fn new(modules: &'a [Module]) -> Self {
        Checker {
            guests: [None; Guest::ALL.len()],
            modules,
            module: 0,
            names: modules.iter().map(|_| Names::default()).collect(),
            bodies: Vec::new(),
            signatures: Vec::new(),
            generics: Vec::new(),
            has_too_many_versions: HashSet::new(),
            structs: Vec::new(),
            lists: Vec::new(),
            maps: Vec::new(),
            pointers: Vec::new(),
            arrays: Vec::new(),
            views: Vec::new(),
            syncs: Vec::new(),
            callables: Vec::new(),
            closures: closures::Closures::default(),
            globals: Vec::new(),
            shared: Vec::new(),
            starts: Vec::new(),
            in_c: HashMap::new(),
            has_fields: false,
            unchecked_pointers: Vec::new(),
            unchecked_holders: Vec::new(),
            has_owners: false,
            can_be_loan: false,
            in_unsafe: false,
            methods: HashMap::new(),
            constants: HashMap::new(),
            misses_constant: false,
            leaves_out: false,
            unknown_constants: Vec::new(),
            known_functions: HashMap::new(),
            open_functions: Vec::new(),
            steps: 0,
            calls: 0,
            owner: None,
            receivers: Vec::new(),
            tuples: HashMap::new(),
            unpacked: None,
            bases: HashMap::new(),
            is_replaced: HashSet::new(),
            interface_methods: HashSet::new(),
            unchecked_bounds: Vec::new(),
            open_bounds: Vec::new(),
            interfaces: Vec::new(),
            dispatchers: HashMap::new(),
            boxed_types: BTreeSet::new(),
            replaced: HashMap::new(),
            choosers: HashMap::new(),
            templates: Vec::new(),
            unresolved: Vec::new(),
            type_arguments: Vec::new(),
            shares_fields: false,
            empty_lists: EmptyLists::default(),
            nullable: HashMap::new(),
            found_nullable: false,
            untyped: HashSet::new(),
            rounds: Vec::new(),
            errors: Vec::new(),
            reported: Vec::new(),
            diagnostics: Vec::new(),
            scope: HashMap::new(),
            outside: HashMap::new(),
            misses_shared: false,
            ignores_shared: false,
            is_script: false,
            declared: Vec::new(),
            known: HashMap::new(),
            locals: Vec::new(),
            function: "",
            result: None,
            current: None,
            is_inferred: false,
            is_closure: false,
            returns_value: false,
            returns_null: false,
            waits_for: Vec::new(),
            reports_cycles: false,
            prints_text: false,
            decides_late: false,
            skipped_return: false,
            loops: Vec::new(),
            label: None,
            has_else: false,
            last_keyword: None,
            has_finally: false,
            reachable: true,
            completions: None,
            uses: None,
            finding: None,
            firsts: HashMap::new(),
        }
    }

    fn error(&mut self, span: Span, message: impl Into<String>) {
        self.diagnostics.push(Diagnostic::error(span, message));
    }

    fn for_each_module(&mut self, mut visit: impl FnMut(&mut Self, &'a Module)) {
        for (index, module) in self.modules.iter().enumerate() {
            self.module = index;
            visit(self, module);
            let errors = self.diagnostics.drain(..);
            self.reported.extend(errors.map(|error| (index, error)));
        }
    }

    fn is_high(&self) -> bool {
        self.modules[self.module].program.level == ast::Level::High
    }

    fn is_low(&self) -> bool {
        self.modules[self.module].program.level == ast::Level::Low
    }

    /// The type of a whole number that nothing else decides: at the low level the one
    /// of Rust and C.
    fn default_int(&self) -> Type {
        if self.is_low() {
            Type::signed(32)
        } else {
            Type::INT
        }
    }

    /// Notes that a file names, keeps, builds or compares strings, which needs their
    /// library below the high level. Printing, throwing and passing on do not.
    fn uses_string(&mut self, span: Span) {
        let module = &self.modules[self.module];
        let is_allowed = self.is_high()
            || module.name.starts_with("std.")
            // What takes types can get strings from files that import it.
            || (self.type_arguments.iter()).any(|(_, ty)| ty.is_some_and(|ty| self.has_strings(ty)))
            || module
                .imports
                .iter()
                .any(|import| self.modules[*import].name == STRINGS);
        if !is_allowed {
            self.diagnostics.push(
                Diagnostic::error(span, NEEDS_STRINGS)
                    .with_help("without it, text can only be printed, thrown or passed on"),
            );
        }
    }

    fn is_function(&self, name: &str) -> bool {
        is_print(name)
            || matches!(
                self.item_named(name),
                Some(Item::Function(_) | Item::Generic(_) | Item::Memory(..))
            )
    }

    /// A type that every file has, by its name. At the high level, `char` is a name like any other.
    fn basic_type(&self, name: &str) -> Option<Type> {
        Type::from_name(name).filter(|ty| *ty != Type::Char || !self.is_high())
    }

    fn is_type(&self, name: &str) -> bool {
        self.basic_type(name).is_some()
            || matches!(
                self.item_named(name),
                Some(Item::Struct(_) | Item::Template(_) | Item::Interface(_))
            )
    }

    /// Checks a body. `id` is `None` for one whose parameters have no types yet.
    fn function(
        &mut self,
        body: Body<'a>,
        id: Option<FunctionId>,
        signature: &Signature,
    ) -> hir::Function {
        self.empty_lists.forget();
        self.nullable.clear();
        let errors = self.diagnostics.len();
        let waits = self.waits_for.len();
        loop {
            let function = self.function_once(body, id, signature);
            // Each time finds the type of at least one more variable.
            let found = std::mem::take(&mut self.found_nullable);
            if !self.found_lists() && !found {
                return function;
            }
            // Forget all that depended on what was not known.
            self.diagnostics.truncate(errors);
            self.waits_for.truncate(waits);
            if let Some(id) = id {
                self.signatures[id.0] = signature.clone();
            }
        }
    }

    fn function_once(
        &mut self,
        body: Body<'a>,
        id: Option<FunctionId>,
        signature: &Signature,
    ) -> hir::Function {
        let function = body.function;
        self.module = body.module;
        self.current = id;
        self.forget_found(id);
        if let Some(interface) = id.and_then(|id| self.dispatchers.get(&id)) {
            let made = self.dispatcher(function, *interface, signature);
            let version = body.version.map(|(_, number)| number);
            return hir::Function { version, ..made };
        }
        if let Some(&(class, own)) = id.and_then(|id| self.choosers.get(&id)) {
            let made = self.chooser(function, class, own);
            let version = body.version.map(|(_, number)| number);
            return hir::Function { version, ..made };
        }
        if let Some(callable) = id.and_then(|id| self.closures.calls(id)) {
            return self.closure_caller(callable, function);
        }
        let closure = id.and_then(|id| self.closures.body(id)).cloned();
        let owner = function.owner.as_ref();
        self.owner = match &closure {
            Some(closure) => closure.owner,
            None => owner.map(|owner| (body.module, owner.text.as_str())),
        };
        self.scope.clear();
        self.outside.clear();
        self.is_script = function.is_script;
        self.declared.clear();
        self.known.clear();
        self.firsts.clear();
        if let Some(uses) = &mut self.uses {
            uses.function = id;
        }
        self.untyped.clear();
        self.locals.clear();
        self.errors.clear();
        self.function = &function.name.text;
        let copies = closure.as_ref().map_or(0, |closure| closure.copies.len());
        for copy in closure.iter().flat_map(|closure| &closure.copies) {
            self.declare_copy(copy);
        }
        for (param, ty) in function.params.iter().zip(&signature.params[copies..]) {
            // Like in Python, parameters are variables in high-level files.
            let is_self = param.name.text == SELF;
            let kind = if self.is_high() && !is_self {
                LocalKind::Var
            } else {
                LocalKind::Param
            };
            self.declare(&param.name, kind, *ty);
        }
        self.add_globals();
        self.add_shared(function);

        self.function = &function.name.text;
        self.result = signature.result;
        self.current = id;
        self.is_inferred = match closure {
            Some(_) => signature.is_pending,
            None => self.is_high() && function.result.is_none() && !function.is_script,
        };
        self.is_closure = closure.is_some();
        self.returns_value = false;
        self.returns_null = false;
        self.skipped_return = false;
        self.has_finally = false;
        self.in_unsafe = function.is_unsafe;

        let errors = self.diagnostics.len();
        let (statements, completes) = self.block(&function.body);
        self.finish_result(function);
        let result = self.result.unwrap_or(Type::Void);
        let is_foreign = matches!(function.linkage, ast::Linkage::Foreign { .. });
        let has_body = !function.is_native
            && !function.is_abstract
            && !is_foreign
            && !self.is_dispatcher(function);
        if result != Type::Void && completes && has_body {
            let name = self.function;
            let result = self.show(result);
            let message = if name.is_empty() {
                format!("this function can end without returning `{result}`")
            } else {
                format!("function `{name}` can end without returning `{result}`")
            };
            self.error(function.body.close, message);
        }
        if self.diagnostics.len() == errors {
            for (local, span) in given::uses_without_value(&statements) {
                let name = &self.locals[local.0].name;
                let message = format!("`{name}` may not have a value yet");
                self.diagnostics
                    .push(Diagnostic::error(span, message).with_help(
                        "give it one where it is declared, or on every way that leads here",
                    ));
            }
        }
        if self.diagnostics.len() == errors {
            self.check_moves(&statements);
        }
        let kept_result = (self.has_finally && result != Type::Void).then(|| self.hidden(result));
        hir::Function {
            module: self.module,
            name: match &function.owner {
                _ if closure.is_some() => self.closures.symbol(id),
                Some(owner) => format!("{}.{}", owner.text, function.name.text),
                None => function.name.text.clone(),
            },
            version: body.version.map(|(_, number)| number),
            kept_result,
            name_span: function.name.span,
            locals: std::mem::take(&mut self.locals),
            param_count: copies + function.params.len(),
            result,
            throws: function.throws,
            is_native: function.is_native,
            linkage: function.linkage,
            section: function
                .section
                .as_ref()
                .map(|section| section.name.clone()),
            is_exported: function.is_public && function.linkage == ast::Linkage::C,
            body: if function.is_abstract {
                interfaces::never()
            } else {
                statements
            },
        }
    }

    // Statements

    /// Checks a block in its own scope. Also returns whether running it can
    /// reach its end.
    fn block(&mut self, block: &'a ast::Block) -> (Vec<hir::Stmt>, bool) {
        let (statements, completes, _) = self.block_and_variables(block);
        (statements, completes)
    }

    /// Like `block`, and also returns the variables that have a value at its end
    /// but are not visible before it.
    fn block_and_variables(
        &mut self,
        block: &'a ast::Block,
    ) -> (Vec<hir::Stmt>, bool, HashSet<&'a str>) {
        let mut statements = Vec::new();
        let mut completes = true;
        let outer = self.declared.len();
        let block_reachable = self.reachable;
        // For each `defer`, the statements before it and its own.
        let mut deferred = Vec::new();
        for statement in &block.statements {
            self.reachable = block_reachable && completes;
            if let ast::Stmt::Defer(last) = statement {
                let (last, last_completes, _) = self.last_block(last, "defer");
                deferred.push((std::mem::take(&mut statements), last));
                completes &= last_completes;
                continue;
            }
            statements.extend(start_of(statement).map(hir::Stmt::At));
            let (checked, statement_completes) = self.statement(statement);
            // Failed statements are dropped, which is safe because each one
            // left a diagnostic and so no program is returned.
            statements.extend(checked);
            completes &= statement_completes;
        }
        for (before, last) in deferred.into_iter().rev() {
            let body = std::mem::replace(&mut statements, before);
            let error = self.hidden(Type::Error);
            statements.push(hir::Stmt::Finally { body, error, last });
        }
        self.reachable = block_reachable;
        let mut variables = HashSet::new();
        for name in self.declared.split_off(outer) {
            if self.leave(name) {
                variables.insert(name);
            }
        }
        (statements, completes, variables)
    }

    /// Checks one of the blocks of an `if` or `match`, of which one runs.
    fn branch(&mut self, block: &'a ast::Block, branches: &mut Branches<'a>) -> Vec<hir::Stmt> {
        let (statements, completes, variables) = self.block_and_variables(block);
        if completes {
            branches.add(variables);
        }
        statements
    }

    /// In high-level files, a variable stays after an `if` or `match` if every
    /// path through it gave it a value. Returns whether there is such a path.
    fn join(&mut self, branches: Branches<'a>) -> bool {
        let Some(variables) = branches.variables else {
            return false;
        };
        if self.is_high() {
            for name in variables {
                if let Some(local) = self.known.get(name).copied() {
                    let binding = Binding {
                        kind: LocalKind::Var,
                        local,
                        defined: self.firsts.get(name).copied(),
                    };
                    self.scope.insert(name, binding);
                    self.declared.push(name);
                }
            }
        }
        true
    }

    /// Checks a statement. Also returns whether running it can continue with
    /// the statement after it, which is known even if the check fails.
    fn statement(&mut self, statement: &'a ast::Stmt) -> (Option<hir::Stmt>, bool) {
        let has_blocks = matches!(
            statement,
            ast::Stmt::If { .. }
                | ast::Stmt::While { .. }
                | ast::Stmt::Loop { .. }
                | ast::Stmt::DoWhile { .. }
                | ast::Stmt::LoopElse { .. }
                | ast::Stmt::For { .. }
                | ast::Stmt::ForEach { .. }
                | ast::Stmt::ForSteps { .. }
                | ast::Stmt::Match { .. }
                | ast::Stmt::Try { .. }
                | ast::Stmt::Lock { .. }
                | ast::Stmt::Unsafe(_)
        );
        let first = self.locals.len();
        let (checked, completes) = self.any_statement(statement);
        self.leaves_out |= checked.is_none();
        match (checked, self.release_from(first)) {
            (Some(checked), Some(release)) if has_blocks => {
                (Some(hir::Stmt::Block(vec![checked, release])), completes)
            }
            (checked, _) => (checked, completes),
        }
    }

    /// Releases the variables declared since there were `first`, whose block ended. In
    /// high-level files they last as long as the function, like in Python.
    fn release_from(&self, first: usize) -> Option<hir::Stmt> {
        let declared = first..self.locals.len();
        (!self.is_high() && !declared.is_empty()).then_some(hir::Stmt::Release(declared))
    }

    fn any_statement(&mut self, statement: &'a ast::Stmt) -> (Option<hir::Stmt>, bool) {
        match statement {
            ast::Stmt::Return { span, .. } => {
                if let Some(keyword) = self.last_keyword {
                    self.error(*span, format!("`return` cannot leave a `{keyword}`"));
                }
                (self.simple_statement(statement), false)
            }
            ast::Stmt::If {
                branches,
                otherwise,
            } => {
                let mut paths = Branches::default();
                let mut checked = Vec::new();
                for branch in branches {
                    let condition = self.condition(&branch.condition);
                    let body = self.branch(&branch.body, &mut paths);
                    checked.extend(condition.map(|condition| (condition, body)));
                }
                let otherwise = match otherwise {
                    Some(block) => self.branch(block, &mut paths),
                    None => {
                        paths.add(HashSet::new());
                        Vec::new()
                    }
                };
                let statement = hir::Stmt::If {
                    branches: checked,
                    otherwise,
                };
                (Some(statement), self.join(paths))
            }
            ast::Stmt::While { condition, body } => {
                if matches!(condition.kind, ast::ExprKind::Bool(true)) {
                    return self.endless(body);
                }
                let condition = self.condition(condition);
                let (body, _) = self.loop_body(body);
                let statement = condition.map(|condition| hir::Stmt::Loop {
                    condition: Some(condition),
                    body,
                    step: Vec::new(),
                });
                (statement, true)
            }
            ast::Stmt::Loop { body } => self.endless(body),
            ast::Stmt::DoWhile { body, condition } => self.do_while(body, condition),
            ast::Stmt::Labeled { label, statement } => {
                let text = label.text.as_str();
                if self.loops.iter().any(|outer| outer.label == Some(text)) {
                    let message = format!("`{text}` is already the name of a loop around this");
                    self.error(label.span, message);
                }
                self.label = Some(text);
                let checked = self.statement(statement);
                self.label = None;
                checked
            }
            ast::Stmt::LoopElse {
                statement,
                otherwise,
            } => self.loop_else(statement, otherwise),
            ast::Stmt::For {
                name,
                start,
                end,
                inclusive,
                body,
            } => {
                let mut rounds = |checker: &mut Self| checker.loop_body(body).0;
                let statement = self.count(name, (start, end), *inclusive, &mut rounds);
                // The range may be empty.
                (statement, true)
            }
            ast::Stmt::ForEach {
                name,
                second: Some(second),
                list,
                body,
            } => {
                let mut rounds = |checker: &mut Self| checker.loop_body(body).0;
                (self.for_pairs((name, second), list, &mut rounds), true)
            }
            ast::Stmt::ForEach {
                name, list, body, ..
            } => {
                let mut rounds = |checker: &mut Self| checker.loop_body(body).0;
                let statement = match self.fields_call(list) {
                    Some(args) => self.for_fields(name, args, list.span, &mut rounds),
                    None => self.for_each(name, list, &mut rounds),
                };
                (statement, true)
            }
            ast::Stmt::ForSteps {
                first,
                condition,
                step,
                body,
            } => self.for_as_in_c(first, condition.as_ref(), step, body),
            ast::Stmt::Match {
                subject,
                cases,
                otherwise,
                is_switch: false,
            } => self.match_statement(subject, cases, otherwise.as_ref()),
            ast::Stmt::Match {
                subject,
                cases,
                otherwise,
                is_switch: true,
            } => self.switch_statement(subject, cases, otherwise.as_ref()),
            ast::Stmt::Throw { span, error } => {
                let span = span.to(error.span);
                (self.throw(error, span), false)
            }
            ast::Stmt::Try {
                body,
                handlers,
                last,
            } => self.try_statement(body, handlers, last.as_ref()),
            ast::Stmt::Break(span, label) => {
                let depth = self.jump("break", *span, label.as_ref());
                (depth.map(hir::Stmt::Break), false)
            }
            ast::Stmt::Continue(span, label) => {
                let depth = self.jump("continue", *span, label.as_ref());
                (depth.map(hir::Stmt::Continue), false)
            }
            ast::Stmt::Unsafe(block) => {
                let outside = std::mem::replace(&mut self.in_unsafe, true);
                let (statements, completes) = self.block(block);
                self.in_unsafe = outside;
                (Some(hir::Stmt::Block(statements)), completes)
            }
            ast::Stmt::Lock { name, shared, body } => self.lock_statement(name, shared, body),
            // Only the block around it knows what comes before.
            ast::Stmt::Defer(_) => unreachable!("handled with the block it is in"),
            ast::Stmt::Let { .. }
            | ast::Stmt::Declare { .. }
            | ast::Stmt::Assign { .. }
            | ast::Stmt::Global(_)
            | ast::Stmt::Together(_)
            | ast::Stmt::Unpack { .. }
            | ast::Stmt::Expr(_) => (self.simple_statement(statement), true),
        }
    }

    /// Checks `for i = 0; i < 10; i += 1`. Also returns whether it can end.
    fn for_as_in_c(
        &mut self,
        first: &'a [ast::Stmt],
        condition: Option<&'a ast::Expr>,
        step: &'a [ast::Stmt],
        body: &'a ast::Block,
    ) -> (Option<hir::Stmt>, bool) {
        let outer = self.declared.len();
        let mut statements = Vec::new();
        for statement in first {
            // In high-level files, giving a value declares.
            if let (false, ast::Stmt::Assign { target, .. }) = (self.is_high(), statement) {
                let name = &target.variable;
                if !self.scope.contains_key(name.text.as_str()) {
                    let text = &name.text;
                    let ty = if self.is_low() { "i32" } else { "int" };
                    self.diagnostics.push(
                        Diagnostic::error(name.span, format!("unknown name `{text}`")).with_help(
                            format!("declare it here, as in `for {text}: {ty} = 0; ...`"),
                        ),
                    );
                    self.declare(name, LocalKind::Var, None);
                    continue;
                }
            }
            statements.extend(self.simple_statement(statement));
        }
        let is_endless = condition.is_none();
        let condition = condition.map(|condition| self.condition(condition));
        let (body, has_break) = self.loop_body(body);
        let step = step.iter();
        let step = step.filter_map(|statement| self.simple_statement(statement));
        let step = step.collect();
        for name in self.declared.split_off(outer) {
            self.leave(name);
        }
        let completes = !is_endless || has_break;
        let condition = match condition {
            Some(None) => return (None, completes),
            Some(condition) => condition,
            None => None,
        };
        statements.push(hir::Stmt::Loop {
            condition,
            body,
            step,
        });
        (Some(hir::Stmt::Block(statements)), completes)
    }

    /// Checks a `for` over the numbers from one to another.
    pub(super) fn count(
        &mut self,
        name: &'a ast::Name,
        (start, end): (&ast::Expr, &ast::Expr),
        inclusive: bool,
        body: Rounds<'_, 'a>,
    ) -> Option<hir::Stmt> {
        let (start, end) = self.bounds(start, end);
        let ty = start.as_ref().map(|start| start.ty);
        let is_new = !self.is_declared(&name.text);
        let variable = self.declare(name, LocalKind::Loop, ty);
        let body = body(self);
        if is_new {
            self.leave(name.text.as_str());
        }
        let parts = variable.zip(start.zip(end));
        parts.map(|(variable, (start, end))| hir::Stmt::For {
            variable,
            start,
            end,
            inclusive,
            body,
        })
    }

    /// Checks the ends of a range, which get the same type.
    pub(super) fn bounds(
        &mut self,
        start: &ast::Expr,
        end: &ast::Expr,
    ) -> (Option<hir::Expr>, Option<hir::Expr>) {
        let start_is_literal = literal_type(start, self.is_high()).is_some();
        let (mut start, end) = self.operands(start, end, None);
        if start_is_literal
            && end
                .as_ref()
                .is_some_and(|end| matches!(end.ty, Type::Float(_)))
        {
            // The literal only followed the type of the end, which is
            // where the mistake is.
            start = None;
        }
        let start = self.integer(start);
        let ty = start.as_ref().map(|start| start.ty);
        let end = match ty {
            Some(_) => self.expect(end, ty),
            None => self.integer(end),
        };
        (start, end)
    }

    /// Why there is no loop for a `break` or `continue`.
    fn outside_of_loops(&self) -> String {
        match self.last_keyword {
            Some(keyword) => format!("cannot leave a `{keyword}`"),
            None => "outside of a loop".to_string(),
        }
    }

    /// Finds what a `break` or `continue` leaves. Returns how many loops are inside of it.
    fn jump(&mut self, keyword: &str, span: Span, label: Option<&ast::Name>) -> Option<usize> {
        let is_break = keyword == "break";
        let target = self.loops.iter().rposition(|outer| match label {
            Some(label) => outer.label == Some(label.text.as_str()),
            None => outer.kind == LoopKind::Loop || is_break && outer.kind == LoopKind::Switch,
        });
        let Some(target) = target else {
            match label {
                Some(label) => {
                    let message = format!("no loop around this is called `{}`", label.text);
                    self.diagnostics
                        .push(Diagnostic::error(label.span, message).with_help(format!(
                            "write the name before the loop, as in `{}: for ...`",
                            label.text
                        )));
                }
                None => {
                    let problem = self.outside_of_loops();
                    self.error(span, format!("`{keyword}` {problem}"));
                }
            }
            return None;
        };
        let found = &mut self.loops[target];
        if !is_break && found.kind == LoopKind::Switch {
            self.error(
                span,
                "`continue` needs a loop, and this is the name of a `switch`",
            );
            return None;
        }
        found.has_continue |= !is_break;
        found.has_break |= is_break && self.reachable;
        let mut outermost = target;
        if is_break && found.has_else {
            outermost -= 1;
            self.loops[outermost].has_break |= self.reachable;
        }
        for left in &mut self.loops[outermost..] {
            left.is_left = true;
        }
        Some(self.loops.len() - 1 - outermost)
    }

    fn enter(&mut self, kind: LoopKind) {
        let takes_else = kind == LoopKind::Loop;
        self.loops.push(LoopInfo {
            kind,
            label: if kind == LoopKind::WithElse {
                None
            } else {
                self.label.take()
            },
            has_else: takes_else && std::mem::take(&mut self.has_else),
            has_break: false,
            has_continue: false,
            is_left: false,
            is_done: false,
        });
    }

    /// Checks a loop and its `else`. Both are in a loop that runs once, which a `break` leaves.
    fn loop_else(
        &mut self,
        statement: &'a ast::Stmt,
        otherwise: &'a ast::Block,
    ) -> (Option<hir::Stmt>, bool) {
        self.enter(LoopKind::WithElse);
        self.has_else = true;
        let (checked, _) = self.statement(statement);
        self.has_else = false;
        let (last, completes) = self.block(otherwise);
        let has_break = self.loops.pop().is_some_and(|around| around.has_break);
        let statement = checked.map(|checked| {
            let mut body = vec![checked];
            body.extend(last);
            once(body, completes)
        });
        (statement, completes || has_break)
    }

    /// Checks `do { } while condition`.
    fn do_while(
        &mut self,
        body: &'a ast::Block,
        condition: &'a ast::Expr,
    ) -> (Option<hir::Stmt>, bool) {
        self.enter(LoopKind::Loop);
        let first = self.locals.len();
        let (mut body, completes, variables) = self.block_and_variables(body);
        if let Some(release) = self.release_from(first) {
            body.insert(0, release.clone());
            body.push(release);
        }
        let has_continue = self.loops.last().is_some_and(|info| info.has_continue);
        let has_break = self.loops.last().is_some_and(|info| info.has_break);
        // In high-level files, the condition can use what every round gives a value.
        let outer = self.declared.len();
        if completes && !has_continue {
            let mut always = Branches::default();
            always.add(variables);
            self.join(always);
        }
        let is_endless = matches!(condition.kind, ast::ExprKind::Bool(true));
        let checked = self.condition(condition);
        self.loops.pop();
        if has_break {
            for name in self.declared.split_off(outer) {
                self.leave(name);
            }
        }
        let statement = checked.map(|checked| {
            let is_over = hir::Expr {
                span: checked.span,
                ty: Type::Bool,
                kind: hir::ExprKind::Not(Box::new(checked)),
            };
            hir::Stmt::Loop {
                condition: None,
                body,
                step: vec![hir::Stmt::If {
                    branches: vec![(is_over, vec![hir::Stmt::Break(0)])],
                    otherwise: Vec::new(),
                }],
            }
        });
        let reaches_condition = completes || has_continue;
        (statement, has_break || reaches_condition && !is_endless)
    }

    /// Checks a `switch`. Values that no case is for skip it.
    fn switch_statement(
        &mut self,
        subject: &ast::Expr,
        cases: &'a [ast::Case],
        otherwise: Option<&'a ast::Block>,
    ) -> (Option<hir::Stmt>, bool) {
        self.enter(LoopKind::Switch);
        let (statement, completes) = self.match_statement(subject, cases, otherwise);
        let Some(info) = self.loops.pop() else {
            unreachable!("it was just entered");
        };
        if !info.is_left {
            return (statement, completes);
        }
        let statement = statement.map(|statement| once(vec![statement], completes));
        (statement, completes || info.has_break)
    }

    fn condition(&mut self, condition: &ast::Expr) -> Option<hir::Expr> {
        let condition = self.expr(condition, None);
        let condition = self.truth(condition);
        let condition = self.expect(condition, Some(Type::Bool));
        self.leaves_out |= condition.is_none();
        condition
    }

    /// Checks a loop that only a `break` ends, and tells whether one can.
    fn endless(&mut self, body: &'a ast::Block) -> (Option<hir::Stmt>, bool) {
        let (body, has_break) = self.loop_body(body);
        let statement = hir::Stmt::Loop {
            condition: None,
            body,
            step: Vec::new(),
        };
        (Some(statement), has_break)
    }

    /// Checks the body of a loop. Also returns whether a `break` can leave it.
    fn loop_body(&mut self, body: &'a ast::Block) -> (Vec<hir::Stmt>, bool) {
        self.enter(LoopKind::Loop);
        let first = self.locals.len();
        let (mut body, _) = self.block(body);
        let has_break = self.loops.pop().is_some_and(|info| info.has_break);
        if let Some(release) = self.release_from(first) {
            // Those of the last round, which `continue` can end anywhere.
            body.insert(0, release.clone());
            body.push(release);
        }
        (body, has_break)
    }

    /// Checks a statement that contains no other statements.
    fn simple_statement(&mut self, statement: &'a ast::Stmt) -> Option<hir::Stmt> {
        match statement {
            ast::Stmt::Let {
                name,
                mutable,
                ty,
                value,
            } => {
                let written = ty.is_some();
                let annotation = ty.as_ref().map(|ty| self.variable_type(ty));
                // The value is checked first, so it cannot refer to the
                // variable being declared.
                let is_empty_list = lists::is_empty(value);
                let value = if annotation == Some(None) && is_empty_list {
                    // Its type was to come from the one that is wrong.
                    None
                } else {
                    self.expr(value, annotation.flatten())
                };
                let (ty, value) = match annotation {
                    Some(ty) => (ty, self.expect(value, ty)),
                    None => {
                        let value = self.storable(value);
                        (value.as_ref().map(|value| value.ty), value)
                    }
                };
                let is_loop = self
                    .unpacked
                    .as_ref()
                    .is_some_and(|unpacked| unpacked.is_loop);
                if !written && self.is_low() && !is_loop {
                    let mut diagnostic =
                        Diagnostic::error(name.span, "variables need a type in low-level files");
                    if let Some(ty) = ty {
                        let ty = self.show(ty);
                        diagnostic =
                            diagnostic.with_help(format!("write it, as in `{}: {ty}`", name.text));
                    }
                    self.diagnostics.push(diagnostic);
                }
                let kind = if *mutable {
                    LocalKind::Var
                } else {
                    LocalKind::Let
                };
                let id = self.declare(name, kind, ty);
                Some(hir::Stmt::Store {
                    local: id?,
                    path: Vec::new(),
                    value: value?,
                })
            }
            ast::Stmt::Declare { name, ty } => {
                let ty = self.variable_type(ty);
                self.declare(name, LocalKind::Var, ty)
                    .map(hir::Stmt::Declare)
            }
            ast::Stmt::Assign {
                target,
                op: None,
                value,
            } if self.creates(target) => {
                let name = &target.variable;
                let known = self.known.get(name.text.as_str()).copied().flatten();
                let mut wanted = known.map(|(_, ty)| ty);
                if self.gives_null(&name.text, value, wanted) {
                    return None;
                }
                let key = self.name_in_round(&name.text);
                self.untyped.insert(key.clone());
                if let Some(id) = self.nullable.get(&key) {
                    wanted = Some(Type::Optional(*id));
                } else if let (None, ast::ExprKind::Null) = (wanted, &value.kind) {
                    self.expr(value, None);
                    self.declare(name, LocalKind::Var, None);
                    return None;
                }
                if wanted.is_none() && self.is_untyped_list(value) {
                    wanted = self.empty_list(&name.text, value);
                    if wanted.is_none() {
                        self.declare(name, LocalKind::Var, None);
                        return None;
                    }
                }
                let value = self.expr(value, wanted);
                let value = match wanted {
                    Some(_) => self.expect(value, wanted),
                    None => self.storable(value),
                };
                let ty = wanted.or(value.as_ref().map(|value| value.ty));
                let id = self.declare(name, LocalKind::Var, ty);
                Some(hir::Stmt::Store {
                    local: id?,
                    path: Vec::new(),
                    value: value?,
                })
            }
            ast::Stmt::Assign { target, op, value } => {
                if let Some(assigned) = self.assign_in_guest(target, *op, value) {
                    return assigned;
                }
                let name = target.variable.text.as_str();
                let is_untyped = self.scope.get(name).is_some_and(|b| b.local.is_none())
                    && self.field_named(name).is_none();
                if op.is_none() && target.steps.is_empty() {
                    let binding = self.scope.get(name).and_then(|binding| binding.local);
                    let ty = binding.map(|(_, ty)| ty);
                    if self.gives_null(&target.variable.text, value, ty) {
                        return None;
                    }
                }
                if is_untyped && target.steps.is_empty() && op.is_none() {
                    if !self.is_untyped_list(value) {
                        let value = self.expr(value, None);
                        self.settle(name, value.map(|value| value.ty));
                    }
                    return None;
                }
                if is_untyped && op.is_none() {
                    match target.steps.as_slice() {
                        [ast::Step::Index(key)] if self.is_untyped_map(name) => {
                            self.settle_map(name, key, value);
                            return None;
                        }
                        _ => {}
                    }
                }
                let place = self.place(&target.variable, target.steps.iter().map(StepRef::from));
                let wanted = place.as_ref().map(|place| place.ty());
                let divides = *op == Some(BinaryOp::Div) && self.is_high();
                let value = self.expr(
                    value,
                    wanted.filter(|ty| !divides || matches!(ty, Type::Float(32) | Type::Decimal)),
                );
                let mut place = place?;
                let mut before = Vec::new();
                let value = if let Some(op) = op {
                    let value = value?;
                    before = self.fix_indexes(&mut place);
                    let span = place.span.to(value.span);
                    if self.is_guest(place.ty()) {
                        // As in the other language, what other variables have too can change.
                        let action = format!("{}=", op.symbol());
                        self.guest_operation(&action, place.read(), value, span)
                    } else {
                        let (kind, ty) = self.operation(*op, place.read(), value, span)?;
                        Some(hir::Expr { kind, ty, span })
                    }
                } else {
                    value
                };
                let value = self.expect(value, wanted)?;
                let store = place.store(value);
                if before.is_empty() {
                    return Some(store);
                }
                before.push(store);
                Some(hir::Stmt::Block(before))
            }
            ast::Stmt::Together(statements) => self.together(statements),
            ast::Stmt::Unpack {
                parts,
                value,
                is_loop,
            } => self.unpack(parts, value, *is_loop),
            ast::Stmt::Global(names) => {
                self.global_statement(names);
                for name in names {
                    self.means_variable(&name.text, name.span);
                }
                Some(hir::Stmt::Block(Vec::new()))
            }
            ast::Stmt::Return { span, value: None } => match self.result_of_bare_return()? {
                Type::Void => Some(hir::Stmt::Return(None)),
                ty => {
                    let ty = self.show(ty);
                    self.error(*span, format!("expected a value of type `{ty}`"));
                    None
                }
            },
            ast::Stmt::Return {
                value: Some(value), ..
            } => {
                let span = value.span;
                let is_inferred = self.is_inferred;
                let can_be_void = self.is_pending() || self.result == Some(Type::Void);
                if self.is_closure && self.is_high() && can_be_void {
                    // As in `fn(): self.names.append("Ana")`.
                    if let Some(statement) = self.append(value) {
                        self.set_result(Type::Void);
                        return statement;
                    }
                }
                self.allow_null(value, None);
                let written = value;
                let value = self.expr(value, self.result.filter(|ty| *ty != Type::Void));
                if self.is_closure && self.is_high() {
                    // It may be there for what it does and not for its value.
                    let is_void = value.as_ref().is_some_and(|value| value.ty == Type::Void);
                    if is_void && self.is_pending() {
                        self.set_result(Type::Void);
                    }
                    if self.result == Some(Type::Void) {
                        return Some(hir::Stmt::Expr(value?));
                    }
                }
                self.allow_null(written, value.as_ref().map(|value| value.ty));
                let value = self.infer_result(value);
                let result = self.result?;
                if result == Type::Void {
                    let name = self.function;
                    let message = if name.is_empty() {
                        "this function does not return a value".to_string()
                    } else {
                        format!("function `{name}` does not return a value")
                    };
                    self.error(span, message);
                    return None;
                }
                let value = value?;
                if is_inferred && value.ty != result && !self.fits_in(value.ty, result) {
                    let (wanted, found) = (self.show(result), self.show(value.ty));
                    let help = format!(
                        "the first `return` decided the type; to choose another, \
                         write it after the parameters, as in `-> {found}`"
                    );
                    self.diagnostics.push(
                        Diagnostic::error(span, format!("expected `{wanted}`, found `{found}`"))
                            .with_help(help),
                    );
                    return None;
                }
                Some(hir::Stmt::Return(Some(
                    self.expect(Some(value), Some(result))?,
                )))
            }
            // Its value alone would do nothing.
            ast::Stmt::Expr(ast::Expr {
                kind: ast::ExprKind::Name(name),
                span,
            }) if !self.scope.contains_key(name.as_str()) && self.is_function(name) => {
                self.error(*span, format!("function `{name}` must be called"));
                None
            }
            ast::Stmt::Expr(expr) => match self.append(expr) {
                Some(statement) => statement,
                None => {
                    let value = hir::Stmt::Expr(self.expr(expr, None)?);
                    Some(self.after_super(expr, value))
                }
            },
            _ => unreachable!("`statement` handles statements with blocks"),
        }
    }

    /// Adds a variable to the current function.
    fn declare(
        &mut self,
        name: &'a ast::Name,
        kind: LocalKind,
        ty: Option<Type>,
    ) -> Option<LocalId> {
        if name.text == SELF && !matches!(kind, LocalKind::Param) {
            self.error(name.span, "`self` is what a method is called on");
            return None;
        }
        if self.basic_type(&name.text).is_some() {
            self.type_name_reused(name);
        } else if self.constant_named(&name.text).is_some() {
            self.constant_reused(&name.text, name.span);
            return None;
        } else if self.is_declared(&name.text) {
            let name_text = &name.text;
            self.error(name.span, format!("`{name_text}` is already declared"));
            return None;
        }
        // The error of a `try` is there without asking for it.
        if !matches!(kind, LocalKind::Error) && ty.is_some_and(|ty| self.has_strings(ty)) {
            self.uses_string(name.span);
        }
        let known = self.known.get(name.text.as_str()).copied().flatten();
        let is_kept = self.is_high() && matches!(kind, LocalKind::Var);
        if let Some((_, known)) =
            known.filter(|(_, known)| is_kept && ty.is_some_and(|ty| ty != *known))
        {
            let (name_text, known) = (&name.text, self.show(known));
            self.error(
                name.span,
                format!("`{name_text}` is `{known}` elsewhere in this function"),
            );
        }
        let local = known.filter(|_| is_kept).or_else(|| {
            ty.map(|ty| {
                let id = LocalId(self.locals.len());
                let global = self.gives_shared(&name.text, kind, ty);
                self.locals.push(Local {
                    name: name.text.clone(),
                    ty,
                    global,
                });
                (id, ty)
            })
        });
        let defined = if is_kept {
            *self.firsts.entry(&name.text).or_insert(name.span)
        } else {
            name.span
        };
        let binding = Binding {
            kind,
            local,
            defined: Some(defined),
        };
        self.scope.insert(&name.text, binding);
        self.means_variable(&name.text, name.span);
        self.declared.push(&name.text);
        if is_kept {
            self.known.insert(&name.text, local);
        }
        local.map(|(id, _)| id)
    }

    /// Whether an assignment gives a high-level variable its first value.
    fn creates(&self, target: &ast::Place) -> bool {
        let name = target.variable.text.as_str();
        self.is_high()
            && target.steps.is_empty()
            && !self.scope.contains_key(name)
            && !self.is_function(name)
            && !matches!(
                self.item_named(name),
                Some(Item::Struct(_) | Item::Template(_) | Item::Interface(_))
            )
    }

    fn constant_reused(&mut self, name: &str, span: Span) {
        self.diagnostics.push(
            Diagnostic::error(span, format!("`{name}` is a constant"))
                .with_help("it never changes, and no variable can have its name"),
        );
    }

    /// Reports the use of a variable that is not in scope.
    fn unknown_name(&mut self, name: &str, span: Span, help: Option<String>) {
        if self.constant_named(name).is_some() {
            // Only an assignment leads here.
            self.constant_reused(name, span);
            return;
        }
        if self.known.contains_key(name) {
            self.diagnostics.push(
                Diagnostic::error(span, format!("`{name}` may have no value here"))
                    .with_help("give it a value before, so that every path to this line sets it"),
            );
            return;
        }
        if self.module_named(name).is_some() {
            // Only an assignment leads here.
            self.error(span, format!("what module `{name}` has cannot change"));
            return;
        }
        let help = if let Some(help) = self.help_with_shared(name) {
            Some(help)
        } else if matches!(name, "True" | "False") {
            Some(format!("it is written `{}`", name.to_lowercase()))
        } else {
            help
        };
        let mut diagnostic = Diagnostic::error(span, format!("unknown name `{name}`"));
        diagnostic.help = help;
        self.diagnostics.push(diagnostic);
    }

    /// Whether an assignment shows that a variable without a written type can be `null`, so
    /// that the function has to be checked again with that type. `ty` is the one it has so far.
    fn gives_null(&mut self, name: &str, value: &ast::Expr, ty: Option<Type>) -> bool {
        let key = self.name_in_round(name);
        if !self.untyped.contains(&key) || self.nullable.contains_key(&key) {
            return false;
        }
        let class = match ty {
            // It was `null` first.
            None => {
                let (errors, locals) = (self.diagnostics.len(), self.locals.len());
                let found = self.expr(value, None).map(|value| value.ty);
                self.diagnostics.truncate(errors);
                self.locals.truncate(locals);
                match found {
                    Some(Type::Class(id) | Type::Optional(id)) => id,
                    _ => return false,
                }
            }
            Some(Type::Class(id)) => {
                let (errors, locals) = (self.diagnostics.len(), self.locals.len());
                let found = self.expr(value, ty).map(|value| value.ty);
                self.diagnostics.truncate(errors);
                self.locals.truncate(locals);
                match found {
                    Some(Type::Optional(_)) => id,
                    _ => return false,
                }
            }
            _ => return false,
        };
        self.nullable.insert(key, class);
        self.found_nullable = true;
        true
    }

    /// Checks `a, b = b, a`.
    fn together(&mut self, statements: &'a [ast::Stmt]) -> Option<hir::Stmt> {
        for (index, statement) in statements.iter().enumerate() {
            let is_whole = |statement: &ast::Stmt| matches!(statement, ast::Stmt::Assign { target, .. } if target.steps.is_empty());
            let name = variable_of(statement);
            let mut earlier = statements[..index].iter();
            if is_whole(statement)
                && earlier.any(|other| is_whole(other) && variable_of(other).text == name.text)
            {
                let message = format!("`{}` is given two values at once", name.text);
                self.error(name.span, message);
                return None;
            }
        }
        let mut stores = Vec::new();
        let mut created = Vec::new();
        for statement in statements {
            let name = variable_of(statement).text.as_str();
            let is_new = !self.scope.contains_key(name);
            stores.push(match self.simple_statement(statement) {
                Some(hir::Stmt::Store { local, path, value }) => Some((local, path, value)),
                Some(_) => unreachable!("without an operator, it only stores"),
                None => None,
            });
            // The values after it cannot use it yet.
            if is_new {
                created.extend(self.scope.remove(name).map(|binding| (name, binding)));
            }
        }
        self.scope.extend(created);
        let stores = stores.into_iter().collect::<Option<Vec<_>>>()?;
        Some(hir::Stmt::StoreAll(stores))
    }

    /// Finds the variable an assignment changes.
    fn assignable(&mut self, target: &ast::Name) -> Option<(LocalId, Type)> {
        let name = &target.text;
        let Some(binding) = self.scope.get(name.as_str()).copied() else {
            if self.is_function(name) {
                self.error(
                    target.span,
                    format!("function `{name}` cannot be assigned to"),
                );
                return None;
            }
            if self.is_type(name) {
                self.error(target.span, format!("type `{name}` cannot be assigned to"));
                return None;
            }
            let example = if self.is_high() { "" } else { "var " };
            let help = format!("declare it first, as in `{example}{name} = ...`");
            self.unknown_name(name, target.span, Some(help));
            return None;
        };
        let is_high = self.is_high();
        let copy = if is_high {
            "copy it into another variable first"
        } else {
            "copy it into a `var` first"
        };
        let (message, help) = match binding.kind {
            LocalKind::Var | LocalKind::Global { is_mutable: true } => return binding.local,
            LocalKind::Let | LocalKind::Global { is_mutable: false } => (
                format!("`{name}` is declared with `let` and cannot change"),
                "declare it with `var` instead",
            ),
            LocalKind::Param if name == SELF => (
                "`self` cannot change".to_string(),
                "a method has a copy of the value, so return a changed one",
            ),
            LocalKind::Copied => (
                format!("`{name}` is a copy in this function, so it cannot change"),
                "to change what others see too, keep it in an object",
            ),
            LocalKind::Param => (format!("parameter `{name}` cannot change"), copy),
            LocalKind::Loop => (
                format!("loop variable `{name}` cannot change"),
                if is_high {
                    "copy it into another variable, or use `while` to control the steps"
                } else {
                    "copy it into a `var`, or use `while` to control the steps"
                },
            ),
            LocalKind::Field(_) => (
                format!("`{name}` cannot change"),
                "a field changes through its own name, as in `item.count = 1`",
            ),
            LocalKind::Error => {
                let keyword = if is_high { "except" } else { "catch" };
                let message = format!("`{name}` comes from a `{keyword}` and cannot change");
                (message, copy)
            }
            LocalKind::Pattern => (
                format!("`{name}` comes from a `match` and cannot change"),
                copy,
            ),
        };
        self.diagnostics
            .push(Diagnostic::error(target.span, message).with_help(help));
        None
    }

    // Expressions. `None` means an expression is invalid and already reported,
    // so callers must not report a consequence of it.

    /// Checks that a value has the wanted type, if both are known.
    fn expect(&mut self, value: Option<hir::Expr>, wanted: Option<Type>) -> Option<hir::Expr> {
        let (value, wanted) = (value?, wanted?);
        if let Some(lent) = self.lend_to(&value, wanted) {
            return lent;
        }
        if self.fits_in(value.ty, wanted) {
            return Some(self.boxed(value, wanted));
        }
        let language = self.language_of(wanted);
        if let (Some(language), false) = (language, matches!(value.ty, Type::Optional(_))) {
            return self.made_guest(language, value);
        }
        if let (Type::Class(_), hir::ExprKind::Null) = (wanted, &value.kind) {
            if let Some(language) = language {
                return self.made_guest(language, value);
            }
            let shown = self.show(wanted);
            self.diagnostics.push(
                Diagnostic::error(value.span, format!("a `{shown}` cannot be `null`"))
                    .with_help(format!("write its type as `{shown}?` to allow that")),
            );
            return None;
        }
        if let Type::Optional(id) = value.ty {
            let class = Type::Class(id);
            if value.ty != wanted && (class == wanted || self.fits_in(class, wanted)) {
                let value = self.not_null(value);
                return self.expect(Some(value), Some(wanted));
            }
        }
        if self.is_guest(value.ty) && value.ty != wanted {
            return self.out_of_guest(value, wanted);
        }
        if self.is_high()
            && matches!(
                (value.ty, wanted),
                (Type::Int(_), Type::Int(_) | Type::Float(_) | Type::Decimal)
                    | (Type::Float(_), Type::Float(_))
            )
        {
            // It panics if an integer does not fit in another one.
            self.finds_conversion(&value, wanted);
            return Some(as_number(value, wanted));
        }
        if value.ty != wanted {
            let found = value.ty;
            let shown = self.show(wanted);
            let message = format!("expected `{shown}`, found `{}`", self.show(found));
            let mut diagnostic = Diagnostic::error(value.span, message);
            if let (Type::Interface(id), Type::Struct(_) | Type::Class(_)) = (wanted, found) {
                diagnostic = diagnostic.with_help(self.lacks_interface(id, found));
            } else if found == Type::Any {
                diagnostic = diagnostic.with_help(FIND_TYPE);
            } else if matches!(value.kind, hir::ExprKind::Quotient(..)) && wanted.is_number() {
                diagnostic =
                    diagnostic.with_help("`/` gives a `float`; for a whole number, use `//`");
            } else if wanted.is_number() && found.is_number() {
                diagnostic = diagnostic.with_help(self.how_to_convert(wanted));
            } else if (wanted, found) == (Type::Char, Type::String) {
                diagnostic = diagnostic.with_help(QUOTE_CHAR);
            } else if (wanted, found) == (Type::String, Type::Char) {
                diagnostic = diagnostic
                    .with_help("write text between double quotes, or convert with `string(...)`");
            } else if wanted == Type::String && self.has_text(found) {
                diagnostic = diagnostic.with_help("convert it with `string(...)`");
            }
            self.diagnostics.push(diagnostic);
            return None;
        }
        Some(self.moved(value))
    }

    fn how_to_convert(&self, ty: Type) -> String {
        let shown = self.show(ty);
        if self.is_low() {
            format!("convert it with `x as {shown}`")
        } else {
            format!("convert it with `{shown}(...)`")
        }
    }

    fn integer(&mut self, value: Option<hir::Expr>) -> Option<hir::Expr> {
        let value = value?;
        if !matches!(value.ty, Type::Int(_)) {
            let found = self.show(value.ty);
            let mut diagnostic =
                Diagnostic::error(value.span, format!("expected an integer, found `{found}`"));
            if matches!(value.ty, Type::Float(_) | Type::Decimal) {
                diagnostic = diagnostic.with_help(self.how_to_convert(self.default_int()));
            }
            self.diagnostics.push(diagnostic);
            return None;
        }
        Some(value)
    }

    /// The object that a value has if its type allows `null`. It panics if there is none.
    fn not_null(&mut self, value: hir::Expr) -> hir::Expr {
        let Type::Optional(id) = value.ty else {
            return value;
        };
        hir::Expr {
            span: value.span,
            kind: hir::ExprKind::NotNull(Box::new(value)),
            ty: Type::Class(id),
        }
    }

    /// Puts a value in an `any` or a value of an interface, with its type.
    fn boxed(&mut self, value: hir::Expr, wanted: Type) -> hir::Expr {
        let span = value.span;
        match (wanted, value.ty) {
            (Type::Interface(interface), Type::Struct(id)) => {
                self.boxed_types.insert((interface, id.0));
            }
            (_, Type::Class(id) | Type::Optional(id)) => {
                // Objects know their class already.
                if let Type::Interface(interface) = wanted {
                    for found in self.descendants(id) {
                        self.boxed_types.insert((interface, found.0));
                    }
                }
                return hir::Expr {
                    kind: hir::ExprKind::ToAny(Box::new(value)),
                    ty: wanted,
                    span,
                };
            }
            _ => {}
        }
        let list = hir::Expr {
            ty: self.list_of(value.ty),
            kind: hir::ExprKind::List(vec![value]),
            span,
        };
        hir::Expr {
            kind: hir::ExprKind::ToAny(Box::new(list)),
            ty: wanted,
            span,
        }
    }

    /// Checks that a value can be kept in a variable.
    fn storable(&mut self, value: Option<hir::Expr>) -> Option<hir::Expr> {
        let value = value?;
        if value.ty == Type::Void {
            self.error(value.span, "cannot store a value of type `void`");
            return None;
        }
        Some(self.moved(value))
    }

    /// Checks an expression. `wanted` is the type its surroundings call for, if
    /// any. Literals adopt it when they can; the caller must still compare the
    /// resulting type.
    fn expr(&mut self, expr: &ast::Expr, mut wanted: Option<Type>) -> Option<hir::Expr> {
        if let Some(language) = wanted.and_then(|ty| self.language_of(ty)) {
            let is_any = matches!(wanted, Some(Type::Class(_)));
            match &expr.kind {
                ast::ExprKind::List(_) | ast::ExprKind::Tuple(_) | ast::ExprKind::Map { .. } => {
                    return self.guest_value(language, expr);
                }
                ast::ExprKind::Null if is_any => return self.guest_value(language, expr),
                ast::ExprKind::Null => {}
                // The other language takes what the literal is by itself.
                _ => wanted = None,
            }
        }
        let (kind, ty) = match &expr.kind {
            ast::ExprKind::Int(value) => self.int_literal(*value, false, wanted, expr.span)?,
            ast::ExprKind::Float(value, exact) => {
                self.float_literal(*value, *exact, wanted, expr.span)?
            }
            ast::ExprKind::Bool(value) => (hir::ExprKind::Bool(*value), Type::Bool),
            ast::ExprKind::Null => self.null(wanted, expr.span)?,
            // Files at the high level have no other way to write one for a function of another file.
            ast::ExprKind::Str(value) if self.is_high() && is_char(value, wanted) => {
                (char_literal(value.chars().next()?), Type::Char)
            }
            ast::ExprKind::Str(value) => (hir::ExprKind::Str(value.clone()), Type::String),
            ast::ExprKind::Char(value) => (char_literal(*value), Type::Char),
            ast::ExprKind::Template(parts) => (self.template(parts, expr.span)?, Type::String),
            // Looking for the method may read it more than once.
            ast::ExprKind::Name(name) if name == methods::RECEIVER => {
                return self.receivers.last().cloned();
            }
            ast::ExprKind::Name(name) if name == MARKER => {
                self.complete_names();
                self.unknown_name(name, expr.span, None);
                return None;
            }
            ast::ExprKind::Name(name) => {
                if let Some(binding) = self.scope.get(name.as_str()).copied() {
                    if let LocalKind::Field(_) = binding.kind {
                        self.field_alone(name, expr.span);
                        return None;
                    }
                    if binding.local.is_none() && wanted.is_some() {
                        self.settle(name, wanted);
                    }
                    self.means_variable(name, expr.span);
                    let (id, ty) = binding.local?;
                    if let LocalKind::Global { is_mutable } = binding.kind {
                        self.finds_type(expr.span, self.innermost_pointee(ty));
                        return self.read_global(name, id, ty, is_mutable, expr.span);
                    }
                    (hir::ExprKind::Local(id), ty)
                } else if let Some(value) = self.guest_named(name, expr.span) {
                    let value = value?;
                    (value.kind, value.ty)
                } else if let Some(value) = self.read_constant(name, expr.span) {
                    let value = value?;
                    (value.kind, value.ty)
                } else {
                    if let Some(found) = self.function_value(name, wanted, expr.span) {
                        let (kind, ty) = found?;
                        self.finds_type(expr.span, ty);
                        return Some(hir::Expr {
                            kind,
                            ty,
                            span: expr.span,
                        });
                    }
                    let message = if self.known.contains_key(name.as_str()) {
                        self.unknown_name(name, expr.span, None);
                        return None;
                    } else if self.is_type(name) {
                        format!("type `{name}` is not a value")
                    } else if self.is_function(name) {
                        format!("function `{name}` must be called")
                    } else if self.module_named(name).is_some() {
                        format!("module `{name}` is not a value")
                    } else {
                        self.unknown_name(name, expr.span, None);
                        return None;
                    };
                    self.error(expr.span, message);
                    return None;
                }
            }
            ast::ExprKind::Function(index) => self.closure(*index, wanted, expr.span)?,
            ast::ExprKind::Unary { op, operand } => self.unary(*op, operand, wanted, expr.span)?,
            ast::ExprKind::Binary { op, lhs, rhs } => {
                self.binary(*op, lhs, rhs, wanted, expr.span)?
            }
            ast::ExprKind::Call {
                path,
                callee,
                types,
                args,
            } if self.is_asm(path, callee) => self.asm(types.first(), args, expr.span)?,
            ast::ExprKind::Call {
                path,
                callee,
                types,
                args,
            } if !types.is_empty()
                && path.first().is_some_and(|first| {
                    path.len() > 1 || self.scope.contains_key(first.text.as_str())
                }) =>
            {
                let base = lists::expression(path);
                self.method_with_types(&base, callee, types, args, expr.span, wanted)?
            }
            ast::ExprKind::Call {
                path,
                callee,
                types,
                args,
            } if !types.is_empty() => {
                let item = self.takes_type(path, callee);
                self.call_with_types(item, callee, types, args, expr.span, wanted)?
            }
            ast::ExprKind::Call {
                path, callee, args, ..
            } if path.is_empty() => self.call(callee, args, expr.span, wanted)?,
            ast::ExprKind::Call {
                path, callee, args, ..
            } => self.call_by_path(path, callee, args, expr.span, wanted)?,
            ast::ExprKind::Field { base, name } => self.field(base, name, expr.span, wanted)?,
            ast::ExprKind::Repeat { value, length } => self.repeat(value, length, wanted)?,
            ast::ExprKind::Bytes(text) => {
                let ty = self.view_of(Type::unsigned(8));
                (hir::ExprKind::Bytes(text.clone().into_bytes()), ty)
            }
            ast::ExprKind::Types(_) => {
                let message = "only something that takes types can have them here";
                self.diagnostics.push(
                    Diagnostic::error(expr.span, message)
                        .with_help("a key of several parts needs parentheses, as in `m[(a, b)]`"),
                );
                return None;
            }
            ast::ExprKind::List(elements) => self.list(elements, wanted, expr.span)?,
            ast::ExprKind::Tuple(values) => self.tuple(values, wanted)?,
            ast::ExprKind::Part(index) => self.part(*index, expr.span)?,
            ast::ExprKind::Map { keys, values } => self.map(keys, values, wanted, expr.span)?,
            ast::ExprKind::Index { base, index } => self.element(base, index)?,
            ast::ExprKind::Convert {
                value,
                ty,
                is_parse,
            } => self.low_conversion(value, ty, *is_parse)?,
            ast::ExprKind::Slice {
                base,
                start,
                end,
                step: None,
            } => self.slice(base, start.as_deref(), end.as_deref(), expr.span)?,
            ast::ExprKind::Slice {
                step: Some(step), ..
            } => self.slice_with_step(expr, step)?,
            ast::ExprKind::Conditional {
                condition,
                value,
                otherwise,
            } => self.conditional(condition, value, otherwise, wanted)?,
            ast::ExprKind::Match {
                subject,
                cases,
                otherwise,
            } => self.match_value(subject, cases, otherwise.as_ref(), wanted, expr.span)?,
            ast::ExprKind::Chain { first, rest } => self.chain(first, rest, expr.span)?,
            ast::ExprKind::Comprehension {
                key,
                value,
                clauses,
            } => self.comprehension(key.as_deref(), value, clauses, wanted, expr.span)?,
            ast::ExprKind::Method {
                base,
                name,
                types,
                args,
            } if !types.is_empty() => {
                self.method_with_types(base, name, types, args, expr.span, wanted)?
            }
            ast::ExprKind::Method {
                base, name, args, ..
            } => self.method(base, name, args, expr.span, wanted)?,
        };
        self.finds_type(expr.span, ty);
        Some(hir::Expr {
            kind,
            ty,
            span: expr.span,
        })
    }

    /// A literal is rounded to the nearest value of its type.
    fn float_literal(
        &mut self,
        value: f64,
        exact: Option<(u128, u32)>,
        wanted: Option<Type>,
        span: Span,
    ) -> Option<(hir::ExprKind, Type)> {
        if wanted == Some(Type::Decimal) {
            let digits = exact.and_then(|(digits, scale)| {
                let digits = i128::try_from(digits).ok()?;
                Some((digits, scale))
            });
            let Some((digits, scale)) = digits else {
                self.no_room_in_decimal(span);
                return None;
            };
            return Some((hir::ExprKind::Decimal(digits, scale), Type::Decimal));
        }
        if wanted != Some(Type::Float(32)) {
            return Some((hir::ExprKind::Float(value), Type::FLOAT));
        }
        if (value as f32).is_infinite() {
            self.error(span, "floating-point literal does not fit in `f32`");
            return None;
        }
        Some((
            hir::ExprKind::Float(f64::from(value as f32)),
            Type::Float(32),
        ))
    }

    fn no_room_in_decimal(&mut self, span: Span) {
        self.diagnostics.push(
            Diagnostic::error(span, "this number has too many digits for a `decimal`")
                .with_help("it holds 38 digits, with up to 38 of them after the point"),
        );
    }

    /// Checks an integer literal together with a minus sign before it, since the
    /// smallest value of a type has no positive counterpart.
    fn int_literal(
        &mut self,
        magnitude: u128,
        negative: bool,
        wanted: Option<Type>,
        span: Span,
    ) -> Option<(hir::ExprKind, Type)> {
        if let Some(ty @ Type::Float(bits)) = wanted {
            let value = if bits == 32 {
                f64::from(magnitude as f32)
            } else {
                magnitude as f64
            };
            // The conversion back stops at the largest `u128`, which no `float` equals.
            if value as u128 != magnitude || magnitude == u128::MAX {
                let shown = self.show(ty);
                self.error(
                    span,
                    format!("integer literal has no exact `{shown}` value"),
                );
                return None;
            }
            let value = if negative { -value } else { value };
            return Some((hir::ExprKind::Float(value), ty));
        }

        if wanted == Some(Type::Decimal) {
            let digits = i128::try_from(magnitude).ok();
            let Some(digits) = digits.filter(|digits| *digits < 10i128.pow(38)) else {
                self.no_room_in_decimal(span);
                return None;
            };
            let digits = if negative { -digits } else { digits };
            return Some((hir::ExprKind::Decimal(digits, 0), Type::Decimal));
        }

        let ty = match wanted {
            Some(ty @ Type::Int(_)) => ty,
            _ => {
                self.finds_undecided(span);
                self.default_int()
            }
        };
        if !fits(magnitude, negative, ty) {
            let shown = self.show(ty);
            let message = format!("integer literal does not fit in `{shown}`");
            let mut error = Diagnostic::error(span, message);
            if wanted.is_none() {
                let larger = [Type::INT, Type::signed(128), Type::unsigned(128)];
                let larger = larger.into_iter().find(|ty| fits(magnitude, negative, *ty));
                if let Some(larger) = larger {
                    let sign = if negative { "-" } else { "" };
                    let larger = self.show(larger);
                    error = error.with_help(if self.is_low() {
                        format!("write its type, as in `{sign}{magnitude} as {larger}`")
                    } else {
                        format!("write its type, as in `{larger}({sign}{magnitude})`")
                    });
                }
            }
            self.diagnostics.push(error);
            return None;
        }
        let bits = magnitude as i128;
        let value = if negative { bits.wrapping_neg() } else { bits };
        Some((hir::ExprKind::Int(value), ty))
    }

    /// Checks two operands that should have the same type. If only one is made
    /// of literals, those adopt the type of the other.
    fn operands(
        &mut self,
        lhs: &ast::Expr,
        rhs: &ast::Expr,
        wanted: Option<Type>,
    ) -> (Option<hir::Expr>, Option<hir::Expr>) {
        let is_high = self.is_high();
        let is_empty =
            |side: &ast::Expr| lists::is_empty(side) || matches!(side.kind, ast::ExprKind::Null);
        match (literal_type(lhs, is_high), literal_type(rhs, is_high)) {
            // The other side tells the type.
            _ if wanted.is_none() && is_empty(lhs) && !is_empty(rhs) => {
                let rhs = self.expr(rhs, None);
                let ty = rhs.as_ref().map(|rhs| rhs.ty);
                (self.expr(lhs, ty), rhs)
            }
            (Some(_), None) => {
                let rhs = self.expr(rhs, wanted);
                let ty = rhs.as_ref().map(|rhs| rhs.ty);
                (self.expr(lhs, ty), rhs)
            }
            (None, _) => {
                let lhs = self.expr(lhs, wanted);
                let ty = lhs.as_ref().map(|lhs| lhs.ty);
                let rhs = self.expr(rhs, ty);
                (lhs, rhs)
            }
            (Some(left), Some(right)) => {
                let is_float = left == Type::FLOAT || right == Type::FLOAT;
                let wanted = match wanted {
                    Some(Type::Float(_) | Type::Decimal) => wanted,
                    _ if is_float => Some(Type::FLOAT),
                    _ => wanted,
                };
                (self.expr(lhs, wanted), self.expr(rhs, wanted))
            }
        }
    }

    fn unary(
        &mut self,
        op: UnaryOp,
        operand: &ast::Expr,
        wanted: Option<Type>,
        span: Span,
    ) -> Option<(hir::ExprKind, Type)> {
        if let (UnaryOp::Neg, ast::ExprKind::Int(magnitude)) = (op, &operand.kind) {
            return self.int_literal(*magnitude, true, wanted, span);
        }

        match op {
            UnaryOp::Async => return self.async_call(operand, wanted),
            UnaryOp::Await => return self.await_task(operand, wanted),
            _ => {}
        }
        if op == UnaryOp::Address {
            return self.address(operand, wanted, span);
        }
        if op == UnaryOp::Deref {
            let operand = self.expr(operand, None)?;
            let ty = self.pointee(operand.ty, span)?;
            let operand = self.through(operand)?;
            return Some((hir::ExprKind::Deref(Box::new(operand)), ty));
        }

        let mut operand = self.expr(operand, wanted)?;
        if op == UnaryOp::Not {
            operand = self.truth(Some(operand))?;
        } else if self.is_guest(operand.ty) {
            let value = self.guest_unary(op, operand, span)?;
            return Some((value.kind, value.ty));
        }
        match (op, operand.ty) {
            // Variables outside functions need a literal, and this is one to the reader.
            (UnaryOp::Neg, ty @ Type::Float(_))
                if matches!(operand.kind, hir::ExprKind::Float(_)) =>
            {
                let hir::ExprKind::Float(value) = operand.kind else {
                    unreachable!("the guard tells that it is a literal");
                };
                Some((hir::ExprKind::Float(-value), ty))
            }
            (UnaryOp::Neg, ty @ Type::Decimal)
                if matches!(operand.kind, hir::ExprKind::Decimal(..)) =>
            {
                let hir::ExprKind::Decimal(digits, scale) = operand.kind else {
                    unreachable!("the guard tells that it is a literal");
                };
                Some((hir::ExprKind::Decimal(-digits, scale), ty))
            }
            (
                UnaryOp::Neg,
                ty @ (Type::Int(IntType { signed: true, .. }) | Type::Float(_) | Type::Decimal),
            ) => Some((hir::ExprKind::Neg(Box::new(operand)), ty)),
            (UnaryOp::Flip, ty @ Type::Int(int)) => {
                let all = if int.signed || int.bits == 128 {
                    -1
                } else {
                    (1i128 << int.bits) - 1
                };
                let all = hir::Expr {
                    kind: hir::ExprKind::Int(all),
                    ty,
                    span,
                };
                let (operand, all) = (Box::new(operand), Box::new(all));
                Some((hir::ExprKind::Arith(ArithOp::BitXor, operand, all), ty))
            }
            (UnaryOp::Not, Type::Bool) => Some((hir::ExprKind::Not(Box::new(operand)), Type::Bool)),
            (_, ty) => {
                let symbol = op.symbol();
                let ty = self.show(ty);
                self.error(
                    span,
                    format!("operator `{symbol}` cannot be applied to `{ty}`"),
                );
                None
            }
        }
    }

    fn binary(
        &mut self,
        op: BinaryOp,
        lhs: &ast::Expr,
        rhs: &ast::Expr,
        wanted: Option<Type>,
        span: Span,
    ) -> Option<(hir::ExprKind, Type)> {
        // Check both sides before giving up, to report errors in each.
        let is_arithmetic = matches!(
            op,
            BinaryOp::Add
                | BinaryOp::Sub
                | BinaryOp::Mul
                | BinaryOp::Div
                | BinaryOp::FloorDiv
                | BinaryOp::Rem
                | BinaryOp::BitAnd
                | BinaryOp::BitOr
                | BinaryOp::BitXor
                | BinaryOp::ShiftLeft
                | BinaryOp::ShiftRight
                | BinaryOp::Pow
        );
        if op == BinaryOp::Div && self.is_high() {
            // Any two numbers divide, so neither side adapts to the other, except to keep
            // an `f32` or a `decimal`.
            let is_literal = |side| literal_type(side, true).is_some();
            let single = |side: &Option<hir::Expr>| {
                let ty = side.as_ref().map(|side| side.ty);
                ty.filter(|ty| matches!(ty, Type::Float(32) | Type::Decimal))
            };
            let (lhs, rhs) = if is_literal(lhs) && !is_literal(rhs) {
                let rhs = self.expr(rhs, None);
                (self.expr(lhs, single(&rhs)), rhs)
            } else {
                let left = self.expr(
                    lhs,
                    wanted.filter(|ty| {
                        matches!(ty, Type::Float(32) | Type::Decimal) && is_literal(lhs)
                    }),
                );
                let wanted = single(&left).filter(|_| is_literal(rhs));
                let rhs = self.expr(rhs, wanted);
                (left, rhs)
            };
            return self.operation(op, lhs?, rhs?, span);
        }
        if matches!(op, BinaryOp::And | BinaryOp::Or) {
            let (lhs, rhs) = (self.expr(lhs, None), self.expr(rhs, None));
            let (lhs, rhs) = (self.truth(lhs), self.truth(rhs));
            return self.operation(op, lhs?, rhs?, span);
        }
        // The operands of a comparison are unrelated to its `bool` result.
        let wanted = wanted.filter(|_| is_arithmetic);
        let (lhs, rhs) = self.operands(lhs, rhs, wanted);
        self.operation(op, lhs?, rhs?, span)
    }

    /// Checks a binary operator whose operands are already checked.
    fn operation(
        &mut self,
        op: BinaryOp,
        lhs: hir::Expr,
        rhs: hir::Expr,
        span: Span,
    ) -> Option<(hir::ExprKind, Type)> {
        let (lhs, rhs) = (self.through(lhs)?, self.through(rhs)?);
        if self.is_for_guest(op, &lhs, &rhs) {
            let value = self.guest_operation(op.symbol(), lhs, rhs, span)?;
            return Some((value.kind, value.ty));
        }
        // `any` can be compared with a value of any type.
        let is_equality = matches!(op, BinaryOp::Eq | BinaryOp::Ne);
        let (lhs, rhs) = match (lhs.ty, rhs.ty) {
            (Type::Any, _) if is_equality => (lhs, self.expect(Some(rhs), Some(Type::Any))?),
            (ty @ Type::Interface(_), other) if is_equality && other != Type::Any => {
                (lhs, self.expect(Some(rhs), Some(ty))?)
            }
            (
                Type::Class(left) | Type::Optional(left),
                Type::Class(right) | Type::Optional(right),
            ) if is_equality && lhs.ty != rhs.ty => {
                let has_null = [lhs.ty, rhs.ty]
                    .iter()
                    .any(|ty| matches!(ty, Type::Optional(_)));
                let ty = if has_null {
                    Type::Optional
                } else {
                    Type::Class
                };
                let (left, right) = (ty(left), ty(right));
                let (lhs, rhs) = if self.fits_in(lhs.ty, right) {
                    (self.boxed(lhs, right), rhs)
                } else {
                    (lhs, rhs)
                };
                let wanted = if lhs.ty == right { right } else { left };
                (
                    self.expect(Some(lhs), Some(wanted))?,
                    self.expect(Some(rhs), Some(wanted))?,
                )
            }
            (left @ Type::Class(_), right @ Type::Class(_)) if is_equality => {
                if self.fits_in(left, right) {
                    (self.expect(Some(lhs), Some(right))?, rhs)
                } else {
                    (lhs, self.expect(Some(rhs), Some(left))?)
                }
            }
            (_, ty) if is_equality && ty.is_boxed() => (self.expect(Some(lhs), Some(ty))?, rhs),
            // At the high level there is one kind of integer, whatever other files use.
            (left @ Type::Int(_), right @ Type::Int(_)) if left != right && self.is_high() => {
                self.finds_conversion(&lhs, Type::INT);
                self.finds_conversion(&rhs, Type::INT);
                (as_number(lhs, Type::INT), as_number(rhs, Type::INT))
            }
            // Integers are exact too.
            (Type::Decimal, Type::Int(_)) if self.is_high() => {
                self.finds_conversion(&rhs, Type::Decimal);
                (lhs, as_number(rhs, Type::Decimal))
            }
            (Type::Int(_), Type::Decimal) if self.is_high() => {
                self.finds_conversion(&lhs, Type::Decimal);
                (as_number(lhs, Type::Decimal), rhs)
            }
            (left, right)
                if left != right
                    && op != BinaryOp::Div
                    && left != Type::Decimal
                    && right != Type::Decimal
                    && left.is_number()
                    && right.is_number()
                    && self.is_high() =>
            {
                self.finds_conversion(&lhs, Type::FLOAT);
                self.finds_conversion(&rhs, Type::FLOAT);
                (as_number(lhs, Type::FLOAT), as_number(rhs, Type::FLOAT))
            }
            (Type::List(_) | Type::String, Type::Int(_))
                if op == BinaryOp::Mul && self.is_high() =>
            {
                return self.times(lhs, rhs, span);
            }
            (Type::Int(_), Type::List(_) | Type::String)
                if op == BinaryOp::Mul && self.is_high() =>
            {
                return self.times(rhs, lhs, span);
            }
            _ => (lhs, rhs),
        };
        let (lhs, rhs) = (Box::new(lhs), Box::new(rhs));
        let is_high = self.is_high();
        let types = (lhs.ty, rhs.ty);
        let ty = lhs.ty;
        let is_same = lhs.ty == rhs.ty;
        let numbers = is_same && ty.is_number();
        let integers = is_same && matches!(ty, Type::Int(_));
        let comparable = is_same && !matches!(ty, Type::Void | Type::Closure(_)) && !self.owns(ty);

        if is_same && self.has_strings(ty) && matches!(op, BinaryOp::Eq | BinaryOp::Ne) {
            self.uses_string(span);
        }

        let arith = |op, lhs, rhs| (hir::ExprKind::Arith(op, lhs, rhs), ty);
        let compare = |op, lhs, rhs| (hir::ExprKind::Compare(op, lhs, rhs), Type::Bool);
        Some(match (op, types) {
            (BinaryOp::Add | BinaryOp::Sub, (Type::Pointer(_), Type::Int(_))) => {
                self.offset(*lhs, *rhs, op == BinaryOp::Sub, span)
            }
            (BinaryOp::Add, _) if numbers => arith(ArithOp::Add, lhs, rhs),
            (BinaryOp::Add, (Type::String, Type::String)) => {
                self.uses_string(span);
                (hir::ExprKind::Concat(vec![*lhs, *rhs]), Type::String)
            }
            (BinaryOp::Add, (Type::List(_), Type::List(_))) if is_same => {
                (hir::ExprKind::Concat(vec![*lhs, *rhs]), ty)
            }
            (BinaryOp::Sub, _) if numbers => arith(ArithOp::Sub, lhs, rhs),
            (BinaryOp::Mul, _) if numbers => arith(ArithOp::Mul, lhs, rhs),
            (
                BinaryOp::Div,
                (Type::Float(32), Type::Float(32)) | (Type::Decimal, Type::Decimal),
            ) => arith(ArithOp::Div, lhs, rhs),
            (BinaryOp::Div, (left, right))
                if is_high
                    && left.is_number()
                    && right.is_number()
                    && left != Type::Decimal
                    && right != Type::Decimal =>
            {
                (hir::ExprKind::Quotient(lhs, rhs), Type::FLOAT)
            }
            (BinaryOp::FloorDiv, _) if numbers => arith(ArithOp::FloorDiv, lhs, rhs),
            (BinaryOp::Rem, _) if numbers && is_high => arith(ArithOp::FloorRem, lhs, rhs),
            (BinaryOp::Div, _) if numbers => arith(ArithOp::Div, lhs, rhs),
            (BinaryOp::Rem, _) if numbers => arith(ArithOp::Rem, lhs, rhs),
            (BinaryOp::BitAnd, _) if integers => arith(ArithOp::BitAnd, lhs, rhs),
            (BinaryOp::BitOr, _) if integers => arith(ArithOp::BitOr, lhs, rhs),
            (BinaryOp::BitXor, _) if integers => arith(ArithOp::BitXor, lhs, rhs),
            (BinaryOp::ShiftLeft, _) if integers => arith(ArithOp::ShiftLeft, lhs, rhs),
            (BinaryOp::ShiftRight, _) if integers => arith(ArithOp::ShiftRight, lhs, rhs),
            (BinaryOp::Eq, _) if comparable => compare(CompareOp::Eq, lhs, rhs),
            (BinaryOp::Ne, _) if comparable => compare(CompareOp::Ne, lhs, rhs),
            (BinaryOp::Pow, (Type::INT | Type::FLOAT, _)) if is_same => {
                arith(ArithOp::Pow, lhs, rhs)
            }
            (BinaryOp::Lt | BinaryOp::Le | BinaryOp::Gt | BinaryOp::Ge, _)
                if is_same
                    && (matches!(ty, Type::String | Type::Char) || self.is_ordered_tuple(ty)) =>
            {
                if self.has_strings(ty) {
                    self.uses_string(span);
                }
                let op = match op {
                    BinaryOp::Lt => CompareOp::Lt,
                    BinaryOp::Le => CompareOp::Le,
                    BinaryOp::Gt => CompareOp::Gt,
                    _ => CompareOp::Ge,
                };
                compare(op, lhs, rhs)
            }
            (BinaryOp::Lt, _) if numbers => compare(CompareOp::Lt, lhs, rhs),
            (BinaryOp::Le, _) if numbers => compare(CompareOp::Le, lhs, rhs),
            (BinaryOp::Gt, _) if numbers => compare(CompareOp::Gt, lhs, rhs),
            (BinaryOp::Ge, _) if numbers => compare(CompareOp::Ge, lhs, rhs),
            (BinaryOp::And, (Type::Bool, Type::Bool)) => (hir::ExprKind::And(lhs, rhs), Type::Bool),
            (BinaryOp::Or, (Type::Bool, Type::Bool)) => (hir::ExprKind::Or(lhs, rhs), Type::Bool),
            (_, (left, right)) => {
                let symbol = op.symbol();
                let (shown, other) = (self.show(left), self.show(right));
                let mut diagnostic = Diagnostic::error(
                    span,
                    format!("operator `{symbol}` cannot be applied to `{shown}` and `{other}`"),
                );
                if left == Type::Any || right == Type::Any {
                    diagnostic = diagnostic.with_help(FIND_TYPE);
                } else if matches!(
                    (left, right),
                    (Type::Decimal, Type::Float(_)) | (Type::Float(_), Type::Decimal)
                ) {
                    // Either way can be right, so the program has to say which one it means.
                    let shown = self.show(if left == Type::Decimal { right } else { left });
                    diagnostic = diagnostic.with_help(if self.is_low() {
                        format!("a `{shown}` is not exact; convert it with `x as decimal`")
                    } else {
                        format!("a `{shown}` is not exact; convert it with `decimal(...)`")
                    });
                } else if left != right && left.is_number() && right.is_number() {
                    diagnostic = diagnostic.with_help(if self.is_low() {
                        format!("convert one side, as in `x as {shown}`")
                    } else {
                        format!("convert one side, as in `{shown}(...)`")
                    });
                } else if matches!(
                    (left, right),
                    (Type::String, Type::Char) | (Type::Char, Type::String)
                ) && op != BinaryOp::Add
                {
                    diagnostic = diagnostic.with_help(CHAR_AND_TEXT);
                } else if matches!((left, right), (Type::Char, Type::Int(_) | Type::Char))
                    && matches!(op, BinaryOp::Add | BinaryOp::Sub)
                {
                    diagnostic = diagnostic.with_help(if self.is_low() {
                        "calculate with its number, as in `(c as u32 + 1) as char`"
                    } else {
                        "calculate with its number, as in `char(int(c) + 1)`"
                    });
                } else if op == BinaryOp::Add && self.list_of(right) == left {
                    diagnostic = diagnostic.with_help(
                        "add one value with `append`, or put it in a list, as in `[value]`",
                    );
                } else if op == BinaryOp::Add && self.is_text_with_value(left, right) {
                    diagnostic = diagnostic
                        .with_help("write the value inside a string, as in `\"total: {value}\"`");
                }
                self.diagnostics.push(diagnostic);
                return None;
            }
        })
    }

    /// Checks a call such as `math.square(2)` or `Shape.Circle(1.0)`.
    fn call_by_path(
        &mut self,
        path: &[ast::Name],
        callee: &ast::Name,
        args: &[ast::Arg],
        span: Span,
        wanted: Option<Type>,
    ) -> Option<(hir::ExprKind, Type)> {
        if callee.text == MARKER {
            self.complete_member(&lists::expression(path));
        }
        let names: Vec<_> = path.iter().collect();
        if let Some(variant) = self.variant(&names, callee, Some(args), span, wanted) {
            return variant;
        }
        let module = &path[0];
        let name = module.text.as_str();
        let is_super = name == methods::SUPER && self.scope.contains_key(SELF);
        let is_guest = self.names[self.module].guests.contains_key(name);
        if path.len() > 1 || is_super || is_guest || self.scope.contains_key(name) {
            if path.len() == 1 && self.module_named(name).is_some() {
                self.error(module.span, format!("`{name}` is a variable, not a module"));
                self.unused_arguments(args);
            } else {
                return self.method(&lists::expression(path), callee, args, span, wanted);
            }
            return None;
        }
        let item = if let Some(target) = self.module_named(name) {
            self.means(module.span, Meaning::Module(target));
            self.item_of(target, callee)
        } else {
            self.unknown_module(module);
            None
        };
        let Some(item) = item else {
            self.unused_arguments(args);
            return None;
        };
        self.call_item(item, &callee.text, args, span, wanted)
    }

    fn call_item(
        &mut self,
        item: Item,
        name: &str,
        args: &[ast::Arg],
        span: Span,
        wanted: Option<Type>,
    ) -> Option<(hir::ExprKind, Type)> {
        match item {
            Item::Function(id) => self.call_function(id, name, args, span),
            Item::Generic(id) => self.call_generic(id, name, None, args, span, wanted),
            Item::Memory(module, position) => self.call_memory(module, position, None, args, span),
            Item::Struct(id) => self.construct(id, args, None, span),
            Item::Interface(_) => {
                self.not_a_value(name, args, span);
                None
            }
            Item::Template(id) => self.construct_template(id, args, span, wanted),
        }
    }

    /// Checks a call that gives types, as in `first[int](items)`.
    fn call_with_types(
        &mut self,
        item: Option<Item>,
        callee: &ast::Name,
        types: &[ast::TypeRef],
        args: &[ast::Arg],
        span: Span,
        wanted: Option<Type>,
    ) -> Option<(hir::ExprKind, Type)> {
        let name = &callee.text;
        if let (None, Some(kind), [ty]) = (item, self.sync_named(name), types) {
            self.means_known(name, callee.span);
            return self.new_sync(kind, Some(ty), args, wanted, span);
        }
        if let (None, BUILD, [ty]) = (item, name.as_str(), types) {
            self.means_known(name, callee.span);
            return self.build(ty, args, span);
        }
        let given = match item {
            Some(Item::Memory(module, position)) if types.len() == 1 => {
                return self.call_memory(module, position, types.first(), args, span);
            }
            Some(Item::Generic(id)) if !self.generics[id.0].body.function.types.is_empty() => {
                let function = self.generics[id.0].body.function;
                let given = self.given_types(callee, &function.types, types);
                if given.is_some() {
                    return self.call_generic(id, name, given, args, span, wanted);
                }
                None
            }
            Some(item @ Item::Template(id)) if self.is_interface(item) => {
                return self.construct_template(id, args, span, wanted);
            }
            Some(Item::Template(id)) => {
                let names = self.templates[id.0].declaration.types();
                let given = self.given_types(callee, names, types);
                given.and_then(|given| self.instantiate(id, given, span))
            }
            _ => {
                self.error(types[0].name.span, format!("`{name}` does not take a type"));
                None
            }
        };
        let Some(Type::Struct(id) | Type::Class(id) | Type::Optional(id)) = given else {
            self.unused_arguments(args);
            return None;
        };
        self.construct(id, args, None, span)
    }

    fn call(
        &mut self,
        callee: &ast::Name,
        args: &[ast::Arg],
        span: Span,
        wanted: Option<Type>,
    ) -> Option<(hir::ExprKind, Type)> {
        let name = callee.text.as_str();
        if name == MARKER {
            self.complete_names();
        }
        let conversion = match name {
            // As in Python.
            "str" if self.is_high() => Some(Type::String),
            _ => self.basic_type(name),
        };
        if let Some(function) = self.callable_variable(callee) {
            return self.call_pointer(function, args, span);
        }
        if let Some(called) = self.call_guest_name(callee, args, span) {
            let called = called?;
            return Some((called.kind, called.ty));
        }
        if let Some(binding) = self.scope.get(name).copied() {
            if let LocalKind::Field(_) = binding.kind {
                self.field_alone(name, callee.span);
                self.unused_arguments(args);
                return None;
            }
            if binding.local.is_none() {
                // Its type is not known, so it may be a function.
                self.unused_arguments(args);
                return None;
            }
            self.error(
                callee.span,
                format!("`{name}` is a variable, not a function"),
            );
            self.unused_arguments(args);
            return None;
        }
        if let Some(item) = self.item_named(name) {
            self.means(callee.span, Meaning::Item(item));
            return self.call_item(item, name, args, span, wanted);
        }
        self.means_known(name, callee.span);
        if let Some(kind) = self.sync_named(name) {
            return self.new_sync(kind, None, args, wanted, span);
        }
        if name == LEN {
            return self.length(args, span);
        }
        if self.is_high() && choices::is_builtin(name) {
            return self.builtin(callee, args, span, wanted);
        }
        if name == ASSERT {
            return self.assert(args, span);
        }
        if name == TYPE_NAME {
            return self.type_name(args, span);
        }
        if name == BUILD {
            let example = if self.is_low() {
                "build::<User>(source)"
            } else {
                "build[User](source)"
            };
            self.diagnostics.push(
                Diagnostic::error(callee.span, "`build` needs the type to make")
                    .with_help(format!("write it, as in `{example}`")),
            );
            self.unused_arguments(args);
            return None;
        }
        if name == FIELDS {
            self.diagnostics.push(
                Diagnostic::error(callee.span, "`fields` is only for a `for` with a block")
                    .with_help("go through it, as in `for field in fields(item)`"),
            );
            self.unused_arguments(args);
            return None;
        }
        if name == RANGE && self.is_high() {
            self.diagnostics.push(
                Diagnostic::error(callee.span, format!("`{name}` is only for a `for`"))
                    .with_help("go through it, as in `for i in range(10)`"),
            );
            self.unused_arguments(args);
            return None;
        }
        if conversion.is_none() && !is_print(name) {
            self.error(callee.span, format!("unknown function `{name}`"));
            self.unused_arguments(args);
            return None;
        }

        if self.is_low() && conversion.is_some_and(Type::is_number) {
            let sized = conversion.map(|ty| self.show(ty)).unwrap_or_default();
            self.diagnostics.push(
                Diagnostic::error(
                    callee.span,
                    format!("`{name}(...)` does not convert at the low level"),
                )
                .with_help(format!(
                    "write `x as {sized}` for a number, or `text.parse::<{sized}>()` for a string"
                )),
            );
            self.unused_arguments(args);
            return None;
        }

        if let (true, true, [first, rest @ ..]) = (is_print(name), self.is_high(), args) {
            if !rest.is_empty() {
                // As in Python, with spaces between them.
                let mut parts = vec![ast::TemplatePart::Value(first.value.clone())];
                for arg in rest {
                    parts.push(ast::TemplatePart::Text(" ".to_string()));
                    parts.push(ast::TemplatePart::Value(arg.value.clone()));
                }
                let kind = ast::ExprKind::Template(parts);
                let value = ast::Expr { kind, span };
                return self.call(callee, &[ast::Arg { name: None, value }], span, wanted);
            }
        }

        let wanted = match args {
            [arg] => self.wanted_in_conversion(&arg.value, conversion),
            _ => conversion,
        };
        self.prints_text = conversion.is_none()
            && matches!(args, [arg] if matches!(arg.value.kind, ast::ExprKind::Template(_)));
        let checked = self.arguments(args, &[wanted]);
        if let Some(ty) = conversion {
            return self.conversion(ty, callee, checked, span);
        }
        let ends_line = name == PRINTLN;
        if ends_line && args.is_empty() {
            return Some((hir::ExprKind::Print(None, ends_line), Type::Void));
        }
        self.expect_args(name, 1, args.len(), span)?;
        let arg = checked.into_iter().next()??;
        let arg = self.through(arg)?;
        if !self.has_text(arg.ty) {
            let ty = self.show(arg.ty);
            let message = format!("cannot print a value of type `{ty}`");
            let mut error = Diagnostic::error(arg.span, message);
            if let Some(help) = self.help_with_sync(arg.ty) {
                error = error.with_help(help);
            }
            self.diagnostics.push(error);
            return None;
        }
        let arg = if matches!(
            arg.ty,
            Type::List(_)
                | Type::Map(_)
                | Type::Struct(_)
                | Type::Class(_)
                | Type::Optional(_)
                | Type::Array(_)
                | Type::View(_)
                | Type::Any
                | Type::Interface(_)
        ) {
            self.text_of(arg)?
        } else {
            arg
        };
        Some((
            hir::ExprKind::Print(Some(Box::new(arg)), ends_line),
            Type::Void,
        ))
    }

    fn template(&mut self, parts: &[ast::TemplatePart], span: Span) -> Option<hir::ExprKind> {
        if !std::mem::take(&mut self.prints_text) {
            self.uses_string(span);
        }
        // All values are checked, to report the errors of each.
        let parts: Vec<Option<hir::Expr>> = parts
            .iter()
            .map(|part| match part {
                ast::TemplatePart::Text(text) => Some(hir::Expr {
                    kind: hir::ExprKind::Str(text.clone()),
                    ty: Type::String,
                    span,
                }),
                ast::TemplatePart::Value(value) => {
                    let value = self.expr(value, None)?;
                    self.text_of(value)
                }
            })
            .collect();
        let mut parts = parts.into_iter().collect::<Option<Vec<_>>>()?;
        Some(if parts.len() == 1 {
            parts.remove(0).kind
        } else {
            hir::ExprKind::Concat(parts)
        })
    }

    fn text_of(&mut self, value: hir::Expr) -> Option<hir::Expr> {
        let span = value.span;
        let value = self.through(value)?;
        if value.ty == Type::String {
            return Some(value);
        }
        if self.is_guest(value.ty) {
            return self.guest_text(value);
        }
        if !self.has_text(value.ty) {
            let ty = self.show(value.ty);
            let message = format!("cannot convert `{ty}` to `string`");
            let mut error = Diagnostic::error(span, message);
            if let Some(help) = self.help_with_sync(value.ty) {
                error = error.with_help(help);
            }
            self.diagnostics.push(error);
            return None;
        }
        Some(hir::Expr {
            kind: hir::ExprKind::ToString(Box::new(value)),
            ty: Type::String,
            span,
        })
    }

    fn call_function(
        &mut self,
        id: FunctionId,
        name: &str,
        args: &[ast::Arg],
        span: Span,
    ) -> Option<(hir::ExprKind, Type)> {
        let signature = self.signatures[id.0].clone();
        if self.bodies[id.0].function.is_unsafe {
            self.needs_unsafe(span, &format!("calling `{name}`"));
        }
        let args = &self.with_defaults(self.bodies[id.0].function, name, args, span)?;
        let is_variadic = matches!(
            self.bodies[id.0].function.linkage,
            ast::Linkage::Foreign { is_variadic: true }
        );
        let args = if is_variadic {
            self.variadic_arguments(name, args, &signature.params, span)?
        } else {
            self.typed_arguments(name, args, &signature.params, span)?
        };
        Some((
            hir::ExprKind::Call(id, args),
            self.result_of(id, name, span)?,
        ))
    }

    /// The arguments of a call, with the defaults of the parameters it leaves out.
    fn with_defaults(
        &mut self,
        function: &ast::Function,
        name: &str,
        args: &[ast::Arg],
        span: Span,
    ) -> Option<Vec<ast::Arg>> {
        let params = &function.params;
        if args.iter().any(|arg| arg.name.is_some()) {
            return self.in_order(params, name, args, span);
        }
        let mut all = args.to_vec();
        let needed = params.iter().filter(|p| p.default.is_none()).count();
        if needed == params.len() || args.len() == params.len() {
            // `expect_args` reports a wrong number.
            return Some(all);
        }
        if args.len() < needed || args.len() > params.len() {
            self.unused_arguments(args);
            let (given, most) = (args.len(), params.len());
            let verb = if given == 1 { "was" } else { "were" };
            self.error(
                span,
                format!("`{name}` takes {needed} to {most} arguments, but {given} {verb} given"),
            );
            return None;
        }
        for param in &params[args.len()..] {
            // Any other was reported, and could need this same call.
            let default = param.default.as_ref();
            let mut value = default.filter(|value| objects::is_plain(value))?.clone();
            // Errors about it belong to this call.
            value.span = span;
            all.push(ast::Arg { name: None, value });
        }
        Some(all)
    }

    /// The arguments of a call that names some of them, as one that gives a value for each
    /// parameter in order.
    fn in_order(
        &mut self,
        params: &[ast::Param],
        name: &str,
        args: &[ast::Arg],
        span: Span,
    ) -> Option<Vec<ast::Arg>> {
        let mut given: Vec<Option<&ast::Expr>> = vec![None; params.len()];
        // Arguments run as they are written, so they also have to be in the order of the
        // parameters.
        let mut last: Option<usize> = None;
        for (place, arg) in args.iter().enumerate() {
            let problem = match &arg.name {
                None if args[..place].iter().any(|arg| arg.name.is_some()) => {
                    let message = "a value without a name cannot follow one with a name";
                    Some(Diagnostic::error(arg.value.span, message))
                }
                None if place >= params.len() => {
                    self.unused_arguments(args);
                    self.expect_args(name, params.len(), args.len(), span)?;
                    return None;
                }
                None => {
                    given[place] = Some(&arg.value);
                    last = Some(place);
                    None
                }
                Some(written) => {
                    let text = &written.text;
                    let index = params.iter().position(|param| param.name.text == *text);
                    match (index, last) {
                        (None, _) => {
                            let message = format!("`{name}` has no parameter `{text}`");
                            Some(Diagnostic::error(written.span, message))
                        }
                        (Some(index), _) if given[index].is_some() => {
                            let message = format!("`{text}` already has a value");
                            Some(Diagnostic::error(written.span, message))
                        }
                        (Some(index), Some(last)) if index < last => {
                            let later = &params[last].name.text;
                            let message = format!("`{text}` comes before `{later}`");
                            let help = "arguments run as they are written, so their order is that \
                                        of the parameters";
                            Some(Diagnostic::error(written.span, message).with_help(help))
                        }
                        (Some(index), _) => {
                            given[index] = Some(&arg.value);
                            last = Some(index);
                            None
                        }
                    }
                }
            };
            if let Some(problem) = problem {
                self.diagnostics.push(problem);
                self.unused_arguments(args);
                return None;
            }
        }
        let mut all = Vec::new();
        for (param, given) in params.iter().zip(given) {
            let value = match (given, &param.default) {
                (Some(value), _) => value.clone(),
                (None, Some(default)) => {
                    // Any other was reported, and could need this same call.
                    let mut value = Some(default)
                        .filter(|value| objects::is_plain(value))?
                        .clone();
                    value.span = span;
                    value
                }
                (None, None) => {
                    let param = &param.name.text;
                    self.error(
                        span,
                        format!("parameter `{param}` of `{name}` has no value"),
                    );
                    self.unused_arguments(args);
                    return None;
                }
            };
            all.push(ast::Arg { name: None, value });
        }
        Some(all)
    }

    /// Checks the arguments of something that takes values of these types.
    fn typed_arguments(
        &mut self,
        name: &str,
        args: &[ast::Arg],
        types: &[Option<Type>],
        span: Span,
    ) -> Option<Vec<hir::Expr>> {
        let checked = self.arguments(args, types);
        self.expect_args(name, types.len(), args.len(), span)?;
        let args: Vec<Option<hir::Expr>> = checked
            .into_iter()
            .zip(types)
            .map(|(arg, ty)| self.expect(arg, *ty))
            .collect();
        args.into_iter().collect()
    }

    /// Checks each argument, even if the call is wrong, to report its own errors.
    /// `wanted` are the types the arguments should have, as far as known.
    fn arguments(&mut self, args: &[ast::Arg], wanted: &[Option<Type>]) -> Vec<Option<hir::Expr>> {
        if let Some(name) = args.iter().find_map(|arg| arg.name.as_ref()) {
            self.error(name.span, "the arguments of this call have no names");
            self.unused_arguments(args);
            return args.iter().map(|_| None).collect();
        }
        let wanted = wanted.iter().copied().chain(std::iter::repeat(None));
        args.iter()
            .zip(wanted)
            .map(|(arg, wanted)| self.expr(&arg.value, wanted))
            .collect()
    }

    /// Reports the errors in the arguments of a call that is itself wrong.
    fn unused_arguments(&mut self, args: &[ast::Arg]) {
        for arg in args {
            // What its place would tell is not known.
            let is_untyped = |index: &usize| {
                let closure = &self.modules[self.module].program.closures[*index];
                closure
                    .function
                    .params
                    .iter()
                    .any(|param| param.ty.is_none())
            };
            if !matches!(&arg.value.kind, ast::ExprKind::Function(index) if is_untyped(index)) {
                self.expr(&arg.value, None);
            }
        }
    }

    /// The type that literals take inside a conversion. Integers in `float(...)` stay
    /// integers, so that the conversion rounds.
    fn wanted_in_conversion(&self, value: &ast::Expr, target: Option<Type>) -> Option<Type> {
        let literal = literal_type(value, self.is_high());
        target.filter(|ty| match ty {
            Type::Float(_) => literal == Some(Type::FLOAT),
            Type::Decimal => literal.is_some(),
            Type::Int(_) => literal.is_some(),
            // A number there is the one of the character.
            Type::Char => false,
            _ => true,
        })
    }

    /// Checks `value as ty` and `value.parse::<ty>()`.
    fn low_conversion(
        &mut self,
        value: &ast::Expr,
        ty: &ast::TypeRef,
        is_parse: bool,
    ) -> Option<(hir::ExprKind, Type)> {
        let target = self.resolve_type(ty);
        let mut wanted = self.wanted_in_conversion(value, target.filter(|_| !is_parse));
        if matches!(wanted, Some(Type::Pointer(_) | Type::Function(_)))
            && literal_type(value, false).is_some()
        {
            // A number written there is an address.
            wanted = Some(Type::unsigned(64));
        }
        let value = self.expr(value, wanted);
        let (target, value) = (target?, value?);
        let shown = self.show(target);
        if !is_parse && self.is_guest(value.ty) {
            let value = self.guest_conversion(value, target)?;
            return Some((value.kind, value.ty));
        }
        if !is_parse {
            let span = value.span.to(ty.name.span);
            if let Some(converted) = self.pointer_conversion(&value, target, span) {
                return converted;
            }
        }
        if target == Type::Char && !is_parse {
            return self.char_from(value);
        }
        if !target.is_number() {
            self.error(ty.name.span, format!("cannot convert to `{shown}`"));
            return None;
        }
        let found = self.show(value.ty);
        if is_parse && value.ty != Type::String {
            self.error(
                value.span,
                format!("`parse` converts a string, found `{found}`"),
            );
            return None;
        }
        if !is_parse && value.ty == Type::String {
            let message = format!("cannot convert `{found}` to `{shown}` with `as`");
            self.diagnostics.push(
                Diagnostic::error(value.span, message)
                    .with_help(format!("write `text.parse::<{shown}>()`")),
            );
            return None;
        }
        self.converted(value, target)
    }

    /// Checks a call such as `u8(x)`.
    fn conversion(
        &mut self,
        ty: Type,
        callee: &ast::Name,
        args: Vec<Option<hir::Expr>>,
        span: Span,
    ) -> Option<(hir::ExprKind, Type)> {
        if ty == Type::Any {
            self.expect_args(&callee.text, 1, args.len(), span)?;
            let value = self.expect(args.into_iter().next()?, Some(ty))?;
            return Some((value.kind, ty));
        }
        if let [Some(value)] = args.as_slice() {
            if self.is_guest(value.ty) && ty != Type::String {
                let value = value.clone();
                let value = if ty == Type::Bool {
                    self.guest_truth(value)?
                } else {
                    self.guest_conversion(value, ty)?
                };
                return Some((value.kind, value.ty));
            }
        }
        if !ty.is_number() && !matches!(ty, Type::String | Type::Char) {
            let ty = self.show(ty);
            self.error(callee.span, format!("cannot convert to `{ty}`"));
            return None;
        }
        self.expect_args(&callee.text, 1, args.len(), span)?;
        let value = args.into_iter().next()??;
        if ty == Type::String {
            self.uses_string(span);
            return Some((self.text_of(value)?.kind, ty));
        }
        if ty == Type::Char {
            return self.char_from(value);
        }
        self.converted(value, ty)
    }

    /// Converts a number to the character that has it in Unicode.
    fn char_from(&mut self, value: hir::Expr) -> Option<(hir::ExprKind, Type)> {
        if matches!(value.ty, Type::Int(_) | Type::Char) {
            return Some((hir::ExprKind::Convert(Box::new(value)), Type::Char));
        }
        let (found, ty) = (self.show(value.ty), self.show(Type::Char));
        let mut error =
            Diagnostic::error(value.span, format!("cannot convert `{found}` to `{ty}`"));
        if value.ty == Type::String {
            error = error.with_help(
                "a `char` goes between single quotes, and `text.chars()` gives those of a text",
            );
        } else if value.ty == Type::Any {
            error = error.with_help(FIND_TYPE);
        }
        self.diagnostics.push(error);
        None
    }

    /// Converts a number or string to a type of number, or a `char` to one of integers.
    fn converted(&mut self, value: hir::Expr, ty: Type) -> Option<(hir::ExprKind, Type)> {
        let has_number = value.ty == Type::Char && matches!(ty, Type::Int(_));
        if !value.ty.is_number() && value.ty != Type::String && !has_number {
            let (found, ty) = (self.show(value.ty), self.show(ty));
            let mut error =
                Diagnostic::error(value.span, format!("cannot convert `{found}` to `{ty}`"));
            if value.ty == Type::Any {
                error = error.with_help(FIND_TYPE);
            }
            self.diagnostics.push(error);
            return None;
        }
        Some((hir::ExprKind::Convert(Box::new(value)), ty))
    }

    /// Whether `print` and `string(...)` accept values of a type.
    fn has_text(&self, ty: Type) -> bool {
        // The text of a task would hide that an `await` is missing.
        !self.owns(ty)
            && !matches!(
                self.innermost(ty),
                Type::Void | Type::Sync(_) | Type::Closure(_)
            )
    }

    /// Whether one side is a string and the other could be written inside it.
    fn is_text_with_value(&self, left: Type, right: Type) -> bool {
        (left == Type::String) != (right == Type::String)
            && self.has_text(left)
            && self.has_text(right)
    }

    fn expect_args(&mut self, name: &str, wanted: usize, given: usize, span: Span) -> Option<()> {
        if wanted == given {
            return Some(());
        }
        let noun = if wanted == 1 { "argument" } else { "arguments" };
        let verb = if given == 1 { "was" } else { "were" };
        self.error(
            span,
            format!("`{name}` takes {wanted} {noun}, but {given} {verb} given"),
        );
        None
    }
}

/// Whether a name is one of the built-in functions that write a value.
fn is_print(name: &str) -> bool {
    name == PRINT || name == PRINTLN
}

fn fits(magnitude: u128, negative: bool, ty: Type) -> bool {
    let Type::Int(int) = ty else { return false };
    let limit = if negative {
        int.min().unsigned_abs()
    } else {
        int.max()
    };
    magnitude <= limit
}

/// A `char` that is known. As every value of the type, it is the number in Unicode.
fn char_literal(value: char) -> hir::ExprKind {
    hir::ExprKind::Int(i128::from(u32::from(value)))
}

/// How a program writes a `char` with this number.
fn show_char(number: i128) -> String {
    let c = u32::try_from(number).ok().and_then(char::from_u32);
    format!("{:?}", c.unwrap_or_default())
}

/// Whether a text is one character where a `char` goes.
fn is_char(text: &str, wanted: Option<Type>) -> bool {
    wanted == Some(Type::Char) && text.chars().count() == 1
}

/// The same number as another type of number.
fn as_number(value: hir::Expr, ty: Type) -> hir::Expr {
    if value.ty == ty {
        return value;
    }
    hir::Expr {
        span: value.span,
        kind: hir::ExprKind::Convert(Box::new(value)),
        ty,
    }
}

/// The variable that a declaration or assignment is about.
/// The first place of a statement that does something, if it is known.
fn start_of(statement: &ast::Stmt) -> Option<Span> {
    Some(match statement {
        ast::Stmt::Let { name, .. }
        | ast::Stmt::Declare { name, .. }
        | ast::Stmt::For { name, .. }
        | ast::Stmt::ForEach { name, .. }
        | ast::Stmt::Lock { name, .. } => name.span,
        ast::Stmt::Assign { target, .. } => target.variable.span,
        ast::Stmt::Return { span, .. }
        | ast::Stmt::Throw { span, .. }
        | ast::Stmt::Break(span, _)
        | ast::Stmt::Continue(span, _) => *span,
        ast::Stmt::Together(parts) | ast::Stmt::Unpack { parts, .. } => {
            return parts.first().and_then(start_of);
        }
        ast::Stmt::ForSteps { first, .. } => return first.first().and_then(start_of),
        ast::Stmt::If { branches, .. } => branches[0].condition.span,
        ast::Stmt::While { condition, .. } => condition.span,
        ast::Stmt::Labeled { statement, .. } | ast::Stmt::LoopElse { statement, .. } => {
            return start_of(statement);
        }
        ast::Stmt::Match { subject, .. } => subject.span,
        ast::Stmt::Expr(expr) => expr.span,
        // These only have other statements.
        ast::Stmt::Loop { .. }
        | ast::Stmt::DoWhile { .. }
        | ast::Stmt::Try { .. }
        | ast::Stmt::Global(_)
        | ast::Stmt::Unsafe(_)
        | ast::Stmt::Defer(_) => return None,
    })
}

fn variable_of(statement: &ast::Stmt) -> &ast::Name {
    match statement {
        ast::Stmt::Let { name, .. } | ast::Stmt::Declare { name, .. } => name,
        ast::Stmt::Assign { target, .. } => &target.variable,
        _ => unreachable!("only these have a variable"),
    }
}

/// The type an expression made only of number literals has by itself, or `None`
/// for any other expression.
/// A loop that runs once, so that `Break` can leave it.
fn once(mut body: Vec<hir::Stmt>, completes: bool) -> hir::Stmt {
    if completes {
        body.push(hir::Stmt::Break(0));
    }
    hir::Stmt::Loop {
        condition: None,
        body,
        step: Vec::new(),
    }
}

fn literal_type(expr: &ast::Expr, is_high: bool) -> Option<Type> {
    match &expr.kind {
        ast::ExprKind::Int(_) => Some(Type::INT),
        ast::ExprKind::Float(..) => Some(Type::FLOAT),
        ast::ExprKind::Unary {
            op: UnaryOp::Neg | UnaryOp::Flip,
            operand,
        } => literal_type(operand, is_high),
        ast::ExprKind::Binary {
            op:
                op @ (BinaryOp::Add
                | BinaryOp::Sub
                | BinaryOp::Mul
                | BinaryOp::Div
                | BinaryOp::FloorDiv
                | BinaryOp::Rem
                | BinaryOp::BitAnd
                | BinaryOp::BitOr
                | BinaryOp::BitXor
                | BinaryOp::ShiftLeft
                | BinaryOp::ShiftRight
                | BinaryOp::Pow),
            lhs,
            rhs,
        } => match (literal_type(lhs, is_high)?, literal_type(rhs, is_high)?) {
            _ if is_high && *op == BinaryOp::Div => Some(Type::FLOAT),
            (Type::INT, Type::INT) => Some(Type::INT),
            _ => Some(Type::FLOAT),
        },
        _ => None,
    }
}
